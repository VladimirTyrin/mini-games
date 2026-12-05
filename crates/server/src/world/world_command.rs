use mg_protocol::proto;

use super::world_role::WorldRole;
use crate::ids::{ConnectionId, SessionId};
use crate::outbound::Outbound;

#[derive(Debug)]
pub(crate) enum WorldCommand {
    /// From the hub, which knows the session's identity. Also switches the role of a member.
    Join {
        session: SessionId,
        connection: ConnectionId,
        identity: proto::Identity,
        outbound: Outbound,
        request_id: u32,
        role: WorldRole,
    },
    /// The session left the world or ended.
    Leave {
        session: SessionId,
        request_id: u32,
    },
    /// The session signed in again (a resume); ignored for sessions outside the world.
    Attach {
        session: SessionId,
        connection: ConnectionId,
        outbound: Outbound,
    },
    Detach {
        session: SessionId,
        connection: ConnectionId,
    },
    /// Straight from the connection, which already rate-limits it.
    Input {
        session: SessionId,
        connection: ConnectionId,
        input: proto::WorldInput,
    },
    Respawn {
        session: SessionId,
        connection: ConnectionId,
        request_id: u32,
    },
    SetCamera {
        session: SessionId,
        connection: ConnectionId,
        request_id: u32,
        camera: proto::SetWorldCamera,
    },
    Stop,
}
