use crate::model::WorldPoint;
use crate::tuning::{MAP_SIDE, SNAPSHOT_MARGIN_SHARE};

/// A square of the world: what a player's screen fits along its longer side. A screen of any
/// shape sees at most this square, so the server needs no screen sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewArea {
    pub center: WorldPoint,
    pub half_side: f32,
}

impl ViewArea {
    /// What a snapshot covers: the view and a margin around it.
    pub fn snapshot_area(self) -> ViewArea {
        ViewArea {
            center: self.center,
            half_side: self.half_side * (1.0 + SNAPSHOT_MARGIN_SHARE),
        }
    }

    /// Whether a circle overlaps the square.
    pub fn touches(self, position: WorldPoint, radius: f32) -> bool {
        let reach = self.half_side + radius;
        (position.x - self.center.x).abs() <= reach && (position.y - self.center.y).abs() <= reach
    }
}

impl Default for ViewArea {
    fn default() -> Self {
        ViewArea {
            center: WorldPoint::new(MAP_SIDE * 0.5, MAP_SIDE * 0.5),
            half_side: crate::tuning::VIEW_BASE,
        }
    }
}
