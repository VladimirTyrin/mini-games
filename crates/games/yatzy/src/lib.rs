//! Yatzy by house rules: fifteen categories, one to four players, five dice thrown by the app or
//! on a real table (then the game only keeps the score). See `docs/yatzy.md`.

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
mod game;
mod io;
mod model;
mod rules;
mod settings;
mod view;

pub use bots::{BOT_BUDGET, BotKind};
pub use game::Yatzy;
pub use io::{Command, WorldEvent};
pub use model::{Category, DICE, Dice, DiceSet, Face, Points};
pub use rules::{EndReason, Refusal, THROWS_PER_TURN, UPPER_BONUS, UPPER_BONUS_FROM};
pub use settings::{DiceMode, RawSettings, Settings};
pub use view::{CategoryPoints, Entry, SheetView, TableDice, View};

#[cfg(test)]
mod tests;
