use crate::model::{CellIndex, Digit};
use crate::rules::CELLS;

/// The clues of a puzzle, in reading order. Not necessarily valid: [`crate::Grid::dealt`]
/// refuses clues that clash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Givens {
    cells: [Option<Digit>; CELLS],
}

impl Givens {
    /// `None` unless exactly 81 values come, each 0 (no clue) or 1..=9.
    pub fn from_values(values: &[u32]) -> Option<Self> {
        if values.len() != CELLS {
            return None;
        }
        let mut cells = [None; CELLS];
        for (cell, value) in cells.iter_mut().zip(values) {
            *cell = match value {
                0 => None,
                value => Some(Digit::new(*value)?),
            };
        }
        Some(Self { cells })
    }

    pub(crate) fn from_cells(cells: [Option<Digit>; CELLS]) -> Self {
        Self { cells }
    }

    /// 0 for a cell without a clue.
    pub fn values(&self) -> impl Iterator<Item = u32> + '_ {
        self.cells
            .iter()
            .map(|cell| cell.map_or(0, |digit| u32::from(digit.get())))
    }

    pub fn at(&self, cell: CellIndex) -> Option<Digit> {
        self.cells.get(cell.index()).copied().flatten()
    }

    pub fn count(&self) -> usize {
        self.cells.iter().flatten().count()
    }

    pub(crate) fn cells(&self) -> &[Option<Digit>; CELLS] {
        &self.cells
    }
}
