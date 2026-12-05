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
