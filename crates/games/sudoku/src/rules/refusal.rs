use std::fmt;

use mg_core::EnglishText;

/// Why a move is refused. Mirrored by `SudokuRefusal` in the game's proto file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotDealtYet,
    /// Clues of the puzzle never change.
    GivenCell,
    /// Notes go in empty cells only.
    CellFilled,
    NothingToErase,
    NothingToUndo,
    // Input no honest client or authority sends. It travels as COMMON_REFUSAL_MALFORMED;
    // clients show a generic "not allowed".
    /// The digit is already there.
    SameDigit,
    AlreadyDealt,
    /// Two clues of a deal clash.
    ClashingDeal,
}

impl EnglishText for Refusal {
    fn english(self) -> &'static str {
        match self {
            Self::NotDealtYet => "the puzzle is not dealt yet",
            Self::GivenCell => "clues of the puzzle cannot be changed",
            Self::CellFilled => "notes go in empty cells only",
            Self::NothingToErase => "the cell is already empty",
            Self::NothingToUndo => "there is nothing to undo",
            Self::SameDigit => "that digit is already there",
            Self::AlreadyDealt => "the puzzle is already dealt",
            Self::ClashingDeal => "two clues of the deal clash",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.english())
    }
}
