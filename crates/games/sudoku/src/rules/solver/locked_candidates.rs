use crate::rules::solver::Candidates;
use crate::rules::solver::candidates::{bits_of, cell_at, digit_bit};
use crate::rules::solver::units::{BOXES, COLUMNS, ROWS, box_of, column_of, row_of, unit};

impl Candidates {
    /// Pointing and claiming: when a digit's places in one house all lie in another house, it
    /// goes there, so the rest of that other house loses it.
    pub(crate) fn locked_candidates(&mut self) -> bool {
        let mut progress = false;
        for digit in 1..=9u8 {
            let bit = digit_bit(digit);
            for box_number in 0..9 {
                let house = BOXES + box_number;
                if let Some(row) = self.common_house(house, bit, row_of) {
                    progress |= self.eliminate_outside(ROWS + row, BOXES + box_number, bit);
                }
                if let Some(column) = self.common_house(house, bit, column_of) {
                    progress |= self.eliminate_outside(COLUMNS + column, BOXES + box_number, bit);
                }
            }
            for line in (ROWS..ROWS + 9).chain(COLUMNS..COLUMNS + 9) {
                if let Some(box_number) = self.common_house(line, bit, box_of) {
                    progress |= self.eliminate_outside(BOXES + box_number, line, bit);
                }
            }
        }
        progress
    }

    /// The house, by `house_of`, holding every place of `bit` in `house`; `None` for no places
    /// or for places in several.
    fn common_house(&self, house: usize, bit: u16, house_of: fn(usize) -> usize) -> Option<usize> {
        let mut cells =
            bits_of(self.places_in(house, bit)).map(|position| cell_at(house, position));
        let first = house_of(cells.next()?);
        cells.all(|cell| house_of(cell) == first).then_some(first)
    }

    /// Strikes `bit` from the cells of `target` that are not in `keep`.
    fn eliminate_outside(&mut self, target: usize, keep: usize, bit: u16) -> bool {
        let kept = unit(keep);
        let mut progress = false;
        for &cell in unit(target) {
            if !kept.contains(&cell) {
                progress |= self.eliminate(usize::from(cell), bit);
            }
        }
        progress
    }
}
