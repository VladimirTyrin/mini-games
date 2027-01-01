use mg_core::{Bot, Budget, CoreRng, Slot};

use super::bots::{play_out, random_position};
use super::{GUEST, HOST, decide, new_game, position};
use crate::bots::{Side, ThreatBoard};
use crate::{
    ForcedPlay, GameEnd, LineWeights, Mark, MinimaxBot, Point, RandomBot, StrongBot, TacticalBoard,
    TicTacToe,
};

/// Small, so debug-build tests stay fast.
const TEST_BUDGET: u64 = 1_000_000;

#[test]
fn starts_in_the_centre() {
    for size in [3, 4, 15, 20] {
        let game = new_game(size, size, 3);
        assert_eq!(
            decide(&mut StrongBot, &game, TEST_BUDGET),
            Point::new(size / 2, size / 2)
        );
    }
}

#[test]
fn takes_a_win_before_blocking() {
    let game = position(10, 4, &[(4, 7), (5, 7), (6, 7)], &[(4, 9), (5, 9), (6, 9)]);
    let point = decide(&mut StrongBot, &game, 0);
    assert!(
        [Point::new(3, 7), Point::new(7, 7)].contains(&point),
        "{point:?}"
    );
}

#[test]
fn blocks_an_immediate_loss_without_any_budget() {
    let xs = [(0, 0), (1, 0), (2, 0), (3, 0)];
    let game = position(10, 5, &xs, &[(5, 5), (9, 9), (0, 9)]);
    assert_eq!(decide(&mut StrongBot, &game, 0), Point::new(4, 0));
}

#[test]
fn answers_an_open_three() {
    let game = position(15, 5, &[(5, 7), (6, 7), (7, 7)], &[(0, 0), (14, 0)]);
    let point = decide(&mut StrongBot, &game, TEST_BUDGET);
    let answers = [(3, 7), (4, 7), (8, 7), (9, 7)].map(|(x, y)| Point::new(x, y));
    assert!(answers.contains(&point), "{point:?}");
}

/// X has three in row 7, two in column 8 and three on a diagonal, each closed by O on one end, so
/// no single move makes two fours. A four that O must answer and then two fours at once win in
/// five plies: (8, 7), then (8, 6), for one.
#[test]
fn wins_by_a_chain_of_fours() {
    let row = [(4, 7), (5, 7), (6, 7)];
    let column = [(8, 4), (8, 5)];
    let diagonal = [(5, 3), (6, 4), (7, 5)];
    let xs = [&row[..], &column, &diagonal].concat();
    // The last one closes the line that the three groups happen to form from (5, 7) to (8, 4).
    let closing = [(3, 7), (8, 3), (4, 2), (9, 3)];
    let far_away = [(0, 0), (0, 14), (14, 0), (14, 14)];
    let os = [&closing[..], &far_away].concat();
    let mut game = position(15, 5, &xs, &os);
    let end = play_out(
        &mut game,
        [&mut StrongBot, &mut MinimaxBot],
        [TEST_BUDGET; 2],
        0,
    );
    assert_eq!(end.winner(), Some(HOST));
    let marks = game.board().cells().iter().flatten().count();
    assert_eq!(marks, xs.len() + os.len() + 5);
}

#[test]
fn a_tactical_board_tells_forced_play() {
    // X: four in row 0, closed on the left by O, so only (5, 0) completes it.
    let xs = [(1, 0), (2, 0), (3, 0), (4, 0), (9, 9)];
    let os = [(0, 0), (7, 7), (12, 3), (3, 12)];
    let mut board = TacticalBoard::new(&position(15, 5, &xs, &os));
    assert_eq!(board.forced_play(Mark::X), ForcedPlay::Win(5));
    assert_eq!(board.forced_play(Mark::O), ForcedPlay::Block(5));

    board.place(5, Mark::O);
    assert_eq!(board.forced_play(Mark::X), ForcedPlay::Nothing);
    board.take_back(5, Mark::O);
    board.take_back(0, Mark::O);
    assert_eq!(board.mark_at(0), None);
    assert_eq!(board.forced_play(Mark::O), ForcedPlay::Loss);
}

/// Every place and take-back must leave exactly what the position alone gives.
#[test]
fn threats_kept_move_by_move_match_a_fresh_board() {
    let mut rng = CoreRng::new(11);
    let weights: Vec<i16> = (0..LineWeights::COUNT)
        .map(|_| (rng.next_u32() >> 16) as i16 / 8)
        .collect();
    let weights = LineWeights::new(&weights).unwrap();
    for (size, win_count) in [(3, 3), (7, 4), (6, 5), (15, 5), (20, 12)] {
        for moves in [0, 5, 9, 40] {
            let game = random_position(size, win_count, moves, &mut rng);
            let mut board = ThreatBoard::new(&game, Mark::X, Some(&weights));
            let before = snapshot(&mut board);
            let empty: Vec<u16> = board
                .cells()
                .filter(|&cell| board.is_empty_cell(cell))
                .take(12)
                .collect();
            let sides = [Side::Bot, Side::Opponent].into_iter().cycle();
            let marks: Vec<(u16, Side)> = empty.into_iter().zip(sides).collect();
            for &(cell, side) in &marks {
                board.place(cell, side);
            }
            for &(cell, side) in marks.iter().rev() {
                board.take_back(cell, side);
            }
            assert_eq!(snapshot(&mut board), before, "{size}x{size}/{win_count}");
        }
    }
}

fn snapshot(board: &mut ThreatBoard) -> String {
    let sides = [Side::Bot, Side::Opponent];
    let threats: Vec<_> = board
        .cells()
        .map(|cell| sides.map(|side| board.threats(cell, side)))
        .collect();
    let totals = sides.map(|side| {
        (
            board.evaluation(side),
            board.can_win_now(side),
            board.can_make_four(side),
        )
    });
    format!("{} {totals:?} {threats:?}", board.key())
}

#[test]
fn is_deterministic_and_stays_within_its_budget() {
    let mut rng = CoreRng::new(3);
    for _ in 0..6 {
        let game = random_position(15, 5, 12, &mut rng);
        let Some(me) = game.current_player() else {
            continue;
        };
        let moves = [1, 2].map(|seed| {
            let mut budget = Budget::new(TEST_BUDGET);
            let chosen = StrongBot.decide(&game, me, &mut CoreRng::new(seed), &mut budget);
            assert!(budget.remaining() <= TEST_BUDGET);
            chosen
        });
        assert_eq!(moves[0], moves[1]);
    }
}

#[test]
fn never_loses_three_by_three() {
    for seed in 0..20 {
        for seat in [HOST, GUEST] {
            let end = play_against(&mut RandomBot, seat, new_game(3, 3, 3), seed);
            let opponent = Slot::new(1 - seat.get());
            assert_ne!(end.winner(), Some(opponent), "seed {seed}");
        }
    }
    for seat in [HOST, GUEST] {
        let end = play_against(&mut MinimaxBot, seat, new_game(3, 3, 3), 0);
        assert_eq!(end, GameEnd::Draw);
    }
}

#[test]
fn beats_minimax_from_either_seat() {
    for seat in [HOST, GUEST] {
        let end = play_against(&mut MinimaxBot, seat, new_game(15, 15, 5), 0);
        assert_eq!(end.winner(), Some(seat));
    }
}

fn play_against(
    opponent: &mut dyn Bot<TicTacToe>,
    strong_seat: Slot,
    mut game: TicTacToe,
    seed: u64,
) -> GameEnd {
    let mut strong = StrongBot;
    let bots: [&mut dyn Bot<TicTacToe>; 2] = if strong_seat == HOST {
        [&mut strong, opponent]
    } else {
        [opponent, &mut strong]
    };
    play_out(&mut game, bots, [TEST_BUDGET; 2], seed)
}
