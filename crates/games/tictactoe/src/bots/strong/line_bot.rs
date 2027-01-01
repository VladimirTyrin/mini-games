use mg_core::{Bot, Budget, CoreRng, Slot};

use super::line_weights::LineWeights;
use super::strong_bot::choose_move;
use crate::game::TicTacToe;
use crate::io::Command;

/// [`crate::StrongBot`]'s search with a trained evaluation. Where the weights do not apply (the
/// win length is not five) it plays as `StrongBot`.
#[derive(Clone, Debug)]
pub struct LineBot {
    weights: LineWeights,
}

impl LineBot {
    pub fn new(weights: LineWeights) -> Self {
        Self { weights }
    }
}

impl Bot<TicTacToe> for LineBot {
    fn decide(
        &mut self,
        game: &TicTacToe,
        me: Slot,
        _rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        choose_move(game, me, Some(&self.weights), budget)
    }
}
