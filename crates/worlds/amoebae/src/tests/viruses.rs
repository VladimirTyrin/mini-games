use super::helpers::{bare_world, masses, place, steps, total};
use crate::model::{Mass, WorldPoint};
use crate::tuning::{EJECT_INTERVAL_TICKS, MAX_PIECES, VIRUS_FEEDS_TO_SHOOT, VIRUS_MASS};
use crate::world::{Virus, World};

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
