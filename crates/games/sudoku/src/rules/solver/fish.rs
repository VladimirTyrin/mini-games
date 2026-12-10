use crate::rules::solver::Candidates;
use crate::rules::solver::candidates::{bits_of, cell_at, digit_bit};
use crate::rules::solver::subsets::{positions_where, subsets_of};
use crate::rules::solver::units::{COLUMNS, ROWS};

impl Candidates {
    /// X-Wing (`size` 2) and Swordfish (3): when a digit's places in `size` rows lie in `size`
    /// columns, those columns lose it everywhere else; the same with rows and columns swapped.
    pub(crate) fn fish(&mut self, size: u32) -> bool {
        let mut progress = false;
        for digit in 1..=9u8 {
            let bit = digit_bit(digit);
            for (base, cover) in [(ROWS, COLUMNS), (COLUMNS, ROWS)] {
                // A line's places are positions in it, and a position names a cover line.
                let places: [u16; 9] = std::array::from_fn(|line| self.places_in(base + line, bit));
                let candidates_lines =
                    positions_where(&places, |places| (2..=size).contains(&places.count_ones()));
                for lines in subsets_of(candidates_lines, size) {
                    let covered = bits_of(lines).fold(0, |covered, line| {
                        covered | places.get(line as usize).copied().unwrap_or(0)
                    });
                    if covered.count_ones() != size {
                        continue;
                    }
                    for cover_line in bits_of(covered) {
                        // In a cover line, a position names a base line.
                        for position in bits_of(0x1ff & !lines) {
                            let cell = cell_at(cover + cover_line as usize, position);
                            progress |= self.eliminate(cell, bit);
                        }
                    }
                }
            }
        }
        progress
    }
}
