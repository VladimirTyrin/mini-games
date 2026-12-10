use mg_core::conformance::{self, Conformance, Setup};
use mg_core::{CoreRng, PlayerSpec, Slot};

use crate::{Cell, CellIndex, Checking, Command, Digit, Level, RawSettings, Sudoku};

impl Conformance for Sudoku {
    fn sample_setups() -> Vec<Setup<Self>> {
        Level::ALL
            .into_iter()
            .zip([Checking::WhenFull, Checking::Live].into_iter().cycle())
            .map(|(level, checking)| {
                Setup::new(RawSettings { level, checking }, vec![PlayerSpec::HUMAN])
            })
            .collect()
    }

    fn invalid_setups() -> Vec<Setup<Self>> {
        vec![
            Setup::new(RawSettings::default(), vec![]),
            Setup::new(RawSettings::default(), vec![PlayerSpec::HUMAN; 2]),
            Setup::new(RawSettings::default(), vec![PlayerSpec::BOT]),
        ]
    }

    /// Mostly moves in open cells, with a clue now and then and the odd Undo.
    fn arbitrary_command(game: &Self, _slot: Slot, rng: &mut CoreRng) -> Command {
        let open: Vec<CellIndex> = CellIndex::all()
            .filter(|cell| !matches!(game.grid().at(*cell), Cell::Given(_)))
            .collect();
        let cell = match rng.below(10) {
            0 => CellIndex::new(rng.below(81)),
            _ => rng.pick(&open).copied(),
        }
        .unwrap_or(CellIndex::all().next().unwrap());
        let digit = Digit::new(rng.range_inclusive(1, 9)).unwrap();
        match rng.below(10) {
            0..=4 => Command::Place { cell, digit },
            5..=7 => Command::ToggleNote { cell, digit },
            8 => Command::Erase { cell },
            _ => Command::Undo,
        }
    }

    fn check_invariants(&self) -> Result<(), String> {
        let clues = self
            .grid()
            .cells()
            .iter()
            .filter(|cell| matches!(cell, Cell::Given(_)))
            .count();
        if self.phase() != crate::Phase::Dealing && clues < 17 {
            return Err(format!("only {clues} clues"));
        }
        Ok(())
    }
}

#[test]
fn passes_conformance() {
    conformance::run_all::<Sudoku>(6);
}

/// Pins the rules: if this value changes, a rule changed — update it deliberately.
const GOLDEN_HASH: u64 = 0x5f2a137b9a4a56e2;

#[test]
fn scripted_hash_is_pinned() {
    let setup = Setup::<Sudoku>::new(RawSettings::default(), vec![PlayerSpec::HUMAN]);
    let hash = conformance::scripted_hash(&setup, 42);
    assert_eq!(hash, GOLDEN_HASH, "pin GOLDEN_HASH = {hash:#018x}");
}
