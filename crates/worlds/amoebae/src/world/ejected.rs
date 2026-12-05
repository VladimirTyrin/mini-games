use crate::model::{Tick, WorldPoint};

/// A blob of mass thrown by a cell; anyone can eat it, and viruses swallow it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ejected {
    pub(crate) position: WorldPoint,
    pub(crate) velocity: WorldPoint,
    pub(crate) born: Tick,
    pub(crate) removed: bool,
}

impl Ejected {
    pub(crate) fn live_position(&self) -> Option<WorldPoint> {
        (!self.removed).then_some(self.position)
    }
}
