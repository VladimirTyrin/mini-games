//! Many snake games side by side for the trainers in `ml/snake`, which play through the pipes: a
//! tick of every game goes out, the turns of its snakes come in.
//!
//! The chairs are `--tables` times `--chairs`, the snakes the trainer plays for; a chair without
//! one, or whose snake is dead, is idle. Per tick, over all chairs one array after the other,
//! little-endian:
//!
//! | Array | Type | What |
//! |---|---|---|
//! | busy | `u8` | 1 when a turn is wanted |
//! | over | `u8` | 1 when the last turn ended its game |
//! | won | `u8` | 1 when it did so by winning |
//! | advice | `u8` | the turn the teacher would make, as below; 3 without one |
//! | reward | `f32` | for the last turn |
//! | numbers | `f32` × `NUMBERS` | [`mg_snake::Sight::numbers`], one being 1.0 |
//! | cells | `u8` × `SIGHT_BYTES` | [`mg_snake::Sight::cells`] |
//!
//! The answer is a `u8` per chair: 0 left, 1 straight on, 2 right.

mod chair;
mod table;

use std::io::{ErrorKind, Read, Write};
use std::num::NonZeroUsize;

use clap::Parser;
use mg_snake::Turn;

use crate::chair::Chair;
use crate::table::Table;

#[derive(Clone, Debug, Parser)]
pub(crate) struct Cli {
    #[arg(long, default_value_t = 1024)]
    tables: usize,
    /// Snakes of the trainer at a table, at most; built-in bots may take more seats.
    #[arg(long, default_value_t = 4)]
    chairs: usize,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Percent of tables where built-in bots take some of the seats: up to ten snakes, or one alone.
    #[arg(long, default_value_t = 0)]
    with_bots: u32,
    /// Percent of tables with settings other than the game's own.
    #[arg(long, default_value_t = 50)]
    other_settings: u32,
    /// Every table has as many snakes as chairs, one of them the trainer's, the others `strong`.
    #[arg(long)]
    exam: bool,
    /// Ticks after which a game is called off: snakes may circle forever.
    #[arg(long, default_value_t = 2_000)]
    longest_game: u32,
    /// Tells what the strong bot would do.
    #[arg(long)]
    teacher: bool,
    /// Worker threads (default: available cores).
    #[arg(long)]
    threads: Option<NonZeroUsize>,
}

pub(crate) type Failure = Box<dyn std::error::Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    let cli = Cli::parse();
    let threads = match cli.threads {
        Some(threads) => threads.get(),
        None => std::thread::available_parallelism()?.get(),
    };
    let mut tables = (0..cli.tables)
        .map(|index| Table::new(&cli, index as u64))
        .collect::<Result<Vec<_>, _>>()?;
    let mut turns = vec![1; cli.tables * cli.chairs];
    let (mut input, mut output) = (std::io::stdin().lock(), std::io::stdout().lock());
    loop {
        write_chairs(&tables, &mut output)?;
        match input.read_exact(&mut turns) {
            Ok(()) => {}
            // The trainer has had enough.
            Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(()),
            Err(error) => return Err(error.into()),
        }
        play_tick(&mut tables, &turns, &cli, threads)?;
    }
}

fn play_tick(tables: &mut [Table], turns: &[u8], cli: &Cli, threads: usize) -> Result<(), Failure> {
    let share = tables.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let workers: Vec<_> = tables
            .chunks_mut(share)
            .zip(turns.chunks(share * cli.chairs))
            .map(|(tables, turns)| {
                scope.spawn(move || {
                    tables
                        .iter_mut()
                        .zip(turns.chunks(cli.chairs))
                        .try_for_each(|(table, turns)| {
                            let turns: Vec<Turn> = turns
                                .iter()
                                .map(|&turn| Turn::ALL.get(usize::from(turn)).copied())
                                .collect::<Option<_>>()
                                .ok_or("no such turn")?;
                            table.play_tick(&turns)
                        })
                })
            })
            .collect();
        workers
            .into_iter()
            .try_for_each(|worker| worker.join().map_err(|_| "a worker panicked")?)
    })
}

fn write_chairs(tables: &[Table], output: &mut impl Write) -> Result<(), Failure> {
    let chairs = || tables.iter().flat_map(Table::chairs);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend(chairs().map(|chair| u8::from(chair.sight.is_some())));
    bytes.extend(chairs().map(|chair| u8::from(chair.is_over)));
    bytes.extend(chairs().map(|chair| u8::from(chair.has_won)));
    bytes.extend(chairs().map(Chair::advice_code));
    bytes.extend(chairs().flat_map(|chair| chair.reward.to_le_bytes()));
    for chair in chairs() {
        bytes.extend(chair.numbers().into_iter().flat_map(f32::to_le_bytes));
    }
    for chair in chairs() {
        bytes.extend_from_slice(chair.cells());
    }
    output.write_all(&bytes)?;
    output.flush()?;
    Ok(())
}
