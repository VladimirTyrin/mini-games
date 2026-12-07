use crate::model::WorldPoint;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Food {
    pub(crate) position: WorldPoint,
    pub(crate) removed: bool,
}

impl Food {
    pub(crate) fn live_position(&self) -> Option<WorldPoint> {
        (!self.removed).then_some(self.position)
    }
}
