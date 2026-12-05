use crate::tuning::{DECAY_PER_SECOND, DECAY_START_MASS, SECONDS_PER_TICK};
use crate::world::World;

impl World {
    /// Heavy cells shrink slowly, so a giant cannot sit still forever.
    pub(crate) fn decay(&mut self) {
        let kept = 1.0 - DECAY_PER_SECOND * SECONDS_PER_TICK;
        for cell in &mut self.cells {
            if cell.is_alive() && cell.mass.get() > DECAY_START_MASS {
                cell.mass = cell.mass * kept;
            }
        }
    }
}
