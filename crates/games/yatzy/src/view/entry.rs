use mg_core::Slot;

use crate::model::{Category, Dice, Points};

/// One line written on a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub slot: Slot,
    pub category: Category,
    pub points: Points,
    /// `None` when only the points were written.
    pub dice: Option<Dice>,
}
