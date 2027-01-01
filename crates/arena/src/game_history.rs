/// Whether an arena run keeps the frames of its games, for a report that shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameHistory {
    Keep,
    Discard,
}
