mod bot_kind;
mod bot_moves;
mod careful_bot;
mod clearing_times;
mod efficient_bot;
mod neural;
mod race;
mod random_bot;
mod solo_plan;
mod strong_bot;
mod timed_paths;

pub use bot_kind::BotKind;
pub(crate) use bot_moves::{
    candidate_directions, claim_when_leading, idle_seat, is_safe, random_safe_turn, turn_towards,
};
pub(crate) use careful_bot::CarefulBot;
pub(crate) use clearing_times::ClearingTimes;
pub(crate) use efficient_bot::EfficientBot;
pub use neural::{NUMBERS, PLANES, SIGHT_BYTES, SIGHT_SIDE, Sight, Turn, load_neural_net};
pub(crate) use race::Race;
pub(crate) use random_bot::RandomBot;
pub(crate) use solo_plan::solo_move;
pub(crate) use strong_bot::StrongBot;
pub(crate) use timed_paths::TimedPaths;
