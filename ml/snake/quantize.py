"""Turns a trained network into the small whole-number one of the game's `neural` bot, a byte per
weight. `SteeringNet` in `crates/games/snake` reads and runs it."""

import argparse
import sys
from pathlib import Path

import torch
from torch import Tensor, nn

from net import INPUTS, SnakeNet, inputs_of
from snake_gym import NUMBERS, Gym

sys.path.append(str(Path(__file__).resolve().parents[1]))
from small_net import quantized, scale_for  # noqa: E402

# What one is in an input.
INPUT_UNIT: int = 40
LOGIT_SCALE: int = 1024


def greatest_activations(net: SnakeNet, gym: Gym, ticks: int) -> list[float]:
    """Of every layer but the last, over games the network plays."""
    layers = [layer for layer in [*net.eyes, *net.mind] if isinstance(layer, nn.ReLU)]
    greatest: list[float] = [0.0] * len(layers)

    def note(number: int, activations: Tensor) -> None:
        greatest[number] = max(greatest[number], float(activations.max()))

    hooks = [
        layer.register_forward_hook(lambda _layer, _inputs, out, number=number: note(number, out))
        for number, layer in enumerate(layers)
    ]
    with torch.inference_mode():
        for _ in range(ticks):
            tick = gym.peek()
            logits, _ = net(tick.cells, tick.numbers)
            gym.turn(torch.distributions.Categorical(logits=logits).sample())
    for hook in hooks:
        hook.remove()
    return greatest


def cell_by_cell(weight: Tensor, channels: int, side: int, near: int) -> Tensor:
    """The game lists what the mind sees by cell, then channel; PyTorch by channel, then cell."""
    far, close, numbers = weight.split([channels * side**2, INPUTS * near**2, NUMBERS], 1)
    far = far.unflatten(1, (channels, side**2)).transpose(1, 2).flatten(1)
    close = close.unflatten(1, (INPUTS, near**2)).transpose(1, 2).flatten(1)
    return torch.cat([far, close, numbers], 1)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("net", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--gym", type=Path, required=True)
    parser.add_argument("--ticks", type=int, default=400)
    options = parser.parse_args()

    net = SnakeNet()
    net.load_state_dict(torch.load(options.net, map_location="cpu"))
    net.eval()
    with Gym(options.gym, 64, 4, "--seed", "5", "--with-bots", "50", device="cpu") as gym:
        greatest = greatest_activations(net, gym, options.ticks)
        side = net.eyes(inputs_of(gym.peek().cells[:1])).shape[-1]
    print("activations up to " + ", ".join(f"{value:.1f}" for value in greatest))
    # The mind also sees the inputs, brought to the scale of the eyes' last layer.
    scales = [float(int(scale_for(value))) for value in greatest]

    layers: list[bytes] = []
    scale_in = float(INPUT_UNIT)
    eyes = [layer for layer in net.eyes if isinstance(layer, nn.Conv2d)]
    for layer, scale in zip(eyes, scales, strict=False):
        assert layer.bias is not None
        layers.append(quantized(layer.weight.detach().flatten(2), layer.bias.detach(), scale_in, scale))
        scale_in = scale
    unit = int(scale_in)
    mind = net.mind[0]
    assert isinstance(mind, nn.Linear)
    weight = cell_by_cell(mind.weight.detach(), eyes[-1].out_channels, side, net.near)
    layers.append(quantized(weight[:, :, None], mind.bias.detach(), scale_in, scales[-1]))
    turn = net.turn
    layers.append(quantized(turn.weight.detach()[:, :, None], turn.bias.detach(), scales[-1], LOGIT_SCALE))
    data = unit.to_bytes(4, "little") + b"".join(layers)
    options.out.write_bytes(data)
    print(f"{len(data)} bytes")


if __name__ == "__main__":
    main()
