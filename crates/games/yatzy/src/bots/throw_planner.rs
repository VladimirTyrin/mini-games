use mg_core::{Bot, Budget, CoreRng, Slot};

use super::{ExpectedPoints, Foresight, HandTable, SheetValue, ThrowOdds};
use crate::game::Yatzy;
use crate::io::Command;
use crate::model::{Category, DICE, Dice, DiceSet, Points, Sheet, Table};
use crate::rules::{THROWS_PER_TURN, points_for};

/// Plays the turn with the best expectation: every way to keep dice over every throw left,
/// exactly. What a turn's end is worth comes from [`SheetValue`].
#[derive(Debug)]
pub(crate) struct ThrowPlanner {
    foresight: Foresight,
    hands: HandTable,
}

#[derive(Clone, Copy, Debug)]
struct Choice {
    category: Category,
    worth: ExpectedPoints,
}

fn best_line(
    value: SheetValue,
    sheet: &Sheet,
    points: &[Points; Category::COUNT],
) -> Option<Choice> {
    sheet
        .free()
        .filter_map(|category| {
            Some(Choice {
                category,
                worth: value.after(category, *points.get(category.index())?),
            })
        })
        .reduce(|best, next| if next.worth > best.worth { next } else { best })
}

impl ThrowPlanner {
    pub(crate) fn new(foresight: Foresight) -> Self {
        Self {
            foresight,
            hands: HandTable::new(),
        }
    }

    /// The best dice to throw again; none when they are best left as they lie.
    fn dice_to_throw(&self, sheet: &Sheet, dice: Dice, throws_left: u8) -> DiceSet {
        let value = SheetValue::new(self.foresight, sheet);
        let mut odds = ThrowOdds::new(&self.hands, |hand| {
            best_line(value, sheet, &hand.points)
                .map_or(ExpectedPoints::default(), |choice| choice.worth)
        });
        for _ in 1..throws_left {
            let next = odds;
            odds = ThrowOdds::new(&self.hands, |hand| next.best_of(hand));
        }
        let worth_of_throwing = |thrown: DiceSet| {
            let kept = dice
                .0
                .iter()
                .enumerate()
                .filter(|(place, _)| !thrown.contains(*place))
                .map(|(_, face)| *face);
            self.hands
                .id_of(kept)
                .map_or(ExpectedPoints::default(), |hand| odds.of_keeping(hand))
        };
        let every_throw = (0..1_u32 << DICE).map(|choice| {
            (0..DICE)
                .filter(|place| choice & (1 << place) != 0)
                .fold(DiceSet::NONE, DiceSet::with)
        });
        // The first of equals: leaving the dice alone comes first.
        every_throw
            .map(|thrown| (thrown, worth_of_throwing(thrown)))
            .reduce(|best, next| if next.1 > best.1 { next } else { best })
            .map_or(DiceSet::NONE, |(thrown, _)| thrown)
    }
}

impl Bot<Yatzy> for ThrowPlanner {
    fn decide(
        &mut self,
        game: &Yatzy,
        me: Slot,
        _rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        if game.turn() != Some(me) {
            return None;
        }
        budget.spend(1);
        let sheet = game.sheet(me)?;
        let (dice, throws) = match game.table() {
            Table::Empty => return Some(Command::Throw(DiceSet::ALL)),
            Table::Rolling { .. } => return None,
            Table::Lying { dice, throws, .. } => (dice, throws),
        };
        let throws_left = THROWS_PER_TURN.saturating_sub(throws);
        if throws_left > 0 {
            let thrown = self.dice_to_throw(sheet, dice, throws_left);
            if !thrown.is_empty() {
                return Some(Command::Throw(thrown));
            }
        }
        let points = Category::ALL.map(|category| points_for(category, dice));
        best_line(SheetValue::new(self.foresight, sheet), sheet, &points)
            .map(|choice| Command::Score(choice.category))
    }
}
