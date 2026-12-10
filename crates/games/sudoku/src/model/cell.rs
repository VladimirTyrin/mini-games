use crate::model::{Digit, Notes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// A clue of the puzzle: never changes.
    Given(Digit),
    /// A digit the player placed.
    Filled(Digit),
    /// No digit; `Notes::NONE` is a blank cell.
    Open(Notes),
}

impl Cell {
    pub const BLANK: Self = Self::Open(Notes::NONE);

    pub fn digit(self) -> Option<Digit> {
        match self {
            Self::Given(digit) | Self::Filled(digit) => Some(digit),
            Self::Open(_) => None,
        }
    }
}
