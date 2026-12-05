use super::helpers::{bare_world, place, steps, total};
use crate::model::{Mass, Tick, WorldPoint};
use crate::tuning::{EJECTED_MASS, FOOD_MASS, SPAWN_PROTECTION_TICKS, START_MASS};
use crate::world::{Food, Life, Targets, World, WorldEvent};

#[test]
fn a_cell_eats_a_lighter_one_it_covers_and_the_victim_dies_named_by_its_eater() {
    let mut world = bare_world();
    let hunter = place(&mut world, WorldPoint::new(2000.0, 2000.0), 100.0);
    let victim = place(&mut world, WorldPoint::new(2030.0, 2000.0), 50.0);
    world.clear_events();
    world.step();

    assert_eq!(total(&world, victim), 0.0);
    assert_eq!(total(&world, hunter), 150.0);
    assert!(world.events().contains(&WorldEvent::Died {
        victim,
        eaten_by: Some(hunter)
    }));
    assert!(!world.status_of(victim).unwrap().life.is_alive());
}

#[test]
fn nobody_eats_a_cell_less_than_a_quarter_lighter() {
    let mut world = bare_world();
    let a = place(&mut world, WorldPoint::new(2000.0, 2000.0), 100.0);
    let b = place(&mut world, WorldPoint::new(2010.0, 2000.0), 81.0);
    world.step();
    assert_eq!(total(&world, a), 100.0);
    assert_eq!(total(&world, b), 81.0);
}

#[test]
fn a_cell_must_cover_most_of_its_victim() {
    let mut world = bare_world();
    let hunter = place(&mut world, WorldPoint::new(2000.0, 2000.0), 100.0);
    // Radius 100 against 50: touching centres is not enough.
    let victim = place(&mut world, WorldPoint::new(2090.0, 2000.0), 25.0);
    world.step();
    assert_eq!(total(&world, victim), 25.0);
    assert_eq!(total(&world, hunter), 100.0);
}

#[test]
fn spawn_protection_keeps_a_new_cell_safe_and_harmless() {
    let mut world = bare_world();
    let hunter = place(&mut world, WorldPoint::new(2000.0, 2000.0), 400.0);
    let newcomer = world.join_person().unwrap();
    for cell in &mut world.cells {
        if cell.owner == newcomer {
            cell.position = WorldPoint::new(2000.0, 2000.0);
        }
    }
    world.set_target(newcomer, WorldPoint::new(2000.0, 2000.0));
    world.step();
    assert_eq!(total(&world, newcomer), START_MASS, "protected");
    assert!(world.status_of(newcomer).unwrap().protected);

    steps(&mut world, SPAWN_PROTECTION_TICKS as usize);
    assert_eq!(total(&world, newcomer), 0.0, "eaten once protection ends");
    assert!(total(&world, hunter) > 400.0);
}

#[test]
fn a_dead_person_respawns_on_request_and_a_live_one_cannot() {
    let mut world = bare_world();
    let hunter = place(&mut world, WorldPoint::new(2000.0, 2000.0), 100.0);
    let victim = place(&mut world, WorldPoint::new(2000.0, 2000.0), 20.0);
    assert_eq!(
        world.respawn(victim),
        Err(crate::RespawnRefusal::StillAlive)
    );
    world.step();
    assert!(!world.status_of(victim).unwrap().life.is_alive());

    world.respawn(victim).unwrap();
    assert_eq!(total(&world, victim), START_MASS);
    assert!(matches!(
        world.status_of(victim).unwrap().life,
        Life::Alive { .. }
    ));
    let _ = hunter;
}

#[test]
fn spawning_avoids_big_cells() {
    let mut world = bare_world();
    let giant = place(&mut world, WorldPoint::new(3000.0, 3000.0), 20_000.0);
    let radius = Mass::new(20_000.0).radius();
    for _ in 0..20 {
        let slot = world.join_person().unwrap();
        let cell = world.cells.iter().find(|cell| cell.owner == slot).unwrap();
        assert!(
            cell.position.distance(WorldPoint::new(3000.0, 3000.0)) > radius,
            "{:?}",
            cell.position
        );
        world.leave(slot);
        world.step();
    }
    let _ = giant;
}

#[test]
fn cells_eat_food_and_the_food_comes_back() {
    let mut world = World::with_targets(
        3,
        Targets {
            population: 0,
            food: 50,
            viruses: 0,
        },
    );
    assert_eq!(world.food.len(), 50);
    let slot = place(&mut world, WorldPoint::new(3000.0, 3000.0), 100.0);
    world.food.push(Food {
        position: WorldPoint::new(3020.0, 3000.0),
        removed: false,
    });
    world.finish_tick();
    world.step();
    assert!(total(&world, slot) >= 100.0 + FOOD_MASS);
    assert_eq!(world.food.len(), 50, "topped up again");
}

#[test]
fn ejected_mass_feeds_another_cell() {
    let mut world = bare_world();
    let thrower = place(&mut world, WorldPoint::new(2000.0, 2000.0), 100.0);
    // The blob comes to rest about 400 units beyond the thrower's edge.
    let eater = place(&mut world, WorldPoint::new(2530.0, 2000.0), 60.0);
    world.set_target(thrower, WorldPoint::new(2530.0, 2000.0));
    world.press_eject(thrower);
    world.step();
    assert_eq!(world.ejected.len(), 1);
    assert!(total(&world, thrower) < 100.0);
    world.set_target(thrower, WorldPoint::new(2000.0, 2000.0));
    steps(&mut world, 40);
    assert!(world.ejected.is_empty());
    assert!(
        (total(&world, eater) - (60.0 + EJECTED_MASS)).abs() < 0.01,
        "{}",
        total(&world, eater)
    );
    assert!(world.tick() > Tick(0));
}
