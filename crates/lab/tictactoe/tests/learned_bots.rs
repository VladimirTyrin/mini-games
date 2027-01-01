use std::sync::Arc;

use mg_core::{Bot, Budget, CoreRng, Game, GameSettings, PlayerSpec, Slot};
use mg_tictactoe::{
    Command, FirstPlayerMode, GameEnd, LineBot, Point, RandomBot, STRONG_BOT_BUDGET, Settings,
    TicTacToe,
};
use mg_tictactoe_lab::{IntuitionBot, ModelError, Net, ZeroBot, line_weights, net};

const FIRST: Slot = Slot::new(0);
const SECOND: Slot = Slot::new(1);

fn new_game() -> TicTacToe {
    let mut raw = Settings::default().to_raw();
    raw.first_player = FirstPlayerMode::Host;
    TicTacToe::new(&Settings::parse(raw).unwrap(), &[PlayerSpec::BOT; 2]).unwrap()
}

/// The players place marks in turn.
fn after(moves: &[(u32, u32)]) -> TicTacToe {
    let mut game = new_game();
    for &(x, y) in moves {
        let slot = game.current_player().unwrap();
        game.apply_command(slot, &Command::Place(Point::new(x, y)))
            .unwrap();
    }
    game
}

fn zero_move(game: &TicTacToe) -> Point {
    let mut bot = ZeroBot::new(net().unwrap());
    let slot = game.current_player().unwrap();
    let Command::Place(point) = bot
        .decide(game, slot, &mut CoreRng::new(1), &mut Budget::new(20))
        .unwrap();
    point
}

/// Plays `bot` against `random`, from either seat; every move must be legal.
fn wins_against_random(mut bot: impl Bot<TicTacToe>, budget: u64, games: u64) -> u64 {
    (0..games)
        .filter(|&seed| {
            let bot_slot = if seed % 2 == 0 { FIRST } else { SECOND };
            let mut rng = CoreRng::new(seed);
            let mut game = new_game();
            while let Some(slot) = game.current_player() {
                let mut budget = Budget::new(budget);
                let command = if slot == bot_slot {
                    bot.decide(&game, slot, &mut rng, &mut budget)
                } else {
                    RandomBot.decide(&game, slot, &mut rng, &mut budget)
                };
                game.apply_command(slot, &command.unwrap()).unwrap();
            }
            let Some(GameEnd::Win { line, .. }) = game.end() else {
                return false;
            };
            game.mark_of(bot_slot) == Some(line.mark)
        })
        .count() as u64
}

#[test]
fn every_learned_bot_beats_random() {
    let net = net().unwrap();
    assert_eq!(
        wins_against_random(ZeroBot::new(Arc::clone(&net)), 10, 4),
        4
    );
    assert_eq!(wins_against_random(IntuitionBot::new(net), 0, 10), 10);
    let lines = LineBot::new(line_weights().unwrap());
    assert_eq!(wins_against_random(lines, STRONG_BOT_BUDGET / 20, 4), 4);
}

#[test]
fn zero_completes_its_line_before_blocking() {
    let game = after(&[
        (3, 7),
        (3, 9),
        (4, 7),
        (4, 9),
        (5, 7),
        (5, 9),
        (6, 7),
        (6, 9),
    ]);
    let point = zero_move(&game);
    assert!(
        [Point::new(2, 7), Point::new(7, 7)].contains(&point),
        "{point:?}"
    );
}

#[test]
fn zero_blocks_a_four() {
    let game = after(&[
        (2, 7),
        (3, 9),
        (0, 0),
        (4, 9),
        (14, 2),
        (5, 9),
        (2, 9),
        (6, 9),
    ]);
    assert_eq!(zero_move(&game), Point::new(7, 9));
}

#[test]
fn a_network_of_another_shape_is_refused() {
    assert!(matches!(
        Net::from_bytes(&[0; 40]),
        Err(ModelError::NetSize { found: 10, .. })
    ));
}
