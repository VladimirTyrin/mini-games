use mg_core::Budget;

use crate::bots::ClearingTimes;
use crate::game::Snake;
use crate::model::{Direction, Point};

/// Shortest ways from a head to every cell it can get to, a cell a tick, through cells that are
/// clear by the time it gets there.
#[derive(Debug)]
pub(crate) struct TimedPaths {
    arrival: Vec<u32>,
    /// The direction the way into each reached cell last went.
    entered_by: Vec<Option<Direction>>,
    /// Reached cells in the order they were reached: nearest first.
    reached: Vec<usize>,
}

impl TimedPaths {
    /// Reaches at most as many cells as `budget` allows, a node each.
    pub(crate) fn from(
        game: &Snake,
        head: Point,
        clearing: &ClearingTimes,
        budget: &mut Budget,
    ) -> Self {
        let field = game.field;
        let mut paths = Self {
            arrival: vec![u32::MAX; field.cell_count()],
            entered_by: vec![None; field.cell_count()],
            reached: Vec::new(),
        };
        let Some(start) = field.index_of(head) else {
            return paths;
        };
        if let Some(arrival) = paths.arrival.get_mut(start) {
            *arrival = 0;
        }
        paths.reached.push(start);
        let mut next = 0;
        while let Some(&from) = paths.reached.get(next) {
            next += 1;
            let tick = paths
                .arrival
                .get(from)
                .map_or(u32::MAX, |&tick| tick.saturating_add(1));
            let Some(point) = field.point_at(from) else {
                continue;
            };
            for direction in Direction::ALL {
                let Some(index) = field
                    .neighbour(point, direction)
                    .and_then(|neighbour| field.index_of(neighbour))
                else {
                    continue;
                };
                if paths.arrival.get(index) != Some(&u32::MAX) || !clearing.is_clear(index, tick) {
                    continue;
                }
                if !budget.spend(1) {
                    return paths;
                }
                if let (Some(arrival), Some(entered_by)) = (
                    paths.arrival.get_mut(index),
                    paths.entered_by.get_mut(index),
                ) {
                    *arrival = tick;
                    *entered_by = Some(direction);
                }
                paths.reached.push(index);
            }
        }
        paths
    }

    pub(crate) fn arrival(&self, game: &Snake, cell: Point) -> Option<u32> {
        let index = game.field.index_of(cell)?;
        self.arrival
            .get(index)
            .copied()
            .filter(|&tick| tick != u32::MAX)
    }

    /// The cells reached, nearest first, with the tick each is reached at.
    pub(crate) fn reached(&self) -> impl Iterator<Item = (usize, u32)> + '_ {
        self.reached
            .iter()
            .filter_map(|&index| Some((index, *self.arrival.get(index)?)))
    }

    /// The moves from the head to `cell`, first move first.
    pub(crate) fn route_to(&self, game: &Snake, cell: Point) -> Option<Vec<Direction>> {
        self.arrival(game, cell)?;
        let field = game.field;
        let mut moves = Vec::new();
        let mut at = cell;
        loop {
            let index = field.index_of(at)?;
            let Some(direction) = *self.entered_by.get(index)? else {
                break;
            };
            moves.push(direction);
            at = field.neighbour(at, direction.opposite())?;
        }
        moves.reverse();
        Some(moves)
    }
}
