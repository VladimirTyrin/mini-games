//! A steady-state tick and everything the server reads from the world for snapshots allocate
//! nothing: the world preallocates all it can hold.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use mg_amoebae::tuning::{MAP_SIDE, MAX_PEOPLE, MAX_PLAYERS};
use mg_amoebae::{PlayerSlot, Standing, World, WorldPoint};

struct CountingAllocator;

thread_local! {
    // Counted per thread, so the test harness's own threads do not disturb the count.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: forwards to the system allocator unchanged; only counts calls.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: the caller upholds `GlobalAlloc::dealloc`'s contract.
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        // SAFETY: the caller upholds `GlobalAlloc::realloc`'s contract.
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn allocations() -> usize {
    ALLOCATIONS.with(Cell::get)
}

/// Moves people about, splits, ejects and respawns them like players would, and reads what a
/// server reads for every player's snapshot.
fn play(
    world: &mut World,
    people: &[PlayerSlot],
    ticks: u64,
    standings: &mut Vec<Standing>,
) -> usize {
    let mut seen = 0usize;
    for tick in 0..ticks {
        for (number, &slot) in people.iter().enumerate() {
            let phase = (tick + number as u64 * 37) % 400;
            let angle = phase as f32 / 400.0 * std::f32::consts::TAU;
            let target = WorldPoint::new(
                MAP_SIDE * 0.5 + angle.cos() * MAP_SIDE * 0.4,
                MAP_SIDE * 0.5 + angle.sin() * MAP_SIDE * 0.4,
            );
            world.set_target(slot, target);
            if phase.is_multiple_of(90) {
                world.press_split(slot);
            }
            if phase.is_multiple_of(7) {
                world.press_eject(slot);
            }
            if world
                .status_of(slot)
                .is_some_and(|status| !status.life.is_alive())
            {
                world.respawn(slot).unwrap();
            }
        }
        world.step();
        world.clear_events();
        // Spectators follow bots too, so every player's area is read.
        for slot in world.players() {
            let Some(status) = world.status_of(slot) else {
                continue;
            };
            let area = status.view.snapshot_area();
            world.for_each_cell_in(area, |_| seen += 1);
            world.for_each_food_in(area, |_| seen += 1);
            world.for_each_ejected_in(area, |_| seen += 1);
            world.for_each_virus_in(area, |_| seen += 1);
        }
        if tick.is_multiple_of(25) {
            world.standings(standings);
        }
    }
    seen
}

#[test]
fn a_busy_world_ticks_without_allocating() {
    let mut standings = Vec::with_capacity(MAX_PLAYERS);
    for people_count in [0, 3, MAX_PEOPLE] {
        let mut world = World::new(11);
        let people: Vec<PlayerSlot> = (0..people_count)
            .map(|_| world.join_person().unwrap())
            .collect();
        // Fill the world to its steady state (pieces split, bots settled, blobs thrown).
        play(&mut world, &people, 200, &mut standings);

        let before = allocations();
        let seen = play(&mut world, &people, 500, &mut standings);
        let allocated = allocations() - before;
        assert!(seen > 0);
        assert_eq!(
            allocated, 0,
            "{allocated} allocations with {people_count} people"
        );
    }
}
