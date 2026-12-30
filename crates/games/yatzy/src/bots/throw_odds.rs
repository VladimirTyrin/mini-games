use super::hand_table::FullHand;
use super::{ExpectedPoints, HandId, HandTable};

/// The worth of keeping some dice and throwing the rest once, for every hand of up to five dice.
/// Worked out from full hands down: keeping four dice is worth the mean over the six faces the
/// fifth may land on, and so on.
#[derive(Debug)]
pub(crate) struct ThrowOdds {
    worth: Vec<ExpectedPoints>,
}

impl ThrowOdds {
    /// `landed`: what five dice are worth once they lie.
    pub(crate) fn new(
        hands: &HandTable,
        mut landed: impl FnMut(&FullHand) -> ExpectedPoints,
    ) -> Self {
        let mut odds = Self {
            worth: vec![ExpectedPoints::default(); hands.len()],
        };
        for hand in hands.full_hands() {
            odds.set(hand.id, landed(hand));
        }
        for hand in hands.short_hands() {
            let mean = ExpectedPoints::mean(hand.grown.map(|grown| odds.of_keeping(grown)));
            odds.set(hand.id, mean);
        }
        odds
    }

    fn set(&mut self, hand: HandId, worth: ExpectedPoints) {
        if let Some(slot) = self.worth.get_mut(hand.index()) {
            *slot = worth;
        }
    }

    pub(crate) fn of_keeping(&self, hand: HandId) -> ExpectedPoints {
        self.worth.get(hand.index()).copied().unwrap_or_default()
    }

    pub(crate) fn best_of(&self, hand: &FullHand) -> ExpectedPoints {
        hand.keepable
            .iter()
            .map(|kept| self.of_keeping(*kept))
            .max()
            .unwrap_or_default()
    }
}
