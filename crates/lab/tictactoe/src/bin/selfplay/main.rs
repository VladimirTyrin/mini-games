//! Plays `strong`, or a network, against itself from random openings and writes the games for
//! the trainers.

#![allow(clippy::print_stdout, reason = "a command-line tool")]

mod judge_process;
mod net_games;
mod self_play_game;
mod strong_games;

use std::fs::File;
use std::io::{BufWriter, Write};
use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
struct Cli {
    #[arg(long)]
    games: u32,
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Work per move of `strong`, see `mg_tictactoe::STRONG_BOT_BUDGET`.
    #[arg(long, default_value_t = 2_000_000)]
    budget: u64,
    /// Visits per move of the tree search, when a network plays.
    #[arg(long, default_value_t = 200)]
    visits: u32,
    /// Games a network plays at the same time: their positions are judged together.
    #[arg(long, default_value_t = 1024)]
    at_once: usize,
    /// Share of moves after the opening, in percent, that are random: positions a good player
    /// would not get into need judging too.
    #[arg(long, default_value_t = 4)]
    random_moves: u32,
    /// Worker threads (default: available cores).
    #[arg(long)]
    threads: Option<NonZeroUsize>,
    #[arg(long)]
    out: PathBuf,
    /// Lets a network play instead of `strong`: the command that judges its positions, e.g.
    /// `-- python ml/tictactoe/judge.py net.pt`.
    #[arg(last = true)]
    judge: Vec<String>,
}

pub(crate) type Failure = Box<dyn std::error::Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    let cli = Cli::parse();
    let threads = match cli.threads {
        Some(threads) => threads.get(),
        None => std::thread::available_parallelism()?.get(),
    };
    let mut out = BufWriter::new(File::create(&cli.out)?);
    match cli.judge.split_first() {
        None => strong_games::play(&cli, threads, &mut out)?,
        Some((program, arguments)) => {
            net_games::play(&cli, threads, program, arguments, &mut out)?;
        }
    }
    out.flush()?;
    println!("{} games in {}", cli.games, cli.out.display());
    Ok(())
}
