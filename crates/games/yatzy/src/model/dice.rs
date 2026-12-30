use crate::model::Face;

/// Dice in a throw.
pub const DICE: usize = 5;

/// Five dice in their places on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dice(pub [Face; DICE]);

impl Dice {
    pub fn sum(self) -> u32 {
        self.0.iter().map(|face| face.pips()).sum()
    }

    pub(crate) fn count(self, face: Face) -> usize {
        self.0.iter().filter(|shown| **shown == face).count()
    }
}
