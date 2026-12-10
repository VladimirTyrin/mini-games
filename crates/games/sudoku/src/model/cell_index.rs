use crate::rules::{BOX_SIZE, CELLS, SIZE};

/// A cell of the 9×9 grid in reading order: `row * 9 + column`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct CellIndex(u8);

impl CellIndex {
    pub fn new(value: u32) -> Option<Self> {
        u8::try_from(value)
            .ok()
            .filter(|value| usize::from(*value) < CELLS)
            .map(Self)
    }

    pub fn at(row: u8, column: u8) -> Option<Self> {
        (row < SIZE && column < SIZE).then(|| Self(row * SIZE + column))
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (0..SIZE * SIZE).map(Self)
    }

    pub fn get(self) -> u32 {
        u32::from(self.0)
    }

    pub(crate) fn index(self) -> usize {
        usize::from(self.0)
    }

    pub fn row(self) -> u8 {
        self.0 / SIZE
    }

    pub fn column(self) -> u8 {
        self.0 % SIZE
    }

    /// Boxes in reading order, 0..9.
    pub fn box_number(self) -> u8 {
        self.row() / BOX_SIZE * BOX_SIZE + self.column() / BOX_SIZE
    }

    /// Shares a row, a column or a box with `other`, and is not `other`.
    pub fn sees(self, other: Self) -> bool {
        self != other
            && (self.row() == other.row()
                || self.column() == other.column()
                || self.box_number() == other.box_number())
    }

    /// The 20 cells this one sees.
    pub fn peers(self) -> impl Iterator<Item = Self> {
        Self::all().filter(move |other| self.sees(*other))
    }
}
