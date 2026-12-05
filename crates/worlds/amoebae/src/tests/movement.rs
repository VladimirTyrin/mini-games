use super::helpers::{bare_world, place, positions, steps, total};
use crate::model::WorldPoint;
use crate::tuning::{DECAY_START_MASS, MAP_SIDE};

#[test]
fn a_cell_swims_to_its_target_and_lighter_cells_are_faster() {
    let mut world = bare_world();
    let light = place(&mut world, WorldPoint::new(1000.0, 1000.0), 20.0);
    let heavy = place(&mut world, WorldPoint::new(1000.0, 4000.0), 400.0);
    world.set_target(light, WorldPoint::new(5000.0, 1000.0));
    world.set_target(heavy, WorldPoint::new(5000.0, 4000.0));
    steps(&mut world, 25);

    let light_moved = positions(&world, light)[0].x - 1000.0;
    let heavy_moved = positions(&world, heavy)[0].x - 1000.0;
    assert!(heavy_moved > 0.0, "the heavy cell moves too");
    assert!(
        light_moved > heavy_moved * 1.5,
        "light {light_moved} vs heavy {heavy_moved}"
    );
    assert!(
        (positions(&world, light)[0].y - 1000.0).abs() < 1.0,
        "straight towards the target"
    );
}

#[test]
fn a_cell_rests_under_its_target_and_stays_inside_the_map() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 50.0);
    world.set_target(slot, WorldPoint::new(3010.0, 3000.0));
    steps(&mut world, 50);
    assert!(positions(&world, slot)[0].distance(WorldPoint::new(3010.0, 3000.0)) < 2.0);

    world.set_target(slot, WorldPoint::from_target_input(i32::MIN, i32::MAX));
    steps(&mut world, 1000);
    let position = positions(&world, slot)[0];
    let radius = crate::model::Mass::new(total(&world, slot)).radius();
    assert!(
        (position.x - radius).abs() < 0.5,
        "pressed against the left wall: {position:?}"
    );
    assert!(
        (position.y - (MAP_SIDE - radius)).abs() < 0.5,
        "and the bottom one: {position:?}"
    );
}

#[test]
fn target_input_never_becomes_nan_and_is_clamped() {
    let point = WorldPoint::from_target_input(i32::MAX, i32::MIN);
    assert!(point.x.is_finite() && point.y.is_finite());
    assert!(point.x <= MAP_SIDE * 1.5 && point.y >= -MAP_SIDE * 0.5);
}

#[test]
fn heavy_cells_decay_and_light_ones_do_not() {
    let mut world = bare_world();
    let heavy = place(
        &mut world,
        WorldPoint::new(1000.0, 1000.0),
        DECAY_START_MASS * 4.0,
    );
    let light = place(
        &mut world,
        WorldPoint::new(4000.0, 4000.0),
        DECAY_START_MASS * 0.5,
    );
    steps(&mut world, 250);
    assert!(total(&world, heavy) < DECAY_START_MASS * 4.0 * 0.99);
    assert_eq!(total(&world, light), DECAY_START_MASS * 0.5);
}
