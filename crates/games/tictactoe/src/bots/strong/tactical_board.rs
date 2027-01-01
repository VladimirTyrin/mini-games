use super::failed_attacks::FailedAttacks;
use super::four_attack::{FourAttack, FourLimits};
use super::threat_board::{ThreatBoard, WinningCells};
use crate::bots::side::Side;
use crate::game::TicTacToe;
use crate::model::Mark;

const LIMITS: FourLimits = FourLimits {
    positions: 200,
    fours: 12,
};

/// A position for searches outside this crate: marks come and go, and it tells when play is
/// forced. Cells are row-major indices.
#[derive(Debug)]
pub struct TacticalBoard {
    board: ThreatBoard,
    failed_attacks: FailedAttacks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForcedPlay {
    /// The side to move wins, by a chain of fours at the longest, starting here.
    Win(u16),
    /// Anything else loses at once.
    Block(u16),
    /// The other side completes a line whatever is played.
    Loss,
    Nothing,
}

impl TacticalBoard {
    pub fn new(game: &TicTacToe) -> Self {
        Self {
            board: ThreatBoard::new(game, Mark::X, None),
            failed_attacks: FailedAttacks::new(),
        }
    }

    pub fn place(&mut self, cell: u16, mark: Mark) {
        self.board.place(cell, side_of(mark));
    }

    pub fn take_back(&mut self, cell: u16, mark: Mark) {
        self.board.take_back(cell, side_of(mark));
    }

    pub fn mark_at(&self, cell: u16) -> Option<Mark> {
        self.board.mark_at(cell).map(|side| match side {
            Side::Bot => Mark::X,
            Side::Opponent => Mark::O,
        })
    }

    pub fn is_full(&self) -> bool {
        self.board.is_full()
    }

    pub fn forced_play(&mut self, to_move: Mark) -> ForcedPlay {
        let side = side_of(to_move);
        let win = FourAttack::find(&mut self.board, side, LIMITS, &mut self.failed_attacks);
        if let Some(win) = win {
            return ForcedPlay::Win(win.first_move);
        }
        match self.board.winning_cells(side.other()) {
            WinningCells::None => ForcedPlay::Nothing,
            WinningCells::One(cell) => ForcedPlay::Block(cell),
            WinningCells::Several => ForcedPlay::Loss,
        }
    }
}

fn side_of(mark: Mark) -> Side {
    match mark {
        Mark::X => Side::Bot,
        Mark::O => Side::Opponent,
    }
}
