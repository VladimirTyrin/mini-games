use super::table_entry::TableEntry;

/// 2^16 entries, about 2 MB, allocated per decision: nothing is held between moves.
const TABLE_BITS: u32 = 16;

/// Positions already searched: the newest result wins a slot.
#[derive(Debug)]
pub(crate) struct PositionTable {
    entries: Vec<Option<TableEntry>>,
}

impl PositionTable {
    pub(crate) fn new() -> Self {
        Self {
            entries: vec![None; 1 << TABLE_BITS],
        }
    }

    pub(crate) fn find(&self, key: u64) -> Option<TableEntry> {
        self.entries
            .get(Self::slot(key))
            .copied()
            .flatten()
            .filter(|entry| entry.key == key)
    }

    pub(crate) fn store(&mut self, entry: TableEntry) {
        if let Some(slot) = self.entries.get_mut(Self::slot(entry.key)) {
            *slot = Some(entry);
        }
    }

    fn slot(key: u64) -> usize {
        (key & ((1 << TABLE_BITS) - 1)) as usize
    }
}
