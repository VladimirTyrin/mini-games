use mg_core::CoreRng;

use super::support::*;
use crate::rules::generate;
use crate::rules::rate;
use crate::rules::solver::Tier;
use crate::{EASY_CLUES, Level};

fn tier_of(givens: &crate::Givens) -> Option<Tier> {
    let cells: Vec<Option<crate::Digit>> = crate::CellIndex::all()
        .map(|cell| givens.at(cell))
        .collect();
    rate(&cells.try_into().unwrap())
}

#[test]
fn every_level_deals_a_puzzle_with_one_solution_that_needs_its_techniques() {
    for level in Level::ALL {
        for seed in 0..4 {
            let givens = generate(level, &mut CoreRng::new(seed));
            assert_eq!(count_solutions(&givens, 2), 1, "{level:?} seed {seed}");
            assert_eq!(
                tier_of(&givens),
                Some(Tier::of(level)),
                "{level:?} seed {seed}"
            );
        }
    }
}

#[test]
fn easy_puzzles_keep_many_clues_and_harder_ones_fewer() {
    let clues = |level| generate(level, &mut CoreRng::new(9)).count();
    assert!(clues(Level::Easy) >= EASY_CLUES);
    assert!(clues(Level::Medium) < EASY_CLUES);
}

#[test]
fn clues_are_symmetric_about_the_centre() {
    let givens = generate(Level::Hard, &mut CoreRng::new(3));
    for cell in crate::CellIndex::all() {
        let mirror = crate::CellIndex::new(80 - cell.get()).unwrap();
        assert_eq!(givens.at(cell).is_some(), givens.at(mirror).is_some());
    }
}

#[test]
fn the_same_seed_deals_the_same_puzzle() {
    let deal = || generate(Level::Expert, &mut CoreRng::new(77));
    assert_eq!(deal(), deal());
}

#[test]
fn the_known_puzzle_rates_as_singles() {
    assert_eq!(tier_of(&givens(PUZZLE)), Some(Tier::Singles));
}
