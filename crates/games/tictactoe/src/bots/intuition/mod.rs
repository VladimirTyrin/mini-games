//! A bot that plays what a small neural network likes best, without looking ahead. The network
//! was trained by `ml/tictactoe`; see `docs/bots.md`.

mod convolution;
mod intuition_bot;
mod loaded_net;
mod policy_net;

pub use intuition_bot::IntuitionBot;
pub use loaded_net::load_intuition_net;
pub use policy_net::WrongNetSize;

pub(crate) use loaded_net::intuition_net;
