/// What a die shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Face {
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
}

impl Face {
    pub const ALL: [Self; 6] = [
        Self::One,
        Self::Two,
        Self::Three,
        Self::Four,
        Self::Five,
        Self::Six,
    ];

    pub fn new(pips: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|face| face.pips() == pips)
    }

    pub const fn pips(self) -> u32 {
        self as u32 + 1
    }
}
