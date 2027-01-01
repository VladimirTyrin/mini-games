//! The strongest bot: wins by chains of fours found to the end, and an alpha-beta search that
//! only considers moves which answer the threats on the board. See `docs/bots.md`.

mod cell_threats;
mod failed_attacks;
mod four_attack;
mod line_windows;
mod per_side;
mod position_table;
mod side_threats;
mod strong_bot;
mod strong_search;
mod table_entry;
mod threat_board;
mod value;
mod window_worth;

pub use strong_bot::{STRONG_BOT_BUDGET, StrongBot};

#[cfg(test)]
pub(crate) use threat_board::ThreatBoard;
