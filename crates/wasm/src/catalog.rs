use mg_core::small_net::WrongNetSize;
use mg_core::{PlayerSpec, ScoreKind};
use mg_protocol::proto;
use mg_registry::{GameKind, bot_kinds, bot_kinds_for_settings, bot_version, create_mirror};
use prost::Message;
use wasm_bindgen::prelude::*;

use crate::settings_problem::SettingsProblem;

fn kind_by_id(game_id: &str) -> Result<GameKind, JsError> {
    GameKind::ALL
        .iter()
        .copied()
        .find(|kind| kind.info().id == game_id)
        .ok_or_else(|| JsError::new(&format!("unknown game `{game_id}`")))
}

/// JSON array describing every game (id, name, seat limits, bots). Built by hand: the catalog is
/// tiny and pulling serde into the WASM bundle would cost far more than it saves.
#[wasm_bindgen(js_name = gameCatalogJson)]
pub fn game_catalog_json() -> String {
    let entries: Vec<String> = GameKind::ALL
        .iter()
        .copied()
        .map(|kind| {
            let info = kind.info();
            format!(
                r#"{{"id":"{}","name":"{}","minPlayers":{},"maxPlayers":{},"hasBots":{},"cooperative":{},"scores":"{}","botKindCount":{}}}"#,
                info.id,
                info.name,
                info.min_players,
                info.max_players,
                info.has_bots,
                info.cooperative,
                match info.scores {
                    ScoreKind::Points => "points",
                    ScoreKind::WinFlag => "winFlag",
                },
                bot_kinds(kind).len()
            )
        })
        .collect();
    format!("[{}]", entries.join(","))
}

/// Encoded default `GameSettings` for a game id.
#[wasm_bindgen(js_name = defaultSettings)]
pub fn default_settings(game_id: &str) -> Result<Vec<u8>, JsError> {
    Ok(mg_registry::default_settings(kind_by_id(game_id)?).encode_to_vec())
}

/// Encoded `BotKind`s a game offers, concatenated as length-delimited messages.
#[wasm_bindgen(js_name = botKinds)]
pub fn bot_kinds_delimited(game_id: &str) -> Result<Vec<u8>, JsError> {
    encode_bot_kinds(&bot_kinds(kind_by_id(game_id)?))
}

/// Which make of the bot (an encoded `BotKind`) this build has.
#[wasm_bindgen(js_name = botVersion)]
pub fn bot_version_of(game_id: &str, bot: &[u8]) -> Result<u16, JsError> {
    Ok(bot_version(kind_by_id(game_id)?, &proto::BotKind::decode(bot)?)?.get())
}

/// Those of them that can play under `settings`; all of them while the settings are invalid (a
/// form being edited).
#[wasm_bindgen(js_name = botKindsForSettings)]
pub fn bot_kinds_for_settings_delimited(settings: &[u8]) -> Result<Vec<u8>, JsError> {
    let settings = proto::GameSettings::decode(settings)?;
    let kinds = match bot_kinds_for_settings(&settings) {
        Ok(kinds) => kinds,
        Err(_) => bot_kinds(GameKind::of_settings(&settings)?),
    };
    encode_bot_kinds(&kinds)
}

fn encode_bot_kinds(kinds: &[proto::BotKind]) -> Result<Vec<u8>, JsError> {
    let mut out = Vec::new();
    for kind in kinds {
        kind.encode_length_delimited(&mut out)?;
    }
    Ok(out)
}

/// Gives TicTacToe's `intuition` bot its network, without which no match with it can start.
#[wasm_bindgen(js_name = loadIntuitionNet)]
pub fn load_intuition_net(bytes: &[u8]) -> Result<(), JsError> {
    mg_tictactoe::load_intuition_net(bytes).map_err(wrong_net)
}

/// The same for Snake's `neural` bot.
#[wasm_bindgen(js_name = loadNeuralNet)]
pub fn load_neural_net(bytes: &[u8]) -> Result<(), JsError> {
    mg_snake::load_neural_net(bytes).map_err(wrong_net)
}

fn wrong_net(error: WrongNetSize) -> JsError {
    JsError::new(&format!("a network of {} bytes is not ours", error.found))
}

/// JSON array of `{"field","min","max"}` bounds of the numeric settings, as the game enforces
/// them for `settings` (a bound may depend on other fields). Field names match
/// [`SettingsProblem::field`].
#[wasm_bindgen(js_name = settingRangesJson)]
pub fn setting_ranges_json(settings: &[u8]) -> Result<String, JsError> {
    let settings =
        proto::GameSettings::decode(settings).map_err(|error| JsError::new(&error.to_string()))?;
    let ranges =
        mg_registry::setting_ranges(&settings).map_err(|error| JsError::new(&error.to_string()))?;
    let entries: Vec<String> = ranges
        .iter()
        .map(|range| {
            format!(
                r#"{{"field":"{}","min":{},"max":{}}}"#,
                range.field, range.min, range.max
            )
        })
        .collect();
    Ok(format!("[{}]", entries.join(",")))
}

/// `None` when the settings are valid for `seats` human players, otherwise the reason. Uses the
/// game's own rules, so the UI never duplicates limits.
#[wasm_bindgen(js_name = validateSettings)]
pub fn validate_settings(settings: &[u8], seats: u8) -> Option<SettingsProblem> {
    let settings = match proto::GameSettings::decode(settings) {
        Ok(settings) => settings,
        Err(error) => return Some(SettingsProblem::general(error.to_string())),
    };
    let players = vec![PlayerSpec::HUMAN; usize::from(seats)];
    create_mirror(&settings, &players)
        .err()
        .map(SettingsProblem::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tictactoe_settings(field_width: u32) -> Vec<u8> {
        let mut settings = mg_registry::default_settings(GameKind::TicTacToe);
        if let Some(proto::game_settings::Game::Tictactoe(tictactoe)) = settings.game.as_mut() {
            tictactoe.field_width = field_width;
        }
        settings.encode_to_vec()
    }

    #[test]
    fn a_rejected_setting_names_its_field() {
        assert_eq!(validate_settings(&tictactoe_settings(15), 2), None);
        let expected = proto::SettingProblem {
            field: "field_width".to_owned(),
            problem: Some(proto::setting_problem::Problem::OutOfRange(
                proto::setting_problem::OutOfRange {
                    value: 2,
                    min: 3,
                    max: 20,
                },
            )),
        };
        assert_eq!(
            validate_settings(&tictactoe_settings(2), 2),
            Some(SettingsProblem {
                field: Some("field_width".to_owned()),
                setting_problem: Some(expected.encode_to_vec()),
                message: "must be between 3 and 20, got 2".to_owned(),
            })
        );
        let wrong_seats = validate_settings(&tictactoe_settings(15), 3).unwrap();
        assert_eq!(wrong_seats.field, None);
        assert_eq!(wrong_seats.setting_problem, None);
    }

    #[test]
    fn ranges_follow_the_current_settings() {
        assert_eq!(
            setting_ranges_json(&tictactoe_settings(9)).unwrap(),
            r#"[{"field":"field_width","min":3,"max":20},{"field":"field_height","min":3,"max":20},{"field":"win_count","min":3,"max":9}]"#
        );
    }
}

/// Points the last snake standing gets on top of its score: the help explains the rule with it.
#[wasm_bindgen(js_name = snakeSurvivalBonus)]
pub fn snake_survival_bonus() -> u32 {
    mg_protocol::snake_survival_bonus()
}
