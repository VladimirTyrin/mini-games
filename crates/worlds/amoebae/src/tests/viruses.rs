use super::helpers::{bare_world, masses, place, steps, total};
use crate::model::{Mass, WorldPoint};
use crate::tuning::{
    EJECT_INTERVAL_TICKS, MAX_PIECES, TICKS_PER_SECOND, VIRUS_FEEDS_TO_SHOOT, VIRUS_MASS,
};
use crate::world::{Ejected, Virus, World};

fn put_virus(world: &mut World, position: WorldPoint) {
    world.viruses.push(Virus {
        position,
        velocity: WorldPoint::ZERO,
        mass: Mass::new(VIRUS_MASS),
        feeds: 0,
        removed: false,
    });
}

#[test]
fn a_big_cell_bursts_on_a_virus_and_keeps_its_mass() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 1000.0);
    put_virus(&mut world, WorldPoint::new(3050.0, 3000.0));
    world.finish_tick();
    world.step();
    assert!(world.viruses.is_empty());
    let pieces = masses(&world, slot);
    assert_eq!(pieces.len(), MAX_PIECES);
    assert!((total(&world, slot) - (1000.0 + VIRUS_MASS)).abs() < 5.0);
}

#[test]
fn a_small_cell_passes_under_a_virus() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), VIRUS_MASS);
    put_virus(&mut world, WorldPoint::new(3000.0, 3000.0));
    world.finish_tick();
    steps(&mut world, 5);
    assert_eq!(world.viruses.len(), 1);
    assert_eq!(masses(&world, slot), vec![VIRUS_MASS]);
}

#[test]
fn a_fed_virus_shoots_a_new_one_the_way_it_was_fed() {
    let mut world = bare_world();
    let feeder = place(&mut world, WorldPoint::new(2000.0, 3000.0), 1000.0);
    put_virus(&mut world, WorldPoint::new(2600.0, 3000.0));
    world.finish_tick();
    world.set_target(feeder, WorldPoint::new(2600.0, 3000.0));
    // Hold still: the target steers ejection, the cell stays where it is.
    for _ in 0..VIRUS_FEEDS_TO_SHOOT {
        world.press_eject(feeder);
        for cell in &mut world.cells {
            cell.position = WorldPoint::new(2000.0, 3000.0);
        }
        steps(&mut world, EJECT_INTERVAL_TICKS as usize);
    }
    steps(&mut world, 30);
    assert_eq!(world.viruses.len(), 2, "{:?}", world.viruses);
    let shot = world
        .viruses
        .iter()
        .map(|virus| virus.position.x)
        .fold(0.0, f32::max);
    assert!(shot > 2800.0, "shot onwards along the feeding line: {shot}");
}

#[test]
fn a_blob_that_reaches_a_virus_this_tick_feeds_it() {
    let mut world = bare_world();
    put_virus(&mut world, WorldPoint::new(3000.0, 3000.0));
    // Indexed where it starts, two buckets away; one tick of flight brings it onto the virus.
    world.ejected.push(Ejected {
        position: WorldPoint::new(2800.0, 3000.0),
        velocity: WorldPoint::new(200.0 * TICKS_PER_SECOND as f32, 0.0),
        born: world.tick,
        removed: false,
    });
    world.finish_tick();
    world.step();
    assert_eq!(world.viruses[0].feeds, 1);
    assert!(world.ejected.is_empty());
}

#[test]
fn bursting_twice_in_a_tick_after_losing_a_piece_keeps_to_sixteen() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 16_000.0);
    for _ in 0..5 {
        world.press_split(slot);
        world.step();
    }
    assert_eq!(masses(&world, slot).len(), MAX_PIECES);
    // One piece is eaten this tick (its entry stays until the tick ends), then two pieces each
    // swallow a virus.
    world.rebuild_piece_lists();
    let indices: Vec<usize> = world.pieces[slot.index()].iter().collect();
    world.cells[indices[0]].fate = crate::world::CellFate::EatenBy(slot);
    for &index in &indices[1..3] {
        let position = world.cells[index].position;
        put_virus(&mut world, position);
    }
    world.refresh_cell_grid();
    world.eat_viruses();
    let alive = world
        .cells
        .iter()
        .filter(|cell| cell.owner == slot && cell.is_alive())
        .count();
    assert_eq!(alive, MAX_PIECES);
}

#[test]
fn every_seven_feeds_shoot_a_virus_even_in_one_tick() {
    let mut world = bare_world();
    put_virus(&mut world, WorldPoint::new(3000.0, 3000.0));
    for _ in 0..2 * VIRUS_FEEDS_TO_SHOOT {
        world.ejected.push(Ejected {
            position: WorldPoint::new(3000.0, 3000.0),
            velocity: WorldPoint::new(1.0, 0.0),
            born: world.tick,
            removed: false,
        });
    }
    world
        .ejected_grid
        .rebuild(&world.ejected, Ejected::live_position);
    world.feed_viruses();
    assert_eq!(world.viruses.len(), 3);
}

#[test]
fn shots_of_one_tick_keep_their_own_directions() {
    let mut world = bare_world();
    put_virus(&mut world, WorldPoint::new(3000.0, 3000.0));
    for (count, velocity) in [
        (VIRUS_FEEDS_TO_SHOOT, WorldPoint::new(1.0, 0.0)),
        (VIRUS_FEEDS_TO_SHOOT, WorldPoint::new(0.0, 1.0)),
    ] {
        for _ in 0..count {
            world.ejected.push(Ejected {
                position: WorldPoint::new(3000.0, 3000.0),
                velocity,
                born: world.tick,
                removed: false,
            });
        }
    }
    world
        .ejected_grid
        .rebuild(&world.ejected, Ejected::live_position);
    world.feed_viruses();
    let mut directions: Vec<WorldPoint> = world.viruses[1..]
        .iter()
        .map(|virus| virus.velocity.normalized_or(WorldPoint::ZERO))
        .collect();
    directions.sort_by(|a, b| a.x.total_cmp(&b.x));
    assert_eq!(directions.len(), 2);
    assert!(
        directions[0].y > 0.99 && directions[1].x > 0.99,
        "{directions:?}"
    );
}
