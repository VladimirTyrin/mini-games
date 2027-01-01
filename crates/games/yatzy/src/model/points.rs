/// Points of one category: at most fifty (a yatzy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Points(u8);

impl Points {
    pub const ZERO: Self = Self(0);
    pub const MAX: u32 = 50;

    pub fn new(points: u32) -> Option<Self> {
        (points <= Self::MAX)
            .then(|| u8::try_from(points).ok().map(Self))
            .flatten()
    }

    pub(crate) const fn constant<const POINTS: u8>() -> Self {
        const { assert!(POINTS as u32 <= Self::MAX, "more than any category gives") };
        Self(POINTS)
    }

    /// The sum of five dice (or some of them) is at most thirty.
    pub(crate) fn of_sum(sum: u32) -> Self {
        Self::new(sum).unwrap_or(Self::ZERO)
    }

    pub fn get(self) -> u32 {
        u32::from(self.0)
    }
}
