use std::collections::BTreeMap;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mg_core::{Bot, BotSeat, GameSettings, Slot};
use mg_protocol::WireBots;
use mg_snake::Snake;
use mg_tictactoe::{LineBot, LineWeights, TicTacToe};
use mg_tictactoe_lab::{BOARD_SIDE, WIN_COUNT, ZeroBot};

use crate::arena_bot::{ArenaBot, BotSource};
use crate::arena_error::ArenaError;
use crate::lab_bot::LabBot;

/// A game that has bots of [`LabBot`].
pub(crate) trait LabGame: WireBots {
    /// What the learned bots know, loaded once for all matches.
    type Models: Debug + Send + Sync;

    fn load_models(
        settings: &Self::Settings,
        bots: &[ArenaBot],
    ) -> Result<Self::Models, ArenaError>;

    /// `net` replaces the bot's own network. `None` when `bot` plays another game.
    fn seat(
        models: &Self::Models,
        bot: LabBot,
        net: Option<&Path>,
        slot: Slot,
    ) -> Option<BotSeat<Self>>;
}

/// The bots' own network and those read from files.
#[derive(Debug)]
pub(crate) struct Nets<N> {
    own: Arc<N>,
    from_files: BTreeMap<PathBuf, Arc<N>>,
}

impl<N> Nets<N> {
    fn load<E>(
        own: Arc<N>,
        bots: &[ArenaBot],
        read: impl Fn(&Path) -> Result<Arc<N>, E>,
    ) -> Result<Self, E> {
        let mut from_files = BTreeMap::new();
        for bot in bots {
            if let BotSource::Lab {
                net: Some(file), ..
            } = &bot.source
            {
                from_files.insert(file.clone(), read(file)?);
            }
        }
        Ok(Self { own, from_files })
    }

    fn get(&self, file: Option<&Path>) -> Arc<N> {
        let net = file.and_then(|file| self.from_files.get(file));
        Arc::clone(net.unwrap_or(&self.own))
    }
}

#[derive(Debug)]
pub(crate) struct TicTacToeModels {
    line_weights: LineWeights,
    nets: Nets<mg_tictactoe_lab::Net>,
}

impl LabGame for TicTacToe {
    type Models = TicTacToeModels;

    fn load_models(
        settings: &Self::Settings,
        bots: &[ArenaBot],
    ) -> Result<Self::Models, ArenaError> {
        let raw = settings.to_raw();
        let side = BOARD_SIDE as u32;
        if (raw.field_width, raw.field_height, raw.win_count) != (side, side, WIN_COUNT) {
            return Err(ArenaError::LabBoard);
        }
        Ok(TicTacToeModels {
            line_weights: mg_tictactoe_lab::line_weights()?,
            nets: Nets::load(
                mg_tictactoe_lab::net()?,
                bots,
                mg_tictactoe_lab::net_from_file,
            )?,
        })
    }

    fn seat(
        models: &Self::Models,
        bot: LabBot,
        net: Option<&Path>,
        slot: Slot,
    ) -> Option<BotSeat<Self>> {
        let net = models.nets.get(net);
        let budget_nodes = bot.budget();
        let bot: Box<dyn Bot<Self>> = match bot {
            LabBot::Lines => Box::new(LineBot::new(models.line_weights.clone())),
            LabBot::Zero | LabBot::ZeroLong => Box::new(ZeroBot::new(net)),
            LabBot::Policy => Box::new(mg_tictactoe_lab::PolicyBot::new(net)),
            LabBot::Neural => return None,
        };
        Some(BotSeat {
            slot,
            bot,
            budget_nodes,
        })
    }
}

impl LabGame for Snake {
    type Models = Nets<mg_snake_lab::Net>;

    fn load_models(
        _settings: &Self::Settings,
        bots: &[ArenaBot],
    ) -> Result<Self::Models, ArenaError> {
        Ok(Nets::load(mg_snake_lab::net()?, bots, |file| {
            mg_snake_lab::Net::from_file(file).map(Arc::new)
        })?)
    }

    fn seat(
        models: &Self::Models,
        bot: LabBot,
        net: Option<&Path>,
        slot: Slot,
    ) -> Option<BotSeat<Self>> {
        (bot == LabBot::Neural).then(|| BotSeat {
            slot,
            bot: Box::new(mg_snake_lab::PolicyBot::new(models.get(net))),
            budget_nodes: bot.budget(),
        })
    }
}
