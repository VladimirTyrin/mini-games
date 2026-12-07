use crate::model::{Mass, PlayerSlot, WorldPoint};
use crate::rules::merge_delay;
use crate::tuning::{
    EJECT_COST, EJECT_INTERVAL_TICKS, EJECT_SPEED, EJECTED_MASS, MAX_EJECTED, MAX_PLAYERS,
    MIN_EJECT_MASS, MIN_SPLIT_MASS, SPLIT_SPEED,
};
use crate::world::{Ejected, World};

const EJECT_SPREAD_RADIANS: f32 = 0.12;

impl World {
    pub(crate) fn apply_actions(&mut self) {
        for index in 0..MAX_PLAYERS {
            let Some(slot) = PlayerSlot::new(index) else {
                continue;
            };
            let now = self.tick;
            let Some(player) = self.player_mut(slot) else {
                continue;
            };
            let split = std::mem::take(&mut player.split_pressed);
            let eject = std::mem::take(&mut player.eject_pressed) && now >= player.next_eject;
            if !player.life.is_alive() {
                continue;
            }
            if eject {
                player.next_eject = now + EJECT_INTERVAL_TICKS;
            }
            let target = player.steering.target();
            if split {
                self.split(slot, target);
            }
            if eject {
                self.eject(slot, target);
            }
        }
    }

    fn split(&mut self, slot: PlayerSlot, target: Option<WorldPoint>) {
        let Some(list) = self.pieces.get(slot.index()).copied() else {
            return;
        };
        let mut pieces = self.live_piece_count(slot);
        for index in list.iter() {
            if pieces >= crate::tuning::MAX_PIECES {
                break;
            }
            let now = self.tick;
            let Some(cell) = self.cells.get_mut(index) else {
                continue;
            };
            if !cell.is_alive() || cell.mass.get() < MIN_SPLIT_MASS {
                continue;
            }
            let half = cell.mass * 0.5;
            let merge_at = now + merge_delay(half);
            cell.mass = half;
            cell.merge_at = merge_at;
            let direction = aim(target, cell.position);
            let position = cell.position;
            self.push_cell(slot, position, direction * SPLIT_SPEED, half, merge_at);
            pieces += 1;
        }
    }

    fn eject(&mut self, slot: PlayerSlot, target: Option<WorldPoint>) {
        let Some(list) = self.pieces.get(slot.index()).copied() else {
            return;
        };
        for index in list.iter() {
            let spread = (self.random_unit() - 0.5) * 2.0 * EJECT_SPREAD_RADIANS;
            let born = self.tick;
            let Some(cell) = self.cells.get_mut(index) else {
                continue;
            };
            if !cell.is_alive() || cell.mass.get() < MIN_EJECT_MASS {
                continue;
            }
            cell.mass = cell.mass - Mass::new(EJECT_COST);
            let toward = aim(target, cell.position);
            let angle = toward.y.atan2(toward.x) + spread;
            let direction = WorldPoint::from_angle(angle);
            let start =
                cell.position + direction * (cell.radius() + Mass::new(EJECTED_MASS).radius());
            let blob = Ejected {
                position: start.clamped_into_map(0.0),
                velocity: direction * EJECT_SPEED,
                born,
                removed: false,
            };
            self.store_ejected(blob);
        }
    }
}

impl World {
    /// Adds a blob, or puts it in place of the oldest one when the storage is full.
    fn store_ejected(&mut self, blob: Ejected) {
        if self.ejected.len() < MAX_EJECTED {
            self.ejected.push(blob);
            return;
        }
        let oldest = self
            .ejected
            .iter_mut()
            .min_by_key(|stored| (!stored.removed, stored.born));
        if let Some(oldest) = oldest {
            *oldest = blob;
        }
    }
}

/// The way from a piece to the target, or to the right when nobody steers.
fn aim(target: Option<WorldPoint>, from: WorldPoint) -> WorldPoint {
    let right = WorldPoint::new(1.0, 0.0);
    target.map_or(right, |target| (target - from).normalized_or(right))
}
