"""Teaches the snake's network: first to turn as the strong bot does, then by playing.

`imitate` lets the network play, with the teacher at its side telling what it would have done
(so it also learns to get out of trouble the teacher never gets into). `play` is PPO: the network
plays against itself and the built-in bots and makes more likely whatever went better than it
expected.
"""

import argparse
import time
from dataclasses import dataclass
from pathlib import Path

import torch
from torch import Tensor, nn

from net import SnakeNet
from snake_gym import NO_ADVICE, NUMBERS, PLANES, SIDE, Gym

CHAIRS: int = 4
# A reward so many ticks ahead counts for a third of one now: 1 / (1 - DISCOUNT).
DISCOUNT: float = 0.995
TRACE: float = 0.95


@dataclass
class Rollout:
    """`TICKS` ticks of every chair, on the graphics card."""

    cells: Tensor
    numbers: Tensor
    busy: Tensor
    turns: Tensor
    likelihood: Tensor
    forecast: Tensor
    reward: Tensor
    over: Tensor
    advice: Tensor

    @classmethod
    def empty(cls, ticks: int, chairs: int) -> "Rollout":
        def zeros(*shape: int, kind: torch.dtype = torch.float32) -> Tensor:
            return torch.zeros(ticks, chairs, *shape, dtype=kind, device="cuda")

        return cls(
            cells=zeros(PLANES, SIDE, SIDE, kind=torch.uint8),
            numbers=zeros(NUMBERS),
            busy=zeros(kind=torch.bool),
            turns=zeros(kind=torch.long),
            likelihood=zeros(),
            forecast=zeros(),
            reward=zeros(),
            over=zeros(kind=torch.bool),
            advice=zeros(kind=torch.long),
        )


@dataclass
class Tally:
    """How the finished games went."""

    games: int = 0
    won: int = 0

    def __str__(self) -> str:
        return f"{self.games} lives, {100 * self.won / max(1, self.games):.1f} % won"


def play_rollout(net: SnakeNet, gym: Gym, rollout: Rollout, tally: Tally, teacher_share: float) -> Tensor:
    """Fills `rollout`; returns the forecast for the tick after it."""
    ticks = rollout.busy.shape[0]
    with torch.inference_mode():
        for step in range(ticks + 1):
            tick = gym.peek()
            if step > 0:
                rollout.reward[step - 1] = tick.reward
                rollout.over[step - 1] = tick.over
                tally.games += int(tick.over.sum())
                tally.won += int(tick.won.sum())
            with torch.autocast("cuda", torch.bfloat16):
                logits, forecast = net(tick.cells, tick.numbers)
            if step == ticks:
                return forecast.float()
            chances = torch.distributions.Categorical(logits=logits.float())
            turns = chances.sample()
            if teacher_share > 0:
                by_teacher = (torch.rand_like(tick.reward) < teacher_share) & (tick.advice != NO_ADVICE)
                turns = torch.where(by_teacher, tick.advice, turns)
            rollout.cells[step] = tick.cells
            rollout.numbers[step] = tick.numbers
            rollout.busy[step] = tick.busy
            rollout.advice[step] = tick.advice
            rollout.turns[step] = turns
            rollout.likelihood[step] = chances.log_prob(turns)
            rollout.forecast[step] = forecast.float()
            gym.turn(turns)
    raise AssertionError("the last step returns")


def returns_of(rollout: Rollout, last_forecast: Tensor) -> tuple[Tensor, Tensor]:
    """Generalized advantage estimates, and the returns they come from."""
    advantage = torch.zeros_like(rollout.reward)
    running = torch.zeros_like(last_forecast)
    upcoming = last_forecast
    for step in reversed(range(rollout.reward.shape[0])):
        goes_on = (~rollout.over[step]).float()
        surprise = rollout.reward[step] + DISCOUNT * upcoming * goes_on - rollout.forecast[step]
        running = surprise + DISCOUNT * TRACE * goes_on * running
        advantage[step] = running
        upcoming = rollout.forecast[step]
    return advantage, advantage + rollout.forecast


def save(net: SnakeNet, path: Path) -> None:
    torch.save(net.state_dict(), path)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("lesson", choices=["imitate", "play"])
    parser.add_argument("--gym", type=Path, required=True)
    parser.add_argument("--start", type=Path, help="a network to go on from")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--minutes", type=float, required=True)
    parser.add_argument("--tables", type=int, default=1024)
    parser.add_argument("--ticks", type=int, default=64)
    parser.add_argument("--with-bots", type=int, default=40)
    parser.add_argument("--longest-game", type=int, default=2000, help="ticks; longer games are called off")
    parser.add_argument("--rate", type=float, default=None)
    parser.add_argument("--passes", type=int, default=None)
    parser.add_argument("--batch", type=int, default=None)
    parser.add_argument("--curiosity", type=float, default=0.006)
    parser.add_argument("--seed", type=int, default=1)
    options = parser.parse_args()
    imitates = options.lesson == "imitate"
    rate = options.rate or (1e-3 if imitates else 3e-4)
    passes = options.passes or 2
    batch = options.batch or (1024 if imitates else 4096)

    torch.manual_seed(options.seed)
    torch.backends.cudnn.benchmark = True
    net = SnakeNet()
    if options.start:
        net.load_state_dict(torch.load(options.start))
    net = net.cuda().to(memory_format=torch.channels_last)
    optimizer = torch.optim.AdamW(net.parameters(), rate, eps=1e-5, weight_decay=1e-4)
    gym_options = ["--seed", str(options.seed), "--with-bots", str(0 if imitates else options.with_bots)]
    gym_options += ["--longest-game", str(options.longest_game)]
    if imitates:
        gym_options.append("--teacher")

    with Gym(options.gym, options.tables, CHAIRS, *gym_options) as gym:
        rollout = Rollout.empty(options.ticks, gym.chairs)
        tally = Tally()
        start = reported = time.monotonic()
        turns_played = 0
        while (elapsed := (time.monotonic() - start) / 60) < options.minutes:
            left = 1 - elapsed / options.minutes
            for group in optimizer.param_groups:
                group["lr"] = rate * max(0.05, left)
            teacher_share = max(0.0, 2 * left - 1) if imitates else 0.0
            last_forecast = play_rollout(net, gym, rollout, tally, teacher_share)
            advantage, returns = returns_of(rollout, last_forecast)
            wanted = rollout.busy.flatten()
            if imitates:
                wanted = wanted & (rollout.advice.flatten() != NO_ADVICE)
            chosen = wanted.nonzero().squeeze(1)
            turns_played += len(chosen)
            cells, numbers = rollout.cells.flatten(0, 1), rollout.numbers.flatten(0, 1)
            turns, advice = rollout.turns.flatten(), rollout.advice.flatten()
            likelihood = rollout.likelihood.flatten()
            advantage, returns = advantage.flatten(), returns.flatten()
            spread = advantage[chosen].std() + 1e-6
            centre = advantage[chosen].mean()
            notes: list[Tensor] = []
            for _ in range(passes):
                for part in chosen[torch.randperm(len(chosen), device="cuda")].split(batch):
                    # Sight mirrored half of the time: left and right are the same game.
                    seen, turn, advised = cells[part], turns[part], advice[part]
                    if torch.rand(()) < 0.5:
                        seen, turn, advised = seen.flip(-1), 2 - turn, 2 - advised
                    with torch.autocast("cuda", torch.bfloat16):
                        logits, forecast = net(seen, numbers[part])
                    logits, forecast = logits.float(), forecast.float()
                    forecast_loss = nn.functional.smooth_l1_loss(forecast, returns[part])
                    if imitates:
                        loss = nn.functional.cross_entropy(logits, advised)
                        right = (logits.argmax(1) == advised).float().mean()
                        notes.append(torch.stack([loss, right, forecast_loss]).detach())
                    else:
                        chances = torch.distributions.Categorical(logits=logits)
                        ratio = (chances.log_prob(turn) - likelihood[part]).exp()
                        gain = (advantage[part] - centre) / spread
                        loss = -torch.min(ratio * gain, ratio.clamp(0.8, 1.2) * gain).mean()
                        surprise = chances.entropy().mean()
                        notes.append(torch.stack([(ratio - 1).abs().mean(), surprise, forecast_loss]).detach())
                        loss = loss - options.curiosity * surprise
                    optimizer.zero_grad()
                    (loss + 0.5 * forecast_loss).backward()
                    nn.utils.clip_grad_norm_(net.parameters(), 1.0)
                    optimizer.step()
            if time.monotonic() - reported > 20:
                reported = time.monotonic()
                first, second, third = torch.stack(notes).mean(0).tolist()
                names = ("loss", "as advised") if imitates else ("change", "entropy")
                print(
                    f"{elapsed:5.1f} min, {turns_played / 1e6:6.1f} M turns, {names[0]} {first:.3f}, "
                    f"{names[1]} {second:.3f}, forecast {third:.4f}; {tally}",
                    flush=True,
                )
                tally = Tally()
                save(net, options.out)
    save(net, options.out)


if __name__ == "__main__":
    main()
