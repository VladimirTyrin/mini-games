use crate::model::WorldPoint;

/// Every pellet has `tuning::FOOD_RADIUS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoodView {
    pub position: WorldPoint,
}
