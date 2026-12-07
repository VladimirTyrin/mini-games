use mg_core::{Bot, Budget, CoreRng, Slot};

use crate::bots::{claim_when_leading, idle_seat, random_safe_turn};
use crate::game::Snake;
use crate::io::Command;

#[derive(Debug)]
pub(crate) struct RandomBot;

impl Bot<Snake> for RandomBot {
    fn decide(
        &mut self,
        game: &Snake,
        me: Slot,
        rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        if let Some(claim) = claim_when_leading(game, me) {
            return Some(claim);
        }
        let seat = idle_seat(game, me)?;
        random_safe_turn(game, me, seat, rng, budget)
    }
}
