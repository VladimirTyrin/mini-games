use mg_core::{Budget, CoreRng, Game, HasBots, PlayerSpec, Slot, StateHasher};

use super::bots::last_snake_standing;
use super::support::{field_settings, new_game};
use crate::{
    BotKind, Command, DeadSnakeBehavior, Direction, RawSettings, Snake, WallCollisionMode,
    load_neural_net,
};

/// Every seat is the bot's; what each of them decided.
fn play_tick(game: &mut Snake, rng: &mut CoreRng) -> Vec<Option<Command>> {
    let commands: Vec<_> = Slot::all(game.seats.len())
        .map(|slot| {
            let mut bot = Snake::make_bot(BotKind::Neural);
            let command = bot.decide(game, slot, rng, &mut Budget::new(0));
            if let Some(command) = &command {
                game.apply_command(slot, command).unwrap();
            }
            command
        })
        .collect();
    for event in game.roll_world(rng) {
        game.apply_world(&event).unwrap();
    }
    game.step();
    commands
}

/// The network's turns are never refused, whatever it sees.
#[test]
fn plays_on_every_field() {
    let fields = [
        (10, 10, 1, WallCollisionMode::Death),
        (10, 50, 2, WallCollisionMode::WrapAround),
        (50, 50, 10, WallCollisionMode::Death),
        (15, 12, 4, WallCollisionMode::WrapAround),
    ];
    for (width, height, seats, walls) in fields {
        for dead in [DeadSnakeBehavior::Disappear, DeadSnakeBehavior::StayOnField] {
            let settings = field_settings(width, height, walls, dead);
            let mut game = new_game(settings, &vec![PlayerSpec::BOT; seats]);
            let mut rng = CoreRng::new(1);
            for _ in 0..40 {
                play_tick(&mut game, &mut rng);
            }
        }
    }
}

#[test]
fn beats_random_snakes() {
    let wins = (0..8)
        .filter(|&seed| {
            let mut kinds = [BotKind::Random; 3];
            kinds[1] = BotKind::Neural;
            last_snake_standing(RawSettings::default(), &kinds, seed) == Some(Slot::new(1))
        })
        .count();
    assert!(wins >= 7, "{wins} of 8");
}

/// The network counts in whole numbers, so every machine, the 32-bit one of the browser
/// included, plays the same game from the same seed.
#[test]
fn plays_the_same_game_everywhere() {
    let mut game = new_game(RawSettings::default(), &[PlayerSpec::BOT; 2]);
    let mut rng = CoreRng::new(1);
    let mut turns = String::new();
    for _ in 0..60 {
        for command in play_tick(&mut game, &mut rng) {
            turns.push(match command {
                Some(Command::Turn(Direction::Up)) => 'u',
                Some(Command::Turn(Direction::Down)) => 'd',
                Some(Command::Turn(Direction::Left)) => 'l',
                Some(Command::Turn(Direction::Right)) => 'r',
                Some(Command::ClaimVictory) => '!',
                None => '.',
            });
        }
    }
    let expected = "..rldd.....l.d..rl.ud...l...ul.d.lld.l..uulrdurru.l.dulr...d.....l.dull.dulldu\
                    lldulldu..lldull...u.l..udrr.d.r..durr..ud";
    assert_eq!(turns, expected);
}

/// A replay names the version, so a new network must come with a new one: raise it in
/// `bot_version` and list it in docs/bots.md, then put both numbers here.
#[test]
fn another_network_is_another_version() {
    let mut hasher = StateHasher::new();
    hasher.bytes(include_bytes!("../../models/neural.bin"));
    let version = Snake::bot_version(BotKind::Neural);
    assert_eq!(
        (version.get(), hasher.finish()),
        (1, 2_106_823_006_385_631_998)
    );
}

#[test]
fn refuses_bytes_that_are_no_network() {
    assert_eq!(load_neural_net(&[1; 100]).unwrap_err().found, 100);
}
