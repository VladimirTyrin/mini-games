use crate::tuning::{DECAY_PER_SECOND, DECAY_START_MASS, EJECTED_LIFETIME_TICKS, SECONDS_PER_TICK};
use crate::world::World;

impl World {
    /// Heavy cells shrink slowly, so a giant cannot sit still forever; old blobs dry up.
    pub(crate) fn decay(&mut self) {
        let kept = 1.0 - DECAY_PER_SECOND * SECONDS_PER_TICK;
        for cell in &mut self.cells {
            if cell.is_alive() && cell.mass.get() > DECAY_START_MASS {
                cell.mass = cell.mass * kept;
            }
        }
        let now = self.tick;
        for blob in &mut self.ejected {
            if now.0 >= blob.born.0 + EJECTED_LIFETIME_TICKS {
                blob.removed = true;
            }
        }
    }
}
