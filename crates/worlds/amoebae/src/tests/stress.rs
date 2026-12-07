//! The world at its heaviest: 100 people, each split into 16 pieces. Not a check (CI runners are
//! too noisy to time) but a measurement, run by hand in release mode:
//! `cargo test -p mg-amoebae --release -- --ignored --nocapture stress`. The numbers go into
//! `docs/amoebae.md`.
#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use crate::model::{Mass, PlayerSlot, WorldPoint};
use crate::tuning::{MAP_SIDE, MAX_PEOPLE, TICKS_PER_SECOND};
use crate::world::World;

const MEASURED_TICKS: u32 = 25 * 20;

fn steer(world: &mut World, people: &[PlayerSlot], tick: u64) {
    for (number, &slot) in people.iter().enumerate() {
        let angle = (tick as f32 / 300.0 + number as f32) * std::f32::consts::TAU;
        let target = WorldPoint::new(
            MAP_SIDE * 0.5 + angle.cos() * MAP_SIDE * 0.45,
            MAP_SIDE * 0.5 + angle.sin() * MAP_SIDE * 0.45,
        );
        world.set_target(slot, target);
        if tick.is_multiple_of(5) {
            world.press_split(slot);
        }
        if (tick + number as u64).is_multiple_of(9) {
            world.press_eject(slot);
        }
        if world
            .status_of(slot)
            .is_some_and(|status| !status.life.is_alive())
        {
            world.respawn(slot).unwrap();
        }
    }
}

/// Keeps everyone heavy enough to stay split into `MAX_PIECES` pieces.
fn feed(world: &mut World) {
    for cell in &mut world.cells {
        if cell.mass.get() < 300.0 {
            cell.mass = Mass::new(300.0);
        }
    }
}

fn measure(label: &str, people_count: usize) {
    let mut world = World::new(42);
    let people: Vec<PlayerSlot> = (0..people_count)
        .map(|_| world.join_person().unwrap())
        .collect();
    for tick in 0..100 {
        feed(&mut world);
        steer(&mut world, &people, tick);
        world.step();
        world.clear_events();
    }
    let (mut step_total, mut step_worst, mut read_total) =
        (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let (mut cells, mut items) = (0usize, 0usize);
    for tick in 0..MEASURED_TICKS {
        feed(&mut world);
        steer(&mut world, &people, 100 + u64::from(tick));
        let started = Instant::now();
        world.step();
        let took = started.elapsed();
        step_total += took;
        step_worst = step_worst.max(took);
        world.clear_events();
        cells += world.cells.len();

        let started = Instant::now();
        for slot in world.players() {
            let Some(status) = world.status_of(slot) else {
                continue;
            };
            let area = status.view.snapshot_area();
            world.for_each_cell_in(area, |_| items += 1);
            world.for_each_food_in(area, |_| items += 1);
            world.for_each_ejected_in(area, |_| items += 1);
            world.for_each_virus_in(area, |_| items += 1);
        }
        read_total += started.elapsed();
    }
    let players = world.player_count().max(1);
    println!(
        "{label}: {players} players, {} cells; step mean {:?}, worst {:?}; reading every \
         snapshot area {:?} per tick, {} items per player; budget {:?}",
        cells / MEASURED_TICKS as usize,
        step_total / MEASURED_TICKS,
        step_worst,
        read_total / MEASURED_TICKS,
        items / MEASURED_TICKS as usize / players,
        Duration::from_secs(1) / TICKS_PER_SECOND,
    );
}

#[test]
#[ignore = "a measurement, run by hand in release mode"]
fn stress() {
    measure("bots only", 0);
    measure("100 people, all split", MAX_PEOPLE);
}
