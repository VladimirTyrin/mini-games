use super::convolution::{CHANNELS, Convolution, MAX_ACTIVATION};
use crate::model::{Board, Mark};
use crate::settings::Dimensions;

/// The side to move's marks, the other side's, and ones, so that the network sees the edge.
const PLANES: usize = 3;
const BLOCKS: usize = 5;

type Stem = Convolution<9, PLANES, CHANNELS>;
type Inner = Convolution<9, CHANNELS, CHANNELS>;
type Head = Convolution<1, CHANNELS, 1>;

/// How promising each cell is, by a small residual convolutional network. Written by
/// `ml/tictactoe/quantize.py`.
#[derive(Debug)]
pub(crate) struct PolicyNet {
    stem: Stem,
    blocks: Vec<[Inner; 2]>,
    head: Head,
}

/// These bytes are no network of ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongNetSize {
    pub found: usize,
}

impl PolicyNet {
    const BYTES: usize = Stem::BYTES + 2 * BLOCKS * Inner::BYTES + Head::BYTES;
    /// Of the scores: this much more and the network finds a cell `e` times as likely.
    pub(super) const SCORE_UNIT: i32 = 256;

    pub(super) fn from_bytes(bytes: &[u8]) -> Result<Self, WrongNetSize> {
        let wrong_size = WrongNetSize { found: bytes.len() };
        if bytes.len() != Self::BYTES {
            return Err(wrong_size);
        }
        let mut rest = bytes;
        Self::read(&mut rest).ok_or(wrong_size)
    }

    fn read(rest: &mut &[u8]) -> Option<Self> {
        Some(Self {
            stem: Stem::read(rest)?,
            blocks: (0..BLOCKS)
                .map(|_| Some([Inner::read(rest)?, Inner::read(rest)?]))
                .collect::<Option<_>>()?,
            head: Head::read(rest)?,
        })
    }

    /// A score per cell in row-major order, marked cells included, for `to_move`.
    pub(crate) fn scores(&self, board: &Board, to_move: Mark) -> Vec<i32> {
        let dimensions: Dimensions = board.dimensions();
        let planes: Vec<i16> = board
            .cells()
            .iter()
            .flat_map(|&mark| {
                let is_own = mark == Some(to_move);
                [is_own, mark.is_some() && !is_own, true].map(i16::from)
            })
            .collect();
        let mut cells = activations(self.stem.apply(&planes, dimensions));
        for [first, second] in &self.blocks {
            let inside = activations(first.apply(&cells, dimensions));
            let mut sums = second.apply(&inside, dimensions);
            for (sum, &cell) in sums.iter_mut().zip(&cells) {
                *sum = sum.saturating_add(i32::from(cell));
            }
            cells = activations(sums);
        }
        self.head.apply(&cells, dimensions)
    }
}

fn activations(sums: Vec<i32>) -> Vec<i16> {
    sums.into_iter()
        .map(|sum| sum.clamp(0, MAX_ACTIVATION) as i16)
        .collect()
}
