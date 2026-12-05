use crate::tuning::MAX_PLAYERS;

/// A place in the world's player table. Reused after a player leaves: a new occupant is announced
/// with [`crate::WorldEvent::PlayerJoined`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlayerSlot(u8);

impl PlayerSlot {
    pub fn new(index: usize) -> Option<Self> {
        if index < MAX_PLAYERS {
            u8::try_from(index).ok().map(Self)
        } else {
            None
        }
    }

    pub fn index(self) -> usize {
        usize::from(self.0)
    }
}
