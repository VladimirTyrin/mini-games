use mg_core::{Bot, Budget, CoreRng, Game, GameSettings, PlayerSpec, Slot};
use mg_tictactoe::{Command, FirstPlayerMode, GameEnd, RandomBot, Settings, TicTacToe};
use mg_tictactoe_lab::{BOARD_SIDE, GameRecord, MoveRecord};

use crate::{Cli, Failure};

/// A game being played for the trainers. It makes the random moves itself and asks for the rest.
#[derive(Debug)]
pub(crate) struct SelfPlayGame {
    pub(crate) game: TicTacToe,
    pub(crate) rng: CoreRng,
    record: GameRecord,
    random_moves: u32,
}

impl SelfPlayGame {
    pub(crate) fn new(cli: &Cli, index: u32) -> Result<Self, Failure> {
        let mut raw = Settings::default().to_raw();
        raw.first_player = FirstPlayerMode::Host;
        let game = TicTacToe::new(&Settings::parse(raw)?, &[PlayerSpec::HUMAN; 2])?;
        let mut rng = CoreRng::derive(cli.seed, u64::from(index));
        let opening_moves = 1 + rng.below(6) as u8;
        Ok(Self {
            game,
            rng,
            record: GameRecord {
                opening_moves,
                ..GameRecord::default()
            },
            random_moves: cli.random_moves,
        })
    }

    /// Makes random moves until a player has to think; `None` when the game is over.
    pub(crate) fn next_to_think(&mut self) -> Result<Option<Slot>, Failure> {
        while let Some(slot) = self.game.current_player() {
            let is_opening = self.record.moves.len() < usize::from(self.record.opening_moves);
            if !is_opening && self.rng.below(100) >= self.random_moves {
                return Ok(Some(slot));
            }
            let command = RandomBot.decide(&self.game, slot, &mut self.rng, &mut Budget::new(0));
            self.play_command(slot, command)?;
        }
        Ok(None)
    }

    pub(crate) fn play_command(
        &mut self,
        slot: Slot,
        command: Option<Command>,
    ) -> Result<(), Failure> {
        let Command::Place(point) = command.ok_or("the bot did not move")?;
        let chosen = MoveRecord {
            cell: u8::try_from(point.y * BOARD_SIDE as u32 + point.x)?,
            search_shares: Vec::new(),
        };
        self.play(slot, chosen)
    }

    pub(crate) fn play(&mut self, slot: Slot, chosen: MoveRecord) -> Result<(), Failure> {
        self.game
            .apply_command(slot, &chosen.command())
            .map_err(|error| error.to_string())?;
        self.record.moves.push(chosen);
        Ok(())
    }

    /// Of a game that is over.
    pub(crate) fn into_record(mut self) -> GameRecord {
        self.record.winner = match self.game.end() {
            Some(GameEnd::Win { line, .. }) => Some(line.mark),
            _ => None,
        };
        self.record
    }
}
