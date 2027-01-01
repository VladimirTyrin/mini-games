use crate::bot::Bot;
use crate::game::Game;

pub trait HasBots: Game {
    type BotKind: Copy + std::fmt::Debug + PartialEq + Eq + Send + Sync + 'static;

    /// In UI order.
    const BOT_KINDS: &'static [Self::BotKind];

    fn make_bot(kind: Self::BotKind) -> Box<dyn Bot<Self>>;

    /// Whether the bot knows how to play under these settings.
    fn can_bot_play(_kind: Self::BotKind, _settings: &Self::Settings) -> bool {
        true
    }

    /// Whether the bot has all it needs; some data is too big to be there from the start.
    fn is_bot_loaded(_kind: Self::BotKind) -> bool {
        true
    }

    /// Work budget per decision, see [`crate::Budget`].
    fn default_bot_budget(kind: Self::BotKind) -> u64;
}
