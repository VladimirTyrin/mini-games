//! Local bot tournaments. Every match runs on the same registry authority the server uses, so a
//! result here is what the bots would do online. Results depend only on the base seed: each game
//! derives its own seed from it, whatever the thread count.

mod arena_bot;
mod arena_config;
mod arena_error;
mod arena_report;
mod bot_tally;
mod duel_tally;
mod game_history;
mod game_lookup;
mod game_seed;
mod html_report;
mod lab_bot;
mod lab_game;
mod match_setup;
mod played_game;
mod replay_writer;
mod run_arena;
mod seating;
mod thinking_time;

pub use arena_bot::{ArenaBot, BotSource};
pub use arena_config::ArenaConfig;
pub use arena_error::ArenaError;
pub use arena_report::ArenaReport;
pub use bot_tally::BotTally;
pub use duel_tally::DuelTally;
pub use game_history::GameHistory;
pub use game_lookup::{game_by_id, settings_from_json};
pub use game_seed::game_seed;
pub use html_report::write_html_report;
pub use lab_bot::LabBot;
pub use played_game::PlayedGame;
pub use run_arena::run_arena;
pub use thinking_time::ThinkingTime;
