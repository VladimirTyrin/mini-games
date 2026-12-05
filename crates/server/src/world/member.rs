use mg_protocol::proto;

use super::member_role::MemberRole;
use super::presence::Presence;

/// A session in the world: a player or a spectator.
#[derive(Debug)]
pub(super) struct Member {
    pub(super) identity: proto::Identity,
    pub(super) role: MemberRole,
    pub(super) presence: Presence,
    /// Refilled every tick: its arrays keep their capacity, so building a snapshot does not
    /// allocate.
    pub(super) snapshot: proto::AmoebaeSnapshot,
    pub(super) encoded: Vec<u8>,
}

impl Member {
    pub(super) fn new(identity: proto::Identity, role: MemberRole, presence: Presence) -> Self {
        Self {
            identity,
            role,
            presence,
            snapshot: proto::AmoebaeSnapshot::default(),
            encoded: Vec::new(),
        }
    }
}
