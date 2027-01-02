//! Small neural networks of bots, in whole numbers only: the same on every machine and a byte
//! per weight.

mod convolution;
mod grid;
mod wrong_net_size;

pub use convolution::{Convolution, MAX_ACTIVATION, activations};
pub use grid::Grid;
pub use wrong_net_size::WrongNetSize;
