use mg_core::{Bot, Budget, CoreRng, Slot};

use super::line_weights::LineWeights;
use super::strong_search::StrongSearch;
use super::threat_board::ThreatBoard;
use crate::game::TicTacToe;
use crate::io::Command;

/// Cells the search may visit per move, like [`crate::MINIMAX_BOT_BUDGET`] and about as long:
/// some 100 ms in a native release build.
pub const STRONG_BOT_BUDGET: u64 = 30_000_000;

/// Fully deterministic: it never uses the rng.
#[derive(Clone, Copy, Debug, Default)]
pub struct StrongBot;

impl Bot<TicTacToe> for StrongBot {
    fn decide(
        &mut self,
        game: &TicTacToe,
        me: Slot,
        _rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        choose_move(game, me, None, budget)
    }
}

/// `weights`: a trained evaluation in place of the built-in one.
pub(super) fn choose_move(
    game: &TicTacToe,
    me: Slot,
    weights: Option<&LineWeights>,
    budget: &mut Budget,
) -> Option<Command> {
    let mark = game.mark_to_place(me)?;
    let dimensions = game.board().dimensions();
    let centre = dimensions.centre();
    let mut board = ThreatBoard::new(game, mark, weights);
    let cell = match StrongSearch::new(&mut board, budget).best_move() {
        Some(cell) => cell,
        // No window is left to either side, or none has a mark yet: any cell will do, the
        // centre being the best first move.
        None => (0_u16..)
            .zip(dimensions.points())
            .filter(|(cell, _)| board.is_empty_cell(*cell))
            .min_by_key(|(_, point)| {
                point.x.abs_diff(centre.x).pow(2) + point.y.abs_diff(centre.y).pow(2)
            })
            .map(|(cell, _)| cell)?,
    };
    let point = dimensions.points().nth(usize::from(cell))?;
    Some(Command::Place(point))
}
