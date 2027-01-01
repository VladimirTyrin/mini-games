use std::num::NonZeroUsize;
use std::path::PathBuf;

use mg_core::Tick;
use mg_protocol::proto;

use crate::arena_bot::ArenaBot;
use crate::game_history::GameHistory;

#[derive(Clone, Debug)]
pub struct ArenaConfig {
    pub settings: proto::GameSettings,
    /// One bot per seat. They change seats from game to game.
    pub bots: Vec<ArenaBot>,
    pub games: u32,
    pub seed: u64,
    /// How many moves the game's `random` bot makes for every seat before its own bot takes
    /// over. Without them deterministic bots repeat the same game.
    pub opening_moves: u32,
    pub threads: NonZeroUsize,
    /// A game still running after this many frames counts as unfinished (real-time games
    /// between strong bots may never end).
    pub max_ticks: Tick,
    /// Where to write replays of the games the first bot lost.
    pub replays: Option<PathBuf>,
    pub history: GameHistory,
}
