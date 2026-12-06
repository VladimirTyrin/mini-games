use mg_protocol::proto;
use prost::bytes::BytesMut;

use super::member_role::MemberRole;
use super::presence::Presence;
use super::snapshot;

/// A session in the world: a player or a spectator.
#[derive(Debug)]
pub(super) struct Member {
    pub(super) identity: proto::Identity,
    pub(super) role: MemberRole,
    pub(super) presence: Presence,
    /// Refilled every tick: its arrays keep their capacity, so building a snapshot does not
    /// allocate.
    pub(super) frame: proto::WorldFrame,
    /// Each frame is split off this buffer; once sent and dropped, its memory comes back here
    /// (`snapshot::encode_frame`).
    pub(super) encoded: BytesMut,
}

impl Member {
    pub(super) fn new(identity: proto::Identity, role: MemberRole, presence: Presence) -> Self {
        Self {
            identity,
            role,
            presence,
            frame: proto::WorldFrame {
                tick: 0,
                place: 0,
                game: Some(proto::world_frame::Game::Amoebae(
                    proto::AmoebaeSnapshot::default(),
                )),
            },
            encoded: BytesMut::with_capacity(snapshot::FRAME_BUFFER_BYTES),
        }
    }
}
