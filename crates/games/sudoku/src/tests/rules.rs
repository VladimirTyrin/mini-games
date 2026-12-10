use mg_core::{CommandError, Game, GameSettings, OutcomeKind, PlayerSpec, Status, Viewer};

use super::support::*;
use crate::{Cell, Checking, Command, Level, Notes, Phase, RawSettings, Refusal, Settings, Sudoku};

fn place(game: &mut Sudoku, row: u8, column: u8, value: u32) -> Result<(), CommandError<Refusal>> {
    game.apply_command(
        PLAYER,
        &Command::Place {
            cell: cell(row, column),
            digit: digit(value),
        },
    )
}

fn note(game: &mut Sudoku, row: u8, column: u8, value: u32) {
    game.apply_command(
        PLAYER,
        &Command::ToggleNote {
            cell: cell(row, column),
            digit: digit(value),
        },
    )
    .unwrap();
}

#[test]
fn clues_cannot_be_changed() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    assert_eq!(
        place(&mut game, 0, 0, 1),
        Err(CommandError::Illegal(Refusal::GivenCell))
    );
    assert_eq!(
        game.apply_command(PLAYER, &Command::Erase { cell: cell(0, 0) }),
        Err(CommandError::Illegal(Refusal::GivenCell))
    );
    assert_eq!(game.grid().at(cell(0, 0)), Cell::Given(digit(5)));
}

#[test]
fn nothing_happens_before_the_deal() {
    let mut game = Sudoku::new(&Settings::default(), &[PlayerSpec::HUMAN]).unwrap();
    assert_eq!(
        place(&mut game, 0, 0, 1),
        Err(CommandError::Illegal(Refusal::NotDealtYet))
    );
}

#[test]
fn a_placed_digit_clears_that_note_from_the_cells_it_sees_only() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    note(&mut game, 0, 2, 4); // same row as (0, 3)
    note(&mut game, 0, 2, 1);
    note(&mut game, 8, 3, 4); // same column
    note(&mut game, 2, 4, 4); // same box
    note(&mut game, 2, 0, 4); // does not see (0, 3)
    place(&mut game, 0, 3, 4).unwrap();
    let notes_of = |row, column| match game.grid().at(cell(row, column)) {
        Cell::Open(notes) => notes,
        other => panic!("({row}, {column}) holds {other:?}"),
    };
    assert_eq!(notes_of(0, 2), Notes::NONE.toggled(digit(1)));
    assert_eq!(notes_of(8, 3), Notes::NONE);
    assert_eq!(notes_of(2, 4), Notes::NONE);
    assert_eq!(notes_of(2, 0), Notes::NONE.toggled(digit(4)));
}

#[test]
fn notes_go_in_empty_cells_only() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    place(&mut game, 0, 2, 4).unwrap();
    assert_eq!(
        game.apply_command(
            PLAYER,
            &Command::ToggleNote {
                cell: cell(0, 2),
                digit: digit(1)
            }
        ),
        Err(CommandError::Illegal(Refusal::CellFilled))
    );
}

#[test]
fn undo_restores_the_cell_and_the_notes_a_move_cleared() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    note(&mut game, 0, 2, 4);
    note(&mut game, 2, 4, 4);
    let before = game.grid().clone();
    place(&mut game, 0, 3, 4).unwrap();
    game.apply_command(PLAYER, &Command::Undo).unwrap();
    assert_eq!(game.grid(), &before);
    assert_eq!(game.view(Viewer::Spectator).last_changed, Some(cell(0, 3)));
    game.apply_command(PLAYER, &Command::Undo).unwrap();
    game.apply_command(PLAYER, &Command::Undo).unwrap();
    assert_eq!(
        game.apply_command(PLAYER, &Command::Undo),
        Err(CommandError::Illegal(Refusal::NothingToUndo))
    );
    assert!(!game.view(Viewer::Spectator).can_undo);
}

#[test]
fn undo_remembers_a_bounded_number_of_moves() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    for _ in 0..crate::UNDO_DEPTH + 10 {
        note(&mut game, 0, 2, 4);
    }
    let mut undone = 0;
    while game.apply_command(PLAYER, &Command::Undo).is_ok() {
        undone += 1;
    }
    assert_eq!(undone, crate::UNDO_DEPTH);
}

#[test]
fn erase_clears_a_digit_or_notes_and_refuses_a_blank_cell() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    let erase =
        |game: &mut Sudoku| game.apply_command(PLAYER, &Command::Erase { cell: cell(0, 2) });
    assert_eq!(
        erase(&mut game),
        Err(CommandError::Illegal(Refusal::NothingToErase))
    );
    note(&mut game, 0, 2, 1);
    erase(&mut game).unwrap();
    place(&mut game, 0, 2, 4).unwrap();
    erase(&mut game).unwrap();
    assert_eq!(game.grid().at(cell(0, 2)), Cell::BLANK);
}

#[test]
fn conflicts_show_live_or_only_once_the_grid_is_full() {
    for checking in [Checking::Live, Checking::WhenFull] {
        let mut game = dealt(PUZZLE, checking);
        place(&mut game, 0, 2, 5).unwrap(); // a second 5 in row 0
        let conflicts = game.view(Viewer::Spectator).conflicts;
        match checking {
            Checking::Live => assert_eq!(conflicts, vec![cell(0, 0), cell(0, 2)]),
            Checking::WhenFull => assert!(conflicts.is_empty()),
        }
    }
}

#[test]
fn a_full_grid_with_a_conflict_shows_it_and_is_not_solved() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    let open = open_cells(&game);
    let (last, rest) = open.split_last().unwrap();
    for cell in rest {
        let value = u32::from(solution_digit(*cell).get());
        place(&mut game, cell.row(), cell.column(), value).unwrap();
    }
    let right = solution_digit(*last).get();
    let wrong = right % 9 + 1;
    place(&mut game, last.row(), last.column(), u32::from(wrong)).unwrap();
    assert_eq!(game.phase(), Phase::Playing);
    assert!(game.view(Viewer::Spectator).conflicts.contains(last));
    place(&mut game, last.row(), last.column(), u32::from(right)).unwrap();
    assert_eq!(game.phase(), Phase::Solved);
    let Status::Finished(outcome) = game.status() else {
        panic!("not finished");
    };
    assert_eq!(outcome.kind, OutcomeKind::Victory);
    assert_eq!(place(&mut game, 0, 2, 4), Err(CommandError::GameOver));
}

#[test]
fn placing_the_same_digit_again_is_refused() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    place(&mut game, 0, 2, 4).unwrap();
    assert_eq!(
        place(&mut game, 0, 2, 4),
        Err(CommandError::Illegal(Refusal::SameDigit))
    );
}

#[test]
fn the_view_counts_each_digit_on_the_grid() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    let fives = game.view(Viewer::Spectator).placed[4];
    place(&mut game, 0, 2, 5).unwrap();
    assert_eq!(game.view(Viewer::Spectator).placed[4], fives + 1);
}

#[test]
fn a_deal_with_clashing_clues_is_refused() {
    let mut game = Sudoku::new(&Settings::default(), &[PlayerSpec::HUMAN]).unwrap();
    let clashing = format!("55{}", ".".repeat(79));
    assert_eq!(
        game.apply_world(&crate::WorldEvent::PuzzleDealt(givens(&clashing))),
        Err(CommandError::Illegal(Refusal::ClashingDeal))
    );
    assert_eq!(game.phase(), Phase::Dealing);
}

#[test]
fn leaving_abandons_the_puzzle() {
    let mut game = dealt(PUZZLE, Checking::WhenFull);
    game.drop_player(PLAYER);
    assert_eq!(game.phase(), Phase::Abandoned);
    assert!(
        matches!(game.status(), Status::Finished(outcome) if outcome.kind == OutcomeKind::Defeat)
    );
}

#[test]
fn settings_round_trip() {
    for level in Level::ALL {
        for checking in [Checking::WhenFull, Checking::Live] {
            let raw = RawSettings { level, checking };
            assert_eq!(Settings::parse(raw).unwrap().to_raw(), raw);
        }
    }
}
