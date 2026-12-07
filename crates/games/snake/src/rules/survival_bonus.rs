use crate::model::Score;

/// Added to the score of the snake that outlives all the others, the moment it does: the winner
/// is the best score with this bonus, not merely the last snake alive.
pub const SURVIVAL_BONUS: Score = Score::new(10);
