use mg_sudoku::{
    Cell, CellIndex, Checking, Command, Digit, Givens, Level, Phase, RawSettings, Refusal, Sudoku,
    View, WorldEvent,
};

use crate::proto::{
    SudokuCellKind as WireCellKind, SudokuChecking as WireChecking, SudokuLevel as WireLevel,
    SudokuPhase as WirePhase, game_command, game_settings, game_view, game_world_event,
    sudoku_command, sudoku_world_event,
};
use crate::{WireError, WireGame, WireRefusal, malformed_refusal, proto};

impl WireGame for Sudoku {
    fn settings_from_wire(settings: &proto::GameSettings) -> Result<RawSettings, WireError> {
        match settings.game.as_ref().ok_or(WireError::Missing("game"))? {
            game_settings::Game::Sudoku(settings) => Ok(RawSettings {
                level: level_from_wire(settings.level)?,
                checking: checking_from_wire(settings.checking)?,
            }),
            _ => Err(WireError::WrongGame),
        }
    }

    fn settings_to_wire(settings: &RawSettings) -> proto::GameSettings {
        proto::GameSettings {
            game: Some(game_settings::Game::Sudoku(proto::SudokuSettings {
                level: level_to_wire(settings.level).into(),
                checking: checking_to_wire(settings.checking).into(),
            })),
        }
    }

    fn command_from_wire(command: &proto::GameCommand) -> Result<Command, WireError> {
        let game_command::Game::Sudoku(command) =
            command.game.as_ref().ok_or(WireError::Missing("game"))?
        else {
            return Err(WireError::WrongGame);
        };
        match command
            .command
            .as_ref()
            .ok_or(WireError::Missing("command"))?
        {
            sudoku_command::Command::Place(place) => Ok(Command::Place {
                cell: cell_from_wire(place.cell)?,
                digit: digit_from_wire(place.digit)?,
            }),
            sudoku_command::Command::Erase(erase) => Ok(Command::Erase {
                cell: cell_from_wire(erase.cell)?,
            }),
            sudoku_command::Command::ToggleNote(note) => Ok(Command::ToggleNote {
                cell: cell_from_wire(note.cell)?,
                digit: digit_from_wire(note.digit)?,
            }),
            sudoku_command::Command::Undo(_) => Ok(Command::Undo),
        }
    }

    fn command_to_wire(command: &Command) -> proto::GameCommand {
        let command = match *command {
            Command::Place { cell, digit } => sudoku_command::Command::Place(proto::SudokuPlace {
                cell: cell.get(),
                digit: digit_to_wire(digit),
            }),
            Command::Erase { cell } => {
                sudoku_command::Command::Erase(proto::SudokuErase { cell: cell.get() })
            }
            Command::ToggleNote { cell, digit } => {
                sudoku_command::Command::ToggleNote(proto::SudokuToggleNote {
                    cell: cell.get(),
                    digit: digit_to_wire(digit),
                })
            }
            Command::Undo => sudoku_command::Command::Undo(proto::SudokuUndo {}),
        };
        proto::GameCommand {
            game: Some(game_command::Game::Sudoku(proto::SudokuCommand {
                command: Some(command),
            })),
        }
    }

    /// The shape only (81 values of 0..=9); whether the clues clash is a game rule.
    fn world_event_from_wire(event: &proto::GameWorldEvent) -> Result<WorldEvent, WireError> {
        let game_world_event::Game::Sudoku(event) =
            event.game.as_ref().ok_or(WireError::Missing("game"))?
        else {
            return Err(WireError::WrongGame);
        };
        match event.event.as_ref().ok_or(WireError::Missing("event"))? {
            sudoku_world_event::Event::PuzzleDealt(dealt) => Ok(WorldEvent::PuzzleDealt(
                Givens::from_values(&dealt.givens).ok_or(WireError::OutOfRange("givens"))?,
            )),
        }
    }

    fn world_event_to_wire(event: &WorldEvent) -> proto::GameWorldEvent {
        let WorldEvent::PuzzleDealt(givens) = event;
        proto::GameWorldEvent {
            game: Some(game_world_event::Game::Sudoku(proto::SudokuWorldEvent {
                event: Some(sudoku_world_event::Event::PuzzleDealt(
                    proto::SudokuPuzzleDealt {
                        givens: givens.values().collect(),
                    },
                )),
            })),
        }
    }

    fn view_to_wire(view: &View) -> proto::GameView {
        proto::GameView {
            game: Some(game_view::Game::Sudoku(proto::SudokuView {
                level: level_to_wire(view.level).into(),
                checking: checking_to_wire(view.checking).into(),
                phase: phase_to_wire(view.phase).into(),
                cells: view.cells.iter().map(|cell| cell_to_wire(*cell)).collect(),
                conflicts: view.conflicts.iter().map(|cell| cell.get()).collect(),
                placed: view.placed.iter().map(|count| u32::from(*count)).collect(),
                can_undo: view.can_undo,
                last_changed: view.last_changed.map(CellIndex::get),
            })),
        }
    }
}

fn level_from_wire(value: i32) -> Result<Level, WireError> {
    match WireLevel::try_from(value) {
        Ok(WireLevel::Easy) => Ok(Level::Easy),
        Ok(WireLevel::Medium) => Ok(Level::Medium),
        Ok(WireLevel::Hard) => Ok(Level::Hard),
        Ok(WireLevel::Expert) => Ok(Level::Expert),
        Ok(WireLevel::Unspecified) => Err(WireError::Missing("level")),
        Err(_) => Err(WireError::UnknownEnumValue("level")),
    }
}

fn level_to_wire(level: Level) -> WireLevel {
    match level {
        Level::Easy => WireLevel::Easy,
        Level::Medium => WireLevel::Medium,
        Level::Hard => WireLevel::Hard,
        Level::Expert => WireLevel::Expert,
    }
}

fn checking_from_wire(value: i32) -> Result<Checking, WireError> {
    match WireChecking::try_from(value) {
        Ok(WireChecking::WhenFull) => Ok(Checking::WhenFull),
        Ok(WireChecking::Live) => Ok(Checking::Live),
        Ok(WireChecking::Unspecified) => Err(WireError::Missing("checking")),
        Err(_) => Err(WireError::UnknownEnumValue("checking")),
    }
}

fn checking_to_wire(checking: Checking) -> WireChecking {
    match checking {
        Checking::WhenFull => WireChecking::WhenFull,
        Checking::Live => WireChecking::Live,
    }
}

fn phase_to_wire(phase: Phase) -> WirePhase {
    match phase {
        Phase::Dealing => WirePhase::Dealing,
        Phase::Playing => WirePhase::Playing,
        Phase::Solved => WirePhase::Solved,
        Phase::Abandoned => WirePhase::Abandoned,
    }
}

fn cell_from_wire(value: u32) -> Result<CellIndex, WireError> {
    CellIndex::new(value).ok_or(WireError::OutOfRange("cell"))
}

fn digit_from_wire(value: u32) -> Result<Digit, WireError> {
    Digit::new(value).ok_or(WireError::OutOfRange("digit"))
}

fn digit_to_wire(digit: Digit) -> u32 {
    u32::from(digit.get())
}

fn cell_to_wire(cell: Cell) -> proto::SudokuCell {
    let (kind, digit, notes) = match cell {
        Cell::Given(digit) => (WireCellKind::Given, digit_to_wire(digit), Vec::new()),
        Cell::Filled(digit) => (WireCellKind::Filled, digit_to_wire(digit), Vec::new()),
        Cell::Open(notes) => (
            WireCellKind::Open,
            0,
            notes.digits().map(digit_to_wire).collect(),
        ),
    };
    proto::SudokuCell {
        kind: kind.into(),
        digit,
        notes,
    }
}

impl WireRefusal for Refusal {
    fn refusal_to_wire(self) -> proto::refusal::Reason {
        let refusal = match self {
            Refusal::NotDealtYet => proto::SudokuRefusal::NotDealtYet,
            Refusal::GivenCell => proto::SudokuRefusal::GivenCell,
            Refusal::CellFilled => proto::SudokuRefusal::CellFilled,
            Refusal::NothingToErase => proto::SudokuRefusal::NothingToErase,
            Refusal::NothingToUndo => proto::SudokuRefusal::NothingToUndo,
            Refusal::SameDigit | Refusal::AlreadyDealt | Refusal::ClashingDeal => {
                return malformed_refusal();
            }
        };
        proto::refusal::Reason::Sudoku(refusal.into())
    }

    fn refusal_from_wire(value: i32) -> Option<Self> {
        Some(match proto::SudokuRefusal::try_from(value).ok()? {
            proto::SudokuRefusal::Unspecified => return None,
            proto::SudokuRefusal::NotDealtYet => Refusal::NotDealtYet,
            proto::SudokuRefusal::GivenCell => Refusal::GivenCell,
            proto::SudokuRefusal::CellFilled => Refusal::CellFilled,
            proto::SudokuRefusal::NothingToErase => Refusal::NothingToErase,
            proto::SudokuRefusal::NothingToUndo => Refusal::NothingToUndo,
        })
    }
}

#[cfg(test)]
#[path = "sudoku_tests.rs"]
mod tests;
