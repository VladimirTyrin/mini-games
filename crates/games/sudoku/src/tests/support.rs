use mg_core::{Game, GameSettings, PlayerSpec, Slot};

use crate::{Cell, CellIndex, Checking, Digit, Givens, Level, RawSettings, Settings, Sudoku};

pub(crate) const PLAYER: Slot = Slot::new(0);

/// A known puzzle (needs singles only) and its solution, both in reading order, `.` for blank.
pub(crate) const PUZZLE: &str =
    "53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79";
pub(crate) const SOLUTION: &str =
    "534678912672195348198342567859761423426853791713924856961537284287419635345286179";

pub(crate) fn givens(text: &str) -> Givens {
    let values: Vec<u32> = text.chars().map(|c| c.to_digit(10).unwrap_or(0)).collect();
    Givens::from_values(&values).unwrap()
}

pub(crate) fn cell(row: u8, column: u8) -> CellIndex {
    CellIndex::at(row, column).unwrap()
}

pub(crate) fn digit(value: u32) -> Digit {
    Digit::new(value).unwrap()
}

pub(crate) fn settings(level: Level, checking: Checking) -> Settings {
    Settings::parse(RawSettings { level, checking }).unwrap()
}

/// A game dealt `puzzle` instead of a generated one.
pub(crate) fn dealt(puzzle: &str, checking: Checking) -> Sudoku {
    let mut game = Sudoku::new(&settings(Level::Easy, checking), &[PlayerSpec::HUMAN]).unwrap();
    game.apply_world(&crate::WorldEvent::PuzzleDealt(givens(puzzle)))
        .unwrap();
    game
}

pub(crate) fn solution_digit(cell: CellIndex) -> Digit {
    digit(
        SOLUTION
            .chars()
            .nth(cell.index())
            .unwrap()
            .to_digit(10)
            .unwrap(),
    )
}

pub(crate) fn open_cells(game: &Sudoku) -> Vec<CellIndex> {
    CellIndex::all()
        .filter(|cell| matches!(game.grid().at(*cell), Cell::Open(_)))
        .collect()
}

/// Solutions of `givens`, counted by plain backtracking up to `limit`: a check independent of
/// the solver under test.
pub(crate) fn count_solutions(givens: &Givens, limit: usize) -> usize {
    let mut grid: Vec<u8> = givens.values().map(|value| value as u8).collect();
    let mut found = 0;
    backtrack(&mut grid, limit, &mut found);
    found
}

fn backtrack(grid: &mut [u8], limit: usize, found: &mut usize) {
    let Some(empty) = grid.iter().position(|value| *value == 0) else {
        *found += 1;
        return;
    };
    for value in 1..=9u8 {
        let fits = (0..81).all(|other| {
            let same_row = other / 9 == empty / 9;
            let same_column = other % 9 == empty % 9;
            let same_box = other / 27 == empty / 27 && other % 9 / 3 == empty % 9 / 3;
            !(same_row || same_column || same_box) || grid[other] != value
        });
        if fits {
            grid[empty] = value;
            backtrack(grid, limit, found);
            grid[empty] = 0;
            if *found >= limit {
                return;
            }
        }
    }
}
