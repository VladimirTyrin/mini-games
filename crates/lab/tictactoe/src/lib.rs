//! TicTacToe (15×15, five in a row) bots that learned to play. Only the arena plays them; unlike
//! the game crates they may use floats and files. Trained by `ml/tictactoe`, see `docs/bots.md`.

mod game_record;
mod model_error;
mod models;
mod net;
mod policy_bot;
mod tree_search;
mod zero_bot;

pub use game_record::{GameRecord, MoveRecord};
pub use model_error::ModelError;
pub use models::{line_weights, net, net_from_file};
pub use net::{Judgement, Net};
pub use policy_bot::PolicyBot;
pub use tree_search::{Beginning, SearchedMove, TreeSearch, Visit};
pub use zero_bot::ZeroBot;

/// The only board these bots know.
pub const BOARD_SIDE: usize = 15;
pub const WIN_COUNT: u32 = 5;
pub(crate) const CELLS: usize = BOARD_SIDE * BOARD_SIDE;

/// `cell`, a row-major index, as the command that marks it.
pub(crate) fn place(cell: u16) -> mg_tictactoe::Command {
    let side = BOARD_SIDE as u32;
    let cell = u32::from(cell);
    mg_tictactoe::Command::Place(mg_tictactoe::Point::new(cell % side, cell / side))
}
