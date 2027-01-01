use std::sync::Arc;

/// Cells of one pattern: a cell and three to each side along a line.
pub(crate) const PATTERN_CELLS: usize = 7;
const PATTERNS: usize = 1 << (2 * PATTERN_CELLS);

/// A trained evaluation: what every pattern of seven cells in a line is worth to the side to
/// move. The position's value is their sum over every cell and direction. Whole numbers, so the
/// search stays deterministic; trained on boards where five in a row win.
#[derive(Clone, Debug)]
pub struct LineWeights(Arc<[i16]>);

/// A table of weights has the wrong size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrongWeightCount {
    pub found: usize,
}

impl LineWeights {
    /// Win length the weights are about.
    pub(crate) const WIN_CELLS: usize = 5;
    /// A pattern's number has two bits for each cell, the first cell lowest: 0 for an empty one,
    /// 1 for a mark of the side to move, 2 for the other side's, 3 beyond the edge.
    pub const COUNT: usize = PATTERNS;

    pub fn new(weights: &[i16]) -> Result<Self, WrongWeightCount> {
        if weights.len() != Self::COUNT {
            return Err(WrongWeightCount {
                found: weights.len(),
            });
        }
        Ok(Self(weights.into()))
    }

    pub(crate) fn of(&self, pattern: u16) -> i32 {
        self.0
            .get(usize::from(pattern))
            .copied()
            .map_or(0, i32::from)
    }
}
