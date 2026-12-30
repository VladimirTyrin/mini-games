mod end_reason;
mod refusal;
mod scoring;

pub use end_reason::EndReason;
pub use refusal::Refusal;
pub use scoring::{UPPER_BONUS, UPPER_BONUS_FROM};
pub(crate) use scoring::{can_give, every_throw, points_for, possible_points};

/// Throws in a turn: the first, then two of any dice.
pub const THROWS_PER_TURN: u8 = 3;
