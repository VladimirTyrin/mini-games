use mg_core::{Bot, Budget, CoreRng, Slot};

use super::loaded_net::intuition_net;
use super::policy_net::PolicyNet;
use crate::bots::side::Side;
use crate::bots::strong::ThreatBoard;
use crate::game::TicTacToe;
use crate::io::Command;

/// Cells the network finds at least half as likely as its favourite (ln 2 of the score unit) are
/// as good to it, and choosing among them keeps its games from repeating.
const AS_GOOD: i32 = PolicyNet::SCORE_UNIT * 693 / 1000;

/// Plays what its network likes at first sight. All it sees for itself is a line to complete, its
/// own or the other side's. Cannot move until the network is loaded.
#[derive(Clone, Copy, Debug)]
pub struct IntuitionBot;

impl Bot<TicTacToe> for IntuitionBot {
    fn decide(
        &mut self,
        game: &TicTacToe,
        me: Slot,
        rng: &mut CoreRng,
        _budget: &mut Budget,
    ) -> Option<Command> {
        let mark = game.mark_to_place(me)?;
        let board = ThreatBoard::new(game, mark, None);
        let completing = [Side::Bot, Side::Opponent]
            .into_iter()
            .find_map(|side| board.completing_cell(side));
        let cell = match completing {
            Some(cell) => usize::from(cell),
            None => {
                let scores = intuition_net()?.scores(game.board(), mark);
                let open_cells = || {
                    (0_usize..)
                        .zip(game.board().cells())
                        .zip(&scores)
                        .filter(|((_, mark), _)| mark.is_none())
                        .map(|((cell, _), &score)| (cell, score))
                };
                let highest = open_cells().map(|(_, score)| score).max()?;
                let as_good: Vec<usize> = open_cells()
                    .filter(|(_, score)| highest.saturating_sub(*score) <= AS_GOOD)
                    .map(|(cell, _)| cell)
                    .collect();
                *rng.pick(&as_good)?
            }
        };
        let point = game.board().dimensions().points().nth(cell)?;
        Some(Command::Place(point))
    }
}
