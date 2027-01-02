"""Writes layers of a trained network as `mg_core::small_net` reads them: a byte per weight and
whole numbers all through.

An activation is a whole number, so many times the trained one (its scale); a layer's sums are
brought to the scale of the next layer by a multiplier per output channel.
"""

import numpy as np
from torch import Tensor

MAX_ACTIVATION: int = 4095
MAX_WEIGHT: int = 127
# Binary digits after the point.
MULTIPLIER_BITS: int = 20
BIAS_BITS: int = 8


def scale_for(greatest: float) -> float:
    """Of activations seen to go up to `greatest`, with a little room for larger ones; what
    still does not fit is cut off."""
    return MAX_ACTIVATION / (1.1 * max(greatest, 1e-6))


def quantized(weight: Tensor, bias: Tensor, scale_in: float, scale_out: float) -> bytes:
    """`weight` is (output, input, neighbour); written neighbour by neighbour, input by input."""
    step = weight.abs().amax((1, 2)).clamp(min=1e-9) / MAX_WEIGHT
    weights = (weight / step[:, None, None]).round().permute(2, 1, 0)
    multipliers = (step * scale_out / scale_in * 2**MULTIPLIER_BITS).round()
    biases = (bias * scale_out * 2**BIAS_BITS).round()
    parts: list[np.ndarray] = [weights.cpu().numpy().astype("i1")]
    parts += [numbers.cpu().numpy().astype("<i4") for numbers in (multipliers, biases)]
    return b"".join(part.tobytes() for part in parts)
