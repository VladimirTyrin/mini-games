use std::time::Duration;

/// How long a bot took over its moves in turn-based games, its random opening left out.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThinkingTime {
    pub moves: u32,
    pub total: Duration,
    pub slowest: Duration,
}

impl ThinkingTime {
    pub(crate) fn record(&mut self, move_time: Duration) {
        self.moves += 1;
        self.total += move_time;
        self.slowest = self.slowest.max(move_time);
    }

    pub(crate) fn merge(&mut self, other: &ThinkingTime) {
        self.moves += other.moves;
        self.total += other.total;
        self.slowest = self.slowest.max(other.slowest);
    }

    pub fn mean(&self) -> Duration {
        self.total.checked_div(self.moves).unwrap_or_default()
    }
}
