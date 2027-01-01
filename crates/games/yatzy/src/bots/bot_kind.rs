use mg_core::{Bot, HasBots};

use super::{EasyBot, Foresight, ThrowPlanner};
use crate::game::Yatzy;

/// Every bot decides in one step: a turn is worked out in full in well under a millisecond.
pub const BOT_BUDGET: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotKind {
    Easy,
    Medium,
    Hard,
}

impl HasBots for Yatzy {
    type BotKind = BotKind;

    const BOT_KINDS: &'static [BotKind] = &[BotKind::Easy, BotKind::Medium, BotKind::Hard];

    fn make_bot(kind: BotKind) -> Box<dyn Bot<Self>> {
        match kind {
            BotKind::Easy => Box::new(EasyBot),
            BotKind::Medium => Box::new(ThrowPlanner::new(Foresight::ThisTurn)),
            BotKind::Hard => Box::new(ThrowPlanner::new(Foresight::WholeSheet)),
        }
    }

    fn default_bot_budget(_kind: BotKind) -> u64 {
        BOT_BUDGET
    }
}
