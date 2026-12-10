use mg_core::{Authority, CoreRng, Game, GameFrame, Match, PlayerSpec, Slot, Viewer};
use mg_sudoku::{
    CellIndex, Checking, Command, Digit, Givens, Level, RawSettings, Settings, Sudoku,
};
use prost::Message;

use crate::proto;
use crate::{WireError, WireGame, frame_from_wire, frame_to_wire};

const PLAYER: Slot = Slot::new(0);

fn digit(value: u32) -> Digit {
    Digit::new(value).unwrap()
}

fn cell(value: u32) -> CellIndex {
    CellIndex::new(value).unwrap()
}

fn wire_settings(level: i32, checking: i32) -> proto::GameSettings {
    proto::GameSettings {
        game: Some(proto::game_settings::Game::Sudoku(proto::SudokuSettings {
            level,
            checking,
        })),
    }
}

fn wire_command(command: proto::sudoku_command::Command) -> proto::GameCommand {
    proto::GameCommand {
        game: Some(proto::game_command::Game::Sudoku(proto::SudokuCommand {
            command: Some(command),
        })),
    }
}

fn wire_deal(givens: Vec<u32>) -> proto::GameWorldEvent {
    proto::GameWorldEvent {
        game: Some(proto::game_world_event::Game::Sudoku(
            proto::SudokuWorldEvent {
                event: Some(proto::sudoku_world_event::Event::PuzzleDealt(
                    proto::SudokuPuzzleDealt { givens },
                )),
            },
        )),
    }
}

fn sudoku_view(view: proto::GameView) -> proto::SudokuView {
    match view.game {
        Some(proto::game_view::Game::Sudoku(view)) => view,
        other => panic!("not a Sudoku view: {other:?}"),
    }
}

/// The solution of `givens`, by plain backtracking.
fn solve(givens: &Givens) -> Vec<u32> {
    fn fill(grid: &mut [u32]) -> bool {
        let Some(empty) = grid.iter().position(|value| *value == 0) else {
            return true;
        };
        for value in 1..=9 {
            let fits = (0..81).all(|other: usize| {
                let sees = other / 9 == empty / 9
                    || other % 9 == empty % 9
                    || (other / 27 == empty / 27 && other % 9 / 3 == empty % 9 / 3);
                !sees || grid[other] != value
            });
            if fits {
                grid[empty] = value;
                if fill(grid) {
                    return true;
                }
                grid[empty] = 0;
            }
        }
        false
    }
    let mut grid: Vec<u32> = givens.values().collect();
    assert!(fill(&mut grid));
    grid
}

#[test]
fn settings_round_trip() {
    for level in Level::ALL {
        for checking in [Checking::WhenFull, Checking::Live] {
            let settings = RawSettings { level, checking };
            let wire = Sudoku::settings_to_wire(&settings);
            assert_eq!(Sudoku::settings_from_wire(&wire), Ok(settings));
        }
    }
}

#[test]
fn commands_round_trip() {
    for command in [
        Command::Place {
            cell: cell(80),
            digit: digit(9),
        },
        Command::Erase { cell: cell(0) },
        Command::ToggleNote {
            cell: cell(40),
            digit: digit(1),
        },
        Command::Undo,
    ] {
        let wire = Sudoku::command_to_wire(&command);
        assert_eq!(Sudoku::command_from_wire(&wire), Ok(command));
    }
}

#[test]
fn deal_round_trips() {
    let game = Sudoku::new(&Settings::default(), &[PlayerSpec::HUMAN]).unwrap();
    for event in game.roll_world(&mut CoreRng::new(9)) {
        let wire = Sudoku::world_event_to_wire(&event);
        assert_eq!(Sudoku::world_event_from_wire(&wire), Ok(event));
    }
}

/// Plays a whole puzzle on an authority (notes, a wrong digit, Undo, Erase), ships every sealed
/// frame through `transport` and replays it on a `Match`.
fn replay_through(transport: impl Fn(proto::TickFrame) -> proto::TickFrame) {
    let settings = Settings {
        level: Level::Hard,
        checking: Checking::Live,
    };
    let players = [PlayerSpec::HUMAN];
    let mut authority = Authority::<Sudoku>::new(&settings, &players, 7, vec![]).unwrap();
    let mut mirror = Match::<Sudoku>::new(&settings, &players).unwrap();
    let ship = |authority: &mut Authority<Sudoku>, mirror: &mut Match<Sudoku>| {
        let frame: GameFrame<Sudoku> = authority.seal_frame();
        let received =
            frame_from_wire::<Sudoku>(&transport(frame_to_wire::<Sudoku>(&frame))).unwrap();
        assert_eq!(received, frame);
        mirror.apply_frame(&received).unwrap();
    };
    ship(&mut authority, &mut mirror);
    let givens = Givens::from_values(
        &authority
            .game()
            .grid()
            .cells()
            .iter()
            .map(|cell| cell.digit().map_or(0, |digit| u32::from(digit.get())))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let solution = solve(&givens);
    let open: Vec<CellIndex> = CellIndex::all()
        .filter(|cell| givens.at(*cell).is_none())
        .collect();
    for (step, cell) in open.iter().enumerate() {
        let right = digit(solution[cell.get() as usize]);
        let wrong = digit(right.get() as u32 % 9 + 1);
        if step % 4 == 0 {
            for note in [right, wrong] {
                authority
                    .submit(
                        PLAYER,
                        Command::ToggleNote {
                            cell: *cell,
                            digit: note,
                        },
                    )
                    .unwrap();
                ship(&mut authority, &mut mirror);
            }
        }
        if step % 5 == 0 {
            authority
                .submit(
                    PLAYER,
                    Command::Place {
                        cell: *cell,
                        digit: wrong,
                    },
                )
                .unwrap();
            ship(&mut authority, &mut mirror);
            let command = if step % 10 == 0 {
                Command::Undo
            } else {
                Command::Erase { cell: *cell }
            };
            authority.submit(PLAYER, command).unwrap();
            ship(&mut authority, &mut mirror);
        }
        authority
            .submit(
                PLAYER,
                Command::Place {
                    cell: *cell,
                    digit: right,
                },
            )
            .unwrap();
        ship(&mut authority, &mut mirror);
    }
    assert!(authority.game().phase().is_over());
    assert_eq!(mirror.game().state_hash(), authority.game().state_hash());
}

#[test]
fn match_replays_identically_through_binary_protobuf() {
    replay_through(|frame| proto::TickFrame::decode(frame.encode_to_vec().as_slice()).unwrap());
}

#[cfg(feature = "json")]
#[test]
fn match_replays_identically_through_json() {
    replay_through(|frame| {
        let json = serde_json::to_string(&frame).unwrap();
        serde_json::from_str(&json).unwrap()
    });
}

#[test]
fn view_carries_cells_notes_and_conflicts() {
    let settings = Settings {
        level: Level::Easy,
        checking: Checking::Live,
    };
    let mut game = Sudoku::new(&settings, &[PlayerSpec::HUMAN]).unwrap();
    for event in game.roll_world(&mut CoreRng::new(3)) {
        game.apply_world(&event).unwrap();
    }
    let (given, given_digit) = CellIndex::all()
        .find_map(|cell| game.grid().at(cell).digit().map(|digit| (cell, digit)))
        .unwrap();
    let open_peer = given
        .peers()
        .find(|peer| game.grid().at(*peer).digit().is_none())
        .unwrap();
    let open_other = CellIndex::all()
        .find(|cell| {
            game.grid().at(*cell).digit().is_none() && *cell != open_peer && !cell.sees(open_peer)
        })
        .unwrap();
    game.apply_command(
        PLAYER,
        &Command::ToggleNote {
            cell: open_other,
            digit: digit(3),
        },
    )
    .unwrap();
    game.apply_command(
        PLAYER,
        &Command::ToggleNote {
            cell: open_other,
            digit: digit(1),
        },
    )
    .unwrap();
    game.apply_command(
        PLAYER,
        &Command::Place {
            cell: open_peer,
            digit: given_digit,
        },
    )
    .unwrap();
    let view = sudoku_view(Sudoku::view_to_wire(&game.view(Viewer::Spectator)));
    assert_eq!(view.cells.len(), 81);
    assert_eq!(
        view.cells[given.get() as usize].kind,
        proto::SudokuCellKind::Given as i32
    );
    let placed = &view.cells[open_peer.get() as usize];
    assert_eq!(placed.kind, proto::SudokuCellKind::Filled as i32);
    assert_eq!(placed.digit, u32::from(given_digit.get()));
    let noted = &view.cells[open_other.get() as usize];
    assert_eq!(noted.kind, proto::SudokuCellKind::Open as i32);
    assert_eq!(noted.notes, vec![1, 3]);
    assert!(view.conflicts.contains(&given.get()));
    assert!(view.conflicts.contains(&open_peer.get()));
    assert_eq!(view.placed.len(), 9);
    assert!(view.can_undo);
    assert_eq!(view.last_changed, Some(open_peer.get()));
    assert_eq!(view.phase, proto::SudokuPhase::Playing as i32);
}

#[test]
fn malformed_settings_are_rejected() {
    assert_eq!(
        Sudoku::settings_from_wire(&proto::GameSettings { game: None }),
        Err(WireError::Missing("game"))
    );
    assert_eq!(
        Sudoku::settings_from_wire(&wire_settings(0, 1)),
        Err(WireError::Missing("level"))
    );
    assert_eq!(
        Sudoku::settings_from_wire(&wire_settings(1, 99)),
        Err(WireError::UnknownEnumValue("checking"))
    );
}

#[test]
fn malformed_commands_are_rejected() {
    use proto::sudoku_command::Command as WireCommand;
    assert_eq!(
        Sudoku::command_from_wire(&wire_command(WireCommand::Place(proto::SudokuPlace {
            cell: 81,
            digit: 1
        }))),
        Err(WireError::OutOfRange("cell"))
    );
    assert_eq!(
        Sudoku::command_from_wire(&wire_command(WireCommand::ToggleNote(
            proto::SudokuToggleNote { cell: 0, digit: 0 }
        ))),
        Err(WireError::OutOfRange("digit"))
    );
    assert_eq!(
        Sudoku::command_from_wire(&proto::GameCommand {
            game: Some(proto::game_command::Game::Sudoku(proto::SudokuCommand {
                command: None
            }))
        }),
        Err(WireError::Missing("command"))
    );
}

#[test]
fn malformed_deals_are_rejected() {
    for givens in [vec![0; 80], vec![0; 82], [vec![10], vec![0; 80]].concat()] {
        assert_eq!(
            Sudoku::world_event_from_wire(&wire_deal(givens)),
            Err(WireError::OutOfRange("givens"))
        );
    }
}
