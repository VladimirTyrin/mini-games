//! Snake bots that learn to play and what they see of the game.

mod model_error;
mod net;
mod policy_bot;
mod sight;
mod turn;

pub use model_error::ModelError;
pub use net::{Net, net};
pub use policy_bot::PolicyBot;
pub use sight::{NUMBERS, PLANES, SIGHT_BYTES, SIGHT_SIDE, Sight};
pub use turn::Turn;
