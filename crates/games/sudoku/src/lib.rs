#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::unreachable,
        clippy::todo
    )
)]
//! **Sudoku**: a single-player 9×9 logic puzzle.
//!
//! The authority deals the clues in the first frame ([`WorldEvent::PuzzleDealt`]): a puzzle with
//! one solution, rated by the hardest solving technique it needs ([`Level`]). The player places
//! digits and pencil notes; a full grid without equal digits in a row, column or box is solved.
//! No solution is kept anywhere: with only one, a full grid without conflicts is it.

mod game;
mod io;
mod model;
mod rules;
mod settings;
mod view;

pub use game::Sudoku;
pub use io::{Command, WorldEvent};
pub use model::{Cell, CellIndex, Digit, Givens, Grid, Notes};
pub use rules::{CELLS, EASY_CLUES, Phase, Refusal, SIZE, UNDO_DEPTH};
pub use settings::{Checking, Level, RawSettings, Settings};
pub use view::View;

#[cfg(test)]
mod tests;
