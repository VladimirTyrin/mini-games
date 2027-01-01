use std::path::PathBuf;

use mg_protocol::proto;
use mg_registry::{GameKind, bot_kinds};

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
    Lab {
        bot: LabBot,
        /// Its network, when not the bot's own: to compare networks.
        net: Option<PathBuf>,
    },
}

impl ArenaBot {
    /// Bots of `game`: those players are offered in UI order, then the others.
    pub fn all(game: GameKind) -> Vec<ArenaBot> {
        bot_kinds(game)
            .into_iter()
            .filter_map(|kind| {
                let name = short_name(&kind)?;
                Some(ArenaBot {
                    name,
                    source: BotSource::BuiltIn(kind),
                })
            })
            .chain(LabBot::all(game).iter().map(|&bot| ArenaBot {
                name: bot.name().to_owned(),
                source: BotSource::Lab { bot, net: None },
            }))
            .collect()
    }

    /// `zero@net.bin` is the bot `zero` with the network in that file.
    pub fn find(game: GameKind, name: &str) -> Result<ArenaBot, ArenaError> {
        let Some((name, file)) = name.split_once('@') else {
            return Self::find_by_name(game, name);
        };
        let found = Self::find_by_name(game, name)?;
        let BotSource::Lab { bot, .. } = found.source else {
            return Err(ArenaError::BotWithoutNet(found.name));
        };
        if !bot.has_net() {
            return Err(ArenaError::BotWithoutNet(found.name));
        }
        let file = PathBuf::from(file);
        let label = file.file_stem().unwrap_or(file.as_os_str());
        Ok(ArenaBot {
            name: format!("{}@{}", found.name, label.to_string_lossy()),
            source: BotSource::Lab {
                bot,
                net: Some(file),
            },
        })
    }

    fn find_by_name(game: GameKind, name: &str) -> Result<ArenaBot, ArenaError> {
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
            BotSource::Lab { .. } => Err(ArenaError::ArenaOnlyBot(self.name.clone())),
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
