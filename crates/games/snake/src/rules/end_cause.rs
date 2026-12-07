use crate::rules::DeathReason;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EndCause {
    /// The last snake died; simultaneous deaths report the lowest seat's reason.
    LastDeath(DeathReason),
    /// The last snake standing ended the match while alive.
    VictoryClaimed,
}

impl EndCause {
    pub(crate) const fn hash_code(self) -> u8 {
        match self {
            EndCause::LastDeath(reason) => reason.hash_code(),
            EndCause::VictoryClaimed => 100,
        }
    }
}
