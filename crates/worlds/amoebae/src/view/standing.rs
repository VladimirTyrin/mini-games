use crate::model::{Mass, PlayerSlot};

/// A line of the world's standings (the top and the Online panel): a player and their total mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub slot: PlayerSlot,
    pub mass: Mass,
}
