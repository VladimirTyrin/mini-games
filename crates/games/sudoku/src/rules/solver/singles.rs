use crate::rules::CELLS;
use crate::rules::solver::Candidates;
use crate::rules::solver::candidates::{ALL_DIGITS, bits_of, cell_at, digit_bit, lowest_digit};
use crate::rules::solver::units::UNITS;

impl Candidates {
    /// Places every cell left with one candidate.
    pub(crate) fn naked_singles(&mut self) -> bool {
        let mut progress = false;
        for cell in 0..CELLS {
            let mask = self.mask(cell);
            if self.digit(cell) == 0 && mask.count_ones() == 1 {
                progress |= self.place(cell, lowest_digit(mask));
            }
        }
        progress
    }

    /// Places every digit that has one place left in some house.
    pub(crate) fn hidden_singles(&mut self) -> bool {
        let mut progress = false;
        for house in 0..UNITS.len() {
            let missing = ALL_DIGITS & !self.placed_in(house);
            for bit in bits_of(missing) {
                let digit = u8::try_from(bit + 1).unwrap_or(0);
                let places = self.places_in(house, digit_bit(digit));
                if places.count_ones() == 1 {
                    progress |= self.place(cell_at(house, places.trailing_zeros()), digit);
                }
            }
        }
        progress
    }
}
