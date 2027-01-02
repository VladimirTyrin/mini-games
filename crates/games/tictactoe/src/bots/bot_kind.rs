use mg_core::{Bot, BotVersion, GameSettings, HasBots};

use super::intuition::{IntuitionBot, intuition_net};
use super::minimax_bot::MinimaxBot;
use super::random_bot::RandomBot;
use super::strong::{STRONG_BOT_BUDGET, StrongBot};
use crate::game::TicTacToe;
use crate::settings::Settings;

pub const RANDOM_BOT_BUDGET: u64 = 1;
/// Cells the minimax search may visit per move (probes, candidate scans, move updates). A cell
/// costs about 2.5–4 ns in a native release build, so a move stays near 100 ms at worst on any
/// allowed settings; on 15×15 / 5 the search reaches about as many nodes as the old 30 000-node
/// budget did.
pub const MINIMAX_BOT_BUDGET: u64 = 20_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotKind {
    Minimax,
    Random,
    Strong,
    Intuition,
}

impl HasBots for TicTacToe {
    type BotKind = BotKind;

    const BOT_KINDS: &'static [BotKind] = &[
        BotKind::Minimax,
        BotKind::Strong,
        BotKind::Intuition,
        BotKind::Random,
    ];

    fn make_bot(kind: BotKind) -> Box<dyn Bot<Self>> {
        match kind {
            BotKind::Minimax => Box::new(MinimaxBot),
            BotKind::Random => Box::new(RandomBot),
            BotKind::Strong => Box::new(StrongBot),
            BotKind::Intuition => Box::new(IntuitionBot),
        }
    }

    fn bot_version(kind: BotKind) -> BotVersion {
        match kind {
            BotKind::Minimax | BotKind::Random | BotKind::Strong => BotVersion::new(1),
            BotKind::Intuition => BotVersion::new(2),
        }
    }

    fn can_bot_play(kind: BotKind, settings: &Settings) -> bool {
        match kind {
            // Its network has only ever seen five in a row.
            BotKind::Intuition => settings.to_raw().win_count == 5,
            BotKind::Minimax | BotKind::Random | BotKind::Strong => true,
        }
    }

    fn is_bot_loaded(kind: BotKind) -> bool {
        match kind {
            BotKind::Intuition => intuition_net().is_some(),
            BotKind::Minimax | BotKind::Random | BotKind::Strong => true,
        }
    }

    fn default_bot_budget(kind: BotKind) -> u64 {
        match kind {
            BotKind::Minimax => MINIMAX_BOT_BUDGET,
            BotKind::Random => RANDOM_BOT_BUDGET,
            BotKind::Strong => STRONG_BOT_BUDGET,
            // It does not search.
            BotKind::Intuition => 0,
        }
    }
}
