use crate::model::{Mass, WorldPoint};
use crate::tuning::{
    FLYING_SPEED, MAX_PLAYERS, MERGE_DELAY_BASE_TICKS, MERGE_DELAY_TICKS_PER_MASS,
};
use crate::world::{CellFate, World};

/// How long a piece of `mass` keeps apart from its siblings after a split.
pub(crate) fn merge_delay(mass: Mass) -> u64 {
    MERGE_DELAY_BASE_TICKS + (mass.get().max(0.0) * MERGE_DELAY_TICKS_PER_MASS) as u64
}

impl World {
    /// One player's pieces push each other apart until they may merge, then the bigger one of a
    /// pair absorbs the other once it covers its centre.
    pub(crate) fn separate_and_merge_pieces(&mut self) {
        let now = self.tick;
        for index in 0..MAX_PLAYERS {
            let Some(list) = self.pieces.get(index).copied() else {
                continue;
            };
            if list.len() < 2 {
                continue;
            }
            for first in 0..list.len() {
                for second in first + 1..list.len() {
                    let (Some(a), Some(b)) = (list.get(first), list.get(second)) else {
                        continue;
                    };
                    let Ok([a, b]) = self.cells.get_disjoint_mut([a, b]) else {
                        continue;
                    };
                    if !a.is_alive() || !b.is_alive() {
                        continue;
                    }
                    let offset = b.position - a.position;
                    let distance = offset.length();
                    let (radius_a, radius_b) = (a.radius(), b.radius());
                    if a.merge_at <= now && b.merge_at <= now {
                        if distance < radius_a.max(radius_b) {
                            let (big, small) = if a.mass >= b.mass { (a, b) } else { (b, a) };
                            big.mass = (big.mass + small.mass).capped();
                            small.fate = CellFate::Merged;
                        }
                        continue;
                    }
                    let flying = FLYING_SPEED * FLYING_SPEED;
                    if a.boost.length_squared() > flying || b.boost.length_squared() > flying {
                        continue;
                    }
                    let overlap = radius_a + radius_b - distance;
                    if overlap <= 0.0 {
                        continue;
                    }
                    let direction = offset.normalized_or(WorldPoint::new(1.0, 0.0));
                    let total = (a.mass + b.mass).get().max(f32::EPSILON);
                    // The lighter piece gives way more.
                    a.position -= direction * (overlap * b.mass.get() / total);
                    b.position += direction * (overlap * a.mass.get() / total);
                    a.position = a.position.clamped_into_map(radius_a);
                    b.position = b.position.clamped_into_map(radius_b);
                }
            }
        }
    }
}
