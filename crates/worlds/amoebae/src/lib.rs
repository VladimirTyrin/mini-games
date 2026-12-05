//! Amoebae: a persistent world where cells eat smaller cells. Unlike the games in
//! `crates/games/*` it is not lockstep: the server alone runs [`World`] and sends each player what
//! is near them, so floats are fine here (see `AGENTS.md`).
//!
//! The world preallocates everything it can hold: a steady-state [`World::step`] and the
//! visibility queries allocate nothing (`tests/no_allocations.rs` keeps it so).
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::unreachable,
        clippy::todo
    )
)]

mod bots;
mod grid;
mod model;
mod rules;
pub mod tuning;
mod view;
mod world;

pub use bots::{BotName, Character};
pub use model::{CellId, Hue, Mass, PlayerSlot, Tick, WorldPoint};
pub use view::{CellView, EjectedView, FoodView, PlayerStatus, Standing, ViewArea, VirusView};
pub use world::{Life, PlayerInfo, PlayerKindInfo, RespawnRefusal, World, WorldEvent, WorldFull};

#[cfg(test)]
mod tests;
