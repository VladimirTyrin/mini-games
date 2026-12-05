use crate::model::WorldPoint;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VirusView {
    pub position: WorldPoint,
    pub radius: f32,
}
