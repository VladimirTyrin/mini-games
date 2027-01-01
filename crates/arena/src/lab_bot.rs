use std::sync::Arc;

use mg_core::{Bot, BotSeat, Slot};
use mg_registry::GameKind;
use mg_tictactoe::{LineBot, LineWeights, STRONG_BOT_BUDGET, TicTacToe};
use mg_tictactoe_lab::{IntuitionBot, ModelError, Net, ZeroBot};

/// Bots that learned to play TicTacToe (`crates/lab/tictactoe`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabBot {
    /// The search of `strong` with a trained evaluation.
    Lines,
    /// Tree search over a neural network, with about the time the others take.
    Zero,
    /// The same with several times more.
    ZeroLong,
    /// The network alone, without any search.
    Intuition,
}

impl LabBot {
    pub(crate) fn all(game: GameKind) -> &'static [Self] {
        match game {
            GameKind::TicTacToe => &[Self::Lines, Self::Zero, Self::ZeroLong, Self::Intuition],
            _ => &[],
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Lines => "lines",
            Self::Zero => "zero",
            Self::ZeroLong => "zero-long",
            Self::Intuition => "intuition",
        }
    }

    /// In the bot's own units: positions for the search, visits for the trees.
    fn budget(self) -> u64 {
        match self {
            Self::Lines => STRONG_BOT_BUDGET,
            Self::Zero => 100,
            Self::ZeroLong => 800,
            Self::Intuition => 0,
        }
    }
}

/// What the learned bots know, loaded once for all games.
#[derive(Debug)]
pub(crate) struct LabModels {
    line_weights: LineWeights,
    net: Arc<Net>,
}

impl LabModels {
    pub(crate) fn load() -> Result<Self, ModelError> {
        Ok(Self {
            line_weights: mg_tictactoe_lab::line_weights()?,
            net: mg_tictactoe_lab::net()?,
        })
    }

    pub(crate) fn seat(&self, bot: LabBot, slot: Slot) -> BotSeat<TicTacToe> {
        let budget_nodes = bot.budget();
        let bot: Box<dyn Bot<TicTacToe>> = match bot {
            LabBot::Lines => Box::new(LineBot::new(self.line_weights.clone())),
            LabBot::Zero | LabBot::ZeroLong => Box::new(ZeroBot::new(Arc::clone(&self.net))),
            LabBot::Intuition => Box::new(IntuitionBot::new(Arc::clone(&self.net))),
        };
        BotSeat {
            slot,
            bot,
            budget_nodes,
        }
    }
}
