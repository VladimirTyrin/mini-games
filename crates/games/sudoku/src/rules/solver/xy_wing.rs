use crate::rules::CELLS;
use crate::rules::solver::Candidates;
use crate::rules::solver::units::{peers, sees};

impl Candidates {
    /// A pivot with candidates {x, y} sees a pincer {x, z} and a pincer {y, z}: one of the
    /// pincers is z, so every cell seeing both loses z.
    pub(crate) fn xy_wing(&mut self) -> bool {
        for pivot in 0..CELLS {
            let pivot_mask = self.mask(pivot);
            if pivot_mask.count_ones() != 2 {
                continue;
            }
            for &first in peers(pivot) {
                let first = usize::from(first);
                let first_mask = self.mask(first);
                let shared = first_mask & pivot_mask;
                if first_mask.count_ones() != 2 || shared.count_ones() != 1 {
                    continue;
                }
                let z = first_mask & !pivot_mask;
                let wanted = (pivot_mask & !shared) | z;
                for &second in peers(pivot) {
                    let second = usize::from(second);
                    if second == first || self.mask(second) != wanted {
                        continue;
                    }
                    let mut progress = false;
                    for cell in 0..CELLS {
                        if cell != pivot && sees(cell, first) && sees(cell, second) {
                            progress |= self.eliminate(cell, z);
                        }
                    }
                    if progress {
                        return true;
                    }
                }
            }
        }
        false
    }
}
