use tokio::time::Instant;

use crate::ids::ConnectionId;
use crate::outbound::Outbound;

#[derive(Debug)]
pub(super) enum Presence {
    Connected {
        connection: ConnectionId,
        outbound: Outbound,
    },
    /// Lost the connection; a resume before `Timing::world_away_grace` runs out takes the same
    /// cell back.
    Away { since: Instant },
}

impl Presence {
    pub(super) fn outbound(&self) -> Option<&Outbound> {
        match self {
            Presence::Connected { outbound, .. } => Some(outbound),
            Presence::Away { .. } => None,
        }
    }

    pub(super) fn is_connection(&self, connection: ConnectionId) -> bool {
        matches!(self, Presence::Connected { connection: current, .. } if *current == connection)
    }
}
