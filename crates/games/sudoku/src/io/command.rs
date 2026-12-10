use crate::model::{CellIndex, Digit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Puts a digit in a cell that is not a clue, replacing what is there; the same digit is
    /// struck from the notes of the cells it sees.
    Place { cell: CellIndex, digit: Digit },
    /// Clears a placed digit or the notes of a cell.
    Erase { cell: CellIndex },
    /// Adds or removes a note in an empty cell.
    ToggleNote { cell: CellIndex, digit: Digit },
    /// Takes back the last move (up to [`crate::UNDO_DEPTH`] of them).
    Undo,
}
