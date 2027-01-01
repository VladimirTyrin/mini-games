"""Trains the network of the `zero` and `intuition` bots: a small residual convolutional net that
names promising moves (policy) and the likely winner (value).

Writes float32 weights in the order `Net` in `crates/lab/tictactoe` reads them, batch
normalization folded into the convolutions.
"""

import argparse
import time
from collections.abc import Iterator
from pathlib import Path

import numpy as np
import torch
from torch import Tensor, nn

from games import SIDE, Positions, read_games

CHANNELS = 48
BLOCKS = 5


class Block(nn.Module):
    def __init__(self) -> None:
        super().__init__()
        self.first = nn.Conv2d(CHANNELS, CHANNELS, 3, padding=1, bias=False)
        self.first_norm = nn.BatchNorm2d(CHANNELS)
        self.second = nn.Conv2d(CHANNELS, CHANNELS, 3, padding=1, bias=False)
        self.second_norm = nn.BatchNorm2d(CHANNELS)

    def forward(self, x: Tensor) -> Tensor:
        y = torch.relu(self.first_norm(self.first(x)))
        return torch.relu(x + self.second_norm(self.second(y)))


class Net(nn.Module):
    def __init__(self) -> None:
        super().__init__()
        self.stem = nn.Conv2d(3, CHANNELS, 3, padding=1, bias=False)
        self.stem_norm = nn.BatchNorm2d(CHANNELS)
        self.blocks = nn.ModuleList(Block() for _ in range(BLOCKS))
        self.policy = nn.Conv2d(CHANNELS, 1, 1)
        self.value_hidden = nn.Linear(2 * CHANNELS, 64)
        self.value = nn.Linear(64, 1)

    def forward(self, planes: Tensor) -> tuple[Tensor, Tensor]:
        x = torch.relu(self.stem_norm(self.stem(planes)))
        for block in self.blocks:
            x = block(x)
        pooled = torch.cat([x.mean((2, 3)), x.amax((2, 3))], 1)
        value = self.value(torch.relu(self.value_hidden(pooled)))
        return self.policy(x).flatten(1), value.squeeze(1)

    def weights(self) -> Iterator[Tensor]:
        def folded(conv: nn.Conv2d, norm: nn.BatchNorm2d) -> Iterator[Tensor]:
            scale = norm.weight / (norm.running_var + norm.eps).sqrt()
            yield conv.weight * scale.view(-1, 1, 1, 1)
            yield norm.bias - norm.running_mean * scale

        yield from folded(self.stem, self.stem_norm)
        for block in self.blocks:
            yield from folded(block.first, block.first_norm)
            yield from folded(block.second, block.second_norm)
        for layer in (self.policy, self.value_hidden, self.value):
            yield layer.weight
            yield layer.bias


def planes_of(stones: Tensor) -> Tensor:
    """Own marks, the other side's, and ones: what lies beyond the edge is 0 in all three."""
    board = stones.view(-1, SIDE, SIDE)
    return torch.stack([board == 1, board == 2, torch.ones_like(board)], 1).float()


def symmetric(board: Tensor, kind: int) -> Tensor:
    """One of the 8 symmetries of the last two dimensions."""
    if kind >= 4:
        board = board.transpose(-1, -2)
    return torch.rot90(board, kind % 4, (-2, -1))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("games", nargs="+", type=Path)
    parser.add_argument(
        "--old-games",
        nargs="+",
        type=Path,
        default=[],
        help="games of a weaker player, a quarter of what is trained on",
    )
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--resume", type=Path, help="a checkpoint (.pt) to go on from")
    parser.add_argument("--minutes", type=float, default=8)
    parser.add_argument("--rate", type=float, default=2e-3)
    options = parser.parse_args()
    torch.manual_seed(1)
    torch.backends.cudnn.benchmark = True

    train, test = read_games(options.games).split()
    print(f"{len(train)} positions, {len(test)} held out")

    def to_gpu(part: Positions) -> tuple[Tensor, Tensor, Tensor]:
        target = torch.zeros(len(part), SIDE * SIDE)
        target.scatter_add_(1, part.policy, part.policy_share)
        return part.stones.cuda(), target.half().cuda(), part.result.cuda()

    pools = [to_gpu(train)]
    batch = 1024
    shares = [batch]
    if options.old_games:
        pools.append(to_gpu(read_games(options.old_games)))
        shares = [batch * 3 // 4, batch // 4]
    test_stones, test_targets, test_results = to_gpu(test)

    net = Net().cuda()
    if options.resume:
        net.load_state_dict(torch.load(options.resume))
    optimizer = torch.optim.AdamW(net.parameters(), lr=options.rate, weight_decay=1e-4)
    value_loss = nn.BCEWithLogitsLoss()

    def policy_loss(logits: Tensor, target: Tensor) -> Tensor:
        return -(target * torch.log_softmax(logits, 1)).sum(1).mean()

    def draw() -> list[Tensor]:
        """Stones, policy targets and results of a random batch."""
        parts: list[list[Tensor]] = []
        for pool, share in zip(pools, shares, strict=True):
            index = torch.randint(len(pool[0]), (share,), device="cuda")
            parts.append([tensor[index] for tensor in pool])
        return [torch.cat(tensors) for tensors in zip(*parts, strict=True)]

    started = time.time()
    step = 0
    while (done := (time.time() - started) / (60 * options.minutes)) < 1:
        stones, targets, results = draw()
        # One cycle by the clock: a short warm-up, then a cosine down to nothing.
        rate = min(1, done * 20) * 0.5 * (1 + np.cos(np.pi * done))
        for group in optimizer.param_groups:
            group["lr"] = options.rate * rate
        kind = step % 8
        planes = symmetric(planes_of(stones), kind)
        target = symmetric(targets.float().view(-1, SIDE, SIDE), kind).flatten(1)
        with torch.autocast("cuda", dtype=torch.bfloat16):
            policy, value = net(planes)
        loss = policy_loss(policy.float(), target) + value_loss(value.float(), results)
        optimizer.zero_grad()
        loss.backward()
        optimizer.step()
        step += 1
        if step % 2000 == 0:
            print(f"step {step}, {done:.0%}: loss {loss.item():.3f}", flush=True)

    net.eval()
    with torch.no_grad():
        outputs = [net(planes_of(chunk)) for chunk in test_stones.split(4096)]
        policy = torch.cat([policy for policy, _ in outputs])
        value = torch.cat([value for _, value in outputs])
        same_move = (policy.argmax(1) == test_targets.argmax(1)).float().mean()
        winner = ((value > 0) == (test_results > 0.5)).float().mean()
        print(
            f"held out after {step} steps: policy loss {policy_loss(policy, test_targets.float()):.3f}, "
            f"same move {same_move:.1%}, value loss {value_loss(value, test_results):.3f}, "
            f"winner named {winner:.1%}"
        )
        flat = torch.cat([weight.flatten() for weight in net.weights()])
        options.out.write_bytes(flat.cpu().numpy().astype("<f4").tobytes())
    torch.save(net.state_dict(), options.out.with_suffix(".pt"))
    print(f"{flat.numel()} weights")


if __name__ == "__main__":
    main()
