#![allow(clippy::print_stdout, reason = "reports timings to the developer")]

use std::time::Instant;

use mg_core::CoreRng;

use crate::Level;
use crate::rules::generate;
use crate::rules::rate;
use crate::rules::solver::Tier;

/// `cargo test -p mg-sudoku --release -- --ignored --nocapture timing`
#[test]
#[ignore = "timing report, run by hand"]
fn generation_timing() {
    for level in Level::ALL {
        let started = Instant::now();
        let mut slowest = 0u128;
        let mut clues = 0;
        let mut off_level = 0;
        const DEALS: u64 = 200;
        for seed in 0..DEALS {
            let one = Instant::now();
            let givens = generate(level, &mut CoreRng::new(seed));
            clues += givens.count();
            let cells: Vec<_> = crate::CellIndex::all()
                .map(|cell| givens.at(cell))
                .collect();
            if rate(&cells.try_into().unwrap()) != Some(Tier::of(level)) {
                off_level += 1;
            }
            slowest = slowest.max(one.elapsed().as_micros());
        }
        println!(
            "{level:?}: {:.1} ms on average, {:.1} ms at worst, {:.1} clues, {off_level} off level",
            started.elapsed().as_micros() as f64 / DEALS as f64 / 1000.0,
            slowest as f64 / 1000.0,
            clues as f64 / DEALS as f64
        );
    }
}
