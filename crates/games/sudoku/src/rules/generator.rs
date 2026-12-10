use mg_core::CoreRng;

use crate::model::{Digit, Givens};
use crate::rules::CELLS;
use crate::rules::solver::{Candidates, SolveOutcome, Tier, random_solution};
use crate::settings::Level;

/// Easy puzzles stop taking clues away here.
pub const EASY_CLUES: usize = 38;

/// Tries for a puzzle that needs its level's techniques before the hardest one found is taken.
fn attempts(level: Level) -> u32 {
    match level {
        Level::Easy | Level::Medium => 1,
        Level::Hard => 200,
        Level::Expert => 300,
    }
}

/// A puzzle of `level` with exactly one solution. Clues are taken away in pairs symmetric about
/// the centre while the rest stays solvable by the level's techniques, which proves the
/// solution unique without a separate count.
pub(crate) fn generate(level: Level, rng: &mut CoreRng) -> Givens {
    let wanted = Tier::of(level);
    let mut best: Option<(Tier, [Option<Digit>; CELLS])> = None;
    for _ in 0..attempts(level) {
        let solution = random_solution(rng).unwrap_or_else(pattern_solution);
        let puzzle = remove_clues(&solution, level, rng);
        let tier = rate(&puzzle).unwrap_or(Tier::Singles);
        if tier == wanted {
            return Givens::from_cells(puzzle);
        }
        if best.as_ref().is_none_or(|(best_tier, _)| tier > *best_tier) {
            best = Some((tier, puzzle));
        }
    }
    best.map_or_else(
        || Givens::from_cells(digits_of(&pattern_solution())),
        |(_, puzzle)| Givens::from_cells(puzzle),
    )
}

/// The tier of the hardest technique `puzzle` needs; `None` when the grader cannot solve it.
pub(crate) fn rate(puzzle: &[Option<Digit>; CELLS]) -> Option<Tier> {
    match Candidates::from_givens(puzzle)?.solve_logically(Tier::Advanced) {
        SolveOutcome::Solved { hardest } => Some(hardest.tier()),
        SolveOutcome::Stuck => None,
    }
}

fn remove_clues(solution: &[u8; CELLS], level: Level, rng: &mut CoreRng) -> [Option<Digit>; CELLS] {
    let tier = Tier::of(level);
    let fewest_clues = if level == Level::Easy { EASY_CLUES } else { 0 };
    let mut puzzle = digits_of(solution);
    let mut clues = CELLS;
    // Cells up to the centre; each stands for itself and its mirror image.
    let mut order: Vec<usize> = (0..=CELLS / 2).collect();
    rng.shuffle(&mut order);
    for cell in order {
        let mirror = CELLS - 1 - cell;
        let removed = if cell == mirror { 1 } else { 2 };
        if clues < fewest_clues + removed {
            continue;
        }
        let kept = (cell_value(&puzzle, cell), cell_value(&puzzle, mirror));
        set(&mut puzzle, cell, None);
        set(&mut puzzle, mirror, None);
        let solvable = Candidates::from_givens(&puzzle).is_some_and(|mut candidates| {
            matches!(
                candidates.solve_logically(tier),
                SolveOutcome::Solved { .. }
            )
        });
        if solvable {
            clues -= removed;
        } else {
            set(&mut puzzle, cell, kept.0);
            set(&mut puzzle, mirror, kept.1);
        }
    }
    puzzle
}

fn digits_of(solution: &[u8; CELLS]) -> [Option<Digit>; CELLS] {
    solution.map(|digit| Digit::new(u32::from(digit)))
}

fn cell_value(puzzle: &[Option<Digit>; CELLS], cell: usize) -> Option<Digit> {
    puzzle.get(cell).copied().flatten()
}

fn set(puzzle: &mut [Option<Digit>; CELLS], cell: usize, value: Option<Digit>) {
    if let Some(slot) = puzzle.get_mut(cell) {
        *slot = value;
    }
}

/// A valid complete grid, for the case that the random fill runs out of budget.
fn pattern_solution() -> [u8; CELLS] {
    std::array::from_fn(|cell| {
        let (row, column) = (cell / 9, cell % 9);
        ((row * 3 + row / 3 + column) % 9 + 1) as u8
    })
}
