/// Rounds of a two-bot run, in points of the first bot. A round is one opening played from both
/// seats, and an opening often decides the game for a seat: a bot is the stronger one when it
/// scores more than half of a round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DuelTally {
    pub won_rounds: u32,
    pub even_rounds: u32,
    pub lost_rounds: u32,
}

impl DuelTally {
    /// `half_points`: 2 for a won game, 1 for a draw, so an even round has 2.
    pub(crate) fn record(&mut self, half_points: u32) {
        match half_points {
            0 | 1 => self.lost_rounds += 1,
            2 => self.even_rounds += 1,
            _ => self.won_rounds += 1,
        }
    }
}
