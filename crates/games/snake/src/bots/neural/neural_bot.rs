use mg_core::{Bot, Budget, CoreRng, Game, Slot, Viewer};

use super::loaded_net::neural_net;
use super::sight::Sight;
use super::turn::Turn;
use crate::bots::{claim_when_leading, idle_seat};
use crate::game::Snake;
use crate::io::Command;

/// Turns where its network likes it best at first sight. The one thing it does not leave to the
/// network is ending a match that is won. Goes straight on until the network is loaded.
#[derive(Debug)]
pub(crate) struct NeuralBot;

impl Bot<Snake> for NeuralBot {
    fn decide(
        &mut self,
        game: &Snake,
        me: Slot,
        _rng: &mut CoreRng,
        _budget: &mut Budget,
    ) -> Option<Command> {
        if let Some(claim) = claim_when_leading(game, me) {
            return Some(claim);
        }
        idle_seat(game, me)?;
        let view = game.view(Viewer::Spectator);
        let heading = view.snakes.get(me.index())?.direction;
        let liking = neural_net()?.judge(&Sight::of(&view, me)?);
        let (turn, _) = Turn::ALL
            .into_iter()
            .zip(liking)
            .max_by_key(|(_, liking)| *liking)?;
        turn.command(heading)
    }
}
