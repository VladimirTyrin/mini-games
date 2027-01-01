/// What a side gains by a mark on an empty cell, summed over the windows through it that the
/// other side has no mark in. Packed into one word, so that a move updates a cell with a single
/// addition per window: three counters of up to 80 windows (four directions, 20 cells) above a
/// 40-bit sum.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CellThreats(u64);

impl CellThreats {
    const WINS: u32 = 56;
    const FOURS: u32 = 48;
    const THREES: u32 = 40;

    /// What one window with `marks` marks of the side gives to its empty cells.
    pub(crate) fn of_window(marks: usize, win_cells: usize) -> Self {
        if marks == 0 || marks >= win_cells {
            return Self::default();
        }
        let missing = win_cells - marks;
        let weight: u64 = match missing {
            1 => 20_000,
            2 => 1_200,
            3 => 180,
            4 => 24,
            _ => 3,
        };
        let counter = match missing {
            1 => 1 << Self::WINS,
            2 => 1 << Self::FOURS,
            3 => 1 << Self::THREES,
            _ => 0,
        };
        Self(counter + weight)
    }

    /// The marked cell completes a line.
    pub(crate) fn wins(self) -> bool {
        self.0 >> Self::WINS != 0
    }

    /// Windows that the marked cell leaves one mark short of a line ("a four" when five win).
    pub(crate) fn fours(self) -> u32 {
        ((self.0 >> Self::FOURS) & 0xFF) as u32
    }

    /// Windows that the marked cell leaves two marks short of a line.
    pub(crate) fn threes(self) -> u32 {
        ((self.0 >> Self::THREES) & 0xFF) as u32
    }

    pub(crate) fn weight(self) -> i32 {
        (self.0 & 0x7FFF_FFFF) as i32
    }

    pub(crate) fn is_nothing(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn replace(&mut self, old: CellThreats, new: CellThreats) {
        self.0 = self.0.wrapping_sub(old.0).wrapping_add(new.0);
    }
}
