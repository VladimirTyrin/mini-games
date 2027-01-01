use mg_core::{
    Authority, Awaiting, BotSeat, Game, GameSettings, HasBots, Match, PlayerSpec, Slot, Viewer,
};
use mg_yatzy::{
    BOT_BUDGET, BotKind, Category, Command, Dice, DiceMode, DiceSet, Face, Points, RawSettings,
    Settings, WorldEvent, Yatzy,
};
use prost::Message;

use crate::proto::{self, yatzy_command};
use crate::{WireBots, WireError, WireGame, frame_from_wire, frame_to_wire};

const DICE: Dice = Dice([Face::One, Face::Six, Face::Three, Face::Three, Face::Two]);

fn wire_command(command: yatzy_command::Command) -> proto::GameCommand {
    proto::GameCommand {
        game: Some(proto::game_command::Game::Yatzy(proto::YatzyCommand {
            command: Some(command),
        })),
    }
}

#[test]
fn settings_round_trip() {
    for dice_mode in [
        DiceMode::WritePoints,
        DiceMode::EnterDice,
        DiceMode::ThrowHere,
    ] {
        let original = RawSettings { dice_mode };
        let wire = Yatzy::settings_to_wire(&original);
        assert_eq!(Yatzy::settings_from_wire(&wire), Ok(original));
    }
}

#[test]
fn commands_events_and_bots_round_trip() {
    let mut commands = vec![
        Command::Throw(DiceSet::ALL),
        Command::Throw(DiceSet::from_places([0, 3]).unwrap()),
        Command::EnterDice(DICE),
        Command::Undo,
    ];
    for category in Category::ALL {
        commands.push(Command::Score(category));
        commands.push(Command::WritePoints {
            category,
            points: Points::new(25).unwrap(),
        });
    }
    for command in commands {
        assert_eq!(
            Yatzy::command_from_wire(&Yatzy::command_to_wire(&command)),
            Ok(command)
        );
    }
    let landed = WorldEvent::DiceLanded(DICE);
    assert_eq!(
        Yatzy::world_event_from_wire(&Yatzy::world_event_to_wire(&landed)),
        Ok(landed)
    );
    for &kind in Yatzy::BOT_KINDS {
        assert_eq!(
            Yatzy::bot_kind_from_wire(&Yatzy::bot_kind_to_wire(kind)),
            Ok(kind)
        );
    }
}

#[test]
fn dice_places_and_points_that_cannot_be_are_refused() {
    for dice in [vec![], vec![1; 4], vec![1; 6], vec![0; 5], vec![7; 5]] {
        assert_eq!(
            Yatzy::command_from_wire(&wire_command(yatzy_command::Command::EnterDice(
                proto::YatzyEnterDice { dice }
            ))),
            Err(WireError::OutOfRange("dice"))
        );
    }
    for places in [vec![5], vec![u32::MAX], vec![0; 100_000]] {
        assert_eq!(
            Yatzy::command_from_wire(&wire_command(yatzy_command::Command::Throw(
                proto::YatzyThrow { places }
            ))),
            Err(WireError::OutOfRange("places"))
        );
    }
    assert_eq!(
        Yatzy::command_from_wire(&wire_command(yatzy_command::Command::WritePoints(
            proto::YatzyWritePoints {
                category: proto::YatzyCategory::Chance.into(),
                points: u32::MAX,
            }
        ))),
        Err(WireError::OutOfRange("points"))
    );
}

/// Every sealed frame goes through the wire (binary protobuf, and protobuf JSON with the `json`
/// feature) before a `Match` applies it, like on a real client.
#[test]
fn a_match_replays_identically_through_the_wire() {
    let players = [PlayerSpec::HUMAN, PlayerSpec::BOT];
    let settings = Settings::parse(RawSettings {
        dice_mode: DiceMode::ThrowHere,
    })
    .unwrap();
    let bot = BotSeat {
        slot: Slot::new(1),
        bot: Yatzy::make_bot(BotKind::Easy),
        budget_nodes: BOT_BUDGET,
    };
    let mut authority = Authority::<Yatzy>::new(&settings, &players, 5, vec![bot]).unwrap();
    let mut mirror = Match::<Yatzy>::new(&settings, &players).unwrap();
    while !authority.game().status().is_finished() {
        match authority.game().awaiting() {
            Awaiting::Turn(slot) if players[slot.index()].is_human() => {
                let view = authority.game().view(Viewer::Player(slot));
                let free = Category::ALL
                    .into_iter()
                    .find(|category| view.offers[category.index()].is_some());
                let command = free.map_or(Command::Throw(DiceSet::ALL), Command::Score);
                authority.submit(slot, command).unwrap();
            }
            _ => authority.run_bots(),
        }
        let frame = frame_to_wire::<Yatzy>(&authority.seal_frame());
        let wire = proto::TickFrame::decode(frame.encode_to_vec().as_slice()).unwrap();
        #[cfg(feature = "json")]
        let wire: proto::TickFrame =
            serde_json::from_str(&serde_json::to_string(&wire).unwrap()).unwrap();
        mirror
            .apply_frame(&frame_from_wire::<Yatzy>(&wire).unwrap())
            .unwrap();
    }
    assert_eq!(mirror.game().state_hash(), authority.game().state_hash());
}

#[test]
fn the_view_lists_offers_and_written_lines_by_category() {
    let mut game = Yatzy::new(
        &Settings {
            dice_mode: DiceMode::EnterDice,
        },
        &[PlayerSpec::HUMAN; 2],
    )
    .unwrap();
    game.apply_command(Slot::new(0), &Command::EnterDice(DICE))
        .unwrap();
    game.apply_command(Slot::new(0), &Command::Score(Category::Pair))
        .unwrap();
    game.apply_command(Slot::new(1), &Command::EnterDice(DICE))
        .unwrap();
    let Some(proto::game_view::Game::Yatzy(view)) =
        Yatzy::view_to_wire(&game.view(Viewer::Spectator)).game
    else {
        panic!("not a yatzy view");
    };
    let pair = proto::YatzyLine {
        category: proto::YatzyCategory::Pair.into(),
        points: 15,
    };
    assert_eq!(view.sheets[0].lines, [pair]);
    assert_eq!(view.offers.len(), Category::COUNT);
    assert!(view.offers.contains(&pair));
    assert_eq!(view.dice, [1, 6, 3, 3, 2]);
    assert_eq!((view.current_slot, view.undo_slot), (Some(1), Some(0)));
}
