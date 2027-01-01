use mg_core::CoreRng;

use super::cell_threats::CellThreats;
use super::line_patterns::LinePatterns;
use super::line_weights::LineWeights;
use super::line_windows::LineWindows;
use super::per_side::PerSide;
use super::side_threats::SideThreats;
use super::window_worth::WindowWorth;
use crate::bots::side::Side;
use crate::game::TicTacToe;
use crate::model::Mark;

/// Any constant will do: the keys only have to differ.
const KEY_SEED: u64 = 0x7E57_B0A2D;

/// The position with every cell's threats kept up to date as marks come and go, so the search
/// reads wins, fours and the evaluation instead of scanning lines.
#[derive(Debug)]
pub(crate) struct ThreatBoard {
    lines: LineWindows,
    marks: Vec<Option<Side>>,
    empty_cells: usize,
    /// Marks of each side in every window.
    window_marks: Vec<PerSide<u8>>,
    sides: PerSide<SideThreats>,
    worth: WindowWorth,
    /// Evaluates in place of the windows when there are trained weights for this win length.
    patterns: Option<LinePatterns>,
    keys: PerSide<Vec<u64>>,
    key: u64,
    /// Cells visited so far; the search charges its budget with it.
    work_done: u64,
}

impl ThreatBoard {
    /// The side to move has the better chances in the same position: about an open pair.
    const TEMPO: i32 = 40;

    pub(crate) fn new(game: &TicTacToe, bot_mark: Mark, weights: Option<&LineWeights>) -> Self {
        let board = game.board();
        let lines = LineWindows::new(board.dimensions(), game.win_length());
        let cells = board.cells().len();
        let mut rng = CoreRng::new(KEY_SEED);
        let mut keys = || (0..cells).map(|_| rng.next_u64()).collect::<Vec<u64>>();
        let mut threat_board = Self {
            marks: vec![None; cells],
            empty_cells: cells,
            window_marks: vec![PerSide::default(); lines.window_count()],
            sides: PerSide::new(SideThreats::new(cells), SideThreats::new(cells)),
            worth: WindowWorth::new(game.win_length().cells()),
            patterns: weights
                .filter(|_| game.win_length().cells() == LineWeights::WIN_CELLS)
                .map(|weights| LinePatterns::new(board.dimensions(), weights.clone())),
            keys: PerSide::new(keys(), keys()),
            key: 0,
            work_done: 0,
            lines,
        };
        for (cell, mark) in (0_u16..).zip(board.cells()) {
            match mark {
                None => {}
                Some(mark) if *mark == bot_mark => threat_board.place(cell, Side::Bot),
                Some(_) => threat_board.place(cell, Side::Opponent),
            }
        }
        threat_board
    }

    pub(crate) fn place(&mut self, cell: u16, side: Side) {
        if let Some(mark) = self.marks.get_mut(usize::from(cell)) {
            *mark = Some(side);
        }
        self.empty_cells -= 1;
        self.update_windows(cell, side, |marks| marks + 1);
    }

    pub(crate) fn take_back(&mut self, cell: u16, side: Side) {
        if let Some(mark) = self.marks.get_mut(usize::from(cell)) {
            *mark = None;
        }
        self.empty_cells += 1;
        self.update_windows(cell, side, |marks| marks - 1);
    }

    fn update_windows(&mut self, cell: u16, side: Side, change: impl Fn(u8) -> u8) {
        self.key ^= at(self.keys.of(side), usize::from(cell));
        if let Some(patterns) = &mut self.patterns {
            self.work_done += patterns.toggle(cell, side) as u64;
        }
        let other = side.other();
        for &window in self.lines.through(cell) {
            let Some(marks) = self.window_marks.get_mut(usize::from(window)) else {
                continue;
            };
            let old = *marks.of(side);
            let new = change(old);
            *marks.of_mut(side) = new;
            let others = *marks.of(other);
            // A window holding both sides' marks is worth nothing to either, before and after.
            let (changed_side, old, new) = match (others, old, new) {
                (0, old, new) => (side, old, new),
                (others, 0, _) => (other, others, 0),
                (others, _, 0) => (other, 0, others),
                _ => {
                    self.work_done += 1;
                    continue;
                }
            };
            self.work_done += self.worth.win_cells as u64;
            self.sides.of_mut(changed_side).revalue_window(
                self.lines.cells_of(window),
                usize::from(old),
                usize::from(new),
                &self.worth,
            );
        }
    }

    pub(crate) fn key(&self) -> u64 {
        self.key
    }

    pub(crate) fn work_done(&self) -> u64 {
        self.work_done
    }

    pub(crate) fn is_full(&self) -> bool {
        self.empty_cells == 0
    }

    pub(crate) fn is_empty_cell(&self, cell: u16) -> bool {
        self.marks.get(usize::from(cell)) == Some(&None)
    }

    pub(crate) fn mark_at(&self, cell: u16) -> Option<Side> {
        self.marks.get(usize::from(cell)).copied().flatten()
    }

    pub(crate) fn threats(&self, cell: u16, side: Side) -> CellThreats {
        at(&self.sides.of(side).cells, usize::from(cell))
    }

    pub(crate) fn can_win_now(&self, side: Side) -> bool {
        self.sides.of(side).winning_windows > 0
    }

    pub(crate) fn can_make_four(&self, side: Side) -> bool {
        self.sides.of(side).four_windows > 0
    }

    /// How much better `side`, which is to move, stands than the other side.
    pub(crate) fn evaluation(&self, side: Side) -> i32 {
        match &self.patterns {
            Some(patterns) => patterns.value(side),
            None => {
                self.sides.of(side).evaluation - self.sides.of(side.other()).evaluation
                    + Self::TEMPO
            }
        }
    }

    /// Every cell, marked ones included.
    pub(crate) fn cells(&mut self) -> std::ops::Range<u16> {
        self.work_done += self.marks.len() as u64 / 4;
        0..self.marks.len() as u16
    }

    pub(crate) fn winning_cell(&mut self, side: Side) -> Option<u16> {
        if !self.can_win_now(side) {
            return None;
        }
        self.cells()
            .find(|&cell| self.is_empty_cell(cell) && self.threats(cell, side).wins())
    }

    /// The cells where `side` completes a line: none, one that the other side must take, or more
    /// than it can.
    pub(crate) fn winning_cells(&mut self, side: Side) -> WinningCells {
        if !self.can_win_now(side) {
            return WinningCells::None;
        }
        self.work_done += self.marks.len() as u64 / 4;
        let mut found = WinningCells::None;
        for ((cell, mark), threats) in (0_u16..).zip(&self.marks).zip(&self.sides.of(side).cells) {
            if mark.is_none() && threats.wins() {
                found = match found {
                    WinningCells::None => WinningCells::One(cell),
                    _ => return WinningCells::Several,
                };
            }
        }
        found
    }

    /// The first cell that completes a line for `side`.
    pub(crate) fn completing_cell(&self, side: Side) -> Option<u16> {
        (0_u16..)
            .zip(&self.marks)
            .zip(&self.sides.of(side).cells)
            .find(|((_, mark), threats)| mark.is_none() && threats.wins())
            .map(|((cell, _), _)| cell)
    }

    /// Where `side` would complete a line after a mark on the empty `cell`, looking only at the
    /// windows through it.
    pub(crate) fn winning_cells_after(&mut self, cell: u16, side: Side) -> WinningCells {
        self.work_done += self.lines.through(cell).len() as u64;
        let mut found = WinningCells::None;
        for &window in self.lines.through(cell) {
            if !self.is_four_window(window, side) {
                continue;
            }
            let missing = self
                .lines
                .cells_of(window)
                .iter()
                .copied()
                .find(|&other| other != cell && self.is_empty_cell(other));
            found = match (found, missing) {
                (found, None) => found,
                (WinningCells::None, Some(missing)) => WinningCells::One(missing),
                (WinningCells::One(first), Some(missing)) if first == missing => found,
                _ => return WinningCells::Several,
            };
        }
        found
    }

    /// Empty cells of the windows that a mark of `side` on `cell` leaves one short of a line.
    /// Unless the other side takes one of them, that mark keeps all its winning cells.
    pub(crate) fn cells_against_four(&self, cell: u16, side: Side, cells: &mut Vec<u16>) {
        cells.clear();
        for &window in self.lines.through(cell) {
            if self.is_four_window(window, side) {
                cells.extend(
                    self.lines
                        .cells_of(window)
                        .iter()
                        .copied()
                        .filter(|&cell| self.is_empty_cell(cell)),
                );
            }
        }
    }

    fn is_four_window(&self, window: u16, side: Side) -> bool {
        self.window_marks
            .get(usize::from(window))
            .is_some_and(|marks| {
                usize::from(*marks.of(side)) == self.worth.win_cells - 2
                    && *marks.of(side.other()) == 0
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WinningCells {
    None,
    One(u16),
    Several,
}

fn at<T: Copy + Default>(values: &[T], index: usize) -> T {
    values.get(index).copied().unwrap_or_default()
}
