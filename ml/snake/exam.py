"""How often a network wins with the strong bot in every other seat, on the game's own settings."""

import argparse
import math
from pathlib import Path

import torch

from net import SnakeNet
from snake_gym import Gym


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("net", type=Path)
    parser.add_argument("--gym", type=Path, required=True)
    parser.add_argument("--chairs", type=int, default=4)
    parser.add_argument("--games", type=int, default=2000)
    options = parser.parse_args()
    net = SnakeNet()
    net.load_state_dict(torch.load(options.net))
    net = net.cuda().eval()
    # Every table plays the same number of games: short ones, soon lost, must not count more.
    tables = 500
    each = options.games // tables
    with Gym(options.gym, tables, options.chairs, "--exam", "--seed", "77", "--longest-game", "1200") as gym, torch.inference_mode():
        games = torch.zeros(gym.chairs, device="cuda").view(tables, -1).sum(1)
        won = torch.zeros_like(games)
        while bool((games < each).any()):
            tick = gym.peek()
            counted = games < each
            over = tick.over.view(tables, -1).any(1)
            won += tick.won.view(tables, -1).any(1) & counted
            games += over & counted
            gym.turn(net(tick.cells, tick.numbers)[0].argmax(1))
    share = float(won.sum() / games.sum())
    margin = 1.96 * math.sqrt(share * (1 - share) / float(games.sum()))
    print(f"{options.net.name}: {100 * share:.1f} % +- {100 * margin:.1f} of {int(games.sum())} games won")


if __name__ == "__main__":
    main()
