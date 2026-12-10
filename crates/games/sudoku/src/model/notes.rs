use crate::model::Digit;

/// Pencil marks in an empty cell: the digits the player thinks may go there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notes(u16);

impl Notes {
    pub const NONE: Self = Self(0);

    pub fn contains(self, digit: Digit) -> bool {
        self.0 & digit.bit() != 0
    }

    pub fn toggled(self, digit: Digit) -> Self {
        Self(self.0 ^ digit.bit())
    }

    pub fn without(self, digit: Digit) -> Self {
        Self(self.0 & !digit.bit())
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn digits(self) -> impl Iterator<Item = Digit> {
        Digit::all().filter(move |digit| self.contains(*digit))
    }

    /// Bit `digit - 1` set for each noted digit.
    pub fn bits(self) -> u16 {
        self.0
    }
}
