use super::helpers::{bare_world, masses, place, positions, steps, total};
use crate::model::{Mass, WorldPoint};
use crate::rules::merge_delay;
use crate::tuning::{MAX_PIECES, MIN_SPLIT_MASS};

#[test]
fn split_halves_a_cell_and_shoots_the_half_towards_the_target() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(2000.0, 2000.0), 200.0);
    world.set_target(slot, WorldPoint::new(4000.0, 2000.0));
    world.press_split(slot);
    world.step();
    assert_eq!(masses(&world, slot), vec![100.0, 100.0]);
    steps(&mut world, 10);
    let xs: Vec<f32> = positions(&world, slot)
        .iter()
        .map(|point| point.x)
        .collect();
    assert!((xs[0] - xs[1]).abs() > 200.0, "the half flew ahead: {xs:?}");
}

#[test]
fn a_cell_too_light_does_not_split() {
    let mut world = bare_world();
    let slot = place(
        &mut world,
        WorldPoint::new(2000.0, 2000.0),
        MIN_SPLIT_MASS - 1.0,
    );
    world.press_split(slot);
    world.step();
    assert_eq!(masses(&world, slot).len(), 1);
}

#[test]
fn splitting_stops_at_sixteen_pieces_and_keeps_the_mass() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 10_000.0);
    for _ in 0..6 {
        world.press_split(slot);
        world.step();
    }
    assert_eq!(masses(&world, slot).len(), MAX_PIECES);
    assert!(
        (total(&world, slot) - 10_000.0).abs() < 50.0,
        "only decay takes mass: {}",
        total(&world, slot)
    );
}

#[test]
fn pieces_push_apart_until_they_may_merge_then_merge() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 200.0);
    world.set_target(slot, WorldPoint::new(3000.0, 3000.0));
    world.press_split(slot);
    world.step();
    steps(&mut world, 30);
    let points = positions(&world, slot);
    let radius = Mass::new(100.0).radius();
    assert!(
        points[0].distance(points[1]) >= radius * 2.0 - 1.0,
        "apart: {points:?}"
    );

    steps(&mut world, merge_delay(Mass::new(100.0)) as usize);
    assert_eq!(masses(&world, slot), vec![200.0]);
}

#[test]
fn pieces_nobody_steers_stay_apart() {
    let mut world = bare_world();
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 400.0);
    world.set_target(slot, WorldPoint::new(4000.0, 3000.0));
    world.press_split(slot);
    world.step();
    steps(&mut world, 20);
    world.stop_steering(slot);
    let apart = |world: &crate::world::World| {
        let points = positions(world, slot);
        points[0].distance(points[1])
    };
    let before = apart(&world);
    steps(&mut world, 50);
    assert!(
        apart(&world) >= before - 1.0,
        "they did not gather: {before} -> {}",
        apart(&world)
    );
}
