use crate::model::Digit;
use crate::rules::CELLS;
use crate::rules::solver::units::{self, peers, unit};

/// All nine digits as a candidate mask.
pub(crate) const ALL_DIGITS: u16 = 0x1ff;

/// A grid being solved: the digits placed so far and, for each empty cell, the digits it may
/// still take (bit `digit - 1`).
#[derive(Clone, Debug)]
pub(crate) struct Candidates {
    digits: [u8; CELLS],
    masks: [u16; CELLS],
}

impl Candidates {
    pub(crate) fn empty() -> Self {
        Self {
            digits: [0; CELLS],
            masks: [ALL_DIGITS; CELLS],
        }
    }

    /// `None` when the clues clash.
    pub(crate) fn from_givens(givens: &[Option<Digit>; CELLS]) -> Option<Self> {
        let mut candidates = Self::empty();
        for (cell, given) in givens.iter().enumerate() {
            if let Some(digit) = given
                && !candidates.place(cell, digit.get())
            {
                return None;
            }
        }
        Some(candidates)
    }

    pub(crate) fn digit(&self, cell: usize) -> u8 {
        self.digits.get(cell).copied().unwrap_or(0)
    }

    pub(crate) fn mask(&self, cell: usize) -> u16 {
        self.masks.get(cell).copied().unwrap_or(0)
    }

    pub(crate) fn digits(&self) -> &[u8; CELLS] {
        &self.digits
    }

    /// Puts `digit` in an empty `cell` and strikes it from the cells it sees; `false` (and no
    /// change) unless it is still a candidate there.
    pub(crate) fn place(&mut self, cell: usize, digit: u8) -> bool {
        let bit = digit_bit(digit);
        if self.digit(cell) != 0 || self.mask(cell) & bit == 0 {
            return false;
        }
        if let (Some(slot), Some(mask)) = (self.digits.get_mut(cell), self.masks.get_mut(cell)) {
            *slot = digit;
            *mask = 0;
        }
        for &peer in peers(cell) {
            if let Some(mask) = self.masks.get_mut(usize::from(peer)) {
                *mask &= !bit;
            }
        }
        true
    }

    /// Strikes `bits` from an empty `cell`; whether anything was struck.
    pub(crate) fn eliminate(&mut self, cell: usize, bits: u16) -> bool {
        match self.masks.get_mut(cell) {
            Some(mask) if *mask & bits != 0 => {
                *mask &= !bits;
                true
            }
            _ => false,
        }
    }

    pub(crate) fn is_solved(&self) -> bool {
        self.digits.iter().all(|digit| *digit != 0)
    }

    /// An empty cell with no candidate left, or a digit with no place left in some house: no
    /// solution follows from here.
    pub(crate) fn is_broken(&self) -> bool {
        let dead_cell = (0..CELLS).any(|cell| self.digit(cell) == 0 && self.mask(cell) == 0);
        dead_cell
            || (0..units::UNITS.len()).any(|house| {
                let mut seen = 0u16;
                for &cell in unit(house) {
                    let cell = usize::from(cell);
                    seen |= self.mask(cell) | digit_bit(self.digit(cell));
                }
                seen != ALL_DIGITS
            })
    }

    /// The digits already placed in `house`, as a mask.
    pub(crate) fn placed_in(&self, house: usize) -> u16 {
        unit(house).iter().fold(0, |placed, &cell| {
            placed | digit_bit(self.digit(usize::from(cell)))
        })
    }

    /// Positions 0..9 within `house` where `bit` is a candidate, as a 9-bit mask.
    pub(crate) fn places_in(&self, house: usize, bit: u16) -> u16 {
        unit(house)
            .iter()
            .enumerate()
            .fold(0, |places, (position, &cell)| {
                if self.mask(usize::from(cell)) & bit != 0 {
                    places | 1 << position
                } else {
                    places
                }
            })
    }
}

/// Bit `digit - 1`; 0 for 0 (an empty cell).
pub(crate) fn digit_bit(digit: u8) -> u16 {
    match digit {
        1..=9 => 1 << (digit - 1),
        _ => 0,
    }
}

/// The digit of a mask's lowest set bit.
pub(crate) fn lowest_digit(mask: u16) -> u8 {
    u8::try_from(mask.trailing_zeros() + 1).unwrap_or(0)
}

/// The cell at `position` (0..9) of `house`.
pub(crate) fn cell_at(house: usize, position: u32) -> usize {
    unit(house)
        .get(position as usize)
        .map_or(0, |cell| usize::from(*cell))
}

/// Set bits of `mask`, lowest first.
pub(crate) fn bits_of(mask: u16) -> impl Iterator<Item = u32> {
    (0..16).filter(move |bit| mask & (1 << bit) != 0)
}
