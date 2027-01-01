use crate::model::{Category, Points};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CategoryPoints {
    pub category: Category,
    /// Ascending.
    pub points: Vec<Points>,
}
