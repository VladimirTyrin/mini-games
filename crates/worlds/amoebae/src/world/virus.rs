use crate::model::{Mass, WorldPoint};

#[derive(Clone, Copy, Debug)]
pub(crate) struct Virus {
    pub(crate) position: WorldPoint,
    /// Only a virus just shot by another one moves.
    pub(crate) velocity: WorldPoint,
    pub(crate) mass: Mass,
    pub(crate) feeds: u8,
    pub(crate) removed: bool,
}

impl Virus {
    pub(crate) fn radius(&self) -> f32 {
        self.mass.radius()
    }
}
