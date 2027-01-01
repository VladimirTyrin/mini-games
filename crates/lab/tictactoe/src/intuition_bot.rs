use std::sync::Arc;

use mg_core::{Bot, Budget, CoreRng, Slot};
use mg_tictactoe::{Command, TacticalBoard, TicTacToe};

use crate::net::Net;
use crate::{CELLS, place};

/// Plays the move the net likes best at first sight: no search and no rules of thumb, so what it
/// plays is all the net has learned.
#[derive(Clone, Debug)]
pub struct IntuitionBot {
    net: Arc<Net>,
}

impl IntuitionBot {
    pub fn new(net: Arc<Net>) -> Self {
        Self { net }
    }
}

impl Bot<TicTacToe> for IntuitionBot {
    fn decide(
        &mut self,
        game: &TicTacToe,
        me: Slot,
        _rng: &mut CoreRng,
        _budget: &mut Budget,
    ) -> Option<Command> {
        let mark = game
            .mark_of(me)
            .filter(|_| game.current_player() == Some(me))?;
        let board = TacticalBoard::new(game);
        let judgement = self.net.judge(&board, mark);
        (0..CELLS as u16)
            .filter(|&cell| board.mark_at(cell).is_none())
            .max_by(|&a, &b| {
                let policy = &judgement.policy;
                policy[usize::from(a)].total_cmp(&policy[usize::from(b)])
            })
            .map(place)
    }
}
