use crate::bot::Bot;
use crate::budget::Budget;
use crate::game::Game;
use crate::game_secret::SecretCommand;
use crate::rng::CoreRng;
use crate::slot::Slot;

/// Plays its first moves with one bot and the rest with another. Deterministic bots repeat one
/// game forever; a random opening makes their games differ. The random stream belongs to the
/// seat, so with the same seed the opening stays the same when the bots swap seats.
#[derive(Debug)]
pub struct OpeningBot<G: Game> {
    opening: Box<dyn Bot<G>>,
    opening_moves_left: u32,
    main: Box<dyn Bot<G>>,
}

impl<G: Game> OpeningBot<G> {
    pub fn new(opening: Box<dyn Bot<G>>, opening_moves: u32, main: Box<dyn Bot<G>>) -> Self {
        Self {
            opening,
            opening_moves_left: opening_moves,
            main,
        }
    }
}

impl<G: Game> Bot<G> for OpeningBot<G> {
    fn decide(
        &mut self,
        game: &G,
        me: Slot,
        rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<G::Command> {
        if self.opening_moves_left == 0 {
            return self.main.decide(game, me, rng, budget);
        }
        self.opening_moves_left -= 1;
        self.opening.decide(game, me, rng, budget)
    }

    fn decide_secret(&mut self, game: &G, me: Slot, rng: &mut CoreRng) -> Option<SecretCommand<G>> {
        self.main.decide_secret(game, me, rng)
    }
}
