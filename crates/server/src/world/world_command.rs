use mg_protocol::proto;

use super::reply_to::ReplyTo;
use super::world_role::WorldRole;
use crate::ids::{ConnectionId, SessionId};
use crate::outbound::Outbound;

#[derive(Debug)]
pub(crate) enum WorldCommand {
    /// From the hub, which knows the session's identity. Also switches the role of a member, and
    /// is how a member who lost the connection comes back: a resume alone does not bring a
    /// session back into the world (a reloaded page may not want it), so the grace runs out
    /// unless the client asks again.
    Join {
        session: SessionId,
        connection: ConnectionId,
        identity: proto::Identity,
        outbound: Outbound,
        request_id: u32,
        role: WorldRole,
    },
    /// From the hub: the session left the world (answered with `Ack`, after any join it sent
    /// before) or ended (no answer). Through the hub like `Join`, so a leave sent right after a
    /// join is never handled before it.
    Leave {
        session: SessionId,
        reply: Option<ReplyTo>,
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
    /// Answered on the connection that asked, member or not.
    Respawn {
        session: SessionId,
        connection: ConnectionId,
        reply: ReplyTo,
    },
    SetCamera {
        session: SessionId,
        connection: ConnectionId,
        reply: ReplyTo,
        camera: proto::SetWorldCamera,
    },
    Stop,
}
