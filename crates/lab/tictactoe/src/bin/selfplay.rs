//! Plays `strong`, or the network, against itself from random openings and writes the games for
//! the trainers.

#![allow(clippy::print_stdout, reason = "a command-line tool")]

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use clap::Parser;
use mg_core::{Bot, Budget, CoreRng, Game, GameSettings, PlayerSpec, Slot};
use mg_tictactoe::{
    Command, FirstPlayerMode, GameEnd, Mark, RandomBot, Settings, StrongBot, TicTacToe,
};
use mg_tictactoe_lab::{BOARD_SIDE, GameRecord, MoveRecord, Net, TreeSearch};

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long)]
    games: u32,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Work per move of `strong`, see `mg_tictactoe::STRONG_BOT_BUDGET`.
    #[arg(long, default_value_t = 2_000_000)]
    budget: u64,
    /// Play the tree search over the current network instead, with this many visits per move.
    #[arg(long)]
    net_visits: Option<u64>,
    /// Share of moves after the opening, in percent, that are random: positions a good player
    /// would not get into need judging too.
    #[arg(long, default_value_t = 4)]
    random_moves: u32,
    #[arg(long)]
    out: PathBuf,
}

type Failure = Box<dyn std::error::Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    let cli = Cli::parse();
    let player = match cli.net_visits {
        Some(visits) => Player::Net {
            net: mg_tictactoe_lab::net()?,
            visits,
        },
        None => Player::Strong { budget: cli.budget },
    };
    let out = Mutex::new(BufWriter::new(File::create(&cli.out)?));
    let next_game = AtomicU32::new(0);
    let workers = std::thread::available_parallelism()?.get();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| -> Result<(), Failure> {
                    loop {
                        let index = next_game.fetch_add(1, Ordering::Relaxed);
                        if index >= cli.games {
                            return Ok(());
                        }
                        let mut rng = CoreRng::derive(cli.seed, u64::from(index));
                        let record = play(&cli, &player, &mut rng)?;
                        let mut out = out.lock().map_err(|_| "a worker failed while writing")?;
                        record.write(&mut *out)?;
                    }
                })
            })
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().map_err(|_| "a worker panicked")?)
    })?;
    out.into_inner()
        .map_err(|_| "a worker failed while writing")?
        .flush()?;
    println!("{} games in {}", cli.games, cli.out.display());
    Ok(())
}

enum Player {
    Strong { budget: u64 },
    Net { net: Arc<Net>, visits: u64 },
}

impl Player {
    fn choose(
        &self,
        game: &TicTacToe,
        slot: Slot,
        rng: &mut CoreRng,
    ) -> Result<MoveRecord, Failure> {
        match self {
            Self::Strong { budget } => {
                let command = StrongBot.decide(game, slot, rng, &mut Budget::new(*budget));
                unsearched(command)
            }
            Self::Net { net, visits } => {
                let mark = game.mark_of(slot).ok_or("nobody sits there")?;
                let moves =
                    TreeSearch::new(net, game).run(mark, &mut Budget::new(*visits), Some(rng));
                MoveRecord::of_search(&moves).ok_or_else(|| "the net did not move".into())
            }
        }
    }
}

fn unsearched(command: Option<Command>) -> Result<MoveRecord, Failure> {
    let Command::Place(point) = command.ok_or("the bot did not move")?;
    Ok(MoveRecord {
        cell: u8::try_from(point.y * BOARD_SIDE as u32 + point.x)?,
        search_shares: Vec::new(),
    })
}

fn play(cli: &Cli, player: &Player, rng: &mut CoreRng) -> Result<GameRecord, Failure> {
    let mut raw = Settings::default().to_raw();
    raw.first_player = FirstPlayerMode::Host;
    let settings = Settings::parse(raw)?;
    let mut game = TicTacToe::new(&settings, &[PlayerSpec::HUMAN; 2])?;
    let opening_moves = 1 + rng.below(6) as u8;
    let mut record = GameRecord {
        opening_moves,
        ..GameRecord::default()
    };
    while let Some(slot) = game.current_player() {
        let is_random =
            record.moves.len() < usize::from(opening_moves) || rng.below(100) < cli.random_moves;
        let chosen = if is_random {
            unsearched(RandomBot.decide(&game, slot, rng, &mut Budget::new(0)))?
        } else {
            player.choose(&game, slot, rng)?
        };
        game.apply_command(slot, &chosen.command())
            .map_err(|error| error.to_string())?;
        record.moves.push(chosen);
    }
    record.winner = match game.end() {
        Some(GameEnd::Win { line, .. }) => Some(line.mark),
        _ => None::<Mark>,
    };
    Ok(record)
}
