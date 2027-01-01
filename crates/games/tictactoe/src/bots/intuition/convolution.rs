use crate::settings::Dimensions;

/// Features of every cell the network works with.
pub(super) const CHANNELS: usize = 48;
/// Activations are cut off here, which keeps the sums within 32 bits.
pub(super) const MAX_ACTIVATION: i32 = 4095;
const MULTIPLIER_BITS: u32 = 20;
const BIAS_BITS: u32 = 8;

/// A layer that looks at a cell and, with nine `NEIGHBOURS`, at the cells around it (nothing is
/// beyond the edge). Whole numbers all through, so it gives the same on every machine.
#[derive(Debug)]
pub(super) struct Convolution<const NEIGHBOURS: usize, const INPUTS: usize, const OUTPUTS: usize> {
    /// By neighbour, then input, then output: the innermost loop runs over outputs, and an input
    /// that is zero, as about half of them are, is skipped whole.
    weights: Vec<i8>,
    outputs: Vec<OutputScale>,
}

/// Brings a channel's sums to the scale of the next layer.
#[derive(Clone, Copy, Debug)]
struct OutputScale {
    multiplier: i64,
    bias: i64,
}

impl<const NEIGHBOURS: usize, const INPUTS: usize, const OUTPUTS: usize>
    Convolution<NEIGHBOURS, INPUTS, OUTPUTS>
{
    const WEIGHTS: usize = NEIGHBOURS * INPUTS * OUTPUTS;
    pub(super) const BYTES: usize = Self::WEIGHTS + 2 * 4 * OUTPUTS;

    /// Takes its [`BYTES`](Self::BYTES) off `rest`; `None` when there are not as many.
    pub(super) fn read(rest: &mut &[u8]) -> Option<Self> {
        let (own, left) = rest.split_at_checked(Self::BYTES)?;
        *rest = left;
        let (weights, scales) = own.split_at_checked(Self::WEIGHTS)?;
        let (numbers, _) = scales.as_chunks::<4>();
        let (multipliers, biases) = numbers.split_at_checked(OUTPUTS)?;
        Some(Self {
            weights: weights.iter().map(|&byte| byte.cast_signed()).collect(),
            outputs: multipliers
                .iter()
                .zip(biases)
                .map(|(&multiplier, &bias)| OutputScale {
                    multiplier: i64::from(i32::from_le_bytes(multiplier)),
                    bias: i64::from(i32::from_le_bytes(bias)) << (MULTIPLIER_BITS - BIAS_BITS),
                })
                .collect(),
        })
    }

    /// `cells` has `INPUTS` numbers per cell, the result `OUTPUTS`.
    pub(super) fn apply(&self, cells: &[i16], dimensions: Dimensions) -> Vec<i32> {
        let mut result = vec![0; dimensions.cell_count() * OUTPUTS];
        for (point, sums) in dimensions
            .points()
            .zip(result.chunks_exact_mut(OUTPUTS.max(1)))
        {
            let reach: std::ops::RangeInclusive<i32> = if NEIGHBOURS == 1 { 0..=0 } else { -1..=1 };
            let neighbours = reach
                .clone()
                .flat_map(|dy| reach.clone().map(move |dx| (dx, dy)));
            let kernels = self.weights.chunks_exact((INPUTS * OUTPUTS).max(1));
            for ((dx, dy), kernel) in neighbours.zip(kernels) {
                let features = point
                    .offset(dx, dy)
                    .and_then(|point| dimensions.index_of(point))
                    .and_then(|cell| cells.get(cell * INPUTS..(cell + 1) * INPUTS))
                    .unwrap_or_default();
                for (&feature, weights) in features
                    .iter()
                    .zip(kernel.chunks_exact(OUTPUTS.max(1)))
                    .filter(|(feature, _)| **feature != 0)
                {
                    for (sum, &weight) in sums.iter_mut().zip(weights) {
                        *sum += i32::from(feature) * i32::from(weight);
                    }
                }
            }
            for (sum, scale) in sums.iter_mut().zip(&self.outputs) {
                let scaled = i64::from(*sum) * scale.multiplier + scale.bias;
                *sum = (scaled >> MULTIPLIER_BITS) as i32;
            }
        }
        result
    }
}
