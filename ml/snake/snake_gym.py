"""`snake-gym` (crates/lab/snake) from Python: many games of snake, a tick of all at a time."""

import subprocess
from dataclasses import dataclass
from pathlib import Path
from types import TracebackType

import numpy as np
import torch
from torch import Tensor

SIDE: int = 21
PLANES: int = 6
NUMBERS: int = 8
# What the gym advises when it has no advice.
NO_ADVICE: int = 3


@dataclass(frozen=True)
class Tick:
    """What every chair sees and how its last turn went; the gym's `main.rs` tells the rest."""

    busy: Tensor
    over: Tensor
    won: Tensor
    advice: Tensor
    reward: Tensor
    numbers: Tensor
    cells: Tensor


class Gym:
    def __init__(
        self, program: Path, tables: int, chairs: int, *options: str, device: str = "cuda"
    ) -> None:
        self.device = device
        self.chairs = tables * chairs
        command = [str(program), "--tables", str(tables), "--chairs", str(chairs), *options]
        self.process = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=1 << 20
        )
        per_chair = 4 + 4 + 4 * NUMBERS + PLANES * SIDE * SIDE
        # Pinned memory reaches the graphics card while the processor goes on.
        self.buffer = torch.empty(
            self.chairs * per_chair, dtype=torch.uint8, pin_memory=device == "cuda"
        )
        self.seen: Tick | None = None

    def __enter__(self) -> "Gym":
        return self

    def __exit__(
        self,
        kind: type[BaseException] | None,
        error: BaseException | None,
        trace: TracebackType | None,
    ) -> None:
        if self.process.stdin:
            self.process.stdin.close()
        self.process.kill()
        self.process.wait()

    def peek(self) -> Tick:
        """The tick now; the same one until `turn`."""
        if self.seen is None:
            self.seen = self._read()
        return self.seen

    def _read(self) -> Tick:
        assert self.process.stdout
        view = memoryview(self.buffer.numpy()).cast("B")
        if self.process.stdout.readinto(view) != len(view):
            raise RuntimeError("the gym is gone")
        everything = self.buffer.to(self.device)
        count = self.chairs
        flags = everything[: 4 * count].view(4, count)
        reward = everything[4 * count : 8 * count].view(torch.float32)
        numbers_end = 8 * count + 4 * NUMBERS * count
        return Tick(
            busy=flags[0].bool(),
            over=flags[1].bool(),
            won=flags[2].bool(),
            advice=flags[3].long(),
            reward=reward,
            numbers=everything[8 * count : numbers_end].view(torch.float32).view(count, NUMBERS),
            cells=everything[numbers_end:].view(count, PLANES, SIDE, SIDE),
        )

    def turn(self, turns: Tensor) -> None:
        assert self.process.stdin
        self.process.stdin.write(turns.to(torch.uint8).cpu().numpy().astype(np.uint8).tobytes())
        self.process.stdin.flush()
        self.seen = None
