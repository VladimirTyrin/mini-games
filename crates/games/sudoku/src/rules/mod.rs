mod constants;
mod generator;
mod phase;
mod refusal;
pub(crate) mod solver;

pub(crate) use constants::BOX_SIZE;
pub use constants::{CELLS, SIZE, UNDO_DEPTH};
pub use generator::EASY_CLUES;
pub(crate) use generator::generate;
#[cfg(test)]
pub(crate) use generator::rate;
pub use phase::Phase;
pub use refusal::Refusal;
