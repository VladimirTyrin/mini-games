//! The rules of a tick, one `impl World` per step of `World::step`.

mod actions;
mod decay;
mod eating;
mod movement;
mod pieces;
mod spawning;
mod viruses;

pub(crate) use eating::covers;
pub(crate) use pieces::merge_delay;
