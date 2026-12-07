use crate::model::WorldPoint;

/// Every blob weighs `tuning::EJECTED_MASS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EjectedView {
    pub position: WorldPoint,
}
