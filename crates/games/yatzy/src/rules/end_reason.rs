/// Why the game is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason {
    /// Every sheet still in play is full.
    SheetsFull,
    /// Everyone else left: the last one at the table wins.
    OthersLeft,
    /// Nobody (or only bots, where people played) is left.
    Abandoned,
}

impl EndReason {
    pub(crate) fn code(self) -> u8 {
        match self {
            Self::SheetsFull => 1,
            Self::OthersLeft => 2,
            Self::Abandoned => 3,
        }
    }
}
