use mg_core::small_net::{Convolution, Grid, MAX_ACTIVATION, WrongNetSize, activations};

use super::sight::{NUMBERS, SIGHT_SIDE, Sight};

/// The planes of a [`Sight`] as the network gets them: some become several.
const INPUTS: usize = 9;
/// What one is in an input: each of their fractions is a whole number of these.
const INPUT_UNIT: i32 = 40;
/// The cells right around the head come in once more, unblurred.
const NEAR: usize = 5;
/// The sight's side after the two layers that keep every other cell.
const FAR: usize = SIGHT_SIDE.div_ceil(2).div_ceil(2);
const SEEN: usize = FAR * FAR * 32 + NEAR * NEAR * INPUTS + NUMBERS;
const MIND: usize = 192;
const TURNS: usize = 3;

const SIGHT: Grid = Grid {
    width: SIGHT_SIDE,
    height: SIGHT_SIDE,
};
/// Of a layer that sees everything at once.
const WHOLE: Grid = Grid {
    width: 1,
    height: 1,
};

/// How good each turn looks, by a small convolutional network. Written by
/// `ml/snake/quantize.py`.
#[derive(Debug)]
pub(crate) struct SteeringNet {
    /// What one is in the activations of the last of the eyes' layers.
    activation_unit: i32,
    eyes: Eyes,
    mind: Convolution<1, SEEN, MIND>,
    turn: Convolution<1, MIND, TURNS>,
}

#[derive(Debug)]
struct Eyes {
    first: Convolution<9, INPUTS, 32>,
    second: Convolution<9, 32, 48>,
    third: Convolution<9, 48, 64>,
    fourth: Convolution<9, 64, 64>,
    fifth: Convolution<9, 64, 64>,
    last: Convolution<1, 64, 32>,
}

impl SteeringNet {
    const BYTES: usize = 4
        + Convolution::<9, INPUTS, 32>::BYTES
        + Convolution::<9, 32, 48>::BYTES
        + Convolution::<9, 48, 64>::BYTES
        + 2 * Convolution::<9, 64, 64>::BYTES
        + Convolution::<1, 64, 32>::BYTES
        + Convolution::<1, SEEN, MIND>::BYTES
        + Convolution::<1, MIND, TURNS>::BYTES;

    pub(super) fn from_bytes(bytes: &[u8]) -> Result<Self, WrongNetSize> {
        let wrong_size = WrongNetSize { found: bytes.len() };
        if bytes.len() != Self::BYTES {
            return Err(wrong_size);
        }
        let mut rest = bytes;
        Self::read(&mut rest).ok_or(wrong_size)
    }

    fn read(rest: &mut &[u8]) -> Option<Self> {
        let (unit, left) = rest.split_first_chunk::<4>()?;
        *rest = left;
        Some(Self {
            activation_unit: i32::from_le_bytes(*unit).clamp(1, MAX_ACTIVATION),
            eyes: Eyes {
                first: Convolution::read(rest)?,
                second: Convolution::read(rest)?,
                third: Convolution::read(rest)?,
                fourth: Convolution::read(rest)?,
                fifth: Convolution::read(rest)?,
                last: Convolution::read(rest)?,
            },
            mind: Convolution::read(rest)?,
            turn: Convolution::read(rest)?,
        })
    }

    /// A score for each of [`super::Turn::ALL`].
    pub(crate) fn judge(&self, sight: &Sight) -> [i32; TURNS] {
        let inputs = inputs_of(sight);
        let mut seen = self.eyes.look(&inputs);
        let scaled = |value: i32, unit: i32| {
            (value * self.activation_unit / unit).clamp(-MAX_ACTIVATION, MAX_ACTIVATION) as i16
        };
        let first = (SIGHT_SIDE - NEAR) / 2;
        for row in first..first + NEAR {
            let near = inputs
                .iter()
                .skip((row * SIGHT_SIDE + first) * INPUTS)
                .take(NEAR * INPUTS);
            seen.extend(near.map(|&input| scaled(i32::from(input), INPUT_UNIT)));
        }
        seen.extend(sight.numbers.map(|number| scaled(number, Sight::ONE)));
        let mind = activations(self.mind.apply(&seen, WHOLE, 1));
        let turns = self.turn.apply(&mind, WHOLE, 1);
        turns.try_into().unwrap_or([0; TURNS])
    }
}

impl Eyes {
    fn look(&self, inputs: &[i16]) -> Vec<i16> {
        let (half, quarter) = (SIGHT.thinned(2), SIGHT.thinned(2).thinned(2));
        let x = activations(self.first.apply(inputs, SIGHT, 1));
        let x = activations(self.second.apply(&x, SIGHT, 2));
        let x = activations(self.third.apply(&x, half, 1));
        let x = activations(self.fourth.apply(&x, half, 2));
        let x = activations(self.fifth.apply(&x, quarter, 1));
        activations(self.last.apply(&x, quarter, 1))
    }
}

/// `inputs_of` in `ml/snake/net.py`, cell by cell, in [`INPUT_UNIT`]s.
fn inputs_of(sight: &Sight) -> Vec<i16> {
    let cells = SIGHT_SIDE * SIGHT_SIDE;
    let plane = |plane: usize| sight.cells.iter().skip(plane * cells).take(cells);
    let yes_or_no = |is_so: bool| if is_so { INPUT_UNIT } else { 0 };
    plane(0)
        .zip(plane(1))
        .zip(plane(2))
        .zip(plane(3))
        .zip(plane(4))
        .zip(plane(5))
        .flat_map(
            |(((((&clearing, &own), &rival_head), &contested), &food), &food_that_way)| {
                [
                    yes_or_no(clearing > 0),
                    yes_or_no(own > 0),
                    // Clears within 8 ticks, within 40, never.
                    (i32::from(clearing) * INPUT_UNIT / 8).min(INPUT_UNIT),
                    i32::from(clearing).min(INPUT_UNIT),
                    yes_or_no(clearing == Sight::NEVER_CLEARS),
                    yes_or_no(rival_head > 0),
                    i32::from(contested) * INPUT_UNIT / 2,
                    yes_or_no(food > 0),
                    yes_or_no(food_that_way > 0),
                ]
                .map(|input| input as i16)
            },
        )
        .collect()
}
