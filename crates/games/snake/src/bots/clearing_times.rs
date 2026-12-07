use crate::game::Snake;
use crate::settings::DeadSnakeBehavior;

/// When each cell stops being an obstacle, in ticks from now: 0 for a free cell, `k` for the
/// body segment its snake's tail leaves `k` ticks from now, never for the body of a dead snake
/// that stays on the field. A snake that eats keeps its tail a tick longer, which this ignores.
#[derive(Debug)]
pub(crate) struct ClearingTimes {
    ticks: Vec<u32>,
}

impl ClearingTimes {
    pub(crate) fn of(game: &Snake) -> Self {
        let mut ticks = vec![0; game.field.cell_count()];
        let dead_bodies_stay = game.dead_snake_behavior == DeadSnakeBehavior::StayOnField;
        for seat in game
            .seats
            .iter()
            .filter(|seat| seat.is_alive() || dead_bodies_stay)
        {
            let length = u32::try_from(seat.body.len()).unwrap_or(u32::MAX);
            for (from_head, &cell) in (0u32..).zip(&seat.body) {
                let clears_in = if seat.is_alive() {
                    length - from_head
                } else {
                    u32::MAX
                };
                if let Some(tick) = game
                    .field
                    .index_of(cell)
                    .and_then(|index| ticks.get_mut(index))
                {
                    *tick = clears_in;
                }
            }
        }
        Self { ticks }
    }

    pub(crate) fn is_clear(&self, index: usize, at_tick: u32) -> bool {
        self.ticks
            .get(index)
            .is_some_and(|&clears| clears <= at_tick)
    }
}
