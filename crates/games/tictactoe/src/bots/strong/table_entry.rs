use super::value::Value;

/// What a stored value says about the real one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bound {
    Exact,
    AtLeast,
    AtMost,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct TableEntry {
    pub(crate) key: u64,
    /// Plies counted from this position; see [`Value::counted_from_position`].
    pub(crate) value: Value,
    pub(crate) depth: i32,
    pub(crate) bound: Bound,
    pub(crate) best_move: u16,
}
