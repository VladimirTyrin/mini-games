use mg_protocol::proto;

/// A bot that plays a seat's first moves before the seat's own bot takes over; see
/// [`mg_core::OpeningBot`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BotOpening {
    pub bot: proto::BotKind,
    pub moves: u32,
}
