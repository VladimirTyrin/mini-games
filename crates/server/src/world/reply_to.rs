use mg_protocol::proto;

use crate::outbound::Outbound;

/// Where to answer a request the world handles: the connection that sent it.
#[derive(Debug)]
pub(crate) struct ReplyTo {
    pub(crate) request_id: u32,
    pub(crate) outbound: Outbound,
}

impl ReplyTo {
    /// A message sent with request id 0 (fire and forget) gets no answer.
    pub(crate) fn send(&self, message: &proto::ServerMessage) {
        if self.request_id != 0 {
            self.outbound.send(message);
        }
    }
}
