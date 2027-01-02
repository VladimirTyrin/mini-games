use std::num::NonZeroUsize;
use std::path::PathBuf;

use mg_arena::{
    ArenaBot, ArenaConfig, ArenaError, ArenaReport, DuelTally, GameHistory, game_by_id, run_arena,
    settings_from_json, write_html_report,
};
use mg_core::{Status, Tick};
use mg_protocol::proto;
use mg_registry::{GameKind, load_replay_file};
use prost::Message;

const SMALL_TICTACTOE: &str = r#"{"tictactoe":{"fieldWidth":3,"fieldHeight":3,"winCount":3,"firstPlayer":"TIC_TAC_TOE_FIRST_PLAYER_MODE_RANDOM"}}"#;

fn tictactoe_config(bots: &[&str], games: u32, seed: u64, threads: usize) -> ArenaConfig {
    let game = game_by_id("tictactoe").unwrap();
    ArenaConfig {
        settings: settings_from_json(game, SMALL_TICTACTOE).unwrap(),
        bots: bots
            .iter()
            .map(|name| ArenaBot::find(game, name).unwrap())
            .collect(),
        games,
        seed,
        opening_moves: 0,
        threads: NonZeroUsize::new(threads).unwrap(),
        max_ticks: Tick::new(1_000),
        replays: None,
        history: GameHistory::Keep,
    }
}

/// Everything but the measured times.
fn outcome_of(report: &ArenaReport) -> String {
    let tallies: Vec<_> = report
        .bots
        .iter()
        .map(|tally| (tally.wins, tally.draws, tally.losses, tally.unfinished))
        .collect();
    let games: Vec<_> = report
        .history
        .iter()
        .map(|game| (game.index, &game.bots_by_slot, cells_of(&game.frames)))
        .collect();
    format!(
        "{tallies:?} {:?} {} {} {games:?}",
        report.duel, report.total_ticks, report.distinct_games
    )
}

/// The cells marked in the game, in order.
fn cells_of(frames: &[proto::TickFrame]) -> Vec<(u32, u32)> {
    frames
        .iter()
        .flat_map(|frame| &frame.inputs)
        .filter_map(|input| {
            let Some(proto::frame_input::Input::Command(command)) = &input.input else {
                return None;
            };
            let Some(proto::game_command::Game::Tictactoe(command)) =
                &command.command.as_ref()?.game
            else {
                return None;
            };
            let proto::tic_tac_toe_command::Command::Place(point) = command.command.as_ref()?;
            Some((point.x, point.y))
        })
        .collect()
}

#[test]
fn results_depend_on_the_seed_not_on_the_thread_count() {
    let single = run_arena(&tictactoe_config(&["random", "random"], 60, 7, 1)).unwrap();
    let parallel = run_arena(&tictactoe_config(&["random", "random"], 60, 7, 4)).unwrap();
    assert_eq!(outcome_of(&single), outcome_of(&parallel));
    assert_eq!(single.bots[0].finished(), 60);
}

#[test]
fn minimax_beats_random() {
    let report = run_arena(&tictactoe_config(&["minimax", "random"], 40, 42, 4)).unwrap();
    let minimax = &report.bots[0];
    let random = &report.bots[1];
    assert_eq!(minimax.losses, 0, "{report}");
    assert!(minimax.wins > random.wins, "{report}");
    assert_eq!(minimax.unfinished, 0);
}

#[test]
fn replays_of_the_first_bots_losses_replay_to_the_recorded_result() {
    let dir = scratch_dir("arena-replays");
    let mut config = tictactoe_config(&["random", "minimax"], 12, 3, 2);
    config.replays = Some(dir.clone());
    let report = run_arena(&config).unwrap();
    assert!(report.bots[0].losses > 0, "{report}");
    assert_eq!(report.replays_written, report.bots[0].losses);

    let mut files = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        let header = proto::ReplayFile::decode(bytes.as_slice())
            .unwrap()
            .header
            .unwrap();
        let first_bot = header
            .seats
            .iter()
            .position(|seat| seat.player.as_ref().unwrap().display_name == "random")
            .unwrap();
        assert!(header.seats.iter().all(|seat| seat.bot_version > 0));
        let mut replay = load_replay_file(&bytes).unwrap();
        let end = replay.log.end();
        replay.mirror.apply_compact_log(&replay.log, end).unwrap();
        let Status::Finished(outcome) = replay.mirror.status() else {
            panic!("replay did not reach the end");
        };
        assert_eq!(outcome.winners.len(), 1);
        assert_ne!(outcome.winners[0].index(), first_bot);
        files += 1;
    }
    assert_eq!(files, report.replays_written);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_round_plays_one_opening_from_both_seats() {
    let mut config = tictactoe_config(&["random", "random"], 20, 5, 4);
    config.settings = mg_registry::default_settings(GameKind::TicTacToe);
    config.opening_moves = 2;
    let report = run_arena(&config).unwrap();
    for round in report.history.chunks(2) {
        assert_eq!(round[0].bots_by_slot, [0, 1]);
        assert_eq!(round[1].bots_by_slot, [1, 0]);
        let opening = |game: usize| cells_of(&round[game].frames)[..4].to_vec();
        assert_eq!(opening(0), opening(1));
    }
    let openings: std::collections::BTreeSet<_> = report
        .history
        .iter()
        .map(|game| cells_of(&game.frames)[..4].to_vec())
        .collect();
    assert_eq!(openings.len(), 10);
}

#[test]
fn learned_bots_play_the_same_openings_as_the_built_in_ones() {
    let openings_of = |bots: &[&str]| {
        let mut config = tictactoe_config(bots, 4, 5, 4);
        config.settings = mg_registry::default_settings(GameKind::TicTacToe);
        config.opening_moves = 2;
        let report = run_arena(&config).unwrap();
        assert_eq!(report.bots[0].finished(), 4);
        report
            .history
            .iter()
            .map(|game| cells_of(&game.frames)[..4].to_vec())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        openings_of(&["policy", "random"]),
        openings_of(&["random", "random"])
    );
}

#[test]
fn replays_of_learned_bots_play_to_their_end() {
    let mut tictactoe = tictactoe_config(&["random", "policy"], 2, 5, 2);
    tictactoe.settings = mg_registry::default_settings(GameKind::TicTacToe);
    let snake = ArenaConfig {
        settings: mg_registry::default_settings(GameKind::Snake),
        bots: ["random", "policy"]
            .map(|name| ArenaBot::find(GameKind::Snake, name).unwrap())
            .into(),
        max_ticks: Tick::new(10_000),
        ..tictactoe.clone()
    };
    for mut config in [tictactoe, snake] {
        let dir = scratch_dir("arena-lab-replays");
        config.replays = Some(dir.clone());
        let report = run_arena(&config).unwrap();
        assert_eq!(report.replays_written, 2, "{report}");
        for entry in std::fs::read_dir(&dir).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            let mut replay = load_replay_file(&bytes).unwrap();
            let end = replay.log.end();
            replay.mirror.apply_compact_log(&replay.log, end).unwrap();
            assert!(replay.mirror.status().is_finished());
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn a_network_from_a_file_plays_like_the_same_one_built_in() {
    let file = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../lab/tictactoe/models/net.bin"
    );
    let moves_of = |bot: &str| {
        let mut config = tictactoe_config(&[bot, "random"], 2, 5, 2);
        config.settings = mg_registry::default_settings(GameKind::TicTacToe);
        let report = run_arena(&config).unwrap();
        let moves: Vec<_> = report
            .history
            .iter()
            .map(|game| cells_of(&game.frames))
            .collect();
        (report.bots[0].bot.name.clone(), moves)
    };
    let (name, moves) = moves_of(&format!("policy@{file}"));
    assert_eq!(name, "policy@net");
    assert_eq!(moves, moves_of("policy").1);
    assert!(matches!(
        ArenaBot::find(GameKind::TicTacToe, &format!("lines@{file}")),
        Err(ArenaError::BotWithoutNet(_))
    ));
}

#[test]
fn learned_bots_refuse_a_board_they_do_not_know() {
    let config = tictactoe_config(&["policy", "random"], 2, 5, 1);
    assert!(matches!(run_arena(&config), Err(ArenaError::LabBoard)));
}

#[test]
fn the_learned_snake_plays_with_the_built_in_ones() {
    let mut config = tictactoe_config(&[], 4, 5, 2);
    config.settings = mg_registry::default_settings(GameKind::Snake);
    config.bots = ["policy", "careful", "random"]
        .into_iter()
        .map(|name| ArenaBot::find(GameKind::Snake, name).unwrap())
        .collect();
    let report = run_arena(&config).unwrap();
    assert!(
        report.bots.iter().all(|bot| bot.finished() == 4),
        "{report}"
    );
    assert!(ArenaBot::find(GameKind::Snake, "zero").is_err());
}

#[test]
fn a_bot_shares_every_opening_with_itself() {
    let mut config = tictactoe_config(&["minimax", "minimax"], 9, 5, 4);
    config.opening_moves = 1;
    let report = run_arena(&config).unwrap();
    // The ninth game has no second one to make a round of.
    assert_eq!(
        report.duel,
        Some(DuelTally {
            won_rounds: 0,
            even_rounds: 4,
            lost_rounds: 0,
        })
    );
}

#[test]
fn the_page_holds_every_game_with_its_moves() {
    let dir = scratch_dir("arena-report");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("report.html");
    let config = tictactoe_config(&["minimax", "random"], 6, 11, 2);
    let report = run_arena(&config).unwrap();
    write_html_report(&path, &config, &report).unwrap();

    let page = std::fs::read_to_string(&path).unwrap();
    let (_, after) = page.split_once("const data = ").unwrap();
    let data: serde_json::Value = serde_json::Deserializer::from_str(after)
        .into_iter()
        .next()
        .unwrap()
        .unwrap();
    let games = data["games"].as_array().unwrap();
    assert_eq!(games.len(), 6);
    for (game, played) in games.iter().zip(&report.history) {
        assert_eq!(
            game["moves"].as_array().unwrap().len(),
            cells_of(&played.frames).len()
        );
        let is_won = !game["winners"].as_array().unwrap().is_empty();
        assert_eq!(game["line"].is_object(), is_won);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bad_names_and_foreign_settings_are_explained() {
    let tictactoe = game_by_id("tictactoe").unwrap();
    assert!(matches!(
        ArenaBot::find(tictactoe, "alphazero"),
        Err(ArenaError::UnknownBot { known, .. }) if known
            == ["minimax", "strong", "intuition", "random", "lines", "zero", "zero-long", "policy"]
    ));
    assert!(matches!(
        game_by_id("chess"),
        Err(ArenaError::UnknownGame { .. })
    ));
    let snake = game_by_id("snake").unwrap();
    assert_eq!(snake, GameKind::Snake);
    assert!(matches!(
        settings_from_json(snake, SMALL_TICTACTOE),
        Err(ArenaError::SettingsForAnotherGame { .. })
    ));
}

/// A fresh directory under the target dir, so parallel test runs do not share files.
fn scratch_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    dir
}
