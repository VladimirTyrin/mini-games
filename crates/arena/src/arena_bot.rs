use mg_protocol::proto;
use mg_registry::{GameKind, bot_kinds, unlisted_bot_kinds};

use crate::arena_error::ArenaError;
use crate::lab_bot::LabBot;

/// A bot of one game, named as on the command line (`minimax`, `random`, ...).
#[derive(Clone, Debug)]
pub struct ArenaBot {
    pub name: String,
    pub source: BotSource,
}

#[derive(Clone, Debug)]
pub enum BotSource {
    /// Comes with the game.
    BuiltIn(proto::BotKind),
    /// Learned to play and is known to the arena only.
    Lab(LabBot),
}

impl ArenaBot {
    /// Bots of `game`: those players are offered in UI order, then the others.
    pub fn all(game: GameKind) -> Vec<ArenaBot> {
        bot_kinds(game)
            .into_iter()
            .chain(unlisted_bot_kinds(game))
            .filter_map(|kind| {
                let name = short_name(&kind)?;
                Some(ArenaBot {
                    name,
                    source: BotSource::BuiltIn(kind),
                })
            })
            .chain(LabBot::all(game).iter().map(|&bot| ArenaBot {
                name: bot.name().to_owned(),
                source: BotSource::Lab(bot),
            }))
            .collect()
    }

    pub fn find(game: GameKind, name: &str) -> Result<ArenaBot, ArenaError> {
        let mut bots = Self::all(game);
        let found = bots
            .iter()
            .position(|bot| bot.name.eq_ignore_ascii_case(name));
        match found {
            Some(index) => Ok(bots.swap_remove(index)),
            None => Err(ArenaError::UnknownBot {
                game: game.info().id,
                name: name.to_owned(),
                known: bots.into_iter().map(|bot| bot.name).collect(),
            }),
        }
    }

    /// The bot as the rest of the system names it, which learned bots are unknown to.
    pub fn built_in_kind(&self) -> Result<proto::BotKind, ArenaError> {
        match self.source {
            BotSource::BuiltIn(kind) => Ok(kind),
            BotSource::Lab(_) => Err(ArenaError::ArenaOnlyBot(self.name.clone())),
        }
    }
}

/// The JSON mapping names the enum value (`{"tictactoe":"TIC_TAC_TOE_BOT_KIND_MINIMAX"}`), so the
/// short name needs no per-game code: it is the part after `BOT_KIND_`, lowercased.
fn short_name(kind: &proto::BotKind) -> Option<String> {
    let json = serde_json::to_value(kind).ok()?;
    let value = json.as_object()?.values().next()?.as_str()?;
    let (_, name) = value.split_once("BOT_KIND_")?;
    Some(name.to_ascii_lowercase())
}
