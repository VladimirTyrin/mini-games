use mg_core::{
    Authority, CommandError, Game, OutcomeKind, PlayerSpec, SetupError, Slot, Status, Viewer,
};

use crate::{
    Category, Command, Dice, DiceMode, DiceSet, EndReason, Face, Points, Refusal, Settings, View,
    WorldEvent, Yatzy,
};

const FIRST: Slot = Slot::new(0);
const SECOND: Slot = Slot::new(1);

fn game(dice_mode: DiceMode, players: usize) -> Yatzy {
    Yatzy::new(&Settings { dice_mode }, &vec![PlayerSpec::HUMAN; players]).unwrap()
}

fn view(game: &Yatzy) -> View {
    game.view(Viewer::Spectator)
}

fn dice(pips: [u32; 5]) -> Dice {
    Dice(pips.map(|pips| Face::new(pips).unwrap()))
}

fn write(category: Category, points: u32) -> Command {
    Command::WritePoints {
        category,
        points: Points::new(points).unwrap(),
    }
}

fn places(places: &[u32]) -> DiceSet {
    DiceSet::from_places(places.iter().copied()).unwrap()
}

fn throw(game: &mut Yatzy, slot: Slot, thrown: DiceSet, landed: [u32; 5]) {
    game.apply_command(slot, &Command::Throw(thrown)).unwrap();
    game.apply_world(&WorldEvent::DiceLanded(dice(landed)))
        .unwrap();
}

fn illegal(refusal: Refusal) -> Result<(), CommandError<Refusal>> {
    Err(CommandError::Illegal(refusal))
}

#[test]
fn any_dice_may_be_thrown_again_twice_and_the_rest_stay() {
    let mut authority = Authority::<Yatzy>::new(
        &Settings {
            dice_mode: DiceMode::ThrowHere,
        },
        &[PlayerSpec::HUMAN],
        7,
        Vec::new(),
    )
    .unwrap();
    authority
        .submit(FIRST, Command::Throw(DiceSet::ALL))
        .unwrap();
    authority.seal_frame();
    let first = view(authority.game()).table.unwrap().dice;

    authority
        .submit(FIRST, Command::Throw(places(&[1, 4])))
        .unwrap();
    authority.seal_frame();
    let second = view(authority.game());
    let lying = second.table.unwrap();
    assert_eq!(lying.thrown, places(&[1, 4]));
    for kept in [0, 2, 3] {
        assert_eq!(lying.dice.0[kept], first.0[kept]);
    }
    assert_eq!((second.throws_left, second.throw_count), (1, 2));

    authority
        .submit(FIRST, Command::Throw(places(&[0])))
        .unwrap();
    authority.seal_frame();
    assert_eq!(
        authority.submit(FIRST, Command::Throw(places(&[0]))),
        illegal(Refusal::NoThrowsLeft)
    );
}

#[test]
fn a_turn_starts_with_all_five_dice() {
    let mut game = game(DiceMode::ThrowHere, 1);
    assert_eq!(
        game.apply_command(FIRST, &Command::Score(Category::Chance)),
        illegal(Refusal::NoDiceYet)
    );
    assert_eq!(
        game.apply_command(FIRST, &Command::Throw(places(&[0, 1]))),
        illegal(Refusal::FirstThrowTakesAllDice)
    );
    throw(&mut game, FIRST, DiceSet::ALL, [1, 2, 3, 4, 5]);
    assert_eq!(
        game.apply_command(FIRST, &Command::Throw(DiceSet::NONE)),
        illegal(Refusal::NoDiceToThrow)
    );
}

#[test]
fn a_kept_die_cannot_change_with_the_throw() {
    let mut game = game(DiceMode::ThrowHere, 1);
    throw(&mut game, FIRST, DiceSet::ALL, [1, 2, 3, 4, 5]);
    game.apply_command(FIRST, &Command::Throw(places(&[0])))
        .unwrap();
    assert_eq!(
        game.apply_world(&WorldEvent::DiceLanded(dice([6, 6, 3, 4, 5]))),
        illegal(Refusal::KeptDiceChanged)
    );
}

#[test]
fn scoring_the_dice_passes_the_turn() {
    let mut game = game(DiceMode::ThrowHere, 2);
    throw(&mut game, FIRST, DiceSet::ALL, [3, 3, 3, 5, 5]);
    let offers = view(&game).offers;
    assert_eq!(offers[Category::FullHouse.index()], Points::new(25));
    assert_eq!(offers[Category::Yatzy.index()], Some(Points::ZERO));

    game.apply_command(FIRST, &Command::Score(Category::FullHouse))
        .unwrap();
    let after = view(&game);
    assert_eq!(after.current, Some(SECOND));
    assert_eq!(after.table, None);
    assert_eq!(after.throws_left, 3);
    assert_eq!(after.sheets[0].total, 25);
    // The dice stay known, so the board can show what was scored until the next throw.
    assert_eq!(after.last_entry.unwrap().dice, Some(dice([3, 3, 3, 5, 5])));
}

#[test]
fn a_filled_line_is_not_offered_or_written_again() {
    let mut game = game(DiceMode::EnterDice, 1);
    for _ in 0..2 {
        game.apply_command(FIRST, &Command::EnterDice(dice([6, 6, 6, 6, 6])))
            .unwrap();
        if view(&game).sheets[0].entries[Category::Yatzy.index()].is_none() {
            game.apply_command(FIRST, &Command::Score(Category::Yatzy))
                .unwrap();
        }
    }
    assert_eq!(view(&game).offers[Category::Yatzy.index()], None);
    assert_eq!(
        game.apply_command(FIRST, &Command::Score(Category::Yatzy)),
        illegal(Refusal::CategoryTaken)
    );
}

#[test]
fn entered_dice_can_be_corrected_before_they_are_scored() {
    let mut game = game(DiceMode::EnterDice, 2);
    for entered in [[1, 1, 1, 1, 1], [6, 6, 5, 4, 1]] {
        game.apply_command(FIRST, &Command::EnterDice(dice(entered)))
            .unwrap();
    }
    game.apply_command(FIRST, &Command::Score(Category::Pair))
        .unwrap();
    assert_eq!(view(&game).sheets[0].total, 22);
}

#[test]
fn hand_written_points_must_be_possible() {
    let mut game = game(DiceMode::WritePoints, 1);
    for (category, points) in [
        (Category::Twos, 7),
        (Category::FullHouse, 24),
        (Category::Chance, 4),
    ] {
        assert_eq!(
            game.apply_command(FIRST, &write(category, points)),
            illegal(Refusal::ImpossiblePoints)
        );
    }
    game.apply_command(FIRST, &write(Category::LargeStraight, 0))
        .unwrap();
}

#[test]
fn an_author_takes_back_the_last_entry_and_plays_the_turn_again() {
    let mut game = game(DiceMode::WritePoints, 2);
    assert_eq!(
        game.apply_command(FIRST, &Command::Undo),
        illegal(Refusal::NothingToUndo)
    );
    game.apply_command(FIRST, &write(Category::Chance, 21))
        .unwrap();
    assert_eq!(view(&game).undo_by, Some(FIRST));
    assert_eq!(
        game.apply_command(SECOND, &Command::Undo),
        illegal(Refusal::NotYourEntry)
    );

    game.apply_command(FIRST, &Command::Undo).unwrap();
    let after = view(&game);
    assert_eq!(after.current, Some(FIRST));
    assert_eq!(after.sheets[0].total, 0);
    assert_eq!(after.undo_by, None);
}

#[test]
fn taking_back_a_scored_line_leaves_the_dice_to_score_elsewhere() {
    let mut game = game(DiceMode::EnterDice, 2);
    game.apply_command(FIRST, &Command::EnterDice(dice([6, 6, 5, 4, 1])))
        .unwrap();
    game.apply_command(FIRST, &Command::Score(Category::Ones))
        .unwrap();
    game.apply_command(FIRST, &Command::Undo).unwrap();
    game.apply_command(FIRST, &Command::Score(Category::Pair))
        .unwrap();
    assert_eq!(view(&game).sheets[0].total, 22);
}

#[test]
fn thrown_dice_are_never_taken_back() {
    let mut game = game(DiceMode::ThrowHere, 1);
    throw(&mut game, FIRST, DiceSet::ALL, [1, 2, 3, 4, 6]);
    game.apply_command(FIRST, &Command::Score(Category::Yatzy))
        .unwrap();
    assert_eq!(view(&game).undo_by, None);
    assert_eq!(
        game.apply_command(FIRST, &Command::Undo),
        illegal(Refusal::WrongDiceMode)
    );
}

#[test]
fn each_mode_takes_only_its_own_commands() {
    let throw = Command::Throw(DiceSet::ALL);
    let enter = Command::EnterDice(dice([1, 2, 3, 4, 5]));
    let written = write(Category::Chance, 20);
    for (mode, foreign) in [
        (DiceMode::WritePoints, [throw, enter]),
        (DiceMode::EnterDice, [throw, written]),
        (DiceMode::ThrowHere, [enter, written]),
    ] {
        for command in foreign {
            assert_eq!(
                game(mode, 1).apply_command(FIRST, &command),
                illegal(Refusal::WrongDiceMode),
                "{mode:?} {command:?}"
            );
        }
    }
}

/// Everyone writes `points` by slot in Chance and gives up every other line.
fn play_out(players: usize, chance: &[u32]) -> Yatzy {
    let mut game = game(DiceMode::WritePoints, players);
    for category in Category::ALL {
        for slot in Slot::all(players) {
            let points = if category == Category::Chance {
                chance[slot.index()]
            } else {
                0
            };
            game.apply_command(slot, &write(category, points)).unwrap();
        }
    }
    game
}

fn outcome(game: &Yatzy) -> mg_core::Outcome {
    match game.status() {
        Status::Finished(outcome) => outcome,
        Status::InProgress => panic!("the game goes on"),
    }
}

#[test]
fn most_points_win_once_every_sheet_is_full() {
    let won = outcome(&play_out(3, &[12, 28, 20]));
    assert_eq!(won.kind, OutcomeKind::Winner);
    assert_eq!(won.winners, [SECOND]);
    assert_eq!(won.scores, [12, 28, 20]);
}

#[test]
fn players_level_at_the_top_share_the_win() {
    let shared = outcome(&play_out(3, &[28, 28, 20]));
    assert_eq!(shared.winners, [FIRST, SECOND]);
    assert_eq!(outcome(&play_out(2, &[20, 20])).kind, OutcomeKind::Draw);
}

#[test]
fn alone_a_full_sheet_is_a_success() {
    let alone = outcome(&play_out(1, &[25]));
    assert_eq!((alone.kind, alone.scores), (OutcomeKind::Victory, vec![25]));
}

#[test]
fn a_group_plays_on_without_a_player_who_left() {
    let mut game = game(DiceMode::ThrowHere, 3);
    throw(&mut game, FIRST, DiceSet::ALL, [1, 2, 3, 4, 5]);
    game.drop_player(FIRST);
    let after = view(&game);
    assert_eq!((after.current, after.table), (Some(SECOND), None));
    assert!(after.sheets[0].has_left);

    game.drop_player(SECOND);
    assert_eq!(view(&game).end, Some(EndReason::OthersLeft));
    assert_eq!(outcome(&game).winners, [Slot::new(2)]);
}

#[test]
fn the_last_one_left_wins_even_if_it_is_a_bot() {
    let mut game = Yatzy::new(
        &Settings {
            dice_mode: DiceMode::ThrowHere,
        },
        &[PlayerSpec::HUMAN, PlayerSpec::BOT],
    )
    .unwrap();
    game.drop_player(FIRST);
    assert_eq!(view(&game).end, Some(EndReason::OthersLeft));
    assert_eq!(outcome(&game).winners, [SECOND]);
}

#[test]
fn those_left_draw_with_equal_totals() {
    let mut game = game(DiceMode::ThrowHere, 3);
    game.drop_player(FIRST);
    while view(&game).end.is_none() {
        let slot = view(&game).current.unwrap();
        throw(&mut game, slot, DiceSet::ALL, [1, 2, 3, 4, 6]);
        let free = Category::ALL
            .into_iter()
            .find(|category| game.check_command(slot, &Command::Score(*category)).is_ok())
            .unwrap();
        game.apply_command(slot, &Command::Score(free)).unwrap();
    }
    assert_eq!(outcome(&game).kind, OutcomeKind::Draw);
}

#[test]
fn bots_need_dice_thrown_by_the_game() {
    for dice_mode in [DiceMode::WritePoints, DiceMode::EnterDice] {
        assert!(matches!(
            Yatzy::new(
                &Settings { dice_mode },
                &[PlayerSpec::HUMAN, PlayerSpec::BOT]
            ),
            Err(SetupError::InvalidPlayers(_))
        ));
    }
}
