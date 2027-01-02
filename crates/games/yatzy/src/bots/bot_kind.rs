use mg_core::{Bot, BotVersion, HasBots};

use super::{EasyBot, Foresight, ThrowPlanner};
use crate::game::Yatzy;
use crate::settings::Settings;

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

    fn bot_version(kind: BotKind) -> BotVersion {
        match kind {
            BotKind::Easy | BotKind::Medium | BotKind::Hard => BotVersion::new(1),
        }
    }

    /// A bot has no hands for real dice.
    fn can_bot_play(_kind: BotKind, settings: &Settings) -> bool {
        !settings.dice_mode.has_real_dice()
    }

    fn default_bot_budget(_kind: BotKind) -> u64 {
        BOT_BUDGET
    }
}
