use crate::model::{Category, Points};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetView {
    /// In the order of [`Category::ALL`]; `None` is free.
    pub entries: [Option<Points>; Category::COUNT],
    pub upper_sum: u32,
    pub bonus: u32,
    pub total: u32,
    /// The seat left: its sheet stays as it was and wins nothing.
    pub has_left: bool,
}
