use mg_core::{Budget, CoreRng};
use mg_tictactoe::{ForcedPlay, Mark, TacticalBoard, TicTacToe};

use crate::CELLS;
use crate::net::{Judgement, Net};

/// Weight of the net's first impression against what the search has found.
const EXPLORATION: f32 = 1.6;
/// A move not tried yet is taken to be this much worse than its position.
const UNTRIED_PENALTY: f32 = 0.2;
/// Only the moves the net likes best are searched.
const MOVES: usize = 32;
/// Share of the root's priors that noise takes in self-play.
const NOISE: f32 = 0.25;

/// Monte Carlo tree search guided by a net, as in AlphaZero (PUCT). Forced play is not left to
/// the net: a chain of fours found settles a position, and a forced block is its only move.
///
/// The search stops whenever it needs the net's judgement, so many games can be judged at once:
/// [`begin`](Self::begin), then [`visit`](Self::visit) as often as wanted, and
/// [`resume`](Self::resume) after each of them that waits. [`run`](Self::run) does all of it.
#[derive(Debug)]
pub struct TreeSearch {
    /// The root, or the position waiting for its judgement.
    board: TacticalBoard,
    root_to_move: Mark,
    nodes: Vec<Node>,
    /// From the root to the position waiting.
    path: Vec<PathStep>,
    /// The only move of the position waiting, where play is forced.
    forced_block: Option<u16>,
}

#[derive(Clone, Copy, Debug)]
struct PathStep {
    node: usize,
    edge: usize,
    cell: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beginning {
    /// There is nothing to search for.
    Forced(SearchedMove),
    NeedsJudgement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visit {
    Done,
    /// Done after [`TreeSearch::resume`].
    NeedsJudgement,
}

/// A move at the root with how often the search went into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchedMove {
    pub cell: u16,
    pub visits: u32,
}

#[derive(Debug)]
struct Node {
    /// For the side to move there.
    first_value: f32,
    /// Empty when the position is settled: `first_value` is then final.
    edges: Vec<Edge>,
}

#[derive(Debug)]
struct Edge {
    cell: u16,
    prior: f32,
    visits: u32,
    /// Sum over the visits, for the side making the move.
    value_sum: f32,
    child: Option<usize>,
}

impl TreeSearch {
    pub fn new(game: &TicTacToe, to_move: Mark) -> Self {
        Self {
            board: TacticalBoard::new(game),
            root_to_move: to_move,
            nodes: Vec::new(),
            path: Vec::new(),
            forced_block: None,
        }
    }

    /// Searches until the budget, one unit a visit, is out. The moves come most visited first. A
    /// forced move comes alone.
    pub fn run(&mut self, net: &Net, budget: &mut Budget) -> Vec<SearchedMove> {
        if let Beginning::Forced(forced) = self.begin() {
            return vec![forced];
        }
        self.resume(&net.judge(&self.board, self.to_move()));
        while budget.spend(1) {
            if self.visit() == Visit::NeedsJudgement {
                self.resume(&net.judge(&self.board, self.to_move()));
            }
        }
        self.moves()
    }

    pub fn begin(&mut self) -> Beginning {
        match self.board.forced_play(self.root_to_move) {
            ForcedPlay::Win(cell) | ForcedPlay::Block(cell) => {
                Beginning::Forced(SearchedMove { cell, visits: 1 })
            }
            ForcedPlay::Loss | ForcedPlay::Nothing => Beginning::NeedsJudgement,
        }
    }

    /// The position to judge, for [`to_move`](Self::to_move).
    pub fn board(&self) -> &TacticalBoard {
        &self.board
    }

    pub fn to_move(&self) -> Mark {
        if self.path.len().is_multiple_of(2) {
            self.root_to_move
        } else {
            self.root_to_move.opponent()
        }
    }

    /// Goes down the tree to a position it has not seen, or one that is settled.
    pub fn visit(&mut self) -> Visit {
        let mut node = 0;
        loop {
            let Some(chosen) = self.choose_edge(node) else {
                self.back_up(self.nodes[node].first_value);
                return Visit::Done;
            };
            let edge = &self.nodes[node].edges[chosen];
            let (cell, child) = (edge.cell, edge.child);
            self.board.place(cell, self.to_move());
            self.path.push(PathStep {
                node,
                edge: chosen,
                cell,
            });
            match child {
                Some(child) => node = child,
                None => break,
            }
        }
        let settled_value = match self.board.forced_play(self.to_move()) {
            ForcedPlay::Win(_) => 1.0,
            ForcedPlay::Loss => -1.0,
            _ if self.board.is_full() => 0.0,
            ForcedPlay::Block(cell) => {
                self.forced_block = Some(cell);
                return Visit::NeedsJudgement;
            }
            ForcedPlay::Nothing => return Visit::NeedsJudgement,
        };
        self.add(Node {
            first_value: settled_value,
            edges: Vec::new(),
        });
        Visit::Done
    }

    /// Takes the judgement of [`board`](Self::board) and goes back to the root.
    pub fn resume(&mut self, judgement: &Judgement) {
        let edges = match self.forced_block.take() {
            Some(cell) => vec![Edge::new(cell, 1.0)],
            None => self.promising_edges(&judgement.policy),
        };
        self.add(Node {
            first_value: judgement.value,
            edges,
        });
    }

    /// The moves, most visited first.
    pub fn moves(&self) -> Vec<SearchedMove> {
        let mut moves: Vec<SearchedMove> = self
            .nodes
            .first()
            .into_iter()
            .flat_map(|root| &root.edges)
            .map(|edge| SearchedMove {
                cell: edge.cell,
                visits: edge.visits,
            })
            .collect();
        moves.sort_by_key(|searched| std::cmp::Reverse(searched.visits));
        moves
    }

    /// Makes self-play try what the net would not. For the root, once it is judged.
    pub fn add_noise(&mut self, rng: &mut CoreRng) {
        if let Some(root) = self.nodes.first_mut() {
            add_noise(&mut root.edges, rng);
        }
    }

    /// Adds the position at the end of the path.
    fn add(&mut self, node: Node) {
        let value = node.first_value;
        if let Some(step) = self.path.last() {
            self.nodes[step.node].edges[step.edge].child = Some(self.nodes.len());
        }
        self.nodes.push(node);
        self.back_up(value);
    }

    /// `value` is for the side to move at the end of the path.
    fn back_up(&mut self, mut value: f32) {
        while let Some(step) = self.path.pop() {
            value = -value;
            self.board.take_back(step.cell, self.to_move());
            let edge = &mut self.nodes[step.node].edges[step.edge];
            edge.visits += 1;
            edge.value_sum += value;
        }
    }

    fn choose_edge(&self, node: usize) -> Option<usize> {
        let node = &self.nodes[node];
        let visits: u32 = node.edges.iter().map(|edge| edge.visits).sum();
        let value_sum: f32 = node.edges.iter().map(|edge| edge.value_sum).sum();
        let untried = (node.first_value + value_sum) / (visits + 1) as f32 - UNTRIED_PENALTY;
        let spread = EXPLORATION * ((visits + 1) as f32).sqrt();
        let score = |edge: &Edge| {
            let value = if edge.visits == 0 {
                untried
            } else {
                edge.value_sum / edge.visits as f32
            };
            value + spread * edge.prior / (1 + edge.visits) as f32
        };
        node.edges
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| score(a).total_cmp(&score(b)))
            .map(|(index, _)| index)
    }

    fn promising_edges(&self, policy: &[f32]) -> Vec<Edge> {
        let mut cells: Vec<u16> = (0..CELLS as u16)
            .filter(|&cell| self.board.mark_at(cell).is_none())
            .collect();
        let logit = |cell: u16| policy[usize::from(cell)];
        cells.sort_by(|&a, &b| logit(b).total_cmp(&logit(a)));
        cells.truncate(MOVES);
        let highest = cells.first().map_or(0.0, |&cell| logit(cell));
        let total: f32 = cells
            .iter()
            .map(|&cell| (logit(cell) - highest).exp())
            .sum();
        cells
            .into_iter()
            .map(|cell| Edge::new(cell, (logit(cell) - highest).exp() / total))
            .collect()
    }
}

impl Edge {
    fn new(cell: u16, prior: f32) -> Self {
        Self {
            cell,
            prior,
            visits: 0,
            value_sum: 0.0,
            child: None,
        }
    }
}

/// Spiky like AlphaZero's Dirichlet noise: cubes of exponential variables put most of it on a
/// few moves.
fn add_noise(edges: &mut [Edge], rng: &mut CoreRng) {
    let spikes: Vec<f32> = edges
        .iter()
        .map(|_| {
            let uniform = (rng.next_u32() as f32 + 1.0) / (u32::MAX as f32 + 2.0);
            (-uniform.ln()).powi(3)
        })
        .collect();
    let total: f32 = spikes.iter().sum();
    for (edge, spike) in edges.iter_mut().zip(spikes) {
        edge.prior = (1.0 - NOISE) * edge.prior + NOISE * spike / total;
    }
}
