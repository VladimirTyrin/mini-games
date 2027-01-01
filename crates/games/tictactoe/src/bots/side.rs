use super::stone::Stone;

/// Search perspective: the bot maximizes, its opponent minimizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    Bot,
    Opponent,
}

impl Side {
    pub(crate) const fn other(self) -> Side {
        match self {
            Side::Bot => Side::Opponent,
            Side::Opponent => Side::Bot,
        }
    }

    /// Tells positions with the same marks and another side to move apart in a hash table.
    pub(crate) const fn key(self) -> u64 {
        match self {
            Side::Bot => 0,
            Side::Opponent => 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub(crate) const fn stone(self) -> Stone {
        match self {
            Side::Bot => Stone::Bot,
            Side::Opponent => Stone::Opponent,
        }
    }
}
