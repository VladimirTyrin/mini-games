use mg_amoebae::tuning::MAP_SIDE;
use mg_amoebae::{PlayerSlot, ViewArea, WorldPoint};
use mg_protocol::proto;

/// A free camera may show from this close...
const MIN_FREE_HALF_SIDE: f32 = 200.0;
/// ...to the whole map with a margin.
const MAX_FREE_HALF_SIDE: f32 = MAP_SIDE * 0.75;

/// What a spectator watches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Camera {
    /// Whoever leads the standings at the moment.
    Leader,
    Follow(PlayerSlot),
    Free(ViewArea),
}

impl Camera {
    /// `None` when the request names neither a slot nor a free camera.
    pub(super) fn parse(request: proto::SetWorldCamera) -> Option<Camera> {
        use proto::set_world_camera::Camera as Wire;
        match request.camera? {
            Wire::FollowSlot(slot) => Some(
                usize::try_from(slot)
                    .ok()
                    .and_then(PlayerSlot::new)
                    .map_or(Camera::Leader, Camera::Follow),
            ),
            Wire::Free(free) => Some(Camera::Free(ViewArea {
                center: WorldPoint::new(
                    (free.center_x as f32).clamp(0.0, MAP_SIDE),
                    (free.center_y as f32).clamp(0.0, MAP_SIDE),
                ),
                half_side: (free.half_side as f32).clamp(MIN_FREE_HALF_SIDE, MAX_FREE_HALF_SIDE),
            })),
        }
    }
}
