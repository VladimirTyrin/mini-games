use crate::model::{Dice, DiceSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableDice {
    pub dice: Dice,
    /// The dice the last throw moved, for the animation; none when they were entered.
    pub thrown: DiceSet,
}
