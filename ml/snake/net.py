"""The snake's network: what it sees, turned so that it heads up, to a turn and a forecast."""

import torch
from torch import Tensor, nn

from snake_gym import NUMBERS, PLANES, SIDE

# The planes of `Sight` as the network gets them: some of the gym's planes become several.
INPUTS: int = 9
TURNS: int = 3


def inputs_of(cells: Tensor) -> Tensor:
    """`cells` are the gym's bytes, (chair, plane, row, column)."""
    clearing = cells[:, 0].float()
    own = cells[:, 1].float()
    taken = (clearing > 0).float()
    return torch.stack(
        [
            taken,
            own,
            # Clears soon, later, never.
            (clearing / 8).clamp(max=1),
            (clearing / 40).clamp(max=1),
            (clearing == 255).float(),
            cells[:, 2].float(),
            cells[:, 3].float() / 2,
            cells[:, 4].float(),
            cells[:, 5].float(),
        ],
        1,
    )


class SnakeNet(nn.Module):
    def __init__(self) -> None:
        super().__init__()
        self.eyes = nn.Sequential(
            nn.Conv2d(INPUTS, 32, 3, padding=1),
            nn.ReLU(),
            nn.Conv2d(32, 48, 3, stride=2, padding=1),
            nn.ReLU(),
            nn.Conv2d(48, 64, 3, padding=1),
            nn.ReLU(),
            nn.Conv2d(64, 64, 3, stride=2, padding=1),
            nn.ReLU(),
            nn.Conv2d(64, 64, 3, padding=1),
            nn.ReLU(),
            nn.Conv2d(64, 32, 1),
            nn.ReLU(),
        )
        side = ((SIDE + 1) // 2 + 1) // 2
        # The cells right around the head matter most and come in unblurred.
        self.near = 5
        self.mind = nn.Sequential(
            nn.Linear(32 * side * side + INPUTS * self.near**2 + NUMBERS, 192), nn.ReLU()
        )
        self.turn = nn.Linear(192, TURNS)
        self.forecast = nn.Linear(192, 1)
        nn.init.orthogonal_(self.turn.weight, 0.01)
        nn.init.orthogonal_(self.forecast.weight, 1.0)

    def forward(self, cells: Tensor, numbers: Tensor) -> tuple[Tensor, Tensor]:
        inputs = inputs_of(cells)
        first = (SIDE - self.near) // 2
        near = inputs[:, :, first : first + self.near, first : first + self.near]
        seen = self.eyes(inputs.contiguous(memory_format=torch.channels_last))
        mind = self.mind(torch.cat([seen.flatten(1), near.flatten(1), numbers], 1))
        return self.turn(mind), self.forecast(mind).squeeze(1)
