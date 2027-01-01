"""Makes the network stronger by turns: it plays itself through the tree search, then learns from
where the search went and who won, as AlphaZero does.

Leaves `net<round>.pt` and `net<round>.bin` in the working directory after every round.
"""

import argparse
import subprocess
import sys
import time
from pathlib import Path

HERE: Path = Path(__file__).parent


def play(options: argparse.Namespace, checkpoint: Path, round_number: int) -> list[Path]:
    """Two players side by side: one searches while the card judges for the other."""
    files: list[Path] = []
    players: list[subprocess.Popen[bytes]] = []
    for player in range(2):
        out = options.work_dir / f"games{round_number}-{player}.bin"
        seed = 1_000_000 + 10 * round_number + player
        command = [options.selfplay, "--games", options.games // 2, "--visits", options.visits]
        command += ["--seed", seed, "--threads", options.threads // 2, "--out", out]
        command += ["--", sys.executable, HERE / "judge.py", checkpoint]
        players.append(subprocess.Popen([str(part) for part in command]))
        files.append(out)
    for player_process in players:
        if player_process.wait() != 0:
            raise RuntimeError("self-play failed")
    return files


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("checkpoint", type=Path, help="the network to start from (.pt)")
    parser.add_argument("--selfplay", type=Path, required=True, help="tictactoe-selfplay, built")
    parser.add_argument("--work-dir", type=Path, required=True)
    parser.add_argument("--old-games", nargs="*", type=Path, default=[])
    parser.add_argument("--rounds", type=int, default=5)
    parser.add_argument("--first-round", type=int, default=1)
    parser.add_argument("--games", type=int, default=4000, help="games per round")
    parser.add_argument("--visits", type=int, default=200)
    parser.add_argument("--minutes", type=float, default=3, help="of training per round")
    parser.add_argument("--rate", type=float, default=1e-3)
    parser.add_argument("--threads", type=int, default=22)
    options = parser.parse_args()

    checkpoint: Path = options.checkpoint
    options.work_dir.mkdir(parents=True, exist_ok=True)
    for round_number in range(options.first_round, options.first_round + options.rounds):
        started = time.time()
        play(options, checkpoint, round_number)
        print(f"round {round_number}: played in {time.time() - started:.0f} s", flush=True)
        # The oldest games were played by a network much weaker than this one.
        recent = range(max(1, round_number - 3), round_number + 1)
        games = [path for number in recent for path in options.work_dir.glob(f"games{number}-*.bin")]
        out = options.work_dir / f"net{round_number}.bin"
        command = [sys.executable, HERE / "train_net.py", *games, "--resume", checkpoint]
        command += ["--out", out, "--minutes", options.minutes, "--rate", options.rate]
        if options.old_games:
            command += ["--old-games", *options.old_games]
        subprocess.run([str(part) for part in command], check=True)
        checkpoint = out.with_suffix(".pt")


if __name__ == "__main__":
    main()
