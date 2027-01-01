use mg_core::{Authority, BotSeat, GameSettings, HasBots, OpeningBot, PlayerSpec, Slot};
use mg_protocol::WireBots;
use mg_registry::{BotOpening, CreateError, DynAuthority, GameKind, SeatSpec, erase_authority};
use mg_tictactoe::{RandomBot, TicTacToe};
use mg_tictactoe_lab::{BOARD_SIDE, WIN_COUNT};

use crate::arena_bot::{ArenaBot, BotSource};
use crate::arena_config::ArenaConfig;
use crate::arena_error::ArenaError;
use crate::lab_bot::LabModels;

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
    Lab(Box<LabMatchMaker>),
}

#[derive(Debug)]
struct LabMatchMaker {
    settings: mg_tictactoe::Settings,
    models: LabModels,
}

impl<'a> MatchSetup<'a> {
    pub(crate) fn new(config: &'a ArenaConfig, game: GameKind) -> Result<Self, ArenaError> {
        let has_lab_bots = config
            .bots
            .iter()
            .any(|bot| matches!(bot.source, BotSource::Lab { .. }));
        let maker = if has_lab_bots {
            MatchMaker::Lab(Box::new(LabMatchMaker::new(config)?))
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
                let bots = bots_by_slot.iter().map(|&bot| &self.config.bots[bot]);
                maker.create_authority(bots, self.config.opening_moves, seed)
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

impl LabMatchMaker {
    fn new(config: &ArenaConfig) -> Result<Self, ArenaError> {
        let settings = mg_registry::parse_settings::<TicTacToe>(&config.settings)?;
        let raw = settings.to_raw();
        let side = BOARD_SIDE as u32;
        if (raw.field_width, raw.field_height, raw.win_count) != (side, side, WIN_COUNT) {
            return Err(ArenaError::LabBoard);
        }
        Ok(Self {
            settings,
            models: LabModels::load(&config.bots)?,
        })
    }

    fn create_authority<'b>(
        &self,
        bots: impl Iterator<Item = &'b ArenaBot>,
        opening_moves: u32,
        seed: u64,
    ) -> Result<Box<dyn DynAuthority>, ArenaError> {
        let mut seats = Vec::new();
        for (slot, bot) in Slot::all(usize::from(u8::MAX)).zip(bots) {
            let mut seat = match &bot.source {
                BotSource::Lab { bot, net } => self.models.seat(*bot, net.as_deref(), slot),
                BotSource::BuiltIn(kind) => {
                    let kind = TicTacToe::bot_kind_from_wire(kind).map_err(CreateError::from)?;
                    BotSeat {
                        slot,
                        bot: TicTacToe::make_bot(kind),
                        budget_nodes: TicTacToe::default_bot_budget(kind),
                    }
                }
            };
            if opening_moves > 0 {
                seat.bot = Box::new(OpeningBot::new(
                    Box::new(RandomBot),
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
