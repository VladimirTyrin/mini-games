use mg_core::small_net::{Convolution, Grid, WrongNetSize, activations};

use crate::model::{Board, Mark};

/// Features of every cell the network works with.
const CHANNELS: usize = 48;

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
        let dimensions = board.dimensions();
        let grid = Grid {
            width: dimensions.width() as usize,
            height: dimensions.height() as usize,
        };
        let planes: Vec<i16> = board
            .cells()
            .iter()
            .flat_map(|&mark| {
                let is_own = mark == Some(to_move);
                [is_own, mark.is_some() && !is_own, true].map(i16::from)
            })
            .collect();
        let mut cells = activations(self.stem.apply(&planes, grid, 1));
        for [first, second] in &self.blocks {
            let inside = activations(first.apply(&cells, grid, 1));
            let mut sums = second.apply(&inside, grid, 1);
            for (sum, &cell) in sums.iter_mut().zip(&cells) {
                *sum = sum.saturating_add(i32::from(cell));
            }
            cells = activations(sums);
        }
        self.head.apply(&cells, grid, 1)
    }
}
