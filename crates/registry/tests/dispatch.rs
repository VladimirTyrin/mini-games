use mg_core::{Clock, Game, GameSettings, HasBots, PlayerSpec, Slot, Viewer};
use mg_numbers_match::NumbersMatch;
use mg_protocol::{WireBots, WireGame, proto};
use mg_puzzle2048::Puzzle2048;
use mg_registry::{
    CreateError, GameKind, SeatSpec, SubmitError, bot_kinds_for_settings, create_authority,
    create_mirror, validate_bot,
};
use mg_snake::Snake;
use mg_stack_attack::StackAttack;
use mg_tictactoe::TicTacToe;

fn default_settings<G: WireGame>() -> proto::GameSettings
where
    G::Settings: Default,
{
    G::settings_to_wire(&G::Settings::default().to_raw())
}

/// Runs a few frames through the type-erased authority and mirror and checks they agree.
fn run_frames(settings: &proto::GameSettings, seats: &[SeatSpec], frames: usize) {
    let mut authority = create_authority(settings, seats, 7).unwrap();
    let players: Vec<PlayerSpec> = seats.iter().map(SeatSpec::player_spec).collect();
    let mut mirror = create_mirror(settings, &players).unwrap();
    assert_eq!(authority.kind(), mirror.kind());
    for _ in 0..frames {
        if authority.status().is_finished() {
            break;
        }
        authority.run_bots();
        let frame = authority.seal_frame();
        mirror.apply_frame(&frame).unwrap();
    }
    assert_eq!(authority.next_tick(), mirror.next_tick());
    assert!(mirror.view(Viewer::Spectator).game.is_some());
}

#[test]
fn every_game_runs_through_the_registry() {
    let human = || SeatSpec::Human;
    run_frames(
        &default_settings::<Snake>(),
        &[
            human(),
            SeatSpec::Bot(Snake::bot_kind_to_wire(Snake::BOT_KINDS[0])),
        ],
        50,
    );
    run_frames(
        &default_settings::<TicTacToe>(),
        &[
            SeatSpec::Bot(TicTacToe::bot_kind_to_wire(mg_tictactoe::BotKind::Random)),
            SeatSpec::Bot(TicTacToe::bot_kind_to_wire(mg_tictactoe::BotKind::Random)),
        ],
        300,
    );
    run_frames(&default_settings::<StackAttack>(), &[human(), human()], 50);
    run_frames(&default_settings::<Puzzle2048>(), &[human()], 3);
    run_frames(&default_settings::<NumbersMatch>(), &[human()], 3);
}

#[test]
fn kinds_and_clocks_are_reported() {
    let settings = default_settings::<Snake>();
    assert_eq!(GameKind::of_settings(&settings).unwrap(), GameKind::Snake);
    let authority = create_authority(&settings, &[SeatSpec::Human], 1).unwrap();
    assert!(matches!(authority.clock(), Clock::Realtime { .. }));
    assert!(GameKind::ALL.contains(&GameKind::Snake));
    assert_eq!(GameKind::TicTacToe.info().id, TicTacToe::INFO.id);
}

#[test]
fn bots_are_rejected_for_games_without_bots() {
    let bot = SeatSpec::Bot(Snake::bot_kind_to_wire(Snake::BOT_KINDS[0]));
    let error = create_authority(
        &default_settings::<StackAttack>(),
        &[SeatSpec::Human, bot],
        1,
    )
    .unwrap_err();
    assert!(matches!(error, CreateError::NoBots(_)));
}

#[test]
fn foreign_bot_kind_and_missing_settings_are_rejected() {
    let snake_bot = SeatSpec::Bot(Snake::bot_kind_to_wire(Snake::BOT_KINDS[0]));
    assert!(
        create_authority(
            &default_settings::<TicTacToe>(),
            &[SeatSpec::Human, snake_bot],
            1
        )
        .is_err()
    );
    assert!(create_authority(&proto::GameSettings { game: None }, &[SeatSpec::Human], 1).is_err());
}

#[test]
fn submitted_commands_are_decoded_and_validated() {
    let settings = default_settings::<Puzzle2048>();
    let mut authority = create_authority(&settings, &[SeatSpec::Human], 3).unwrap();
    authority.seal_frame();
    let foreign = TicTacToe::command_to_wire(&mg_tictactoe::Command::Place(mg_tictactoe::Point {
        x: 0,
        y: 0,
    }));
    assert!(authority.submit(Slot::new(0), &foreign).is_err());
}

#[test]
fn a_mirror_answers_what_a_command_would_do_without_doing_it() {
    let settings = default_settings::<TicTacToe>();
    let seats = [SeatSpec::Human, SeatSpec::Human];
    let mut authority = create_authority(&settings, &seats, 3).unwrap();
    let mut mirror = create_mirror(&settings, &[PlayerSpec::HUMAN, PlayerSpec::HUMAN]).unwrap();
    mirror.apply_frame(&authority.seal_frame()).unwrap();
    let Some(proto::game_view::Game::Tictactoe(board)) = mirror.view(Viewer::Spectator).game else {
        panic!("not a tic-tac-toe view");
    };
    let mover = Slot::new(u8::try_from(board.current_slot.unwrap()).unwrap());
    let waiting = Slot::new(1 - mover.get());
    let corner = TicTacToe::command_to_wire(&mg_tictactoe::Command::Place(mg_tictactoe::Point {
        x: 0,
        y: 0,
    }));
    let hash = mirror.state_hash();

    assert!(mirror.check_command(mover, &corner).is_ok());
    assert!(mirror.check_command(waiting, &corner).is_err());
    assert!(!mirror.status_after(mover, &corner).unwrap().is_finished());
    assert_eq!(mirror.state_hash(), hash, "asking changed the mirror");
}

#[test]
fn a_rejection_carries_the_games_refusal_for_the_wire() {
    let settings = default_settings::<TicTacToe>();
    let seats = [SeatSpec::Human, SeatSpec::Human];
    let mut authority = create_authority(&settings, &seats, 3).unwrap();
    authority.seal_frame();
    let Some(mover) = (0..2)
        .map(Slot::new)
        .find(|slot| authority.awaiting() == mg_core::Awaiting::Turn(*slot))
    else {
        panic!("nobody to move");
    };
    let waiting = Slot::new(1 - mover.get());
    let corner = TicTacToe::command_to_wire(&mg_tictactoe::Command::Place(mg_tictactoe::Point {
        x: 0,
        y: 0,
    }));
    authority.submit(mover, &corner).unwrap();
    authority.seal_frame();

    let reason = |error| match error {
        Err(SubmitError::Rejected(rejection)) => rejection.refusal.reason,
        other => panic!("not a rejection: {other:?}"),
    };
    assert_eq!(
        reason(authority.submit(waiting, &corner)),
        Some(proto::refusal::Reason::Tictactoe(
            proto::TicTacToeRefusal::CellTaken.into()
        ))
    );
    assert_eq!(
        reason(authority.submit(mover, &corner)),
        Some(proto::refusal::Reason::Common(
            proto::CommonRefusal::NotYourTurn.into()
        ))
    );
}

#[test]
fn a_broken_setting_rule_is_named_for_the_wire() {
    let mut settings = default_settings::<Puzzle2048>();
    if let Some(proto::game_settings::Game::Puzzle2048(puzzle)) = settings.game.as_mut() {
        puzzle.target = 12;
    }
    let error = create_mirror(&settings, &[PlayerSpec::HUMAN]).unwrap_err();
    assert_eq!(
        error.setting_problem(),
        Some(proto::SettingProblem {
            field: "target".to_owned(),
            problem: Some(proto::setting_problem::Problem::BrokenRule(
                proto::setting_problem::BrokenRule {
                    rule: proto::SettingRule::PowerOfTwo.into(),
                    value: 12,
                }
            )),
        })
    );
}

#[test]
fn a_bot_is_offered_only_where_it_can_play() {
    let intuition = TicTacToe::bot_kind_to_wire(mg_tictactoe::BotKind::Intuition);
    let five_in_a_row = default_settings::<TicTacToe>();
    assert!(
        bot_kinds_for_settings(&five_in_a_row)
            .unwrap()
            .contains(&intuition)
    );
    assert!(validate_bot(&five_in_a_row, &intuition).is_ok());

    let mut four_in_a_row = five_in_a_row;
    if let Some(proto::game_settings::Game::Tictactoe(tictactoe)) = &mut four_in_a_row.game {
        tictactoe.win_count = 4;
    }
    let others = bot_kinds_for_settings(&four_in_a_row).unwrap();
    assert!(!others.is_empty() && !others.contains(&intuition));
    assert!(matches!(
        validate_bot(&four_in_a_row, &intuition),
        Err(CreateError::BotCannotPlay)
    ));
    let seats = [SeatSpec::Human, SeatSpec::Bot(intuition)];
    assert!(matches!(
        create_authority(&four_in_a_row, &seats, 1),
        Err(CreateError::BotCannotPlay)
    ));
}
