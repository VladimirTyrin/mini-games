use crate::model::PlayerSlot;

/// What happened since the events were last cleared, for the server to pass on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldEvent {
    /// A person who joined or a bot the world added; the slot may have had another occupant
    /// before.
    PlayerJoined {
        slot: PlayerSlot,
    },
    PlayerLeft {
        slot: PlayerSlot,
    },
    /// The player's last piece was eaten; `eaten_by` is `None` only if no eater was recorded.
    Died {
        victim: PlayerSlot,
        eaten_by: Option<PlayerSlot>,
    },
}
