use crate::model::{Cell, CellIndex};

/// What a cell held before a move changed it; Undo puts it back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CellChange {
    pub(crate) cell: CellIndex,
    pub(crate) before: Cell,
}
