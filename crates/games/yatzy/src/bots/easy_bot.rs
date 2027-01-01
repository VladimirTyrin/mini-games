use mg_core::{Bot, Budget, CoreRng, Slot};

use crate::game::Yatzy;
use crate::io::Command;
use crate::model::{Category, Dice, DiceSet, Face, Points, Table};
use crate::rules::{THROWS_PER_TURN, points_for};

/// Collects whatever number it has most of, stops at once on a made combination, and half the
/// time writes the first line that comes to mind instead of the best one.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct EasyBot;

/// A combination worth stopping for: a full house or better.
const GOOD_ENOUGH: Points = Points::constant::<25>();

fn all_but_the_most_common(dice: Dice) -> DiceSet {
    let most_common = Face::ALL.into_iter().max_by_key(|face| dice.count(*face));
    dice.0
        .iter()
        .enumerate()
        .filter(|(_, face)| Some(**face) != most_common)
        .fold(DiceSet::NONE, |set, (place, _)| set.with(place))
}

impl Bot<Yatzy> for EasyBot {
    fn decide(
        &mut self,
        game: &Yatzy,
        me: Slot,
        rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        if game.turn() != Some(me) {
            return None;
        }
        budget.spend(1);
        let (dice, throws) = match game.table() {
            Table::Empty => return Some(Command::Throw(DiceSet::ALL)),
            Table::Rolling { .. } => return None,
            Table::Lying { dice, throws, .. } => (dice, throws),
        };
        let free: Vec<Category> = game.sheet(me)?.free().collect();
        let best = free
            .iter()
            .copied()
            .max_by_key(|category| points_for(*category, dice))?;
        let thrown = all_but_the_most_common(dice);
        if throws < THROWS_PER_TURN && points_for(best, dice) < GOOD_ENOUGH && !thrown.is_empty() {
            return Some(Command::Throw(thrown));
        }
        let scoring: Vec<Category> = free
            .into_iter()
            .filter(|category| points_for(*category, dice) > Points::ZERO)
            .collect();
        let hasty = rng.chance(1, 2);
        let chosen = rng.pick(&scoring).copied().filter(|_| hasty);
        Some(Command::Score(chosen.unwrap_or(best)))
    }
}
