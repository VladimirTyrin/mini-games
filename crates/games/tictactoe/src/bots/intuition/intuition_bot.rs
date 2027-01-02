use mg_core::{Bot, Budget, CoreRng, Slot};

use super::loaded_net::intuition_net;
use super::policy_net::PolicyNet;
use crate::game::TicTacToe;
use crate::io::Command;

/// Cells the network finds at least half as likely as its favourite (ln 2 of the score unit) are
/// as good to it, and choosing among them keeps its games from repeating.
const AS_GOOD: i32 = PolicyNet::SCORE_UNIT * 693 / 1000;

/// Plays what its network likes at first sight and has no rules of its own: completing a line and
/// blocking one are things the network has learned. Cannot move until it is loaded.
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
        let point = game
            .board()
            .dimensions()
            .points()
            .nth(*rng.pick(&as_good)?)?;
        Some(Command::Place(point))
    }
}
