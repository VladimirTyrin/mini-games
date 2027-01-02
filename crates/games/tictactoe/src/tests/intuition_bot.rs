use mg_core::{Bot, Budget, CoreRng, Game, HasBots, StateHasher};

use super::bots::{play_out, random_position};
use super::{HOST, decide, new_game, position, settings};
use crate::{BotKind, Command, IntuitionBot, Point, RandomBot, TicTacToe, load_intuition_net};

/// Nobody tells it these two: the network has learned them.
#[test]
fn completes_its_line_before_blocking() {
    let xs = [(4, 7), (5, 7), (6, 7), (7, 7)];
    let game = position(15, 5, &xs, &[(4, 9), (5, 9), (6, 9), (7, 9)]);
    let point = decide(&mut IntuitionBot, &game, 0);
    assert!(
        [Point::new(3, 7), Point::new(8, 7)].contains(&point),
        "{point:?}"
    );
}

#[test]
fn blocks_a_four() {
    let xs = [(0, 0), (1, 0), (2, 0), (3, 0)];
    let game = position(15, 5, &xs, &[(5, 5), (9, 9), (0, 9)]);
    assert_eq!(decide(&mut IntuitionBot, &game, 0), Point::new(4, 0));
}

#[test]
fn moves_legally_on_every_board() {
    let mut rng = CoreRng::new(5);
    for size in [5, 6, 9, 15, 20] {
        for moves in [0, 3, size as usize, (size * size) as usize - 1] {
            let game = random_position(size, 5, moves, &mut rng);
            let Some(slot) = game.current_player() else {
                continue;
            };
            let command = IntuitionBot
                .decide(&game, slot, &mut rng, &mut Budget::new(0))
                .unwrap();
            let played = game.clone().apply_command(slot, &command);
            assert!(played.is_ok(), "{size}: {command:?}");
        }
    }
}

#[test]
fn beats_random() {
    for seed in 0..4 {
        let mut game = new_game(15, 15, 5);
        let end = play_out(&mut game, [&mut IntuitionBot, &mut RandomBot], [0, 1], seed);
        assert_eq!(end.winner(), Some(HOST));
    }
}

/// The network counts in whole numbers, so every machine, the 32-bit one of the browser
/// included, plays the same game from the same seed.
#[test]
fn plays_the_same_game_everywhere() {
    let mut game = new_game(15, 15, 5);
    let mut rng = CoreRng::new(1);
    let mut cells = Vec::new();
    for _ in 0..12 {
        let slot = game.current_player().unwrap();
        let Some(Command::Place(point)) =
            IntuitionBot.decide(&game, slot, &mut rng, &mut Budget::new(0))
        else {
            panic!("no move");
        };
        cells.push((point.x, point.y));
        super::place(&mut game, point.x, point.y);
    }
    let expected = [
        (10, 8),
        (10, 9),
        (9, 9),
        (11, 7),
        (9, 10),
        (9, 7),
        (8, 10),
        (10, 7),
        (8, 7),
        (7, 10),
        (9, 11),
        (9, 12),
    ];
    assert_eq!(cells, expected);
}

#[test]
fn plays_only_five_in_a_row() {
    assert!(TicTacToe::can_bot_play(
        BotKind::Intuition,
        &settings(9, 9, 5)
    ));
    assert!(!TicTacToe::can_bot_play(
        BotKind::Intuition,
        &settings(3, 3, 3)
    ));
    assert!(TicTacToe::can_bot_play(BotKind::Strong, &settings(3, 3, 3)));
}

/// A replay names the version, so a new network must come with a new one: raise it in
/// `bot_version` and list it in docs/bots.md, then put both numbers here.
#[test]
fn another_network_is_another_version() {
    let mut hasher = StateHasher::new();
    hasher.bytes(include_bytes!("../../models/intuition.bin"));
    let version = TicTacToe::bot_version(BotKind::Intuition);
    assert_eq!(
        (version.get(), hasher.finish()),
        (2, 14_177_899_422_861_004_829)
    );
}

#[test]
fn refuses_bytes_that_are_no_network() {
    assert_eq!(load_intuition_net(&[1; 100]).unwrap_err().found, 100);
}
