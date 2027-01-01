use mg_core::Budget;

use super::failed_attacks::FailedAttacks;
use super::four_attack::{FourAttack, FourLimits};
use super::per_side::PerSide;
use super::position_table::PositionTable;
use super::table_entry::{Bound, TableEntry};
use super::threat_board::{ThreatBoard, WinningCells};
use super::value::Value;
use crate::bots::side::Side;

const MAX_DEPTH: i32 = 40;
/// Forced replies do not use up depth, so the ply needs a limit of its own.
const MAX_PLY: u32 = 80;
/// Moves considered at the root and below it, best-ordered first.
const ROOT_MOVES: usize = 40;
const INNER_MOVES: usize = 12;
/// Limits of the searches for a win by fours: at the root, and in every other position.
const ROOT_FOURS: FourLimits = FourLimits {
    positions: 20_000,
    fours: 30,
};
const INNER_FOURS: FourLimits = FourLimits {
    positions: 60,
    fours: 8,
};
/// Having the move is worth about an open pair.
const TEMPO: i32 = 40;

/// Iterative-deepening alpha-beta (negamax, null windows after the first move). Positions with
/// threats on the board are cut down to the moves that answer them, which loses nothing: any
/// other move loses at once.
#[derive(Debug)]
pub(crate) struct StrongSearch<'a> {
    board: &'a mut ThreatBoard,
    budget: &'a mut Budget,
    charged_work: u64,
    is_out_of_budget: bool,
    table: PositionTable,
    failed_attacks: FailedAttacks,
    /// How often a quiet move refuted a line, by side and cell.
    history: PerSide<Vec<i32>>,
    /// The last moves that refuted a line, by ply.
    killers: Vec<[u16; 2]>,
}

#[derive(Clone, Copy, Debug)]
struct OrderedMove {
    cell: u16,
    order: i32,
    /// Makes or stops a four or a three: never searched shallower than the rest.
    is_sharp: bool,
}

/// What the threats on the board leave the side to move.
#[derive(Debug)]
enum Choice {
    Win(Value),
    Loss(Value),
    Forced(u16),
    Moves(Vec<OrderedMove>),
}

const NO_CELL: u16 = u16::MAX;

impl<'a> StrongSearch<'a> {
    pub(crate) fn new(board: &'a mut ThreatBoard, budget: &'a mut Budget) -> Self {
        let cells = board.cells().len();
        Self {
            board,
            budget,
            charged_work: 0,
            is_out_of_budget: false,
            table: PositionTable::new(),
            failed_attacks: FailedAttacks::new(),
            history: PerSide::new(vec![0; cells], vec![0; cells]),
            killers: vec![[NO_CELL; 2]; MAX_PLY as usize + 2],
        }
    }

    /// `None` when no cell is worth anything to either side.
    pub(crate) fn best_move(mut self) -> Option<u16> {
        // Wins and forced blocks come out of this search at once, whatever the budget.
        let attack = FourAttack::find(self.board, Side::Bot, ROOT_FOURS, &mut FailedAttacks::new());
        if let Some(win) = attack {
            return Some(win.first_move);
        }
        if let WinningCells::One(cell) = self.board.winning_cells(Side::Opponent) {
            return Some(cell);
        }
        let mut moves = self.moves_against(Side::Bot, 0, NO_CELL);
        if moves.is_empty() {
            // Every move loses; make the opponent show it.
            moves = self.all_moves(Side::Bot, 0, NO_CELL);
        }
        moves.truncate(ROOT_MOVES);
        let mut best = moves.first()?.cell;
        if moves.len() == 1 {
            return Some(best);
        }
        for depth in 1..=MAX_DEPTH {
            let mut alpha = -Value::INFINITE;
            let mut best_of_depth = None;
            for (index, root_move) in moves.iter().enumerate() {
                let value = self.search_move(
                    root_move,
                    index,
                    depth,
                    0,
                    Side::Bot,
                    alpha,
                    Value::INFINITE,
                );
                if self.is_out_of_budget {
                    break;
                }
                if value > alpha {
                    alpha = value;
                    best_of_depth = Some(index);
                }
            }
            // The best move of the depth before is searched first, so even an unfinished depth
            // only replaces it with a move found to be better.
            if let Some(index) = best_of_depth {
                if let Some(leader) = moves.get(index) {
                    best = leader.cell;
                }
                if let Some(head) = moves.get_mut(..=index) {
                    head.rotate_right(1);
                }
            }
            if self.is_out_of_budget || alpha.is_decided() {
                break;
            }
        }
        Some(best)
    }

    /// Value of `candidate` for `side`, which makes it at `ply`.
    fn search_move(
        &mut self,
        candidate: &OrderedMove,
        index: usize,
        depth: i32,
        ply: u32,
        side: Side,
        alpha: Value,
        beta: Value,
    ) -> Value {
        self.board.place(candidate.cell, side);
        let other = side.other();
        let value = if index == 0 {
            -self.node(depth - 1, ply + 1, other, -beta, -alpha)
        } else {
            let reduction = if depth < 3 || index < 4 || candidate.is_sharp {
                0
            } else if index < 10 {
                1
            } else {
                2
            };
            let above_alpha = alpha.just_above();
            let mut value = -self.node(depth - 1 - reduction, ply + 1, other, -above_alpha, -alpha);
            if value > alpha && reduction > 0 {
                value = -self.node(depth - 1, ply + 1, other, -above_alpha, -alpha);
            }
            if value > alpha && value < beta {
                value = -self.node(depth - 1, ply + 1, other, -beta, -alpha);
            }
            value
        };
        self.board.take_back(candidate.cell, side);
        value
    }

    /// Value of the position for `side`, which is to move. Meaningless once the budget is out.
    fn node(&mut self, depth: i32, ply: u32, side: Side, mut alpha: Value, beta: Value) -> Value {
        if !self.charge_work() {
            return Value::DRAW;
        }
        let key = self.board.key() ^ side.key();
        let known = self.table.find(key);
        if let Some(entry) = known
            && entry.depth >= depth
        {
            let value = entry.value.counted_from_root(ply);
            match entry.bound {
                Bound::Exact => return value,
                Bound::AtLeast if value >= beta => return value,
                Bound::AtMost if value <= alpha => return value,
                _ => {}
            }
        }
        let table_move = known.map_or(NO_CELL, |entry| entry.best_move);
        let moves = match self.choice(depth, ply, side, table_move) {
            Choice::Win(value) | Choice::Loss(value) => return value,
            Choice::Forced(cell) => {
                self.board.place(cell, side);
                let value = -self.node(depth, ply + 1, side.other(), -beta, -alpha);
                self.board.take_back(cell, side);
                return value;
            }
            Choice::Moves(moves) => moves,
        };
        if self.board.is_full() {
            return Value::DRAW;
        }
        if depth <= 0 || ply >= MAX_PLY || moves.is_empty() {
            return Value::evaluation(self.board.evaluation(side) + TEMPO);
        }

        let window_start = alpha;
        let mut best = -Value::INFINITE;
        let mut best_move = NO_CELL;
        for (index, candidate) in moves.iter().enumerate() {
            let value = self.search_move(candidate, index, depth, ply, side, alpha, beta);
            if self.is_out_of_budget {
                return Value::DRAW;
            }
            if value > best {
                best = value;
                best_move = candidate.cell;
            }
            alpha = alpha.max(value);
            if alpha >= beta {
                self.remember_refutation(candidate.cell, depth, ply, side);
                break;
            }
        }
        self.table.store(TableEntry {
            key,
            value: best.counted_from_position(ply),
            depth,
            bound: if best >= beta {
                Bound::AtLeast
            } else if best > window_start {
                Bound::Exact
            } else {
                Bound::AtMost
            },
            best_move,
        });
        best
    }

    fn choice(&mut self, depth: i32, ply: u32, side: Side, table_move: u16) -> Choice {
        let other = side.other();
        if self.board.can_win_now(side) {
            return Choice::Win(Value::win_at(ply + 1));
        }
        match self.board.winning_cells(other) {
            WinningCells::None => {}
            WinningCells::One(cell) if ply < MAX_PLY => return Choice::Forced(cell),
            WinningCells::One(_) => return Choice::Moves(Vec::new()),
            WinningCells::Several => return Choice::Loss(-Value::win_at(ply + 2)),
        }
        if self.board.can_make_four(side) {
            let win = FourAttack::find(self.board, side, INNER_FOURS, &mut self.failed_attacks);
            if let Some(win) = win {
                return Choice::Win(Value::win_at(ply + win.plies));
            }
        }
        if depth <= 0 && !self.board.can_make_four(other) {
            return Choice::Moves(Vec::new());
        }
        let mut moves = self.moves_against(side, ply, table_move);
        if moves.is_empty() && !self.board.is_full() && self.board.can_make_four(other) {
            // Nothing stops the open four, and no four of ours puts it off.
            return Choice::Loss(-Value::win_at(ply + 4));
        }
        moves.truncate(INNER_MOVES);
        Choice::Moves(moves)
    }

    /// Moves of `side`, best first. When the other side threatens a four with two winning cells,
    /// only the moves that prevent it and our own fours are left; none when nothing helps.
    fn moves_against(&mut self, side: Side, ply: u32, table_move: u16) -> Vec<OrderedMove> {
        let mut moves = self.all_moves(side, ply, table_move);
        let other = side.other();
        if !self.board.can_make_four(other) {
            return moves;
        }
        let mut answers = Vec::new();
        for threat in self.board.cells() {
            if !self.board.is_empty_cell(threat)
                || self.board.threats(threat, other).fours() < 2
                || self.board.winning_cells_after(threat, other) != WinningCells::Several
            {
                continue;
            }
            self.board.cells_against_four(threat, other, &mut answers);
            moves.retain(|candidate| {
                self.board.threats(candidate.cell, side).fours() > 0
                    || answers.contains(&candidate.cell)
            });
        }
        moves
    }

    /// Every empty cell that is worth something to either side, best first.
    fn all_moves(&mut self, side: Side, ply: u32, table_move: u16) -> Vec<OrderedMove> {
        let other = side.other();
        let killers = self
            .killers
            .get(ply as usize)
            .copied()
            .unwrap_or([NO_CELL; 2]);
        let cells = self.board.cells();
        let mut moves: Vec<OrderedMove> = Vec::with_capacity(cells.len());
        for cell in cells {
            if !self.board.is_empty_cell(cell) {
                continue;
            }
            let own = self.board.threats(cell, side);
            let others = self.board.threats(cell, other);
            if own.is_nothing() && others.is_nothing() {
                continue;
            }
            let history = self
                .history
                .of(side)
                .get(usize::from(cell))
                .copied()
                .unwrap_or_default();
            let mut order = own.weight() + others.weight() + history.min(1_000);
            if cell == table_move {
                order = i32::MAX;
            } else if killers.contains(&cell) {
                order += 1_500;
            }
            moves.push(OrderedMove {
                cell,
                order,
                is_sharp: own.fours() > 0
                    || others.fours() > 0
                    || own.threes() > 1
                    || others.threes() > 1,
            });
        }
        // Stable, so equal moves keep the order of their cells and the bot stays deterministic.
        moves.sort_by_key(|candidate| std::cmp::Reverse(candidate.order));
        moves
    }

    fn remember_refutation(&mut self, cell: u16, depth: i32, ply: u32, side: Side) {
        if let Some(history) = self.history.of_mut(side).get_mut(usize::from(cell)) {
            *history += depth * depth;
        }
        if let Some(killers) = self.killers.get_mut(ply as usize)
            && !killers.contains(&cell)
        {
            killers.rotate_right(1);
            if let Some(newest) = killers.first_mut() {
                *newest = cell;
            }
        }
    }

    /// Spends the work done since the last call; `false` once the budget is out, after which
    /// every value is incomplete and must be ignored.
    fn charge_work(&mut self) -> bool {
        if self.is_out_of_budget {
            return false;
        }
        let work_done = self.board.work_done();
        let work = work_done - self.charged_work;
        self.charged_work = work_done;
        self.is_out_of_budget = !self.budget.spend(work);
        !self.is_out_of_budget
    }
}
