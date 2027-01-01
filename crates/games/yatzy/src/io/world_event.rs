use crate::model::Dice;

/// Randomness is resolved by the authority and sent to everyone as a world event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldEvent {
    /// How the dice lie after a throw, the kept ones included.
    DiceLanded(Dice),
}
