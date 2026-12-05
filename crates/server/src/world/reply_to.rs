use crate::outbound::Outbound;

/// Where to answer a request the world handles for the hub.
#[derive(Debug)]
pub(crate) struct ReplyTo {
    pub(crate) request_id: u32,
    pub(crate) outbound: Outbound,
}
