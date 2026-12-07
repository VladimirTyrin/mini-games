use super::helpers::steps;
use crate::PlayerKindInfo;
use crate::tuning::{MAX_PEOPLE, MAX_PLAYERS, TARGET_POPULATION};
use crate::world::{World, WorldEvent, WorldFull};

fn bot_count(world: &World) -> usize {
    world
        .players()
        .filter(|&slot| {
            matches!(
                world.player_info(slot).unwrap().kind,
                PlayerKindInfo::Bot { .. }
            )
        })
        .count()
}

#[test]
fn an_empty_world_fills_with_bots_that_have_different_names() {
    let mut world = World::new(5);
    world.step();
    assert_eq!(bot_count(&world), TARGET_POPULATION);
    let mut names: Vec<u8> = world
        .players()
        .filter_map(|slot| match world.player_info(slot).unwrap().kind {
            PlayerKindInfo::Bot { name } => Some(name.index()),
            PlayerKindInfo::Person => None,
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), TARGET_POPULATION);
}

#[test]
fn people_push_bots_out_and_bots_return_when_people_leave() {
    let mut world = World::new(6);
    world.step();
    let mut people = Vec::new();
    for _ in 0..5 {
        people.push(world.join_person().unwrap());
    }
    // Fresh bots are small, so they leave at once.
    world.step();
    assert_eq!(bot_count(&world), TARGET_POPULATION - 5);
    assert_eq!(world.player_count(), TARGET_POPULATION);

    for slot in people {
        world.leave(slot);
    }
    world.clear_events();
    world.step();
    assert_eq!(bot_count(&world), TARGET_POPULATION);
    assert_eq!(
        world
            .events()
            .iter()
            .filter(|event| matches!(event, WorldEvent::PlayerJoined { .. }))
            .count(),
        5
    );
}

#[test]
fn the_world_takes_at_most_a_hundred_people() {
    let mut world = World::new(7);
    world.step();
    for _ in 0..MAX_PEOPLE {
        world.join_person().unwrap();
    }
    assert_eq!(world.join_person(), Err(WorldFull));
    steps(&mut world, 3);
    assert_eq!(world.people_count(), MAX_PEOPLE);
    assert!(world.player_count() <= MAX_PLAYERS);
}

#[test]
fn bots_live_eat_and_respawn_on_their_own() {
    let mut world = World::new(8);
    steps(&mut world, 25 * 60);
    assert_eq!(bot_count(&world), TARGET_POPULATION);
    let heaviest = world
        .cells
        .iter()
        .map(|cell| cell.mass.get())
        .fold(0.0, f32::max);
    assert!(heaviest > 30.0, "bots grew: {heaviest}");
}

#[test]
fn people_coming_and_going_between_ticks_leave_nothing_in_storage() {
    let mut world = World::new(9);
    world.step();
    let stored = world.cells.len();
    for _ in 0..500 {
        let slot = world.join_person().unwrap();
        world.leave(slot);
    }
    assert_eq!(world.cells.len(), stored);
    world.step();
}

#[test]
fn a_big_bot_steers_around_a_virus_on_its_way_to_food() {
    use crate::model::{Mass, WorldPoint};
    let mut world = super::helpers::bare_world();
    let slot = world.add_bot().unwrap();
    for cell in &mut world.cells {
        cell.position = WorldPoint::new(3000.0, 3000.0);
        cell.mass = Mass::new(600.0);
    }
    world.viruses.push(crate::world::Virus {
        position: WorldPoint::new(3300.0, 3000.0),
        velocity: WorldPoint::ZERO,
        mass: Mass::new(crate::tuning::VIRUS_MASS),
        feeds: 0,
        removed: false,
    });
    world.food.push(crate::world::Food {
        position: WorldPoint::new(3500.0, 3000.0),
        removed: false,
    });
    world.finish_tick();
    for _ in 0..crate::tuning::BOT_THINK_INTERVAL_TICKS {
        world.think_bots();
        world.tick = world.tick + 1;
    }
    let target = world.player(slot).unwrap().steering.target().unwrap();
    assert!(
        (target.y - 3000.0).abs() > 50.0,
        "not straight through the virus: {target:?}"
    );
}

/// A bot of `mass` alone at `position` in a bare world, its looks run by the caller.
fn lone_bot(position: crate::model::WorldPoint, mass: f32) -> (World, crate::model::PlayerSlot) {
    let mut world = super::helpers::bare_world();
    let slot = world.add_bot().unwrap();
    for cell in &mut world.cells {
        cell.position = position;
        cell.mass = crate::model::Mass::new(mass);
    }
    world.finish_tick();
    (world, slot)
}

fn look(world: &mut World, times: u64) {
    for _ in 0..times * crate::tuning::BOT_THINK_INTERVAL_TICKS {
        world.think_bots();
        world.tick = world.tick + 1;
    }
}

#[test]
fn a_bot_leaves_food_in_a_corner_it_cannot_reach() {
    use crate::model::WorldPoint;
    // Radius 200: its centre stays 200 from the walls, too far to cover a pellet in the corner.
    let (mut world, slot) = lone_bot(WorldPoint::new(300.0, 300.0), 400.0);
    world.food.push(crate::world::Food {
        position: WorldPoint::new(10.0, 10.0),
        removed: false,
    });
    world.food.push(crate::world::Food {
        position: WorldPoint::new(800.0, 300.0),
        removed: false,
    });
    world.finish_tick();
    look(&mut world, 1);
    let target = world.player(slot).unwrap().steering.target().unwrap();
    assert_eq!(target, WorldPoint::new(800.0, 300.0));
}

#[test]
fn a_bot_stuck_against_a_wall_wanders_off() {
    use crate::model::WorldPoint;
    let (mut world, slot) = lone_bot(WorldPoint::new(3000.0, 100.0), 100.0);
    // A target past the wall: the cell presses against it and goes nowhere.
    world.set_target(slot, WorldPoint::new(3000.0, -2000.0));
    for _ in 0..12 {
        look(&mut world, 1);
        world.move_everything();
        world.refresh_view(slot);
    }
    let target = world.player(slot).unwrap().steering.target().unwrap();
    assert!(target.y > 0.0, "sent somewhere it can go: {target:?}");
}
