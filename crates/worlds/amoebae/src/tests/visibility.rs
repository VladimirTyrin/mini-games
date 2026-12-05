use super::helpers::{bare_world, place};
use crate::model::WorldPoint;
use crate::view::{Standing, ViewArea};

#[test]
fn an_area_shows_the_cells_touching_it_and_nothing_else() {
    let mut world = bare_world();
    let near = place(&mut world, WorldPoint::new(1000.0, 1000.0), 50.0);
    let far = place(&mut world, WorldPoint::new(5000.0, 5000.0), 50.0);
    // A giant whose centre is outside the area but whose body reaches into it.
    let giant = place(&mut world, WorldPoint::new(2500.0, 1000.0), 10_000.0);
    let area = ViewArea {
        center: WorldPoint::new(1000.0, 1000.0),
        half_side: 600.0,
    };
    let mut seen = Vec::new();
    world.for_each_cell_in(area, |cell| seen.push(cell.owner));
    seen.sort();
    assert_eq!(seen, vec![near, giant]);
    let _ = far;
}

#[test]
fn the_view_widens_with_mass_and_follows_the_pieces() {
    let mut world = bare_world();
    let small = place(&mut world, WorldPoint::new(1000.0, 1000.0), 10.0);
    let big = place(&mut world, WorldPoint::new(4000.0, 4000.0), 5000.0);
    let small_view = world.status_of(small).unwrap().view;
    let big_view = world.status_of(big).unwrap().view;
    assert!(big_view.half_side > small_view.half_side * 1.5);
    assert!(small_view.center.distance(WorldPoint::new(1000.0, 1000.0)) < 1.0);
    assert!(big_view.snapshot_area().half_side > big_view.half_side);
}

#[test]
fn standings_list_everyone_heaviest_first() {
    let mut world = bare_world();
    let a = place(&mut world, WorldPoint::new(1000.0, 1000.0), 30.0);
    let b = place(&mut world, WorldPoint::new(3000.0, 3000.0), 90.0);
    let c = place(&mut world, WorldPoint::new(5000.0, 5000.0), 60.0);
    let mut standings = Vec::new();
    world.standings(&mut standings);
    let order: Vec<_> = standings
        .iter()
        .map(|Standing { slot, .. }| *slot)
        .collect();
    assert_eq!(order, vec![b, c, a]);
}
