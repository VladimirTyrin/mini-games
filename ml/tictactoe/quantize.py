"""Turns a trained network into the small whole-number one of the game's `intuition` bot: the
policy alone, a byte per weight. `PolicyNet` in `crates/games/tictactoe` reads and runs it.

Every activation is a whole number, `ACTIVATION_SCALE` times smaller or larger than the trained
one; a layer's sums are brought back to that scale by a multiplier per output channel.
"""

import argparse
from pathlib import Path

import numpy as np
import torch
from torch import Tensor

from games import read_games
from train_net import BLOCKS, CHANNELS, Net, planes_of

MAX_ACTIVATION: int = 4095
MAX_WEIGHT: int = 127
# Binary digits after the point.
MULTIPLIER_BITS: int = 20
BIAS_BITS: int = 8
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


def quantized(weight: Tensor, bias: Tensor, scale_in: float, scale_out: float) -> bytes:
    """`weight` is (output, input, neighbour); written neighbour by neighbour, input by input."""
    step = weight.abs().amax((1, 2)).clamp(min=1e-9) / MAX_WEIGHT
    weights = (weight / step[:, None, None]).round().permute(2, 1, 0)
    multipliers = (step * scale_out / scale_in * 2**MULTIPLIER_BITS).round()
    biases = (bias * scale_out * 2**BIAS_BITS).round()
    parts: list[np.ndarray] = [weights.cpu().numpy().astype("i1")]
    parts += [numbers.cpu().numpy().astype("<i4") for numbers in (multipliers, biases)]
    return b"".join(part.tobytes() for part in parts)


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
    # A little room for positions not seen here; what still does not fit is cut off.
    scale = MAX_ACTIVATION / (1.1 * greatest)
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
