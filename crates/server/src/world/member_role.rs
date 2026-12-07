use mg_amoebae::PlayerSlot;

use super::camera::Camera;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum MemberRole {
    Player(PlayerSlot),
    Spectator(Camera),
}
