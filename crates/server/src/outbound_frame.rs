use axum::body::Bytes;
use axum::extract::ws::{Message, Utf8Bytes};

#[derive(Debug)]
pub(crate) enum OutboundFrame {
    /// A `ServerMessage` in its JSON mapping.
    Text(Utf8Bytes),
    /// An `AmoebaeSnapshot`.
    Binary(Bytes),
}

impl OutboundFrame {
    pub(crate) fn len(&self) -> usize {
        match self {
            OutboundFrame::Text(text) => text.len(),
            OutboundFrame::Binary(bytes) => bytes.len(),
        }
    }

    #[cfg(test)]
    pub(crate) fn as_text(&self) -> Option<&str> {
        match self {
            OutboundFrame::Text(text) => Some(text.as_str()),
            OutboundFrame::Binary(_) => None,
        }
    }

    pub(crate) fn into_message(self) -> Message {
        match self {
            OutboundFrame::Text(text) => Message::Text(text),
            OutboundFrame::Binary(bytes) => Message::Binary(bytes),
        }
    }
}
