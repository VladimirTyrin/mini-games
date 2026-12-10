use crate::model::{Cell, CellIndex};
use crate::rules::Phase;
use crate::settings::{Checking, Level};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub level: Level,
    pub checking: Checking,
    pub phase: Phase,
    /// Reading order; all blank while dealing.
    pub cells: Vec<Cell>,
    /// Cells clashing with a cell they see; empty unless the checking shows them now (live, or
    /// once the grid is full).
    pub conflicts: Vec<CellIndex>,
    /// `placed[digit - 1]`: cells holding the digit, clues included.
    pub placed: [u8; 9],
    pub can_undo: bool,
    /// The cell the last move changed (Undo included), for its animation.
    pub last_changed: Option<CellIndex>,
}
