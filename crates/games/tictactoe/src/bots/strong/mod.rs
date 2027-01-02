//! The strongest bot: wins by chains of fours found to the end, and an alpha-beta search that
//! only considers moves which answer the threats on the board. See `docs/bots.md`.

mod cell_threats;
mod failed_attacks;
mod four_attack;
mod line_bot;
mod line_patterns;
mod line_weights;
mod line_windows;
mod per_side;
mod position_table;
mod side_threats;
mod strong_bot;
mod strong_search;
mod table_entry;
mod tactical_board;
mod threat_board;
mod value;
mod window_worth;

pub use line_bot::LineBot;
pub use line_weights::{LineWeights, WrongWeightCount};
pub use strong_bot::{STRONG_BOT_BUDGET, StrongBot};
pub use tactical_board::{ForcedPlay, TacticalBoard};

#[cfg(test)]
pub(crate) use threat_board::ThreatBoard;
