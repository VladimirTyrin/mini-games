use crate::model::{CellId, Mass, PlayerSlot, Tick, WorldPoint};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Cell {
    pub(crate) id: CellId,
    pub(crate) owner: PlayerSlot,
    pub(crate) position: WorldPoint,
    /// Velocity from a split or a pop, fading every tick; added to the steered movement.
    pub(crate) boost: WorldPoint,
    pub(crate) mass: Mass,
    /// Until then the cell pushes its own pieces away instead of merging with them.
    pub(crate) merge_at: Tick,
    /// Eaten or merged during this tick; dropped when the tick ends.
    pub(crate) removed: bool,
    pub(crate) eaten_by: Option<PlayerSlot>,
}

impl Cell {
    pub(crate) fn radius(&self) -> f32 {
        self.mass.radius()
    }

    pub(crate) fn live_position(&self) -> Option<WorldPoint> {
        (!self.removed).then_some(self.position)
    }
}
