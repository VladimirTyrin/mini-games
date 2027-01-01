use mg_core::PlayerSpec;
use mg_protocol::proto;

use crate::bot_opening::BotOpening;

/// A seat as the lobby describes it.
#[derive(Clone, Debug, PartialEq)]
pub enum SeatSpec {
    Human,
    Bot(proto::BotKind),
    BotAfterOpening {
        bot: proto::BotKind,
        opening: BotOpening,
    },
}

impl SeatSpec {
    pub fn player_spec(&self) -> PlayerSpec {
        match self {
            Self::Human => PlayerSpec::HUMAN,
            Self::Bot(_) | Self::BotAfterOpening { .. } => PlayerSpec::BOT,
        }
    }
}
