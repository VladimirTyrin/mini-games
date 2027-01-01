use std::sync::Arc;

use mg_core::{Bot, Budget, CoreRng, Slot};
use mg_tictactoe::{Command, TicTacToe};

use crate::net::Net;
use crate::place;
use crate::tree_search::TreeSearch;

/// [`TreeSearch`] over the net; its budget is in visits, each of them about one run of the net.
/// Deterministic: it never uses the rng.
#[derive(Clone, Debug)]
pub struct ZeroBot {
    net: Arc<Net>,
}

impl ZeroBot {
    pub fn new(net: Arc<Net>) -> Self {
        Self { net }
    }
}

impl Bot<TicTacToe> for ZeroBot {
    fn decide(
        &mut self,
        game: &TicTacToe,
        me: Slot,
        _rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        let mark = game
            .mark_of(me)
            .filter(|_| game.current_player() == Some(me))?;
        let moves = TreeSearch::new(&self.net, game).run(mark, budget, None);
        moves.first().map(|chosen| place(chosen.cell))
    }
}
