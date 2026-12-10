//! Lookup tables for the solver and the generator, built at compile time. Cells are plain
//! `usize` positions 0..81 inside the solver: it is a hot, self-contained algorithm.

use crate::rules::CELLS;

/// The 27 houses: rows 0..9, columns 9..18, boxes 18..27.
pub(crate) const UNITS: [[u8; 9]; 27] = build_units();
/// The 20 cells each cell sees.
pub(crate) const PEERS: [[u8; 20]; CELLS] = build_peers();
pub(crate) const ROWS: usize = 0;
pub(crate) const COLUMNS: usize = 9;
pub(crate) const BOXES: usize = 18;

#[allow(
    clippy::indexing_slicing,
    reason = "evaluated at compile time: an index out of bounds fails the build"
)]
const fn build_units() -> [[u8; 9]; 27] {
    let mut units = [[0u8; 9]; 27];
    let mut unit = 0;
    while unit < 9 {
        let mut place = 0;
        while place < 9 {
            units[ROWS + unit][place] = (unit * 9 + place) as u8;
            units[COLUMNS + unit][place] = (place * 9 + unit) as u8;
            units[BOXES + unit][place] =
                ((unit / 3) * 27 + (unit % 3) * 3 + (place / 3) * 9 + place % 3) as u8;
            place += 1;
        }
        unit += 1;
    }
    units
}

#[allow(
    clippy::indexing_slicing,
    reason = "evaluated at compile time: an index out of bounds fails the build"
)]
const fn build_peers() -> [[u8; 20]; CELLS] {
    let mut peers = [[0u8; 20]; CELLS];
    let mut cell = 0;
    while cell < CELLS {
        let mut found = 0;
        let mut other = 0;
        while other < CELLS {
            let same_row = cell / 9 == other / 9;
            let same_column = cell % 9 == other % 9;
            let same_box = cell / 27 == other / 27 && (cell % 9) / 3 == (other % 9) / 3;
            if other != cell && (same_row || same_column || same_box) {
                peers[cell][found] = other as u8;
                found += 1;
            }
            other += 1;
        }
        cell += 1;
    }
    peers
}

pub(crate) fn unit(unit: usize) -> &'static [u8; 9] {
    UNITS.get(unit).unwrap_or(&[0; 9])
}

pub(crate) fn peers(cell: usize) -> &'static [u8; 20] {
    PEERS.get(cell).unwrap_or(&[0; 20])
}

pub(crate) fn row_of(cell: usize) -> usize {
    cell / 9
}

pub(crate) fn column_of(cell: usize) -> usize {
    cell % 9
}

pub(crate) fn box_of(cell: usize) -> usize {
    cell / 27 * 3 + cell % 9 / 3
}

pub(crate) fn sees(first: usize, second: usize) -> bool {
    first != second
        && (row_of(first) == row_of(second)
            || column_of(first) == column_of(second)
            || box_of(first) == box_of(second))
}
