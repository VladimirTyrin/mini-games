use mg_core::Slot;

/// Who sits where in one game. The games come in rounds of as many games as there are bots: a
/// round shares one seed, and so its opening and its first player, and the bots move one seat
/// on with every game, so each of them plays the same opening from every side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seating {
    bots: usize,
    shift: usize,
    pub(crate) round: u32,
}

impl Seating {
    pub(crate) fn of_game(index: u32, bots: usize) -> Self {
        let per_round = u32::try_from(bots).unwrap_or(u32::MAX).max(1);
        Self {
            bots,
            shift: (index % per_round) as usize,
            round: index / per_round,
        }
    }

    pub(crate) fn slot_of_bot(self, bot_index: usize) -> Slot {
        Slot::all(self.bots)
            .nth((bot_index + self.shift) % self.bots)
            .unwrap_or(Slot::new(0))
    }

    /// Indices of the bots in slot order.
    pub(crate) fn bots_by_slot(self) -> impl Iterator<Item = usize> {
        (0..self.bots).map(move |slot| (slot + self.bots - self.shift) % self.bots)
    }
}
