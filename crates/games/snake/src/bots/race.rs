use mg_core::{Budget, Slot};

use crate::bots::ClearingTimes;
use crate::game::Snake;
use crate::model::{CellContent, Direction};

const UNREACHED: u8 = u8::MAX;
const CONTESTED: u8 = u8::MAX - 1;

/// The given heads spreading over the field at once, a cell a tick, through cells that are clear
/// by the time they get there (a body segment is passable once its tail has moved past). A cell
/// belongs to whoever reaches it first; one reached by several at the same tick belongs to
/// nobody and is not spread from. With one head it is the room that snake can still get to.
#[derive(Debug)]
pub(crate) struct Race {
    /// Cells won by each seat, by seat index.
    territory: Vec<u32>,
    /// Ticks until the focus seat gets to the nearest food it wins.
    focus_food_ticks: Option<u32>,
}

impl Race {
    /// Claims at most `cell_limit` cells (spending one node a cell), nearest first.
    pub(crate) fn run(
        game: &Snake,
        clearing: &ClearingTimes,
        runners: &[Slot],
        focus: Slot,
        cell_limit: u64,
        budget: &mut Budget,
    ) -> Self {
        let field = game.field;
        let mut territory = vec![0; game.seats.len()];
        let mut focus_food_ticks = None;
        let mut owner = vec![UNREACHED; field.cell_count()];
        let mut reached_at = vec![u32::MAX; field.cell_count()];
        let mut frontier: Vec<usize> = Vec::new();
        for &runner in runners {
            let Some(index) = game
                .seat(runner)
                .and_then(|seat| seat.head())
                .and_then(|head| field.index_of(head))
            else {
                continue;
            };
            if let (Some(cell_owner), Some(cell_tick)) =
                (owner.get_mut(index), reached_at.get_mut(index))
            {
                *cell_owner = runner.get();
                *cell_tick = 0;
                frontier.push(index);
            }
        }
        let mut claimed = 0u64;
        let mut next_frontier = Vec::new();
        let mut tick = 0u32;
        while !frontier.is_empty() && claimed < cell_limit {
            tick += 1;
            for &from in &frontier {
                let Some(&runner) = owner.get(from) else {
                    continue;
                };
                if runner == CONTESTED {
                    continue;
                }
                let Some(point) = field.point_at(from) else {
                    continue;
                };
                for direction in Direction::ALL {
                    let Some(index) = field
                        .neighbour(point, direction)
                        .and_then(|next| field.index_of(next))
                    else {
                        continue;
                    };
                    if !clearing.is_clear(index, tick) {
                        continue;
                    }
                    let (Some(cell_owner), Some(cell_tick)) =
                        (owner.get_mut(index), reached_at.get_mut(index))
                    else {
                        continue;
                    };
                    if *cell_owner == UNREACHED {
                        if claimed >= cell_limit || !budget.spend(1) {
                            break;
                        }
                        claimed += 1;
                        *cell_owner = runner;
                        *cell_tick = tick;
                        next_frontier.push(index);
                        if let Some(won) = territory.get_mut(usize::from(runner)) {
                            *won += 1;
                        }
                    } else if *cell_tick == tick
                        && *cell_owner != runner
                        && *cell_owner != CONTESTED
                    {
                        if let Some(lost) = territory.get_mut(usize::from(*cell_owner)) {
                            *lost -= 1;
                        }
                        *cell_owner = CONTESTED;
                    }
                }
            }
            std::mem::swap(&mut frontier, &mut next_frontier);
            next_frontier.clear();
            if focus_food_ticks.is_none() {
                let focus_found_food = frontier.iter().any(|&index| {
                    owner.get(index) == Some(&focus.get())
                        && field
                            .point_at(index)
                            .is_some_and(|point| game.grid.get(point) == Some(CellContent::Food))
                });
                if focus_found_food {
                    focus_food_ticks = Some(tick);
                }
            }
        }
        Self {
            territory,
            focus_food_ticks,
        }
    }

    pub(crate) fn territory_of(&self, slot: Slot) -> u32 {
        self.territory.get(slot.index()).copied().unwrap_or(0)
    }

    pub(crate) fn focus_food_ticks(&self) -> Option<u32> {
        self.focus_food_ticks
    }
}
