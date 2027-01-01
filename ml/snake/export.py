"""Writes a trained network as the float32 weights `Net` in `crates/lab/snake` reads."""

import argparse
from pathlib import Path

import numpy as np
import torch

from net import SnakeNet


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("net", type=Path)
    parser.add_argument("out", type=Path)
    options = parser.parse_args()
    net = SnakeNet()
    net.load_state_dict(torch.load(options.net, map_location="cpu"))
    layers = [layer for layer in net.eyes if isinstance(layer, torch.nn.Conv2d)]
    layers += [layer for layer in net.mind if isinstance(layer, torch.nn.Linear)]
    layers.append(net.turn)
    weights = [part.detach().numpy().ravel() for layer in layers for part in (layer.weight, layer.bias)]
    np.concatenate(weights).astype("<f4").tofile(options.out)


if __name__ == "__main__":
    main()
