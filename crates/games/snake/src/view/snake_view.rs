use mg_core::{PlayerKind, Slot};

use crate::model::{Direction, Point, Score, StepCount};
use crate::rules::DeathReason;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnakeView {
    pub slot: Slot,
    pub player: PlayerKind,
    /// Head first. Kept after death; see [`crate::DeadSnakeBehavior`].
    pub body: Vec<Point>,
    /// Direction of the last move (the starting direction before the first one).
    pub direction: Direction,
    /// Queued turns, oldest first.
    pub queued_turns: Vec<Direction>,
    /// `None` while alive.
    pub death: Option<DeathReason>,
    pub score: Score,
    /// [`crate::SURVIVAL_BONUS`] for the snake that outlived all the others, otherwise zero.
    pub survival_bonus: Score,
    /// The step that last moved its head onto food, for drawing the swallow.
    pub last_meal: Option<StepCount>,
}

impl SnakeView {
    pub fn is_alive(&self) -> bool {
        self.death.is_none()
    }

    /// What decides the winner.
    pub fn total(&self) -> Score {
        self.score.plus(self.survival_bonus)
    }
}
