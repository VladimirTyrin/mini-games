use crate::model::{Mass, WorldPoint};
use crate::rules::eating::covers;
use crate::rules::merge_delay;
use crate::tuning::{
    EJECTED_MASS, MAX_PIECES, MAX_VIRUSES, POP_MIN_PIECE_MASS, POP_SPEED, VIRUS_FEEDS_TO_SHOOT,
    VIRUS_MASS, VIRUS_SHOT_SPEED, VIRUS_SHOTS_PER_TICK,
};
use crate::world::{Virus, World};

impl World {
    /// A cell heavy enough to eat a virus that covers it swallows it and bursts into pieces.
    /// Smaller cells pass under viruses unharmed.
    pub(crate) fn eat_viruses(&mut self) {
        for virus_index in 0..self.viruses.len() {
            let Some(virus) = self.viruses.get(virus_index).copied() else {
                continue;
            };
            if virus.removed {
                continue;
            }
            let virus_radius = virus.radius();
            let mut eater = None;
            let World {
                cells,
                cell_grid,
                largest_radius,
                ..
            } = self;
            cell_grid.for_each_near(virus.position, *largest_radius, |cell_index| {
                if eater.is_some() {
                    return;
                }
                let Some(cell) = cells.get(cell_index) else {
                    return;
                };
                if cell.is_alive()
                    && cell.mass.outweighs(virus.mass)
                    && covers(
                        cell.radius(),
                        virus_radius,
                        cell.position.distance_squared(virus.position),
                    )
                {
                    eater = Some(cell_index);
                }
            });
            if let Some(cell_index) = eater {
                if let Some(eaten) = self.viruses.get_mut(virus_index) {
                    eaten.removed = true;
                }
                self.pop(cell_index, virus.mass);
            }
        }
    }

    fn pop(&mut self, cell_index: usize, virus_mass: Mass) {
        let Some(cell) = self.cells.get(cell_index) else {
            return;
        };
        let owner = cell.owner;
        let mass = (cell.mass + virus_mass).capped();
        let available = MAX_PIECES.saturating_sub(self.live_piece_count(owner));
        let affordable = ((mass.get() / POP_MIN_PIECE_MASS) as usize).saturating_sub(1);
        let new_pieces = available.min(affordable);
        let piece_mass = mass * (1.0 / (new_pieces + 1) as f32);
        let merge_at = self.tick + merge_delay(piece_mass);
        let first_angle = self.random_angle();
        let Some(cell) = self.cells.get_mut(cell_index) else {
            return;
        };
        cell.mass = piece_mass;
        if new_pieces == 0 {
            return;
        }
        cell.merge_at = merge_at;
        let position = cell.position;
        let step = std::f32::consts::TAU / new_pieces as f32;
        for piece in 0..new_pieces {
            let direction = WorldPoint::from_angle(first_angle + step * piece as f32);
            self.push_cell(owner, position, direction * POP_SPEED, piece_mass, merge_at);
        }
    }

    /// Ejected blobs that hit a virus feed it; after `VIRUS_FEEDS_TO_SHOOT` it shoots a new virus
    /// the way the last blob was flying.
    pub(crate) fn feed_viruses(&mut self) {
        let blob_mass = Mass::new(EJECTED_MASS);
        let blob_radius = blob_mass.radius();
        for virus_index in 0..self.viruses.len() {
            let World {
                viruses,
                ejected,
                ejected_grid,
                ..
            } = self;
            let Some(virus) = viruses.get_mut(virus_index) else {
                continue;
            };
            if virus.removed {
                continue;
            }
            let mut shots = [WorldPoint::ZERO; VIRUS_SHOTS_PER_TICK];
            let mut shot_count = 0usize;
            let reach = virus.radius() + blob_radius;
            ejected_grid.for_each_near(virus.position, reach, |blob_index| {
                let Some(blob) = ejected.get_mut(blob_index) else {
                    return;
                };
                if blob.removed || blob.position.distance_squared(virus.position) >= reach * reach {
                    return;
                }
                blob.removed = true;
                virus.feeds += 1;
                virus.mass += blob_mass;
                if virus.feeds >= VIRUS_FEEDS_TO_SHOOT {
                    virus.feeds = 0;
                    virus.mass = Mass::new(VIRUS_MASS);
                    let fallback =
                        (virus.position - blob.position).normalized_or(WorldPoint::new(1.0, 0.0));
                    if let Some(shot) = shots.get_mut(shot_count) {
                        *shot = blob.velocity.normalized_or(fallback);
                        shot_count += 1;
                    }
                }
            });
            let position = virus.position;
            let radius = virus.radius();
            for (number, &direction) in shots.iter().take(shot_count).enumerate() {
                if self.viruses.len() >= MAX_VIRUSES {
                    break;
                }
                // Further out each, so shots of the same tick do not start on each other.
                let start = radius * 2.0 * (number + 1) as f32;
                self.viruses.push(Virus {
                    position: (position + direction * start).clamped_into_map(radius),
                    velocity: direction * VIRUS_SHOT_SPEED,
                    mass: Mass::new(VIRUS_MASS),
                    feeds: 0,
                    removed: false,
                });
            }
        }
    }

    pub(crate) fn spawn_virus(&mut self) {
        if self.viruses.len() >= MAX_VIRUSES {
            return;
        }
        let radius = Mass::new(VIRUS_MASS).radius();
        let position = self.clear_point(radius * 2.0, |_| true);
        self.viruses.push(Virus {
            position,
            velocity: WorldPoint::ZERO,
            mass: Mass::new(VIRUS_MASS),
            feeds: 0,
            removed: false,
        });
    }
}
