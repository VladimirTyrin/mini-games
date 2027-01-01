use crate::model::DICE;

/// Some of the five dice, by their places on the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiceSet(u8);

impl DiceSet {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self((1 << DICE) - 1);

    /// `None` when a place is not one of the five.
    pub fn from_places(places: impl IntoIterator<Item = u32>) -> Option<Self> {
        places.into_iter().try_fold(Self::NONE, |set, place| {
            let place = usize::try_from(place).ok().filter(|place| *place < DICE)?;
            Some(set.with(place))
        })
    }

    pub(crate) fn with(self, place: usize) -> Self {
        Self(self.0 | (1 << place))
    }

    pub fn contains(self, place: usize) -> bool {
        place < DICE && self.0 & (1 << place) != 0
    }

    pub fn places(self) -> impl Iterator<Item = usize> {
        (0..DICE).filter(move |place| self.contains(*place))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn bits(self) -> u8 {
        self.0
    }
}
