use crate::model::WorldPoint;

/// What a player's pieces swim to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Steering {
    Toward(WorldPoint),
    /// Nobody steers (a person who lost the connection): pieces only drift and push apart.
    Idle,
}

impl Steering {
    pub(crate) fn target(self) -> Option<WorldPoint> {
        match self {
            Steering::Toward(target) => Some(target),
            Steering::Idle => None,
        }
    }
}
