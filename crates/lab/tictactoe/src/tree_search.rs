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
#[derive(Debug)]
pub struct TreeSearch<'a> {
    net: &'a Net,
    board: TacticalBoard,
    nodes: Vec<Node>,
}

/// A move at the root with how often the search went into it.
#[derive(Clone, Copy, Debug)]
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

impl<'a> TreeSearch<'a> {
    pub fn new(net: &'a Net, game: &TicTacToe) -> Self {
        Self {
            net,
            board: TacticalBoard::new(game),
            nodes: Vec::new(),
        }
    }

    /// Searches until the budget, one unit a visit, is out. The moves come most visited first. A
    /// forced move comes alone. `noise` makes self-play try what the net would not.
    pub fn run(
        &mut self,
        to_move: Mark,
        budget: &mut Budget,
        noise: Option<&mut CoreRng>,
    ) -> Vec<SearchedMove> {
        if let ForcedPlay::Win(cell) | ForcedPlay::Block(cell) = self.board.forced_play(to_move) {
            return vec![SearchedMove { cell, visits: 1 }];
        }
        let judgement = self.net.judge(&self.board, to_move);
        let mut root = self.open(&judgement);
        if let Some(rng) = noise {
            add_noise(&mut root.edges, rng);
        }
        self.nodes = vec![root];
        while budget.spend(1) {
            self.visit(0, to_move);
        }
        let mut moves: Vec<SearchedMove> = self.nodes[0]
            .edges
            .iter()
            .map(|edge| SearchedMove {
                cell: edge.cell,
                visits: edge.visits,
            })
            .collect();
        moves.sort_by_key(|searched| std::cmp::Reverse(searched.visits));
        moves
    }

    /// Value of the node for `to_move`, after one more visit.
    fn visit(&mut self, node: usize, to_move: Mark) -> f32 {
        let Some(chosen) = self.choose_edge(node) else {
            return self.nodes[node].first_value;
        };
        let edge = &self.nodes[node].edges[chosen];
        let (cell, child) = (edge.cell, edge.child);
        self.board.place(cell, to_move);
        let other = to_move.opponent();
        let value = match child {
            Some(child) => -self.visit(child, other),
            None => {
                let opened = self.open_position(other);
                let value = -opened.first_value;
                self.nodes.push(opened);
                self.nodes[node].edges[chosen].child = Some(self.nodes.len() - 1);
                value
            }
        };
        self.board.take_back(cell, to_move);
        let edge = &mut self.nodes[node].edges[chosen];
        edge.visits += 1;
        edge.value_sum += value;
        value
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

    fn open_position(&mut self, to_move: Mark) -> Node {
        let settled = |first_value| Node {
            first_value,
            edges: Vec::new(),
        };
        match self.board.forced_play(to_move) {
            ForcedPlay::Win(_) => settled(1.0),
            ForcedPlay::Loss => settled(-1.0),
            _ if self.board.is_full() => settled(0.0),
            ForcedPlay::Block(cell) => Node {
                first_value: self.net.judge(&self.board, to_move).value,
                edges: vec![Edge::new(cell, 1.0)],
            },
            ForcedPlay::Nothing => {
                let judgement = self.net.judge(&self.board, to_move);
                self.open(&judgement)
            }
        }
    }

    fn open(&self, judgement: &Judgement) -> Node {
        let mut cells: Vec<u16> = (0..CELLS as u16)
            .filter(|&cell| self.board.mark_at(cell).is_none())
            .collect();
        let logit = |cell: u16| judgement.policy[usize::from(cell)];
        cells.sort_by(|&a, &b| logit(b).total_cmp(&logit(a)));
        cells.truncate(MOVES);
        let highest = cells.first().map_or(0.0, |&cell| logit(cell));
        let total: f32 = cells
            .iter()
            .map(|&cell| (logit(cell) - highest).exp())
            .sum();
        Node {
            first_value: judgement.value,
            edges: cells
                .into_iter()
                .map(|cell| Edge::new(cell, (logit(cell) - highest).exp() / total))
                .collect(),
        }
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
