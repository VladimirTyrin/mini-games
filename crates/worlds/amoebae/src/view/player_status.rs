use crate::model::Mass;
use crate::view::ViewArea;
use crate::world::Life;

/// What a player's own screen shows besides the field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerStatus {
    pub life: Life,
    pub protected: bool,
    pub mass: Mass,
    pub view: ViewArea,
}
