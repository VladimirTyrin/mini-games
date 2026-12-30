use std::ops::Add;

/// Points in fixed point (the game crates use no floats), exact through a whole turn: averaging
/// over a thrown die divides by six, up to five dice in each of two more throws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct ExpectedPoints(i64);

impl ExpectedPoints {
    /// Ten divisions by six stay whole.
    const UNIT: i64 = 6_i64.pow(10);

    /// `tenths` of a point.
    pub(crate) const fn from_tenths(tenths: i64) -> Self {
        Self(tenths * (Self::UNIT / 2) / 5)
    }

    /// The mean over the six faces of one die.
    pub(crate) fn mean(by_face: [Self; 6]) -> Self {
        Self(by_face.iter().map(|value| value.0).sum::<i64>() / 6)
    }
}

impl Add for ExpectedPoints {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}
