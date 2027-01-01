use mg_registry::GameKind;
use mg_tictactoe::STRONG_BOT_BUDGET;

/// Bots that learned to play (`crates/lab`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabBot {
    /// TicTacToe: the search of `strong` with a trained evaluation.
    Lines,
    /// Tree search over a neural network, with about the time the others take.
    Zero,
    /// The same with several times more.
    ZeroLong,
    /// The network alone, as trained: what `intuition` has in whole numbers.
    Policy,
    /// Snake: a network that steers by what it sees around its head.
    Neural,
}

impl LabBot {
    pub(crate) fn all(game: GameKind) -> &'static [Self] {
        match game {
            GameKind::TicTacToe => &[Self::Lines, Self::Zero, Self::ZeroLong, Self::Policy],
            GameKind::Snake => &[Self::Neural],
            _ => &[],
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Lines => "lines",
            Self::Zero => "zero",
            Self::ZeroLong => "zero-long",
            Self::Policy => "policy",
            Self::Neural => "neural",
        }
    }

    pub(crate) fn has_net(self) -> bool {
        match self {
            Self::Lines => false,
            Self::Zero | Self::ZeroLong | Self::Policy | Self::Neural => true,
        }
    }

    /// In the bot's own units: positions for the search, visits for the trees.
    pub(crate) fn budget(self) -> u64 {
        match self {
            Self::Lines => STRONG_BOT_BUDGET,
            Self::Zero => 100,
            Self::ZeroLong => 800,
            Self::Policy | Self::Neural => 0,
        }
    }
}
