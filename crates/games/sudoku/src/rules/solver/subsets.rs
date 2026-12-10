use crate::rules::solver::Candidates;
use crate::rules::solver::candidates::{ALL_DIGITS, bits_of, cell_at};
use crate::rules::solver::units::UNITS;

impl Candidates {
    /// `size` cells of a house whose candidates together are `size` digits take those digits,
    /// so the other cells of the house lose them.
    pub(crate) fn naked_subsets(&mut self, size: u32) -> bool {
        let mut progress = false;
        for house in 0..UNITS.len() {
            let masks: [u16; 9] =
                std::array::from_fn(|position| self.mask(cell_at(house, position as u32)));
            let open = positions_where(&masks, |mask| mask != 0);
            let small = positions_where(&masks, |mask| (2..=size).contains(&mask.count_ones()));
            for subset in subsets_of(small, size) {
                let digits = bits_of(subset).fold(0, |digits, position| {
                    digits | masks.get(position as usize).copied().unwrap_or(0)
                });
                if digits.count_ones() != size {
                    continue;
                }
                for position in bits_of(open & !subset) {
                    progress |= self.eliminate(cell_at(house, position), digits);
                }
            }
        }
        progress
    }

    /// `size` digits whose places in a house are `size` cells fill those cells, so the cells
    /// lose every other candidate.
    pub(crate) fn hidden_subsets(&mut self, size: u32) -> bool {
        let mut progress = false;
        for house in 0..UNITS.len() {
            let places: [u16; 9] = std::array::from_fn(|bit| self.places_in(house, 1 << bit));
            let missing = ALL_DIGITS & !self.placed_in(house);
            let few = missing
                & positions_where(&places, |places| (2..=size).contains(&places.count_ones()));
            for digits in subsets_of(few, size) {
                let cells = bits_of(digits).fold(0, |cells, bit| {
                    cells | places.get(bit as usize).copied().unwrap_or(0)
                });
                if cells.count_ones() != size {
                    continue;
                }
                for position in bits_of(cells) {
                    progress |= self.eliminate(cell_at(house, position), ALL_DIGITS & !digits);
                }
            }
        }
        progress
    }
}

/// Bits of the positions 0..9 whose value passes `test`.
pub(crate) fn positions_where(values: &[u16; 9], test: impl Fn(u16) -> bool) -> u16 {
    values
        .iter()
        .enumerate()
        .fold(0, |positions, (position, value)| {
            if test(*value) {
                positions | 1 << position
            } else {
                positions
            }
        })
}

/// Every `size`-bit subset of the 9-bit mask `available`.
pub(crate) fn subsets_of(available: u16, size: u32) -> impl Iterator<Item = u16> {
    (1u16..512).filter(move |subset| subset.count_ones() == size && subset & !available == 0)
}
