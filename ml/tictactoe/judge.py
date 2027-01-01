"""Judges positions for `tictactoe-selfplay` on the graphics card, batch after batch.

stdin: a little-endian uint32 count, then 225 bytes per position as in `Positions.stones`.
stdout: 226 float32 per position, the policy logits and the value from -1 to 1.
"""

import sys
from pathlib import Path

import numpy as np
import torch

from games import CELLS
from train_net import Net, planes_of


def main() -> None:
    torch.backends.cudnn.benchmark = True
    net = Net()
    net.load_state_dict(torch.load(Path(sys.argv[1])))
    # Half precision throughout: twice as fast as autocast.
    net = net.cuda().eval().half().to(memory_format=torch.channels_last)
    stdin, stdout = sys.stdin.buffer, sys.stdout.buffer
    with torch.inference_mode():
        while header := stdin.read(4):
            count = int.from_bytes(header, "little")
            stones = np.frombuffer(bytearray(stdin.read(count * CELLS)), np.uint8)
            # Padding to a few sizes keeps cudnn from tuning itself to every new one.
            padded = (count + 255) // 256 * 256
            batch = torch.zeros(padded, CELLS, dtype=torch.uint8, device="cuda")
            batch[:count] = torch.from_numpy(stones).view(count, CELLS).cuda()
            policy, value = net(planes_of(batch).half().contiguous(memory_format=torch.channels_last))
            judged = torch.cat([policy.float(), torch.tanh(value.float() / 2)[:, None]], 1)
            stdout.write(judged[:count].cpu().numpy().astype("<f4").tobytes())
            stdout.flush()


if __name__ == "__main__":
    main()
