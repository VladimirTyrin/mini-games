use mg_core::CoreRng;

use crate::rules::CELLS;
use crate::rules::solver::Candidates;
use crate::rules::solver::candidates::{bits_of, digit_bit};

/// Guesses the backtracking fill may make before it gives up; an empty grid with the
/// fewest-candidates-first rule needs about 81 and almost never backtracks.
const FILL_BUDGET: u32 = 20_000;

/// A random complete grid; `None` in the (practically unseen) case that the budget runs out.
pub(crate) fn random_solution(rng: &mut CoreRng) -> Option<[u8; CELLS]> {
    let mut budget = FILL_BUDGET;
    fill(Candidates::empty(), rng, &mut budget).map(|solved| *solved.digits())
}

fn fill(candidates: Candidates, rng: &mut CoreRng, budget: &mut u32) -> Option<Candidates> {
    let Some(cell) = (0..CELLS)
        .filter(|cell| candidates.digit(*cell) == 0)
        .min_by_key(|cell| candidates.mask(*cell).count_ones())
    else {
        return Some(candidates);
    };
    let mut digits: Vec<u8> = bits_of(candidates.mask(cell))
        .filter_map(|bit| u8::try_from(bit + 1).ok())
        .collect();
    rng.shuffle(&mut digits);
    for digit in digits {
        *budget = budget.checked_sub(1)?;
        let mut next = candidates.clone();
        if next.mask(cell) & digit_bit(digit) != 0
            && next.place(cell, digit)
            && !next.is_broken()
            && let Some(solved) = fill(next, rng, budget)
        {
            return Some(solved);
        }
    }
    None
}
