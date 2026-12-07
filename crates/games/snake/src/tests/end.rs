use mg_core::{
    Awaiting, CommandError, CoreRng, Game, Outcome, OutcomeKind, PlayerSpec, Slot, Status, Viewer,
};

use super::support::{arrange, field_settings, humans, line, new_game, point, put_food};
use crate::{
    Command, DeadSnakeBehavior, DeathReason, Direction, EndCause, GameEnd, Refusal, Score, Snake,
    WallCollisionMode,
};

use Direction::{Down, Left, Right, Up};

const HUMAN: PlayerSpec = PlayerSpec::HUMAN;
const BOT: PlayerSpec = PlayerSpec::BOT;

fn game(players: &[PlayerSpec]) -> Snake {
    new_game(
        field_settings(
            20,
            20,
            WallCollisionMode::Death,
            DeadSnakeBehavior::Disappear,
        ),
        players,
    )
}

fn outcome(game: &Snake) -> Outcome {
    match game.status() {
        Status::Finished(outcome) => outcome,
        Status::InProgress => panic!("game still running"),
    }
}

/// Puts seat 0 one step from the top wall heading into it; other seats far away and safe.
fn doom_seat_zero(game: &mut Snake) {
    let mut layout = vec![(line(point(1, 0), Down, 3), Up)];
    for column in 1..game.seats.len() {
        let column = u16::try_from(column).unwrap();
        layout.push((line(point(column * 2 + 2, 10), Down, 3), Up));
    }
    arrange(game, &layout);
}

#[test]
fn solo_game_ends_with_defeat_when_the_snake_dies() {
    let mut game = game(&[HUMAN]);
    let head = game.seats[0].body[0];
    put_food(&mut game, point(head.x, head.y - 1));
    game.step();
    assert_eq!(game.status(), Status::InProgress);
    assert_eq!(game.view(Viewer::Spectator).victory_claimable_by, None);
    arrange(&mut game, &[(line(point(1, 0), Down, 3), Up)]);
    game.step();
    assert_eq!(
        outcome(&game),
        Outcome {
            kind: OutcomeKind::Defeat,
            winners: vec![],
            scores: vec![1],
        }
    );
    assert_eq!(
        game.end,
        Some(GameEnd {
            cause: EndCause::LastDeath(DeathReason::WallCollision),
            winners: vec![],
        })
    );
    assert_eq!(game.awaiting(), Awaiting::Nobody);
}

#[test]
fn the_last_snake_standing_gets_the_bonus_and_plays_on() {
    let mut game = game(&humans(2));
    doom_seat_zero(&mut game);
    game.step();
    assert_eq!(game.status(), Status::InProgress);
    let view = game.view(Viewer::Spectator);
    assert_eq!(view.victory_claimable_by, Some(Slot::new(1)));
    game.seats[0].score = Score::new(10);
    assert_eq!(
        game.view(Viewer::Spectator).victory_claimable_by,
        None,
        "level on points"
    );
    assert_eq!(view.snakes[0].survival_bonus, Score::ZERO);
    assert_eq!(view.snakes[1].survival_bonus, crate::SURVIVAL_BONUS);
}

#[test]
fn a_dead_leader_beats_a_survivor_behind_it() {
    let mut game = game(&humans(2));
    game.seats[0].score = Score::new(15);
    game.seats[1].score = Score::new(3);
    game.drop_player(Slot::new(0));
    game.drop_player(Slot::new(1));
    assert_eq!(
        outcome(&game),
        Outcome {
            kind: OutcomeKind::Winner,
            winners: vec![Slot::new(0)],
            scores: vec![15, 13],
        }
    );
}

#[test]
fn the_bonus_counts_after_the_survivor_dies() {
    let mut game = game(&humans(2));
    game.seats[0].score = Score::new(12);
    game.seats[1].score = Score::new(3);
    game.drop_player(Slot::new(0));
    game.seats[1].score = Score::new(5);
    game.drop_player(Slot::new(1));
    assert_eq!(outcome(&game).winners, [Slot::new(1)]);
    assert_eq!(outcome(&game).scores, [12, 15]);
}

#[test]
fn the_last_snake_standing_may_claim_victory() {
    let mut game = game(&humans(3));
    game.seats[0].score = Score::new(5);
    game.drop_player(Slot::new(0));
    game.drop_player(Slot::new(1));
    game.apply_command(Slot::new(2), &Command::ClaimVictory)
        .unwrap();
    assert_eq!(
        game.end,
        Some(GameEnd {
            cause: EndCause::VictoryClaimed,
            winners: vec![Slot::new(2)],
        })
    );
    assert_eq!(outcome(&game).scores, [5, 0, 10]);
    assert!(game.seats[2].is_alive());
}

#[test]
fn only_the_last_snake_standing_ahead_may_claim_victory() {
    let refused = |game: &mut Snake, slot: u8| {
        let before = game.state_hash();
        assert_eq!(
            game.apply_command(Slot::new(slot), &Command::ClaimVictory),
            Err(CommandError::Illegal(Refusal::NotWinningYet)),
            "seat {slot}"
        );
        assert_eq!(game.state_hash(), before);
    };
    refused(&mut self::game(&[HUMAN]), 0);
    let mut game = game(&humans(3));
    refused(&mut game, 0);
    game.drop_player(Slot::new(0));
    refused(&mut game, 1);
    game.drop_player(Slot::new(1));
    refused(&mut game, 0);
    refused(&mut game, 1);
    game.seats[0].score = Score::new(10);
    refused(&mut game, 2);
}

#[test]
fn simultaneous_last_deaths_give_nobody_the_bonus() {
    let mut game = game(&humans(2));
    arrange(
        &mut game,
        &[
            (line(point(4, 5), Left, 3), Right),
            (line(point(6, 5), Right, 3), Left),
        ],
    );
    game.step();
    assert_eq!(outcome(&game).kind, OutcomeKind::Draw);
    assert!(outcome(&game).winners.is_empty());
    assert_eq!(outcome(&game).scores, [0, 0]);
}

#[test]
fn equal_best_totals_share_the_win() {
    let mut game = game(&humans(3));
    game.seats[0].score = Score::new(13);
    game.seats[1].score = Score::new(2);
    game.seats[2].score = Score::new(3);
    for slot in [0, 1, 2] {
        game.drop_player(Slot::new(slot));
    }
    assert_eq!(outcome(&game).kind, OutcomeKind::Winner);
    assert_eq!(outcome(&game).winners, [Slot::new(0), Slot::new(2)]);
}

#[test]
fn tables_play_on_after_their_humans_are_out() {
    for players in [vec![HUMAN, BOT, BOT], vec![BOT, BOT, BOT]] {
        let mut game = game(&players);
        doom_seat_zero(&mut game);
        game.step();
        assert_eq!(game.status(), Status::InProgress, "{players:?}");
    }
}

#[test]
fn dropping_a_player_kills_its_snake() {
    let mut game = game(&humans(2));
    game.drop_player(Slot::new(1));
    assert_eq!(game.seats[1].death, Some(DeathReason::PlayerDisconnected));
    assert_eq!(game.status(), Status::InProgress);
    game.drop_player(Slot::new(0));
    assert_eq!(
        game.end,
        Some(GameEnd {
            cause: EndCause::LastDeath(DeathReason::PlayerDisconnected),
            winners: vec![Slot::new(0)],
        })
    );
    let before = game.state_hash();
    game.drop_player(Slot::new(0));
    game.drop_player(Slot::new(9));
    assert_eq!(game.state_hash(), before);
}

#[test]
fn finished_games_are_frozen() {
    let mut game = game(&humans(2));
    game.drop_player(Slot::new(1));
    game.drop_player(Slot::new(0));
    let before = game.state_hash();
    game.step();
    assert!(game.roll_world(&mut CoreRng::new(1)).is_empty());
    assert_eq!(game.state_hash(), before);
}

/// Every cell of a 10x10 field in one winding line, row by row.
fn winding_field() -> Vec<crate::Point> {
    (0..10u16)
        .flat_map(|row| {
            let columns: Vec<u16> = if row % 2 == 0 {
                (0..10).collect()
            } else {
                (0..10).rev().collect()
            };
            columns.into_iter().map(move |column| point(column, row))
        })
        .collect()
}

fn small_field(players: &[PlayerSpec]) -> Snake {
    new_game(
        field_settings(
            10,
            10,
            WallCollisionMode::Death,
            DeadSnakeBehavior::StayOnField,
        ),
        players,
    )
}

#[test]
fn a_lone_snake_that_fills_the_field_wins() {
    let mut game = small_field(&[HUMAN]);
    let cells = winding_field();
    arrange(&mut game, &[(cells[1..].to_vec(), Left)]);
    put_food(&mut game, cells[0]);
    let before = game.state_hash();
    game.step();
    assert_eq!(
        game.end,
        Some(GameEnd {
            cause: EndCause::FieldFilled,
            winners: vec![],
        })
    );
    assert_ne!(game.state_hash(), before);
    assert_eq!(outcome(&game).kind, OutcomeKind::Victory);
    assert_eq!(outcome(&game).scores, [1]);
    assert!(game.seats[0].is_alive());
}

#[test]
fn a_full_field_with_food_left_on_it_plays_on() {
    let mut game = new_game(
        crate::RawSettings {
            max_food_count: 2,
            ..field_settings(
                10,
                10,
                WallCollisionMode::Death,
                DeadSnakeBehavior::StayOnField,
            )
        },
        &[HUMAN],
    );
    let cells = winding_field();
    arrange(&mut game, &[(cells[2..].to_vec(), Left)]);
    put_food(&mut game, cells[0]);
    put_food(&mut game, cells[1]);
    game.step();
    assert_eq!(game.status(), Status::InProgress, "one apple still to eat");
    game.step();
    assert_eq!(outcome(&game).kind, OutcomeKind::Victory);
}

#[test]
fn a_field_filled_round_a_dead_snake_ends_on_the_best_total() {
    let mut game = small_field(&humans(2));
    let cells = winding_field();
    arrange(
        &mut game,
        &[(cells[1..50].to_vec(), Left), (cells[50..].to_vec(), Up)],
    );
    game.seats[1].score = Score::new(20);
    game.drop_player(Slot::new(1));
    put_food(&mut game, cells[0]);
    game.step();
    assert_eq!(
        game.end,
        Some(GameEnd {
            cause: EndCause::FieldFilled,
            winners: vec![Slot::new(1)],
        })
    );
    assert_eq!(outcome(&game).kind, OutcomeKind::Winner);
    assert_eq!(outcome(&game).scores, [11, 20]);
}
