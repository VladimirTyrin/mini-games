use crate::rules::SIZE;

/// 1..=9, valid by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Digit(u8);

impl Digit {
    pub fn new(value: u32) -> Option<Self> {
        u8::try_from(value)
            .ok()
            .filter(|value| (1..=SIZE).contains(value))
            .map(Self)
    }

    pub fn get(self) -> u8 {
        self.0
    }

    pub fn all() -> impl Iterator<Item = Self> {
        (1..=SIZE).map(Self)
    }

    /// Bit `digit - 1`: how [`crate::Notes`] and the solver's candidate masks store a digit.
    pub(crate) fn bit(self) -> u16 {
        1 << (self.0 - 1)
    }
}
