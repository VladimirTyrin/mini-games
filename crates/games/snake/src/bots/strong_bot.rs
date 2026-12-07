use mg_core::{Bot, Budget, CoreRng, Game, Slot};

use crate::bots::{
    ClearingTimes, Race, candidate_directions, claim_when_leading, idle_seat, is_safe, solo_move,
    turn_towards,
};
use crate::game::Snake;
use crate::io::Command;
use crate::model::{Direction, Point, SeatState};

/// Plays each of its moves against every way the nearest rivals may move this tick, on copies of
/// the game, and judges what comes out by a race for the field: every head spreads at once
/// through cells that are free by the time it gets there, and a cell is won by whoever comes
/// first. A move is worth its worst outcome plus a quarter of the average one.
///
/// What it looks for, most important first: staying alive, not being shut into less room than
/// its own length (the pocket another snake is closing, which the careful bot's count of free
/// cells does not see coming), shutting rivals in, then mass: food, the nearest one it gets to
/// first or else the nearest it can reach at all, so it never just circles. Kills and a larger
/// share of the field than the rivals' come after.
#[derive(Debug)]
pub(crate) struct StrongBot;

const WIN: i64 = 1_000_000;
const LOSS: i64 = -1_000_000;
const DRAW: i64 = -400_000;
const KILL: i64 = 5_000;
const SHUT_IN: i64 = 200_000;
const RIVAL_SHUT_IN: i64 = 30_000;
const CELL: i64 = 160;
/// Territory counts up to this many times the snake's length.
const ROOMY: i64 = 3;
const EAT: i64 = 5_000;
/// Per tick nearer to food, counted from the far side of the field.
const FOOD_STEP: i64 = 200;
/// Rivals whose every move is tried; the others keep straight on, or take their first safe way.
const BRANCHING_RIVALS: usize = 2;
const BRANCHING_REACH: u32 = 6;

/// One rival's move this tick: `None` keeps its direction (or takes its queued turn).
type RivalMove = (Slot, Option<Command>);

impl Bot<Snake> for StrongBot {
    fn decide(
        &mut self,
        game: &Snake,
        me: Slot,
        rng: &mut CoreRng,
        budget: &mut Budget,
    ) -> Option<Command> {
        if let Some(claim) = claim_when_leading(game, me) {
            return Some(claim);
        }
        let seat = idle_seat(game, me)?;
        if living_rivals(game, me).next().is_none()
            && let Some(direction) = solo_move(game, me, seat, rng, budget)
        {
            return turn_towards(seat, direction);
        }
        let head = seat.head()?;
        let near = nearest_rivals(game, me, head);
        let usual_moves: Vec<RivalMove> = living_rivals(game, me)
            .filter(|(slot, _)| !near.contains(slot))
            .map(|(slot, rival)| (slot, usual_move(game, slot, rival)))
            .collect();
        let replies = rival_replies(game, &near, &usual_moves);
        let my_moves: Vec<Direction> = candidate_directions(seat).collect();
        let mut evaluations_left = my_moves.len() * replies.len();
        let mut best_score: Option<i64> = None;
        let mut best_directions: Vec<Direction> = Vec::new();
        for direction in my_moves {
            let mut worst = i64::MAX;
            let mut total = 0i64;
            let mut outcomes = 0i64;
            for reply in &replies {
                let allowance =
                    budget.remaining() / u64::try_from(evaluations_left.max(1)).unwrap_or(1);
                evaluations_left = evaluations_left.saturating_sub(1);
                let Some(outcome) = play_tick(game, me, seat, direction, reply) else {
                    continue;
                };
                let score = judge(game, &outcome, me, &near, allowance, budget);
                worst = worst.min(score);
                total += score;
                outcomes += 1;
            }
            if outcomes == 0 {
                continue;
            }
            let score = worst + total / outcomes / 2;
            if best_score.is_none_or(|best| score > best) {
                best_score = Some(score);
                best_directions.clear();
            }
            if best_score == Some(score) {
                best_directions.push(direction);
            }
        }
        // Doomed whatever it does: no command, rather than a pointless turn.
        if best_score.is_none_or(|best| best <= LOSS) {
            return None;
        }
        rng.pick(&best_directions)
            .and_then(|&direction| turn_towards(seat, direction))
    }
}

fn living_rivals(game: &Snake, me: Slot) -> impl Iterator<Item = (Slot, &SeatState)> {
    Slot::all(game.seats.len())
        .zip(&game.seats)
        .filter(move |(slot, seat)| *slot != me && seat.is_alive())
}

/// Up to [`BRANCHING_RIVALS`] living rivals with heads within [`BRANCHING_REACH`], nearest first.
fn nearest_rivals(game: &Snake, me: Slot, head: Point) -> Vec<Slot> {
    let mut near: Vec<(u32, Slot)> = living_rivals(game, me)
        .filter_map(|(slot, rival)| {
            let distance = game.field.distance(head, rival.head()?);
            (distance <= BRANCHING_REACH).then_some((distance, slot))
        })
        .collect();
    near.sort_unstable();
    near.into_iter()
        .take(BRANCHING_RIVALS)
        .map(|(_, slot)| slot)
        .collect()
}

/// A rival's moves worth trying: every safe one, or just its queued turn.
fn rival_options(game: &Snake, slot: Slot, rival: &SeatState) -> Vec<Option<Command>> {
    if !rival.queued_turns.is_empty() {
        return vec![None];
    }
    let safe: Vec<Option<Command>> = candidate_directions(rival)
        .filter(|&direction| is_safe(game, slot, rival, direction))
        .map(|direction| turn_towards(rival, direction))
        .collect();
    if safe.is_empty() { vec![None] } else { safe }
}

fn usual_move(game: &Snake, slot: Slot, rival: &SeatState) -> Option<Command> {
    rival_options(game, slot, rival)
        .into_iter()
        .next()
        .flatten()
}

/// Every combination of the near rivals' options, each with the others' usual moves.
fn rival_replies(game: &Snake, near: &[Slot], usual_moves: &[RivalMove]) -> Vec<Vec<RivalMove>> {
    let mut replies: Vec<Vec<RivalMove>> = vec![usual_moves.to_vec()];
    for &slot in near {
        let Some(rival) = game.seat(slot) else {
            continue;
        };
        let options = rival_options(game, slot, rival);
        replies = replies
            .iter()
            .flat_map(|reply| {
                options.iter().map(move |&option| {
                    let mut extended = reply.clone();
                    extended.push((slot, option));
                    extended
                })
            })
            .collect();
    }
    replies
}

/// The game a tick later, or `None` if a move is refused (it never is for an idle seat).
fn play_tick(
    game: &Snake,
    me: Slot,
    seat: &SeatState,
    direction: Direction,
    reply: &[RivalMove],
) -> Option<Snake> {
    let mut outcome = game.clone();
    if let Some(command) = turn_towards(seat, direction) {
        outcome.apply_command(me, &command).ok()?;
    }
    for (slot, command) in reply {
        if let Some(command) = command {
            outcome.apply_command(*slot, command).ok()?;
        }
    }
    outcome.step();
    Some(outcome)
}

fn judge(
    before: &Snake,
    after: &Snake,
    me: Slot,
    near: &[Slot],
    allowance: u64,
    budget: &mut Budget,
) -> i64 {
    let Some(my_seat) = after.seat(me) else {
        return LOSS;
    };
    if !my_seat.is_alive() {
        return if after.seats.iter().any(SeatState::is_alive) {
            LOSS
        } else {
            DRAW
        };
    }
    if !after.is_running() {
        return WIN;
    }
    let mut score = 0;
    let kills = living_rivals(before, me)
        .filter(|(slot, _)| after.seat(*slot).is_some_and(|rival| !rival.is_alive()))
        .count();
    score += KILL * i64::try_from(kills).unwrap_or(0);

    let clearing = ClearingTimes::of(after);
    let runners: Vec<Slot> = Slot::all(after.seats.len())
        .zip(&after.seats)
        .filter(|(_, seat)| seat.is_alive())
        .map(|(slot, _)| slot)
        .collect();
    let race = Race::run(after, &clearing, &runners, me, allowance / 2, budget);
    let rivals: Vec<Slot> = runners.iter().copied().filter(|&slot| slot != me).collect();
    let rival_territory: i64 = rivals
        .iter()
        .map(|&slot| useful_territory(after, &race, slot))
        .sum();
    let rival_count = i64::try_from(rivals.len()).unwrap_or(1).max(1);
    score += CELL * useful_territory(after, &race, me) - CELL * rival_territory / rival_count;

    let room_share = allowance / 4 / u64::try_from(near.len() + 1).unwrap_or(1);
    score -= shut_in_penalty(after, &clearing, me, SHUT_IN, room_share, budget);
    for &rival in near {
        if after.seat(rival).is_some_and(SeatState::is_alive) {
            score += shut_in_penalty(after, &clearing, rival, RIVAL_SHUT_IN, room_share, budget);
        }
    }

    let horizon = u32::from(after.field.width()) + u32::from(after.field.height());
    let food_closeness = |ticks: u32| i64::from(horizon.saturating_sub(ticks));
    let ate = after.seat(me).map(|seat| seat.score) != before.seat(me).map(|seat| seat.score);
    if ate {
        // Worth more than standing next to food: the food eaten is gone from the copy (the next
        // one has not spawned), and hovering by it must not pay better than eating it.
        score += EAT + FOOD_STEP * food_closeness(0);
    } else if let Some(ticks) = race.focus_food_ticks() {
        score += FOOD_STEP * food_closeness(ticks);
    } else if let Some(ticks) =
        Race::run(after, &clearing, &[me], me, allowance / 4, budget).focus_food_ticks()
    {
        score += FOOD_STEP / 2 * food_closeness(ticks);
    }
    score
}

/// The cells a snake won, counted up to [`ROOMY`] times its length: more room than that does not
/// make it safer, and valuing it made the bot pass food by to keep a larger share of the field.
fn useful_territory(game: &Snake, race: &Race, slot: Slot) -> i64 {
    let length = game.seat(slot).map_or(0, |seat| seat.body.len());
    let cap = i64::try_from(length)
        .unwrap_or(i64::MAX)
        .saturating_mul(ROOMY);
    i64::from(race.territory_of(slot)).min(cap)
}

/// `weight` scaled by how far the room a snake can still get to falls short of its own length:
/// 0 when it has room enough, or when `cell_limit` is too small to tell.
fn shut_in_penalty(
    game: &Snake,
    clearing: &ClearingTimes,
    slot: Slot,
    weight: i64,
    cell_limit: u64,
    budget: &mut Budget,
) -> i64 {
    let Some(length) = game.seat(slot).map(|seat| seat.body.len()) else {
        return 0;
    };
    let length = i64::try_from(length).unwrap_or(i64::MAX);
    let length_cells = u64::try_from(length).unwrap_or(u64::MAX);
    if cell_limit < length_cells {
        return 0;
    }
    let room = Race::run(game, clearing, &[slot], slot, length_cells, budget).territory_of(slot);
    let missing = length.saturating_sub(i64::from(room)).max(0);
    weight * missing / length.max(1)
}
