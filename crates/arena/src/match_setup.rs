use std::fmt::Debug;

use mg_core::{Authority, BotSeat, OpeningBot, PlayerSpec, Slot};
use mg_registry::{BotOpening, CreateError, DynAuthority, GameKind, SeatSpec, erase_authority};
use mg_snake::Snake;
use mg_tictactoe::TicTacToe;

use crate::arena_bot::{ArenaBot, BotSource};
use crate::arena_config::ArenaConfig;
use crate::arena_error::ArenaError;
use crate::lab_game::LabGame;

const OPENING_BOT: &str = "random";

/// Seats the bots of a run at its matches.
#[derive(Debug)]
pub(crate) struct MatchSetup<'a> {
    config: &'a ArenaConfig,
    maker: MatchMaker,
}

#[derive(Debug)]
enum MatchMaker {
    /// Built-in bots only: the registry makes the match, as the server does.
    Registry(Vec<SeatSpec>),
    /// The registry does not know learned bots, so their matches are put together here.
    Lab(Box<dyn MakeMatch>),
}

impl<'a> MatchSetup<'a> {
    pub(crate) fn new(config: &'a ArenaConfig, game: GameKind) -> Result<Self, ArenaError> {
        let has_lab_bots = config
            .bots
            .iter()
            .any(|bot| matches!(bot.source, BotSource::Lab { .. }));
        let maker = if has_lab_bots {
            MatchMaker::Lab(match game {
                GameKind::TicTacToe => Box::new(LabMatchMaker::<TicTacToe>::new(config, game)?),
                GameKind::Snake => Box::new(LabMatchMaker::<Snake>::new(config, game)?),
                _ => return Err(ArenaError::NoLabBots(game.info().id)),
            })
        } else {
            MatchMaker::Registry(registry_seats(config, game)?)
        };
        Ok(Self { config, maker })
    }

    pub(crate) fn create_authority(
        &self,
        bots_by_slot: &[usize],
        seed: u64,
    ) -> Result<Box<dyn DynAuthority>, ArenaError> {
        match &self.maker {
            MatchMaker::Registry(entrants) => {
                let seats: Vec<SeatSpec> = bots_by_slot
                    .iter()
                    .map(|&bot| entrants[bot].clone())
                    .collect();
                Ok(mg_registry::create_authority(
                    &self.config.settings,
                    &seats,
                    seed,
                )?)
            }
            MatchMaker::Lab(maker) => {
                let bots: Vec<&ArenaBot> = bots_by_slot
                    .iter()
                    .map(|&bot| &self.config.bots[bot])
                    .collect();
                maker.create_authority(&bots, self.config.opening_moves, seed)
            }
        }
    }
}

fn registry_seats(config: &ArenaConfig, game: GameKind) -> Result<Vec<SeatSpec>, ArenaError> {
    let opening = match config.opening_moves {
        0 => None,
        moves => Some(BotOpening {
            bot: ArenaBot::find(game, OPENING_BOT)?.built_in_kind()?,
            moves,
        }),
    };
    config
        .bots
        .iter()
        .map(|bot| {
            let bot = bot.built_in_kind()?;
            Ok(match opening {
                None => SeatSpec::Bot(bot),
                Some(opening) => SeatSpec::BotAfterOpening { bot, opening },
            })
        })
        .collect()
}

/// Makes matches of one game whose learned bots are loaded.
trait MakeMatch: Debug + Send + Sync {
    fn create_authority(
        &self,
        bots: &[&ArenaBot],
        opening_moves: u32,
        seed: u64,
    ) -> Result<Box<dyn DynAuthority>, ArenaError>;
}

#[derive(Debug)]
struct LabMatchMaker<G: LabGame> {
    settings: G::Settings,
    models: G::Models,
    opening_bot: G::BotKind,
}

impl<G: LabGame> LabMatchMaker<G> {
    fn new(config: &ArenaConfig, game: GameKind) -> Result<Self, ArenaError> {
        let settings = mg_registry::parse_settings::<G>(&config.settings)?;
        let opening_bot = ArenaBot::find(game, OPENING_BOT)?.built_in_kind()?;
        Ok(Self {
            models: G::load_models(&settings, &config.bots)?,
            settings,
            opening_bot: G::bot_kind_from_wire(&opening_bot).map_err(CreateError::from)?,
        })
    }
}

impl<G: LabGame> MakeMatch for LabMatchMaker<G> {
    fn create_authority(
        &self,
        bots: &[&ArenaBot],
        opening_moves: u32,
        seed: u64,
    ) -> Result<Box<dyn DynAuthority>, ArenaError> {
        let mut seats = Vec::new();
        for (slot, bot) in Slot::all(bots.len()).zip(bots) {
            let mut seat = match &bot.source {
                BotSource::Lab { bot: kind, net } => {
                    G::seat(&self.models, *kind, net.as_deref(), slot)
                        .ok_or_else(|| ArenaError::ArenaOnlyBot(bot.name.clone()))?
                }
                BotSource::BuiltIn(kind) => {
                    let kind = G::bot_kind_from_wire(kind).map_err(CreateError::from)?;
                    BotSeat {
                        slot,
                        bot: G::make_bot(kind),
                        budget_nodes: G::default_bot_budget(kind),
                    }
                }
            };
            if opening_moves > 0 {
                seat.bot = Box::new(OpeningBot::new(
                    G::make_bot(self.opening_bot),
                    opening_moves,
                    seat.bot,
                ));
            }
            seats.push(seat);
        }
        let players = vec![PlayerSpec::BOT; seats.len()];
        let authority =
            Authority::new(&self.settings, &players, seed, seats).map_err(CreateError::from)?;
        erase_authority(authority).ok_or(ArenaError::LabBoard)
    }
}
