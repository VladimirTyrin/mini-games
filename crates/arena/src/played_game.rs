use mg_core::{Outcome, Tick};
use mg_protocol::proto;

use crate::thinking_time::ThinkingTime;

#[derive(Clone, Debug)]
pub struct PlayedGame {
    pub index: u32,
    pub length: Tick,
    /// `None` when the game hit the tick limit.
    pub outcome: Option<Outcome>,
    /// Indices into the run's bots, in slot order.
    pub bots_by_slot: Vec<usize>,
    /// Empty when the run keeps no history.
    pub frames: Vec<proto::TickFrame>,
    /// Equal for games that went the same way, whoever played them.
    pub(crate) fingerprint: u64,
    /// By bot, like the run's bots.
    pub(crate) thinking: Vec<ThinkingTime>,
    pub(crate) replay_written: bool,
}
