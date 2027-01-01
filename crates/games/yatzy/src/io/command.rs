use crate::model::{Category, Dice, DiceSet, Points};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Throws these dice; the others stay as they lie. The first throw of a turn takes all five.
    Throw(DiceSet),
    /// The dice on the real table; may be entered again until they are scored.
    EnterDice(Dice),
    /// Scores the dice on the table and ends the turn.
    Score(Category),
    /// Writes points counted by hand and ends the turn.
    WritePoints { category: Category, points: Points },
    /// Takes back the last entry (its author only): the turn is theirs again.
    Undo,
}
