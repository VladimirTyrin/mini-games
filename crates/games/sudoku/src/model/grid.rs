use crate::model::{Cell, CellIndex, Digit, Givens};
use crate::rules::CELLS;

/// What every cell holds now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    cells: [Cell; CELLS],
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            cells: [Cell::BLANK; CELLS],
        }
    }
}

impl Grid {
    /// `None` when two clues clash.
    pub fn dealt(givens: &Givens) -> Option<Self> {
        let mut grid = Self::default();
        for (cell, given) in grid.cells.iter_mut().zip(givens.cells()) {
            if let Some(digit) = given {
                *cell = Cell::Given(*digit);
            }
        }
        let clashes = grid.conflicts().next().is_some();
        (!clashes).then_some(grid)
    }

    pub fn at(&self, cell: CellIndex) -> Cell {
        self.cells.get(cell.index()).copied().unwrap_or(Cell::BLANK)
    }

    pub fn put(&mut self, cell: CellIndex, content: Cell) {
        if let Some(slot) = self.cells.get_mut(cell.index()) {
            *slot = content;
        }
    }

    pub fn cells(&self) -> &[Cell; CELLS] {
        &self.cells
    }

    pub fn is_full(&self) -> bool {
        self.cells.iter().all(|cell| cell.digit().is_some())
    }

    /// Cells whose digit is also in a cell they see, in reading order.
    pub fn conflicts(&self) -> impl Iterator<Item = CellIndex> + '_ {
        CellIndex::all().filter(|cell| {
            self.at(*cell).digit().is_some_and(|digit| {
                cell.peers()
                    .any(|peer| self.at(peer).digit() == Some(digit))
            })
        })
    }

    /// How many cells hold `digit`.
    pub fn count_of(&self, digit: Digit) -> usize {
        self.cells
            .iter()
            .filter(|cell| cell.digit() == Some(digit))
            .count()
    }
}
