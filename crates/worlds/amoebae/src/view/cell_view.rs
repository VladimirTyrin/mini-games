use crate::model::{CellId, Mass, PlayerSlot, WorldPoint};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellView {
    pub id: CellId,
    pub owner: PlayerSlot,
    pub position: WorldPoint,
    pub radius: f32,
    pub mass: Mass,
}
