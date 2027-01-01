"""Games written by `tictactoe-selfplay`, as tensors of positions."""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import torch
from torch import Tensor

SIDE: int = 15
CELLS: int = SIDE * SIDE


@dataclass
class Positions:
    """One entry per position; `stones` is 1 for the side to move, 2 for the other, 0 for none."""

    stones: Tensor  # (n, 225) uint8
    result: Tensor  # (n,) float: 1 the side to move won, 0 it lost, 0.5 a draw
    policy: Tensor  # (n, top) int64 cells worth playing, padded with 0
    policy_share: Tensor  # (n, top) float share of each, 0 in the padding
    game: Tensor  # (n,) int64 number of the game

    def __len__(self) -> int:
        return len(self.stones)

    def split(self, held_out_share: float = 0.05) -> tuple["Positions", "Positions"]:
        """Whole games are held out: positions of one game are too alike."""
        held_out = self.game % round(1 / held_out_share) == 0
        return self.select(~held_out), self.select(held_out)

    def select(self, index: Tensor) -> "Positions":
        return Positions(*(getattr(self, name)[index] for name in self.__dataclass_fields__))


def read_games(paths: Sequence[Path], top: int = 16) -> Positions:
    stones: list[np.ndarray] = []
    results: list[float] = []
    cells: list[list[int]] = []
    shares: list[list[float]] = []
    games: list[int] = []
    game = 0
    for path in paths:
        data = path.read_bytes()
        at = 0
        while at < len(data):
            opening, winner, moves = data[at : at + 3]
            at += 3
            board = np.zeros(CELLS, np.uint8)  # 1 is X, 2 is O
            for number in range(moves):
                cell, count = data[at : at + 2]
                at += 2
                searched = [(data[at + 2 * i + 1], data[at + 2 * i]) for i in range(count)]
                at += 2 * count
                mover = 1 + number % 2
                if number >= opening:
                    stones.append(board if mover == 1 else SWAPPED[board])
                    results.append(0.5 if winner == 0 else float(winner == mover))
                    searched = sorted(searched, reverse=True)[:top] or [(255, cell)]
                    total = sum(share for share, _ in searched)
                    padding = [0] * (top - len(searched))
                    cells.append([where for _, where in searched] + padding)
                    shares.append([share / total for share, _ in searched] + padding)
                    games.append(game)
                board = board.copy()
                board[cell] = mover
            game += 1
    return Positions(
        torch.from_numpy(np.stack(stones)),
        torch.tensor(results, dtype=torch.float32),
        torch.tensor(cells, dtype=torch.int64),
        torch.tensor(shares, dtype=torch.float32),
        torch.tensor(games),
    )


SWAPPED = np.array([0, 2, 1], np.uint8)


def has_four_in_five(stones: Tensor) -> Tensor:
    """Whether either side completes a line with one mark: the search never evaluates those."""
    board = stones.view(-1, 1, SIDE, SIDE)
    found = torch.zeros(len(stones), dtype=torch.bool, device=stones.device)
    kernels = torch.zeros(4, 1, 5, 5, device=stones.device)
    for step in range(5):
        kernels[0, 0, 2, step] = kernels[1, 0, step, 2] = 1
        kernels[2, 0, step, step] = kernels[3, 0, step, 4 - step] = 1
    # Beyond the edge nobody can complete a line: it counts as the other side's.
    for own, other in ((1, 2), (2, 1)):
        owned = torch.nn.functional.conv2d((board == own).float(), kernels, padding=2)
        outside = torch.nn.functional.pad((board == other).float(), (2, 2, 2, 2), value=1)
        blocked = torch.nn.functional.conv2d(outside, kernels)
        found |= ((owned > 3.5) & (blocked < 0.5)).flatten(1).any(1)
    return found
