"""Trains the evaluation of the `lines` bot: a weight for every pattern of seven cells in a line.

The value of a position for the side to move is the sum of its patterns' weights, fitted so that
its sigmoid predicts the result (logistic regression). Writes little-endian int16 weights.
"""

import argparse
from pathlib import Path

import torch
from torch import Tensor

from games import SIDE, has_four_in_five, read_games

CELLS = 7
PATTERNS = 4**CELLS
# Points per logit, so the trained values are on about the scale of the built-in evaluation.
SCALE = 400


def pattern_numbers(stones: Tensor) -> Tensor:
    """(n, 900) numbers of the patterns, as `LineWeights` in the game crate counts them."""
    reach = CELLS // 2
    board = torch.nn.functional.pad(stones.view(-1, SIDE, SIDE).long(), (reach,) * 4, value=3)
    size = SIDE + 2 * reach
    flat = board.view(-1, size * size)
    rows, columns = torch.meshgrid(torch.arange(SIDE), torch.arange(SIDE), indexing="ij")
    centres = ((rows + reach) * size + columns + reach).flatten().to(stones.device)
    numbers: list[Tensor] = []
    for stride in (1, size, size + 1, size - 1):
        number = torch.zeros(len(stones), len(centres), dtype=torch.long, device=stones.device)
        for place in range(CELLS):
            number = number + (flat[:, centres + (place - reach) * stride] << (2 * place))
        numbers.append(number)
    return torch.cat(numbers, 1)


def mirrored() -> Tensor:
    numbers = torch.arange(PATTERNS)
    result = torch.zeros_like(numbers)
    for place in range(CELLS):
        result |= ((numbers >> (2 * place)) & 3) << (2 * (CELLS - 1 - place))
    return result


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("games", nargs="+", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--epochs", type=int, default=5)
    parser.add_argument("--decay", type=float, default=2e-6)
    options = parser.parse_args()
    torch.manual_seed(1)

    train, test = read_games(options.games).split()
    parts: list[tuple[Tensor, Tensor]] = []
    for part in (train, test):
        stones = part.stones.cuda()
        keep = torch.cat([~has_four_in_five(chunk) for chunk in stones.split(65536)])
        numbers = torch.cat([pattern_numbers(chunk).short() for chunk in stones[keep].split(65536)])
        parts.append((numbers, part.result.cuda()[keep]))
    (numbers, results), (test_numbers, test_results) = parts
    print(f"{len(numbers)} positions, {len(test_numbers)} held out")

    table = torch.zeros(PATTERNS, device="cuda", requires_grad=True)
    mirror = mirrored().cuda()
    optimizer = torch.optim.Adam([table], lr=0.01)
    schedule = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, options.epochs)
    loss_of = torch.nn.BCEWithLogitsLoss()

    def values(batch: Tensor) -> Tensor:
        weights = (table + table[mirror]) / 2
        return weights[batch.int()].sum(1)

    for epoch in range(options.epochs):
        for index in torch.randperm(len(numbers), device="cuda").split(8192):
            loss = loss_of(values(numbers[index]), results[index])
            loss = loss + options.decay * table.square().sum()
            optimizer.zero_grad()
            loss.backward()
            optimizer.step()
        schedule.step()
        with torch.no_grad():
            value = torch.cat([values(chunk) for chunk in test_numbers.split(65536)])
            test_loss = loss_of(value, test_results)
            right = ((value > 0) == (test_results > 0.5)).float().mean()
        print(f"epoch {epoch + 1}: held-out loss {test_loss:.4f}, winner named {right:.1%}")

    weights = ((table + table[mirror]) / 2 * SCALE).round().clamp(-32768, 32767).short()
    options.out.write_bytes(weights.cpu().numpy().astype("<i2").tobytes())


if __name__ == "__main__":
    main()
