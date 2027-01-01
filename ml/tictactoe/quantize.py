"""Turns a trained network into the small whole-number one of the game's `intuition` bot: the
policy alone, a byte per weight. `PolicyNet` in `crates/games/tictactoe` reads and runs it.
"""

import argparse
import sys
from pathlib import Path

import torch
from torch import Tensor

from games import read_games
from train_net import BLOCKS, CHANNELS, Net, planes_of

sys.path.append(str(Path(__file__).resolve().parents[1]))
from small_net import quantized, scale_for  # noqa: E402

# The head's logits come out in 256ths.
LOGIT_SCALE: int = 256


def greatest_activation(net: Net, stones: Tensor) -> float:
    """Over what the blocks are fed and the activations inside them."""
    greatest = 0.0

    def note(activations: Tensor) -> Tensor:
        nonlocal greatest
        greatest = max(greatest, float(activations.max()))
        return activations

    with torch.inference_mode():
        for chunk in stones.split(4096):
            x = note(torch.relu(net.stem_norm(net.stem(planes_of(chunk)))))
            for block in net.blocks:
                y = note(torch.relu(block.first_norm(block.first(x))))
                x = note(torch.relu(x + block.second_norm(block.second(y))))
    return greatest


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("checkpoint", type=Path)
    parser.add_argument("games", nargs="+", type=Path, help="to see how large activations get")
    parser.add_argument("--out", type=Path, required=True)
    options = parser.parse_args()

    net = Net()
    net.load_state_dict(torch.load(options.checkpoint))
    net = net.cuda().eval()
    stones = read_games(options.games).stones.cuda()
    greatest = greatest_activation(net, stones)
    scale = scale_for(greatest)
    print(f"activations up to {greatest:.1f}, {scale:.1f} steps to one")

    folded = [weight.detach() for weight in net.weights()]
    convolutions = 1 + 2 * BLOCKS
    layers: list[bytes] = []
    for number in range(convolutions):
        weight, bias = folded[2 * number], folded[2 * number + 1]
        scale_in = 1.0 if number == 0 else scale
        layers.append(quantized(weight.flatten(2), bias, scale_in, scale))
    weight, bias = folded[2 * convolutions], folded[2 * convolutions + 1]
    layers.append(quantized(weight.view(1, CHANNELS, 1), bias, scale, LOGIT_SCALE))
    data = b"".join(layers)
    options.out.write_bytes(data)
    print(f"{len(data)} bytes")


if __name__ == "__main__":
    main()
