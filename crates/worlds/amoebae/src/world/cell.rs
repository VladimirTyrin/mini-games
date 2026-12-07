use crate::model::{CellId, Mass, PlayerSlot, Tick, WorldPoint};
use crate::world::CellFate;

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
    pub(crate) fate: CellFate,
}

impl Cell {
    pub(crate) fn radius(&self) -> f32 {
        self.mass.radius()
    }

    pub(crate) fn is_alive(&self) -> bool {
        self.fate == CellFate::Alive
    }

    pub(crate) fn live_position(&self) -> Option<WorldPoint> {
        self.is_alive().then_some(self.position)
    }
}
