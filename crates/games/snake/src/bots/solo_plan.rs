use mg_core::{Budget, CoreRng, Game, Slot};

use crate::bots::{ClearingTimes, TimedPaths, candidate_directions, turn_towards};
use crate::game::Snake;
use crate::model::{CellContent, Direction, SeatState};

/// Foods tried, nearest first, before giving up on eating this tick.
const FOODS_TRIED: usize = 3;

/// The move of a snake alone on the field, where only its length counts and nothing can close in
/// on it but its own body. It goes for the nearest food it can eat and still get back to its tail
/// afterwards, played out on a copy of the game. When there is none, it makes for its tail the
/// longest way round: hugging its tail kept its body in the same shape for ever, round food in a
/// pocket of its own making, while going the long way stretches it out and opens such pockets.
/// `None` when no move keeps its tail within reach.
pub(crate) fn solo_move(
    game: &Snake,
    me: Slot,
    seat: &SeatState,
    rng: &mut CoreRng,
    budget: &mut Budget,
) -> Option<Direction> {
    let head = seat.head()?;
    let clearing = ClearingTimes::of(game);
    let paths = TimedPaths::from(game, head, &clearing, budget);
    let mut foods: Vec<(u32, crate::model::Point)> = game
        .food
        .iter()
        .filter_map(|&food| Some((paths.arrival(game, food)?, food)))
        .collect();
    foods.sort_unstable();
    for &(_, food) in foods.iter().take(FOODS_TRIED) {
        let Some(route) = paths.route_to(game, food) else {
            continue;
        };
        if let Some(&first) = route.first()
            && eats_and_reaches_tail(game, me, &route, budget)
        {
            return Some(first);
        }
    }
    let mut longest = None;
    let mut best: Vec<Direction> = Vec::new();
    for direction in candidate_directions(seat) {
        let mut after = game.clone();
        if !moved(&mut after, me, direction, budget) {
            continue;
        }
        let Some(ticks) = ticks_to_tail(&after, me, budget) else {
            continue;
        };
        if longest.is_none_or(|longest| ticks > longest) {
            longest = Some(ticks);
            best.clear();
        }
        if longest == Some(ticks) {
            best.push(direction);
        }
    }
    rng.pick(&best).copied()
}

/// Whether following `route` the snake eats and can then still get onto its tail.
fn eats_and_reaches_tail(game: &Snake, me: Slot, route: &[Direction], budget: &mut Budget) -> bool {
    let Some(score) = game.seat(me).map(|seat| seat.score) else {
        return false;
    };
    let mut copy = game.clone();
    for &direction in route {
        if !moved(&mut copy, me, direction, budget) {
            return false;
        }
        if copy.seat(me).map(|seat| seat.score) != Some(score) {
            return ticks_to_tail(&copy, me, budget).is_some();
        }
    }
    false
}

/// Plays a tick of `game` with the snake moving `direction`: whether it is still alive.
fn moved(game: &mut Snake, me: Slot, direction: Direction, budget: &mut Budget) -> bool {
    if !budget.spend(1) {
        return false;
    }
    let command = game.seat(me).and_then(|seat| turn_towards(seat, direction));
    if let Some(command) = command
        && game.apply_command(me, &command).is_err()
    {
        return false;
    }
    game.step();
    game.seat(me).is_some_and(SeatState::is_alive)
}

/// Ticks until the head can get onto a cell of its own body once that has cleared, from where it
/// can follow its tail for as long as it does not eat; `None` if it cannot.
fn ticks_to_tail(game: &Snake, me: Slot, budget: &mut Budget) -> Option<u32> {
    let head = game.seat(me)?.head()?;
    let clearing = ClearingTimes::of(game);
    let paths = TimedPaths::from(game, head, &clearing, budget);
    paths
        .reached()
        .skip(1)
        .find(|&(index, _)| {
            game.field
                .point_at(index)
                .is_some_and(|cell| game.grid.get(cell) == Some(CellContent::Body(me)))
        })
        .map(|(_, ticks)| ticks)
}
