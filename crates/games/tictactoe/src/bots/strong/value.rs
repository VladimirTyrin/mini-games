use std::ops::Neg;

/// Value of a position for the side to move. A forced win is worth [`Self::WIN`] less the plies
/// it takes, which no evaluation reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Value(i32);

impl Value {
    const WIN: i32 = 1_000_000;
    /// More plies than any game has.
    const LONGEST_WIN: i32 = 1_000;
    const HIGHEST_EVALUATION: i32 = Self::WIN - 2 * Self::LONGEST_WIN;

    pub(crate) const INFINITE: Value = Value(Self::WIN + 1);
    pub(crate) const DRAW: Value = Value(0);

    pub(crate) fn evaluation(points: i32) -> Self {
        Self(points.clamp(-Self::HIGHEST_EVALUATION, Self::HIGHEST_EVALUATION))
    }

    /// The side to move completes its line with the move at `ply`.
    pub(crate) fn win_at(ply: u32) -> Self {
        Self(Self::WIN - ply.min(Self::LONGEST_WIN as u32) as i32)
    }

    pub(crate) fn is_decided(self) -> bool {
        self.0.abs() > Self::HIGHEST_EVALUATION
    }

    pub(crate) fn just_above(self) -> Self {
        Self(self.0 + 1)
    }

    /// Plies to the end are counted from the root, but a stored position may be met again at
    /// another ply: the table keeps them counted from the position itself.
    pub(crate) fn counted_from_position(self, ply: u32) -> Self {
        self.shifted(ply as i32)
    }

    pub(crate) fn counted_from_root(self, ply: u32) -> Self {
        self.shifted(-(ply as i32))
    }

    fn shifted(self, plies: i32) -> Self {
        if !self.is_decided() {
            self
        } else if self.0 > 0 {
            Self(self.0 + plies)
        } else {
            Self(self.0 - plies)
        }
    }
}

impl Neg for Value {
    type Output = Value;

    fn neg(self) -> Value {
        Value(-self.0)
    }
}
