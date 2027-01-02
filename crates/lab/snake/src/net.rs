use std::path::Path;
use std::sync::Arc;

use mg_snake::{NUMBERS, SIGHT_SIDE, Sight};
use ndarray::linalg::general_mat_mul;
use ndarray::{Array1, Array2, s};

use crate::model_error::ModelError;

const CELLS: usize = SIGHT_SIDE * SIGHT_SIDE;
/// The planes of a [`Sight`] as the net gets them: some become several.
const INPUTS: usize = 9;
/// The cells right around the head come in once more, unblurred.
const NEAR: usize = 5;
const MIND: usize = 192;
const TURNS: usize = 3;

/// Output channels, kernel side and stride of each layer of `SnakeNet.eyes` in `ml/snake/net.py`.
const EYES: [LayerShape; 6] = [
    LayerShape::new(32, 3, 1),
    LayerShape::new(48, 3, 2),
    LayerShape::new(64, 3, 1),
    LayerShape::new(64, 3, 2),
    LayerShape::new(64, 3, 1),
    LayerShape::new(32, 1, 1),
];

#[derive(Clone, Copy, Debug)]
struct LayerShape {
    channels: usize,
    kernel: usize,
    stride: usize,
}

impl LayerShape {
    const fn new(channels: usize, kernel: usize, stride: usize) -> Self {
        Self {
            channels,
            kernel,
            stride,
        }
    }
}

/// The trained network of the `neural` bot, which has it in whole numbers.
pub fn net() -> Result<Arc<Net>, ModelError> {
    Net::from_bytes(include_bytes!("../models/net.bin")).map(Arc::new)
}

/// The network of `ml/snake/net.py`, for the processor.
#[derive(Debug)]
pub struct Net {
    eyes: Vec<Convolution>,
    mind: Dense,
    turn: Dense,
}

impl Net {
    pub fn from_file(path: &Path) -> Result<Self, ModelError> {
        let bytes = std::fs::read(path).map_err(|source| ModelError::Read {
            path: path.to_owned(),
            source,
        })?;
        Self::from_bytes(&bytes)
    }

    /// Reads little-endian `f32`s in the order of `ml/snake/export.py`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ModelError> {
        let (chunks, leftover) = bytes.as_chunks::<4>();
        let weights: Vec<f32> = chunks.iter().copied().map(f32::from_le_bytes).collect();
        let mut expected = 0;
        let (mut input, mut side) = (INPUTS, SIGHT_SIDE);
        for shape in EYES {
            expected += input * shape.kernel * shape.kernel * shape.channels + shape.channels;
            input = shape.channels;
            side = side.div_ceil(shape.stride);
        }
        let seen = input * side * side + INPUTS * NEAR * NEAR + NUMBERS;
        expected += seen * MIND + MIND + MIND * TURNS + TURNS;
        if weights.len() != expected || !leftover.is_empty() {
            return Err(ModelError::NetSize {
                expected,
                found: weights.len(),
            });
        }
        let mut rest = weights.as_slice();
        let mut input = INPUTS;
        let eyes = EYES
            .into_iter()
            .map(|shape| {
                let layer = Convolution::read(&mut rest, input, shape);
                input = shape.channels;
                layer
            })
            .collect();
        Ok(Self {
            eyes,
            mind: Dense::read(&mut rest, seen, MIND),
            turn: Dense::read(&mut rest, MIND, TURNS),
        })
    }

    /// How good each of [`mg_snake::Turn::ALL`] looks, as logits.
    pub fn judge(&self, sight: &Sight) -> [f32; TURNS] {
        let inputs = inputs_of(sight);
        let (mut x, mut side) = (inputs.clone(), SIGHT_SIDE);
        for layer in &self.eyes {
            x = layer.apply(&x, side);
            x.mapv_inplace(|value| value.max(0.0));
            side = side.div_ceil(layer.stride);
        }
        // PyTorch flattens channel by channel.
        let mut seen: Vec<f32> = x.t().iter().copied().collect();
        let first = (SIGHT_SIDE - NEAR) / 2;
        for plane in 0..INPUTS {
            for y in first..first + NEAR {
                seen.extend((first..first + NEAR).map(|x| inputs[[y * SIGHT_SIDE + x, plane]]));
            }
        }
        seen.extend(
            sight
                .numbers
                .map(|number| number as f32 / Sight::ONE as f32),
        );
        let mind = self.mind.apply(&Array1::from(seen)).mapv(|x| x.max(0.0));
        let turns = self.turn.apply(&mind);
        std::array::from_fn(|turn| turns[turn])
    }
}

/// `inputs_of` in `ml/snake/net.py`, as `(cell, plane)`.
fn inputs_of(sight: &Sight) -> Array2<f32> {
    Array2::from_shape_fn((CELLS, INPUTS), |(cell, input)| {
        let plane = |plane: usize| f32::from(sight.cells[plane * CELLS + cell]);
        let clearing = plane(0);
        match input {
            0 => f32::from(u8::from(clearing > 0.0)),
            1 => plane(1),
            2 => (clearing / 8.0).min(1.0),
            3 => (clearing / 40.0).min(1.0),
            4 => f32::from(u8::from(clearing == 255.0)),
            5 => plane(2),
            6 => plane(3) / 2.0,
            7 => plane(4),
            _ => plane(5),
        }
    })
}

/// Over `(cell, channel)` matrices, zeros beyond the edge.
#[derive(Debug)]
struct Convolution {
    /// `(neighbour * input + channel, output)`.
    weights: Array2<f32>,
    bias: Array1<f32>,
    kernel: usize,
    stride: usize,
}

impl Convolution {
    /// From PyTorch's `(output, input, row, column)`.
    fn read(rest: &mut &[f32], input: usize, shape: LayerShape) -> Self {
        let neighbours = shape.kernel * shape.kernel;
        let raw = take(rest, input * neighbours * shape.channels);
        Self {
            weights: Array2::from_shape_fn(
                (neighbours * input, shape.channels),
                |(from, output)| {
                    let (neighbour, channel) = (from / input, from % input);
                    raw[(output * input + channel) * neighbours + neighbour]
                },
            ),
            bias: Array1::from(take(rest, shape.channels).to_vec()),
            kernel: shape.kernel,
            stride: shape.stride,
        }
    }

    fn apply(&self, x: &Array2<f32>, side: usize) -> Array2<f32> {
        let input = x.ncols();
        let (kernel, out_side) = (self.kernel, side.div_ceil(self.stride));
        let mut gathered = Array2::zeros((out_side * out_side, kernel * kernel * input));
        for (cell, mut row) in gathered.outer_iter_mut().enumerate() {
            let (y, x_position) = (cell / out_side * self.stride, cell % out_side * self.stride);
            for neighbour in 0..kernel * kernel {
                let from_y = (y + neighbour / kernel).wrapping_sub(kernel / 2);
                let from_x = (x_position + neighbour % kernel).wrapping_sub(kernel / 2);
                if from_y < side && from_x < side {
                    row.slice_mut(s![neighbour * input..(neighbour + 1) * input])
                        .assign(&x.row(from_y * side + from_x));
                }
            }
        }
        let mut output = Array2::zeros((out_side * out_side, self.bias.len()));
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
    fn read(rest: &mut &[f32], input: usize, output: usize) -> Self {
        let raw = take(rest, input * output);
        Self {
            weights: Array2::from_shape_fn((output, input), |(to, from)| raw[to * input + from]),
            bias: Array1::from(take(rest, output).to_vec()),
        }
    }

    fn apply(&self, x: &Array1<f32>) -> Array1<f32> {
        self.weights.dot(x) + &self.bias
    }
}

/// The count was checked before reading began.
fn take<'a>(rest: &mut &'a [f32], count: usize) -> &'a [f32] {
    let (taken, left) = rest.split_at(count);
    *rest = left;
    taken
}
