//! Snake's neural bot with its network as trained, before it is made small for the game.

mod model_error;
mod net;
mod policy_bot;

pub use model_error::ModelError;
pub use net::{Net, net};
pub use policy_bot::PolicyBot;
