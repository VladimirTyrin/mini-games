use crate::tuning::MAX_PIECES;

/// Indices into `World::cells` of one player's pieces. Rebuilt whenever the cells are compacted;
/// within a tick an entry may point at a cell no longer alive, which callers skip.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PieceList {
    count: u8,
    cells: [u16; MAX_PIECES],
}

impl PieceList {
    pub(crate) const EMPTY: PieceList = PieceList {
        count: 0,
        cells: [0; MAX_PIECES],
    };

    pub(crate) fn len(&self) -> usize {
        usize::from(self.count)
    }

    /// Ignores a piece beyond `MAX_PIECES`: the rules never create one.
    pub(crate) fn push(&mut self, cell_index: usize) {
        if let (Some(entry), Ok(index)) = (
            self.cells.get_mut(usize::from(self.count)),
            u16::try_from(cell_index),
        ) {
            *entry = index;
            self.count += 1;
        }
    }

    pub(crate) fn is_full(&self) -> bool {
        self.len() >= MAX_PIECES
    }

    /// Keeps the entries `keep` says yes to, in order.
    pub(crate) fn retain(&mut self, keep: impl Fn(usize) -> bool) {
        let mut kept = PieceList::EMPTY;
        for index in self.iter() {
            if keep(index) {
                kept.push(index);
            }
        }
        *self = kept;
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.cells
            .iter()
            .take(self.len())
            .map(|&index| usize::from(index))
    }

    pub(crate) fn get(&self, position: usize) -> Option<usize> {
        if position < self.len() {
            self.cells.get(position).map(|&index| usize::from(index))
        } else {
            None
        }
    }
}
