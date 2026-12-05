use crate::model::Mass;
use crate::tuning::{
    COVER_SHARE, EJECTED_EDIBLE_AFTER_TICKS, EJECTED_MASS, FOOD_MASS, FOOD_RADIUS,
};
use crate::world::World;

/// Whether a circle of `eater_radius` at distance `distance` swallows one of `victim_radius`:
/// it covers the victim's centre and `COVER_SHARE` of its radius beyond.
pub(crate) fn covers(eater_radius: f32, victim_radius: f32, distance_squared: f32) -> bool {
    let reach = eater_radius - victim_radius * COVER_SHARE;
    reach > 0.0 && distance_squared < reach * reach
}

impl World {
    pub(crate) fn eat_food(&mut self) {
        let World {
            cells,
            food,
            food_grid,
            ..
        } = self;
        for cell in cells.iter_mut() {
            if cell.removed {
                continue;
            }
            let radius = cell.radius();
            let center = cell.position;
            let mut eaten = 0u32;
            food_grid.for_each_near(center, radius, |index| {
                if let Some(pellet) = food.get_mut(index)
                    && !pellet.removed
                    && covers(
                        radius,
                        FOOD_RADIUS,
                        pellet.position.distance_squared(center),
                    )
                {
                    pellet.removed = true;
                    eaten += 1;
                }
            });
            if eaten > 0 {
                cell.mass = (cell.mass + Mass::new(eaten as f32 * FOOD_MASS)).capped();
            }
        }
    }

    pub(crate) fn eat_ejected(&mut self) {
        let now = self.tick;
        let blob_mass = Mass::new(EJECTED_MASS);
        let blob_radius = blob_mass.radius();
        let World {
            cells,
            ejected,
            ejected_grid,
            ..
        } = self;
        for cell in cells.iter_mut() {
            if cell.removed || !cell.mass.outweighs(blob_mass) {
                continue;
            }
            let radius = cell.radius();
            let center = cell.position;
            let mut eaten = 0u32;
            ejected_grid.for_each_near(center, radius, |index| {
                if let Some(blob) = ejected.get_mut(index)
                    && !blob.removed
                    && now.0 >= blob.born.0 + EJECTED_EDIBLE_AFTER_TICKS
                    && covers(radius, blob_radius, blob.position.distance_squared(center))
                {
                    blob.removed = true;
                    eaten += 1;
                }
            });
            if eaten > 0 {
                cell.mass = (cell.mass + blob_mass * eaten as f32).capped();
            }
        }
    }

    /// Cells of different players: the heavier one by `EAT_RATIO` swallows the other once it
    /// covers it. Nobody eats or is eaten under spawn protection.
    pub(crate) fn eat_cells(&mut self) {
        let protected = self.protected_players();
        let World {
            cells, cell_grid, ..
        } = self;
        for eater_index in 0..cells.len() {
            let Some(eater) = cells.get(eater_index).copied() else {
                continue;
            };
            if eater.removed || protected.get(eater.owner.index()).copied().unwrap_or(true) {
                continue;
            }
            let radius = eater.radius();
            let mut mass = eater.mass;
            cell_grid.for_each_near(eater.position, radius, |victim_index| {
                if victim_index == eater_index {
                    return;
                }
                let Some(victim) = cells.get_mut(victim_index) else {
                    return;
                };
                if victim.removed
                    || victim.owner == eater.owner
                    || !mass.outweighs(victim.mass)
                    || protected.get(victim.owner.index()).copied().unwrap_or(true)
                    || !covers(
                        mass.radius(),
                        victim.radius(),
                        victim.position.distance_squared(eater.position),
                    )
                {
                    return;
                }
                victim.removed = true;
                victim.eaten_by = Some(eater.owner);
                mass = (mass + victim.mass).capped();
            });
            if let Some(cell) = cells.get_mut(eater_index) {
                cell.mass = mass;
            }
        }
    }
}
