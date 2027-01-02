use mg_core::{Budget, CoreRng, Game, HasBots, PlayerSpec, Slot};

use super::support::{arrange, field_settings, line, new_game, point, put_food};
use crate::{BotKind, Command, DeadSnakeBehavior, Direction, Snake, WallCollisionMode};

use Direction::{Down, Left, Right, Up};
use WallCollisionMode::{Death, WrapAround};

fn game(wall: WallCollisionMode, seats: usize) -> Snake {
    new_game(
        crate::RawSettings {
            max_food_count: 2,
            ..field_settings(20, 20, wall, DeadSnakeBehavior::Disappear)
        },
        &vec![PlayerSpec::BOT; seats],
    )
}

fn decide(kind: BotKind, game: &Snake, seed: u64) -> Option<Command> {
    let mut budget = Budget::new(Snake::default_bot_budget(kind));
    Snake::make_bot(kind).decide(game, Slot::new(0), &mut CoreRng::new(seed), &mut budget)
}

#[test]
fn efficient_steps_towards_the_nearest_food() {
    let mut game = game(Death, 1);
    put_food(&mut game, point(3, 10));
    put_food(&mut game, point(10, 0));
    assert_eq!(
        decide(BotKind::Efficient, &game, 1),
        Some(Command::Turn(Left))
    );
}

#[test]
fn efficient_keeps_going_when_food_is_ahead() {
    let mut game = game(Death, 1);
    put_food(&mut game, point(10, 3));
    assert_eq!(decide(BotKind::Efficient, &game, 1), None);
}

#[test]
fn efficient_measures_distance_around_wrapping_walls() {
    for (wall, expected) in [(WrapAround, Left), (Death, Right)] {
        let mut game = game(wall, 1);
        arrange(&mut game, &[(line(point(1, 10), Down, 3), Up)]);
        put_food(&mut game, point(18, 10));
        assert_eq!(
            decide(BotKind::Efficient, &game, 1),
            Some(Command::Turn(expected)),
            "{wall:?}"
        );
    }
}

/// Legacy Efficient kept its direction without food and drove into the wall.
#[test]
fn efficient_without_food_avoids_the_wall() {
    let mut game = game(Death, 1);
    arrange(&mut game, &[(line(point(5, 0), Down, 3), Up)]);
    for seed in 0..50 {
        let command = decide(BotKind::Efficient, &game, seed);
        assert!(
            matches!(command, Some(Command::Turn(Left | Right))),
            "seed {seed}: {command:?}"
        );
    }
}

#[test]
fn bots_wait_while_a_turn_is_queued() {
    let mut game = game(Death, 1);
    put_food(&mut game, point(3, 10));
    game.apply_command(Slot::new(0), &Command::Turn(Right))
        .unwrap();
    for kind in Snake::BOT_KINDS {
        assert_eq!(decide(*kind, &game, 1), None, "{kind:?}");
    }
}

#[test]
fn boxed_in_bots_keep_their_direction() {
    let mut game = game(Death, 2);
    let wall_around = vec![
        point(6, 5),
        point(6, 4),
        point(5, 4),
        point(4, 4),
        point(4, 5),
        // Its tail one further, so the cell to our left stays taken when it moves.
        point(4, 6),
    ];
    arrange(
        &mut game,
        &[(line(point(5, 5), Down, 3), Up), (wall_around, Down)],
    );
    put_food(&mut game, point(15, 15));
    // Every way is death here; which of them the learned bot takes is up to its network.
    let written_by_hand = Snake::BOT_KINDS
        .iter()
        .filter(|kind| **kind != BotKind::Neural);
    for kind in written_by_hand {
        assert_eq!(decide(*kind, &game, 1), None, "{kind:?}");
    }
}

#[test]
fn bot_commands_are_always_accepted() {
    let mut game = new_game(
        crate::RawSettings {
            max_food_count: 5,
            ..field_settings(16, 12, WrapAround, DeadSnakeBehavior::StayOnField)
        },
        &[PlayerSpec::BOT; 6],
    );
    let mut bots: Vec<_> = [BotKind::Efficient, BotKind::Random]
        .into_iter()
        .cycle()
        .take(6)
        .map(Snake::make_bot)
        .collect();
    let mut rng = CoreRng::new(77);
    for _ in 0..400 {
        if !game.is_running() {
            break;
        }
        for (slot, bot) in Slot::all(bots.len()).zip(bots.iter_mut()) {
            let mut budget = Budget::new(64);
            if let Some(command) = bot.decide(&game, slot, &mut rng, &mut budget) {
                game.apply_command(slot, &command).unwrap();
            }
        }
        for event in game.roll_world(&mut rng) {
            game.apply_world(&event).unwrap();
        }
        game.step();
    }
}

#[test]
fn careful_keeps_off_a_cell_another_head_may_enter() {
    let mut game = game(Death, 2);
    arrange(
        &mut game,
        &[
            (line(point(5, 10), Left, 3), Right),
            // Its head right below the cell ahead of ours: it may go up into it.
            (line(point(6, 11), Down, 3), Up),
        ],
    );
    put_food(&mut game, point(7, 10));
    assert_eq!(
        decide(BotKind::Efficient, &game, 1),
        None,
        "efficient goes for the food"
    );
    // Down is where the other head may turn too; up is clear.
    assert_eq!(decide(BotKind::Careful, &game, 1), Some(Command::Turn(Up)));
}

#[test]
fn careful_does_not_go_into_a_pocket_shorter_than_itself() {
    let mut game = game(Death, 2);
    arrange(
        &mut game,
        &[
            (line(point(5, 5), Left, 6), Right),
            // A U of the other body around (6, 5) and (7, 5), its head at the top going up.
            (
                vec![
                    point(6, 4),
                    point(7, 4),
                    point(8, 4),
                    point(8, 5),
                    point(8, 6),
                    point(7, 6),
                    point(6, 6),
                ],
                Up,
            ),
        ],
    );
    put_food(&mut game, point(7, 5));
    assert_eq!(
        decide(BotKind::Efficient, &game, 1),
        None,
        "efficient goes for the food"
    );
    // Up is next to the other head; down leads into open field.
    assert_eq!(
        decide(BotKind::Careful, &game, 1),
        Some(Command::Turn(Down))
    );
}

/// Two bots on a small field until one is left (or 2000 steps): the surviving slot, if any.
fn duel(first: BotKind, second: BotKind, seed: u64) -> Option<Slot> {
    let settings = <crate::Settings as mg_core::GameSettings>::parse(crate::RawSettings {
        max_food_count: 3,
        ..field_settings(12, 12, Death, DeadSnakeBehavior::StayOnField)
    })
    .unwrap();
    let bots = [(Slot::new(0), first), (Slot::new(1), second)]
        .into_iter()
        .map(|(slot, kind)| mg_core::BotSeat {
            slot,
            bot: Snake::make_bot(kind),
            budget_nodes: Snake::default_bot_budget(kind),
        })
        .collect();
    let mut authority =
        mg_core::Authority::<Snake>::new(&settings, &[PlayerSpec::BOT; 2], seed, bots).unwrap();
    for _ in 0..2000 {
        authority.run_bots();
        authority.seal_frame();
        if authority.game().status().is_finished() {
            break;
        }
    }
    assert_eq!(authority.rejected_bot_commands(), 0);
    authority
        .game()
        .end
        .as_ref()
        .and_then(|end| end.winners.first().copied())
}

#[test]
fn careful_outlives_efficient_most_of_the_time() {
    let mut careful = 0;
    let mut efficient = 0;
    for seed in 0..40 {
        // Seats alternate, so where a snake starts does not decide it.
        let (careful_slot, winner) = if seed % 2 == 0 {
            (
                Slot::new(0),
                duel(BotKind::Careful, BotKind::Efficient, seed),
            )
        } else {
            (
                Slot::new(1),
                duel(BotKind::Efficient, BotKind::Careful, seed),
            )
        };
        match winner {
            Some(slot) if slot == careful_slot => careful += 1,
            Some(_) => efficient += 1,
            None => {}
        }
    }
    assert!(
        careful > 2 * efficient,
        "careful {careful}, efficient {efficient}"
    );
}

/// Two careful snakes side by side, one cell apart, the only food in the column between them:
/// the cell beside the food is next to both heads, so each kept off it and, preferring straight
/// on when tied, both went round the wrapping field forever.
#[test]
fn careful_snakes_abreast_do_not_circle_round_their_food_forever() {
    for seed in 0..50 {
        let ticks = ticks_until_abreast_careful_snakes_eat(seed);
        assert!(
            ticks.is_some(),
            "seed {seed}: nobody took the food in 400 ticks"
        );
    }
}

fn ticks_until_abreast_careful_snakes_eat(seed: u64) -> Option<u32> {
    let mut game = game(WrapAround, 2);
    arrange(
        &mut game,
        &[
            (line(point(9, 10), Down, 5), Up),
            (line(point(11, 10), Down, 5), Up),
        ],
    );
    put_food(&mut game, point(10, 0));
    let mut bots = [
        Snake::make_bot(BotKind::Careful),
        Snake::make_bot(BotKind::Careful),
    ];
    let mut rngs = [CoreRng::new(2 * seed), CoreRng::new(2 * seed + 1)];
    for tick in 0..400 {
        if game.food.is_empty() {
            return Some(tick);
        }
        for ((slot, bot), rng) in Slot::all(2).zip(bots.iter_mut()).zip(rngs.iter_mut()) {
            let mut budget = Budget::new(Snake::default_bot_budget(BotKind::Careful));
            if let Some(command) = bot.decide(&game, slot, rng, &mut budget) {
                game.apply_command(slot, &command).unwrap();
            }
        }
        game.step();
        assert!(game.is_running(), "seed {seed}: a snake crashed");
    }
    None
}

/// The careful bot's trap: food in a pocket smaller than the snake with two ways in, one of
/// which a rival is about to take. Counting the free cells now, the pocket is open; a tick later
/// it may hold ten cells for a snake of twelve.
#[test]
fn strong_does_not_go_into_a_pocket_a_rival_may_close() {
    let mut game = new_game(
        crate::RawSettings {
            max_food_count: 2,
            ..field_settings(10, 10, Death, DeadSnakeBehavior::StayOnField)
        },
        &[PlayerSpec::BOT; 3],
    );
    let mut me = line(point(2, 5), Up, 6);
    me.extend(line(point(3, 0), Right, 6));
    let mut rival = line(point(0, 4), Up, 5);
    rival.extend(line(point(1, 0), Down, 4));
    // A dead body walls the pocket (x 0..=2, y 7..=9) in, leaving (2, 6) and (0, 6) open.
    let mut wall = vec![point(1, 6)];
    wall.extend(line(point(3, 6), Down, 4));
    arrange(&mut game, &[(me, Down), (rival, Down), (wall, Down)]);
    game.seats[2].death = Some(crate::DeathReason::SnakeCollision);
    put_food(&mut game, point(2, 8));
    assert_eq!(
        decide(BotKind::Careful, &game, 1),
        None,
        "careful goes down for the food"
    );
    // Straight down, into (2, 6), is the trap; either side leaves a way out.
    for seed in 0..20 {
        assert_ne!(decide(BotKind::Strong, &game, seed), None, "seed {seed}");
    }
}

/// Plays `kinds` (one per seat) on `settings` until one snake is left or 3000 ticks pass: the
/// winner's seat, if any.
pub(super) fn last_snake_standing(
    settings: crate::RawSettings,
    kinds: &[BotKind],
    seed: u64,
) -> Option<Slot> {
    let settings = <crate::Settings as mg_core::GameSettings>::parse(settings).unwrap();
    let bots = Slot::all(kinds.len())
        .zip(kinds)
        .map(|(slot, &kind)| mg_core::BotSeat {
            slot,
            bot: Snake::make_bot(kind),
            budget_nodes: Snake::default_bot_budget(kind),
        })
        .collect();
    let players = vec![PlayerSpec::BOT; kinds.len()];
    let mut authority = mg_core::Authority::<Snake>::new(&settings, &players, seed, bots).unwrap();
    for _ in 0..3000 {
        authority.run_bots();
        authority.seal_frame();
        if authority.game().status().is_finished() {
            break;
        }
    }
    assert_eq!(authority.rejected_bot_commands(), 0);
    authority
        .game()
        .end
        .as_ref()
        .and_then(|end| end.winners.first().copied())
}

/// One strong bot among three others of a kind (careful, efficient, random), in every seat in
/// turn, on both kinds of field: it should win far more than its fair quarter.
#[test]
fn strong_beats_crowds_of_other_bots() {
    let fields = [
        field_settings(15, 15, WrapAround, DeadSnakeBehavior::Disappear),
        crate::RawSettings {
            max_food_count: 2,
            ..field_settings(20, 20, Death, DeadSnakeBehavior::StayOnField)
        },
    ];
    for rival in [BotKind::Careful, BotKind::Efficient, BotKind::Random] {
        let mut strong_wins = 0;
        let mut games = 0;
        for (field_number, settings) in (0u64..).zip(fields) {
            for seed in 0..8u64 {
                let strong_slot = Slot::new(u8::try_from(seed % 4).unwrap());
                let kinds: Vec<BotKind> = Slot::all(4)
                    .map(|slot| {
                        if slot == strong_slot {
                            BotKind::Strong
                        } else {
                            rival
                        }
                    })
                    .collect();
                let winner = last_snake_standing(settings, &kinds, 100 * field_number + seed);
                games += 1;
                if winner == Some(strong_slot) {
                    strong_wins += 1;
                }
            }
        }
        assert!(
            strong_wins * 3 >= games * 2,
            "against {rival:?}: strong won {strong_wins} of {games}"
        );
    }
}

/// Alone and behind on points, it eats until its score with the survival bonus leads, then ends
/// the match; it does not circle forever.
#[test]
fn a_lone_strong_bot_eats_until_it_leads_then_claims_victory() {
    let mut game = game(WrapAround, 2);
    game.seats[1].score = crate::Score::new(15);
    game.drop_player(Slot::new(1));
    let mut bot = Snake::make_bot(BotKind::Strong);
    let mut rng = CoreRng::new(3);
    for _ in 0..1000 {
        if !game.is_running() {
            break;
        }
        let mut budget = Budget::new(Snake::default_bot_budget(BotKind::Strong));
        if let Some(command) = bot.decide(&game, Slot::new(0), &mut rng, &mut budget) {
            game.apply_command(Slot::new(0), &command).unwrap();
        }
        for event in game.roll_world(&mut rng) {
            game.apply_world(&event).unwrap();
        }
        game.step();
    }
    assert_eq!(
        game.end,
        Some(crate::GameEnd {
            cause: crate::EndCause::VictoryClaimed,
            winners: vec![Slot::new(0)],
        })
    );
    assert_eq!(game.seats[0].score.get(), 6);
}

#[test]
fn bots_claim_victory_only_when_last_and_ahead() {
    for kind in Snake::BOT_KINDS.iter().copied() {
        let mut game = game(WrapAround, 3);
        game.seats[1].score = crate::Score::new(10);
        game.drop_player(Slot::new(1));
        assert_eq!(decide(kind, &game, 1), decide(kind, &game, 1), "{kind:?}");
        assert_ne!(
            decide(kind, &game, 1),
            Some(Command::ClaimVictory),
            "{kind:?}: two snakes still alive"
        );
        game.drop_player(Slot::new(2));
        // 0 + 10 against 10: level is not ahead.
        assert_ne!(
            decide(kind, &game, 1),
            Some(Command::ClaimVictory),
            "{kind:?}: level"
        );
        game.seats[0].score = crate::Score::new(1);
        assert_eq!(
            decide(kind, &game, 1),
            Some(Command::ClaimVictory),
            "{kind:?}: ahead"
        );
    }
}

/// How a lone strong bot did: what it ate, its longest time without food, when it died.
struct SoloRun {
    score: u32,
    longest_fast: u32,
    died_at: Option<u32>,
}

fn solo_run(wall: WallCollisionMode, size: u32, seed: u64, ticks: u32) -> SoloRun {
    let mut game = new_game(
        field_settings(size, size, wall, DeadSnakeBehavior::Disappear),
        &[PlayerSpec::BOT],
    );
    let mut bot = Snake::make_bot(BotKind::Strong);
    let mut rng = CoreRng::new(seed);
    let mut since_meal = 0;
    let mut longest_fast = 0;
    for tick in 0..ticks {
        if !game.is_running() {
            return SoloRun {
                score: game.seats[0].score.get(),
                longest_fast,
                died_at: Some(tick),
            };
        }
        let mut budget = Budget::new(Snake::default_bot_budget(BotKind::Strong));
        if let Some(command) = bot.decide(&game, Slot::new(0), &mut rng, &mut budget) {
            game.apply_command(Slot::new(0), &command).unwrap();
        }
        for event in game.roll_world(&mut rng) {
            game.apply_world(&event).unwrap();
        }
        let score = game.seats[0].score;
        game.step();
        since_meal = if game.seats[0].score == score {
            since_meal + 1
        } else {
            0
        };
        longest_fast = longest_fast.max(since_meal);
    }
    SoloRun {
        score: game.seats[0].score.get(),
        longest_fast,
        died_at: None,
    }
}

/// It used to circle round food in a pocket of its own body for good, never eating again.
#[test]
fn a_lone_strong_bot_does_not_circle_round_its_food_but_fills_the_field() {
    for wall in [Death, WrapAround] {
        for seed in 0..2 {
            let run = solo_run(wall, 12, seed, 4_000);
            assert_eq!(run.died_at, None, "{wall:?} seed {seed}");
            // 144 cells, 3 of them the snake it starts as.
            assert!(
                run.score >= 130,
                "{wall:?} seed {seed}: only {} eaten",
                run.score
            );
            assert!(
                run.longest_fast < 1_500,
                "{wall:?} seed {seed}: {} ticks without food",
                run.longest_fast
            );
        }
    }
}
