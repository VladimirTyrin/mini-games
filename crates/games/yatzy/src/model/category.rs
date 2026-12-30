use crate::model::Face;

/// A line of the score sheet, in the order it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Ones,
    Twos,
    Threes,
    Fours,
    Fives,
    Sixes,
    Pair,
    TwoPairs,
    ThreeOfAKind,
    FourOfAKind,
    FullHouse,
    SmallStraight,
    LargeStraight,
    Yatzy,
    Chance,
}

impl Category {
    pub const COUNT: usize = 15;

    pub const ALL: [Self; Self::COUNT] = [
        Self::Ones,
        Self::Twos,
        Self::Threes,
        Self::Fours,
        Self::Fives,
        Self::Sixes,
        Self::Pair,
        Self::TwoPairs,
        Self::ThreeOfAKind,
        Self::FourOfAKind,
        Self::FullHouse,
        Self::SmallStraight,
        Self::LargeStraight,
        Self::Yatzy,
        Self::Chance,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    /// The number an upper category counts; `None` for a combination.
    pub const fn upper_face(self) -> Option<Face> {
        match self {
            Self::Ones => Some(Face::One),
            Self::Twos => Some(Face::Two),
            Self::Threes => Some(Face::Three),
            Self::Fours => Some(Face::Four),
            Self::Fives => Some(Face::Five),
            Self::Sixes => Some(Face::Six),
            _ => None,
        }
    }
}
