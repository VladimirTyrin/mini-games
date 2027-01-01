use std::sync::Arc;

use mg_core::{Bot, Budget, CoreRng, Game, Slot, Viewer};
use mg_snake::{Command, Snake};

use crate::net::Net;
use crate::sight::Sight;
use crate::turn::Turn;

/// Turns where the net likes it best at first sight, without looking ahead. The one thing it does
/// not leave to the net is ending a match that is won.
#[derive(Clone, Debug)]
pub struct PolicyBot {
    net: Arc<Net>,
}

impl PolicyBot {
    pub fn new(net: Arc<Net>) -> Self {
        Self { net }
    }
}

impl Bot<Snake> for PolicyBot {
    fn decide(
        &mut self,
        game: &Snake,
        me: Slot,
        _rng: &mut CoreRng,
        _budget: &mut Budget,
    ) -> Option<Command> {
        let view = game.view(Viewer::Spectator);
        if view.victory_claimable_by == Some(me) {
            return Some(Command::ClaimVictory);
        }
        let heading = view.snakes.get(me.index())?.direction;
        let liking = self.net.judge(&Sight::of(&view, me)?);
        Turn::ALL
            .into_iter()
            .zip(liking)
            .max_by(|(_, a), (_, b)| a.total_cmp(b))
            .and_then(|(turn, _)| turn.command(heading))
    }
}
