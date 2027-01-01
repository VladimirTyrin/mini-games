const TABLE_BITS: u32 = 15;

/// Positions where an attack by fours was searched and found nothing, so the next depths of the
/// main search do not repeat it. The newest position wins a slot.
#[derive(Debug)]
pub(crate) struct FailedAttacks {
    entries: Vec<FailedAttack>,
}

#[derive(Clone, Copy, Debug, Default)]
struct FailedAttack {
    key: u64,
    fours: u32,
}

impl FailedAttacks {
    pub(crate) fn new() -> Self {
        Self {
            entries: vec![FailedAttack::default(); 1 << TABLE_BITS],
        }
    }

    /// Whether an attack of at least `fours` fours failed there.
    pub(crate) fn holds(&self, key: u64, fours: u32) -> bool {
        self.entries
            .get(Self::slot(key))
            .is_some_and(|entry| entry.key == key && entry.fours >= fours)
    }

    pub(crate) fn add(&mut self, key: u64, fours: u32) {
        if let Some(entry) = self.entries.get_mut(Self::slot(key)) {
            *entry = FailedAttack { key, fours };
        }
    }

    fn slot(key: u64) -> usize {
        (key & ((1 << TABLE_BITS) - 1)) as usize
    }
}
