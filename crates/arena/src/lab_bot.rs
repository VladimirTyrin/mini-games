use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_core::{Bot, BotSeat, Slot};
use mg_registry::GameKind;
use mg_tictactoe::{LineBot, LineWeights, STRONG_BOT_BUDGET, TicTacToe};
use mg_tictactoe_lab::{ModelError, Net, PolicyBot, ZeroBot};

use crate::arena_bot::{ArenaBot, BotSource};

/// Bots that learned to play TicTacToe (`crates/lab/tictactoe`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabBot {
    /// The search of `strong` with a trained evaluation.
    Lines,
    /// Tree search over a neural network, with about the time the others take.
    Zero,
    /// The same with several times more.
    ZeroLong,
    /// The network alone, as trained: what `intuition` has in whole numbers.
    Policy,
}

impl LabBot {
    pub(crate) fn all(game: GameKind) -> &'static [Self] {
        match game {
            GameKind::TicTacToe => &[Self::Lines, Self::Zero, Self::ZeroLong, Self::Policy],
            _ => &[],
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Lines => "lines",
            Self::Zero => "zero",
            Self::ZeroLong => "zero-long",
            Self::Policy => "policy",
        }
    }

    pub(crate) fn has_net(self) -> bool {
        match self {
            Self::Lines => false,
            Self::Zero | Self::ZeroLong | Self::Policy => true,
        }
    }

    /// In the bot's own units: positions for the search, visits for the trees.
    fn budget(self) -> u64 {
        match self {
            Self::Lines => STRONG_BOT_BUDGET,
            Self::Zero => 100,
            Self::ZeroLong => 800,
            Self::Policy => 0,
        }
    }
}

/// What the learned bots know, loaded once for all games.
#[derive(Debug)]
pub(crate) struct LabModels {
    line_weights: LineWeights,
    net: Arc<Net>,
    nets_from_files: BTreeMap<PathBuf, Arc<Net>>,
}

impl LabModels {
    pub(crate) fn load(bots: &[ArenaBot]) -> Result<Self, ModelError> {
        let mut nets_from_files = BTreeMap::new();
        for bot in bots {
            if let BotSource::Lab {
                net: Some(file), ..
            } = &bot.source
            {
                nets_from_files.insert(file.clone(), mg_tictactoe_lab::net_from_file(file)?);
            }
        }
        Ok(Self {
            nets_from_files,
            line_weights: mg_tictactoe_lab::line_weights()?,
            net: mg_tictactoe_lab::net()?,
        })
    }

    pub(crate) fn seat(&self, bot: LabBot, net: Option<&Path>, slot: Slot) -> BotSeat<TicTacToe> {
        let net = net
            .and_then(|file| self.nets_from_files.get(file))
            .unwrap_or(&self.net);
        let budget_nodes = bot.budget();
        let bot: Box<dyn Bot<TicTacToe>> = match bot {
            LabBot::Lines => Box::new(LineBot::new(self.line_weights.clone())),
            LabBot::Zero | LabBot::ZeroLong => Box::new(ZeroBot::new(Arc::clone(net))),
            LabBot::Policy => Box::new(PolicyBot::new(Arc::clone(net))),
        };
        BotSeat {
            slot,
            bot,
            budget_nodes,
        }
    }
}
