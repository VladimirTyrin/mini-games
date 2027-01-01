use super::failed_attacks::FailedAttacks;
use super::threat_board::{ThreatBoard, WinningCells};
use crate::bots::side::Side;

/// A win by fours only: every move threatens to complete a line, so each answer is forced and
/// the chain can be followed far deeper than a full search goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FourWin {
    pub(crate) first_move: u16,
    /// Plies from now to the completed line, that one included.
    pub(crate) plies: u32,
}

/// How far a [`FourAttack`] looks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FourLimits {
    pub(crate) positions: u32,
    pub(crate) fours: u32,
}

/// Searches for a [`FourWin`] within [`FourLimits`].
#[derive(Debug)]
pub(crate) struct FourAttack<'a> {
    board: &'a mut ThreatBoard,
    attacker: Side,
    failed: &'a mut FailedAttacks,
    positions_left: u32,
}

impl<'a> FourAttack<'a> {
    /// The attacker is to move. `failed` must only be shared by attacks with the same limits: an
    /// attack that ran into them counts as failed too.
    pub(crate) fn find(
        board: &'a mut ThreatBoard,
        attacker: Side,
        limits: FourLimits,
        failed: &'a mut FailedAttacks,
    ) -> Option<FourWin> {
        FourAttack {
            board,
            attacker,
            failed,
            positions_left: limits.positions,
        }
        .search(limits.fours)
    }

    fn search(&mut self, fours_left: u32) -> Option<FourWin> {
        let attacker = self.attacker;
        let defender = attacker.other();
        if let Some(first_move) = self.board.winning_cell(attacker) {
            return Some(FourWin {
                first_move,
                plies: 1,
            });
        }
        if fours_left == 0 || self.positions_left == 0 || !self.board.can_make_four(attacker) {
            return None;
        }
        let key = self.board.key() ^ attacker.key();
        if self.failed.holds(key, fours_left) {
            return None;
        }
        self.positions_left -= 1;
        let win = match self.board.winning_cells(defender) {
            WinningCells::Several => None,
            // The attack goes on only if the forced block makes a four itself.
            WinningCells::One(cell) => match self.board.winning_cells_after(cell, attacker) {
                WinningCells::None => None,
                WinningCells::Several => Some(FourWin {
                    first_move: cell,
                    plies: 3,
                }),
                WinningCells::One(answer) => self.play_four(cell, answer, fours_left),
            },
            WinningCells::None => self.search_fours(fours_left),
        };
        if win.is_none() {
            self.failed.add(key, fours_left);
        }
        win
    }

    fn search_fours(&mut self, fours_left: u32) -> Option<FourWin> {
        let mut fours = Vec::new();
        for cell in self.board.cells() {
            let threats = self.board.threats(cell, self.attacker);
            if threats.fours() == 0 || !self.board.is_empty_cell(cell) {
                continue;
            }
            match self.board.winning_cells_after(cell, self.attacker) {
                WinningCells::None => {}
                WinningCells::Several => {
                    return Some(FourWin {
                        first_move: cell,
                        plies: 3,
                    });
                }
                WinningCells::One(answer) => fours.push(FourMove {
                    cell,
                    answer,
                    weight: threats.weight(),
                }),
            }
        }
        fours.sort_by_key(|four| std::cmp::Reverse(four.weight));
        fours
            .into_iter()
            .find_map(|four| self.play_four(four.cell, four.answer, fours_left))
    }

    fn play_four(&mut self, cell: u16, answer: u16, fours_left: u32) -> Option<FourWin> {
        let defender = self.attacker.other();
        self.board.place(cell, self.attacker);
        self.board.place(answer, defender);
        let win = self.search(fours_left - 1);
        self.board.take_back(answer, defender);
        self.board.take_back(cell, self.attacker);
        win.map(|win| FourWin {
            first_move: cell,
            plies: win.plies + 2,
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct FourMove {
    cell: u16,
    /// The only cell where the defender stops it.
    answer: u16,
    weight: i32,
}
