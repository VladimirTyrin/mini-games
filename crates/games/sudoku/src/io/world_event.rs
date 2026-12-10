use crate::model::Givens;

/// Randomness is resolved by the authority and sent to everyone as a world event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldEvent {
    PuzzleDealt(Givens),
}
