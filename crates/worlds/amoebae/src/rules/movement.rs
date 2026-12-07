use crate::model::WorldPoint;
use crate::tuning::{
    BOOST_KEPT_PER_TICK, EJECTED_KEPT_PER_TICK, EJECTED_MASS, SECONDS_PER_TICK, VIRUS_KEPT_PER_TICK,
};
use crate::world::World;

/// Below this a fading velocity stops, so resting things do no arithmetic.
const REST_SPEED_SQUARED: f32 = 1.0;

impl World {
    pub(crate) fn move_everything(&mut self) {
        for cell in &mut self.cells {
            if !cell.is_alive() {
                continue;
            }
            let Some(Some(player)) = self.players.get(cell.owner.index()) else {
                continue;
            };
            let radius = cell.radius();
            let to_target = player
                .steering
                .target()
                .map(|target| target - cell.position);
            let distance = to_target.map_or(0.0, WorldPoint::length);
            if let Some(to_target) = to_target
                && distance > 1.0
            {
                // Slows down as the target comes inside the cell, so it rests under the pointer.
                let slowdown = (distance / radius.max(1.0)).min(1.0);
                cell.position +=
                    to_target * (cell.mass.speed() * slowdown * SECONDS_PER_TICK / distance);
            }
            if cell.boost != WorldPoint::ZERO {
                cell.position += cell.boost * SECONDS_PER_TICK;
                cell.boost = fade(cell.boost, BOOST_KEPT_PER_TICK);
            }
            cell.position = cell.position.clamped_into_map(radius);
        }
        let ejected_radius = crate::model::Mass::new(EJECTED_MASS).radius();
        for ejected in &mut self.ejected {
            if ejected.velocity != WorldPoint::ZERO {
                ejected.position += ejected.velocity * SECONDS_PER_TICK;
                ejected.velocity = fade(ejected.velocity, EJECTED_KEPT_PER_TICK);
                ejected.position = ejected.position.clamped_into_map(ejected_radius);
            }
        }
        for virus in &mut self.viruses {
            if virus.velocity != WorldPoint::ZERO {
                virus.position += virus.velocity * SECONDS_PER_TICK;
                virus.velocity = fade(virus.velocity, VIRUS_KEPT_PER_TICK);
                virus.position = virus.position.clamped_into_map(virus.radius());
            }
        }
    }
}

fn fade(velocity: WorldPoint, kept: f32) -> WorldPoint {
    let faded = velocity * kept;
    if faded.length_squared() < REST_SPEED_SQUARED {
        WorldPoint::ZERO
    } else {
        faded
    }
}
