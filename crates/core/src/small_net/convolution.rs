use super::grid::Grid;

/// Activations are cut off here, which keeps the sums within 32 bits.
pub const MAX_ACTIVATION: i32 = 4095;
const MULTIPLIER_BITS: u32 = 20;
const BIAS_BITS: u32 = 8;

/// A layer that looks at a cell and, with nine `NEIGHBOURS`, at the cells around it (nothing is
/// beyond the edge). With one neighbour on a grid of one cell it is a dense layer.
#[derive(Debug)]
pub struct Convolution<const NEIGHBOURS: usize, const INPUTS: usize, const OUTPUTS: usize> {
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
    pub const BYTES: usize = Self::WEIGHTS + 2 * 4 * OUTPUTS;

    /// Takes its [`BYTES`](Self::BYTES) off `rest`; `None` when there are not as many.
    pub fn read(rest: &mut &[u8]) -> Option<Self> {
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

    /// `cells` has `INPUTS` numbers per cell of `grid`, the result `OUTPUTS` per cell of
    /// `grid.thinned(stride)`.
    pub fn apply(&self, cells: &[i16], grid: Grid, stride: usize) -> Vec<i32> {
        let thinned = grid.thinned(stride);
        let mut result = vec![0; thinned.cell_count() * OUTPUTS];
        let places = (0..thinned.height).flat_map(|y| (0..thinned.width).map(move |x| (x, y)));
        let reach = usize::from(NEIGHBOURS > 1);
        for ((x, y), sums) in places.zip(result.chunks_exact_mut(OUTPUTS.max(1))) {
            let neighbours =
                (0..=2 * reach).flat_map(|down| (0..=2 * reach).map(move |right| (right, down)));
            let kernels = self.weights.chunks_exact((INPUTS * OUTPUTS).max(1));
            for ((right, down), kernel) in neighbours.zip(kernels) {
                // Shifted by `reach`, so that nothing is below zero.
                let (x, y) = (x * stride + right, y * stride + down);
                if x < reach || y < reach || x - reach >= grid.width || y - reach >= grid.height {
                    continue;
                }
                let cell = (y - reach) * grid.width + x - reach;
                let features = cells
                    .get(cell * INPUTS..(cell + 1) * INPUTS)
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

/// What a layer's sums are to the next one.
pub fn activations(sums: Vec<i32>) -> Vec<i16> {
    sums.into_iter()
        .map(|sum| sum.clamp(0, MAX_ACTIVATION) as i16)
        .collect()
}
