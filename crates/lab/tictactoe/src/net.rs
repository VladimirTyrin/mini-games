use mg_tictactoe::{Mark, TacticalBoard};
use ndarray::linalg::general_mat_mul;
use ndarray::{Array1, Array2, ArrayView1, Axis};

use crate::model_error::ModelError;
use crate::{BOARD_SIDE, CELLS};

/// Own marks, the other side's, and ones, so that the net sees the edge.
const PLANES: usize = 3;
const CHANNELS: usize = 48;
const BLOCKS: usize = 5;
const VALUE_HIDDEN: usize = 64;
const KERNEL: usize = 9;

/// The residual convolutional network of `ml/tictactoe/train_net.py`, for the processor.
/// Activations are `(cell, channel)` matrices, so a convolution is one matrix product over the
/// gathered neighbourhoods.
#[derive(Debug)]
pub struct Net {
    stem: Convolution,
    blocks: Vec<[Convolution; 2]>,
    policy: Dense,
    value_hidden: Dense,
    value: Dense,
}

/// What the net makes of a position, seen by the side to move.
#[derive(Clone, Debug)]
pub struct Judgement {
    /// How promising each cell is, as logits; marked cells included.
    pub policy: Vec<f32>,
    /// From -1, a sure loss, to 1, a sure win.
    pub value: f32,
}

impl Net {
    /// Reads little-endian `f32`s in the trainer's order.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ModelError> {
        let (chunks, leftover) = bytes.as_chunks::<4>();
        let weights: Vec<f32> = chunks.iter().copied().map(f32::from_le_bytes).collect();
        let expected = Convolution::weight_count(PLANES)
            + 2 * BLOCKS * Convolution::weight_count(CHANNELS)
            + Dense::weight_count(CHANNELS, 1)
            + Dense::weight_count(2 * CHANNELS, VALUE_HIDDEN)
            + Dense::weight_count(VALUE_HIDDEN, 1);
        if weights.len() != expected || !leftover.is_empty() {
            return Err(ModelError::NetSize {
                expected,
                found: weights.len(),
            });
        }
        let mut rest = weights.as_slice();
        Ok(Self {
            stem: Convolution::read(&mut rest, PLANES),
            blocks: (0..BLOCKS)
                .map(|_| {
                    [
                        Convolution::read(&mut rest, CHANNELS),
                        Convolution::read(&mut rest, CHANNELS),
                    ]
                })
                .collect(),
            policy: Dense::read(&mut rest, CHANNELS, 1),
            value_hidden: Dense::read(&mut rest, 2 * CHANNELS, VALUE_HIDDEN),
            value: Dense::read(&mut rest, VALUE_HIDDEN, 1),
        })
    }

    pub fn judge(&self, board: &TacticalBoard, to_move: Mark) -> Judgement {
        let planes = Array2::from_shape_fn((CELLS, PLANES), |(cell, plane)| {
            let mark = board.mark_at(cell as u16);
            let is_set = match plane {
                0 => mark == Some(to_move),
                1 => mark.is_some_and(|mark| mark != to_move),
                _ => true,
            };
            f32::from(u8::from(is_set))
        });
        let mut x = self.stem.apply(&planes);
        rectify(&mut x);
        for [first, second] in &self.blocks {
            let mut y = first.apply(&x);
            rectify(&mut y);
            x += &second.apply(&y);
            rectify(&mut x);
        }
        let policy = (0..CELLS)
            .map(|cell| self.policy.apply(x.row(cell))[0])
            .collect();
        let mut pooled = Array1::zeros(2 * CHANNELS);
        for (channel, values) in x.axis_iter(Axis(1)).enumerate() {
            pooled[channel] = values.sum() / CELLS as f32;
            pooled[CHANNELS + channel] = values.fold(f32::NEG_INFINITY, |a, &b| a.max(b));
        }
        let hidden = self.value_hidden.apply(pooled.view()).mapv(|x| x.max(0.0));
        let logit = self.value.apply(hidden.view())[0];
        Judgement {
            policy,
            // 2 * sigmoid - 1
            value: (logit / 2.0).tanh(),
        }
    }
}

fn rectify(x: &mut Array2<f32>) {
    x.mapv_inplace(|value| value.max(0.0));
}

/// 3×3, zeros beyond the edge, always into [`CHANNELS`].
#[derive(Debug)]
struct Convolution {
    /// `(neighbour * input + channel, output)`.
    weights: Array2<f32>,
    bias: Array1<f32>,
}

impl Convolution {
    fn weight_count(input: usize) -> usize {
        input * KERNEL * CHANNELS + CHANNELS
    }

    /// From PyTorch's `(output, input, row, column)`.
    fn read(rest: &mut &[f32], input: usize) -> Self {
        let raw = take(rest, input * KERNEL * CHANNELS);
        let weights = Array2::from_shape_fn((KERNEL * input, CHANNELS), |(from, output)| {
            let (neighbour, channel) = (from / input, from % input);
            raw[(output * input + channel) * KERNEL + neighbour]
        });
        Self {
            weights,
            bias: Array1::from(take(rest, CHANNELS).to_vec()),
        }
    }

    fn apply(&self, x: &Array2<f32>) -> Array2<f32> {
        let input = x.ncols();
        let mut gathered = Array2::zeros((CELLS, KERNEL * input));
        for (cell, mut row) in gathered.outer_iter_mut().enumerate() {
            let (y, x_position) = (cell / BOARD_SIDE, cell % BOARD_SIDE);
            for neighbour in 0..KERNEL {
                let from_y = (y + neighbour / 3).wrapping_sub(1);
                let from_x = (x_position + neighbour % 3).wrapping_sub(1);
                if from_y < BOARD_SIDE && from_x < BOARD_SIDE {
                    row.slice_mut(ndarray::s![neighbour * input..(neighbour + 1) * input])
                        .assign(&x.row(from_y * BOARD_SIDE + from_x));
                }
            }
        }
        let mut output = Array2::zeros((CELLS, CHANNELS));
        general_mat_mul(1.0, &gathered, &self.weights, 0.0, &mut output);
        output += &self.bias;
        output
    }
}

#[derive(Debug)]
struct Dense {
    /// `(output, input)`.
    weights: Array2<f32>,
    bias: Array1<f32>,
}

impl Dense {
    fn weight_count(input: usize, output: usize) -> usize {
        input * output + output
    }

    fn read(rest: &mut &[f32], input: usize, output: usize) -> Self {
        let raw = take(rest, input * output);
        Self {
            weights: Array2::from_shape_fn((output, input), |(to, from)| raw[to * input + from]),
            bias: Array1::from(take(rest, output).to_vec()),
        }
    }

    fn apply(&self, x: ArrayView1<'_, f32>) -> Array1<f32> {
        self.weights.dot(&x) + &self.bias
    }
}

/// The count was checked before reading began.
fn take<'a>(rest: &mut &'a [f32], count: usize) -> &'a [f32] {
    let (taken, left) = rest.split_at(count);
    *rest = left;
    taken
}
