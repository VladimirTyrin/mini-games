use std::path::Path;

use mg_core::{OutcomeKind, PlayerSpec, Slot, Viewer};
use mg_protocol::proto;
use mg_registry::create_mirror;
use serde_json::{Value, json};

use crate::arena_config::ArenaConfig;
use crate::arena_error::ArenaError;
use crate::arena_report::ArenaReport;
use crate::played_game::PlayedGame;

const TEMPLATE: &str = include_str!("report.html");
const DATA_PLACEHOLDER: &str = "/*ARENA_DATA*/null";

/// One self-contained page: the score, every game of the run's history and, for TicTacToe, its
/// moves on the board.
pub fn write_html_report(
    path: &Path,
    config: &ArenaConfig,
    report: &ArenaReport,
) -> Result<(), ArenaError> {
    let data = serde_json::to_string(&page_data(config, report))
        .map_err(ArenaError::EncodeReport)?
        // Keeps a "</script>" inside a string from ending the script it stands in.
        .replace("</", "<\\/");
    let page = TEMPLATE.replace(DATA_PLACEHOLDER, &data);
    std::fs::write(path, page).map_err(|source| ArenaError::WriteReport {
        path: path.to_owned(),
        source,
    })
}

fn page_data(config: &ArenaConfig, report: &ArenaReport) -> Value {
    let bots: Vec<Value> = report
        .bots
        .iter()
        .map(|tally| {
            json!({
                "name": tally.bot.name,
                "wins": tally.wins,
                "draws": tally.draws,
                "losses": tally.losses,
                "unfinished": tally.unfinished,
                "score": tally.score(),
                "margin": tally.score_margin(),
                "meanMs": tally.thinking.mean().as_secs_f64() * 1_000.0,
                "slowestMs": tally.thinking.slowest.as_secs_f64() * 1_000.0,
            })
        })
        .collect();
    let games: Vec<Value> = report
        .history
        .iter()
        .map(|game| game_data(config, game))
        .collect();
    json!({
        "game": report.game.info().id,
        "seed": report.seed,
        "openingMoves": config.opening_moves,
        "distinctGames": report.distinct_games,
        "board": board_data(&config.settings),
        "duel": report.duel.map(|duel| json!({
            "won": duel.won_rounds,
            "even": duel.even_rounds,
            "lost": duel.lost_rounds,
        })),
        "bots": bots,
        "games": games,
    })
}

fn board_data(settings: &proto::GameSettings) -> Value {
    match &settings.game {
        Some(proto::game_settings::Game::Tictactoe(settings)) => json!({
            "width": settings.field_width,
            "height": settings.field_height,
            "winCount": settings.win_count,
        }),
        _ => Value::Null,
    }
}

fn game_data(config: &ArenaConfig, game: &PlayedGame) -> Value {
    let winners: Vec<usize> = game
        .outcome
        .iter()
        .filter(|outcome| matches!(outcome.kind, OutcomeKind::Winner | OutcomeKind::Victory))
        .flat_map(|outcome| &outcome.winners)
        .filter_map(|slot| bot_in(game, *slot))
        .collect();
    json!({
        "number": game.index,
        "ticks": game.length.get(),
        "isFinished": game.outcome.is_some(),
        "winners": winners,
        "moves": moves_data(game),
        "line": winning_line_data(config, game),
    })
}

fn bot_in(game: &PlayedGame, slot: Slot) -> Option<usize> {
    game.bots_by_slot.get(slot.index()).copied()
}

/// `{ bot, x, y }` per move; empty for games this page has no board for.
fn moves_data(game: &PlayedGame) -> Vec<Value> {
    use proto::frame_input::Input;
    game.frames
        .iter()
        .flat_map(|frame| &frame.inputs)
        .filter_map(|input| {
            let Some(Input::Command(command)) = &input.input else {
                return None;
            };
            let Some(proto::game_command::Game::Tictactoe(tictactoe)) =
                &command.command.as_ref()?.game
            else {
                return None;
            };
            let proto::tic_tac_toe_command::Command::Place(point) = tictactoe.command.as_ref()?;
            let bot = game.bots_by_slot.get(usize::try_from(command.slot).ok()?)?;
            Some(json!({ "bot": bot, "x": point.x, "y": point.y }))
        })
        .collect()
}

/// The winning line as the core found it, by replaying the game.
fn winning_line_data(config: &ArenaConfig, game: &PlayedGame) -> Value {
    if board_data(&config.settings).is_null() {
        return Value::Null;
    }
    let players = vec![PlayerSpec::BOT; game.bots_by_slot.len()];
    let line = create_mirror(&config.settings, &players)
        .ok()
        .and_then(|mut mirror| {
            mirror.catch_up(game.frames.clone(), game.length).ok()?;
            match mirror.view(Viewer::Spectator).game? {
                proto::game_view::Game::Tictactoe(view) => view.end?.winning_line,
                _ => None,
            }
        });
    match line {
        Some(proto::TicTacToeWinningLine {
            start: Some(start),
            end: Some(end),
            ..
        }) => json!({ "x1": start.x, "y1": start.y, "x2": end.x, "y2": end.y }),
        _ => Value::Null,
    }
}
