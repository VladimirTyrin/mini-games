//! A bot that steers by what it sees around its head, as a small neural network likes it,
//! without looking ahead. The network was trained by `ml/snake`; see `docs/bots.md`.

mod loaded_net;
mod neural_bot;
mod sight;
mod steering_net;
mod turn;

pub use loaded_net::load_neural_net;
pub use sight::{NUMBERS, PLANES, SIGHT_BYTES, SIGHT_SIDE, Sight};
pub use turn::Turn;

pub(crate) use loaded_net::neural_net;
pub(crate) use neural_bot::NeuralBot;
