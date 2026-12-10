use crate::model::CellChange;

/// One move as Undo takes it back: every cell it changed, as it was before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UndoStep {
    pub(crate) changes: Vec<CellChange>,
}
