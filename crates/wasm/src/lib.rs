//! WebAssembly surface of the game core. Everything crosses the boundary as binary protobuf
//! (`minigames.v2` messages) so the TypeScript side keeps using its generated types.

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

mod catalog;
mod encoded_refusal;
mod local_host;
mod match_header;
mod match_mirror;
mod match_result;
mod sea_battle_draft;
mod settings_problem;

pub use catalog::{
    bot_kinds_delimited, bot_kinds_for_settings_delimited, bot_version_of, default_settings,
    game_catalog_json, load_intuition_net, load_neural_net, setting_ranges_json,
    snake_survival_bonus, validate_settings,
};
pub use local_host::LocalHost;
pub use match_mirror::MatchMirror;
pub use sea_battle_draft::{sea_battle_fill_fleet, sea_battle_fleet_draft_hints};
pub use settings_problem::SettingsProblem;
