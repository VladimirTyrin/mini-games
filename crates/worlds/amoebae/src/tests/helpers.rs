use crate::model::{Mass, PlayerSlot, Tick, WorldPoint};
use crate::world::{Life, Targets, World};

/// A world with no bots, food or viruses, so a test sees only what it puts in.
pub(super) fn bare_world() -> World {
    World::with_targets(
        1,
        Targets {
            population: 0,
            food: 0,
            viruses: 0,
        },
    )
}

/// Joins a person whose single cell rests at `position` with `mass`, out of spawn protection.
pub(super) fn place(world: &mut World, position: WorldPoint, mass: f32) -> PlayerSlot {
    let slot = world.join_person().expect("room for a person");
    for cell in &mut world.cells {
        if cell.owner == slot {
            cell.position = position;
            cell.mass = Mass::new(mass);
        }
    }
    let player = world.player_mut(slot).expect("just joined");
    player.life = Life::Alive {
        protected_until: Tick(0),
    };
    player.steering = crate::world::Steering::Toward(position);
    world.finish_tick();
    slot
}

pub(super) fn masses(world: &World, slot: PlayerSlot) -> Vec<f32> {
    world
        .cells
        .iter()
        .filter(|cell| cell.owner == slot && cell.is_alive())
        .map(|cell| cell.mass.get())
        .collect()
}

pub(super) fn total(world: &World, slot: PlayerSlot) -> f32 {
    masses(world, slot).iter().sum()
}

pub(super) fn positions(world: &World, slot: PlayerSlot) -> Vec<WorldPoint> {
    world
        .cells
        .iter()
        .filter(|cell| cell.owner == slot)
        .map(|cell| cell.position)
        .collect()
}

pub(super) fn steps(world: &mut World, count: usize) {
    for _ in 0..count {
        world.step();
    }
}
