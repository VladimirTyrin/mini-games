use mg_core::Slot;

use crate::rules::EndCause;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GameEnd {
    pub cause: EndCause,
    /// Seats with the best total (score plus [`crate::SURVIVAL_BONUS`] for the last snake
    /// standing), dead or alive. Empty for a draw (every seat on the best total) and for solo
    /// matches.
    pub winners: Vec<Slot>,
}
