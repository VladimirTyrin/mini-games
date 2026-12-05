use crate::bots::Character;
use crate::model::{Mass, PlayerSlot, WorldPoint};
use crate::tuning::{
    BOT_THINK_INTERVAL_TICKS, EAT_RATIO, MAP_SIDE, MAX_PLAYERS, MIN_EJECT_MASS, VIRUS_MASS,
};
use crate::view::ViewArea;
use crate::world::{PlayerKind, World};

/// How far beyond touching a threat starts to matter, in its radii.
const CAUTIOUS_THREAT_MARGIN: f32 = 2.5;
const AGGRESSIVE_THREAT_MARGIN: f32 = 1.2;
/// Aggressive bots split onto prey closer than this many of their own radii.
const SPLIT_REACH_RADII: f32 = 4.0;
const FLEE_DISTANCE: f32 = 600.0;
/// Near a wall fleeing turns inwards.
const WALL_MARGIN: f32 = 400.0;
/// How well the shot must line up (cosine) before an aggressive bot feeds a virus.
const FEED_AIM: f32 = 0.92;
const FEED_REACH: f32 = 500.0;

#[derive(Clone, Copy)]
struct Piece {
    position: WorldPoint,
    mass: Mass,
}

#[derive(Clone, Copy)]
struct Seen {
    position: WorldPoint,
    mass: Mass,
    distance: f32,
}

impl World {
    /// Each bot looks around every few ticks (bots take turns, so the work spreads over ticks)
    /// and sets its target and presses like a person would.
    pub(crate) fn think_bots(&mut self) {
        for index in 0..MAX_PLAYERS {
            if !(self.tick.0 + index as u64).is_multiple_of(BOT_THINK_INTERVAL_TICKS) {
                continue;
            }
            let Some(slot) = PlayerSlot::new(index) else {
                continue;
            };
            let Some(player) = self.player(slot) else {
                continue;
            };
            let PlayerKind::Bot(mind) = player.kind else {
                continue;
            };
            if !player.life.is_alive() {
                continue;
            }
            self.think(slot, mind.character, player.view, player.steering.target());
        }
    }

    fn think(
        &mut self,
        slot: PlayerSlot,
        character: Character,
        view: ViewArea,
        old_target: Option<WorldPoint>,
    ) {
        let Some(main) = self.main_piece(slot) else {
            return;
        };
        let pieces = self.live_piece_count(slot);
        let main_radius = main.mass.radius();
        let margin = match character {
            Character::Cautious => CAUTIOUS_THREAT_MARGIN,
            Character::Aggressive => AGGRESSIVE_THREAT_MARGIN,
        };

        let mut flee = WorldPoint::ZERO;
        let mut nearest_threat: Option<Seen> = None;
        let mut best_prey: Option<Seen> = None;
        let mut best_prey_score = 0.0f32;
        self.for_each_cell_in(view, |cell| {
            if cell.owner == slot {
                return;
            }
            let distance = cell.position.distance(main.position);
            let seen = Seen {
                position: cell.position,
                mass: cell.mass,
                distance,
            };
            if cell.mass.outweighs(main.mass) {
                let danger = cell.radius * (1.0 + margin) + main_radius;
                if distance < danger {
                    let away =
                        (main.position - cell.position).normalized_or(WorldPoint::new(1.0, 0.0));
                    flee += away * (1.0 - distance / danger);
                    if nearest_threat.is_none_or(|threat| distance < threat.distance) {
                        nearest_threat = Some(seen);
                    }
                }
            } else if main.mass.outweighs(cell.mass) {
                let score = cell.mass.get() / (distance + main_radius);
                if score > best_prey_score {
                    best_prey_score = score;
                    best_prey = Some(seen);
                }
            }
        });

        // A bot big enough to burst on a virus steers clear of the ones close by, threat or not.
        let mut avoid = WorldPoint::ZERO;
        let mut closest_virus: Option<WorldPoint> = None;
        let bursts = main.mass.get() >= VIRUS_MASS * EAT_RATIO;
        self.for_each_virus_in(view, |virus| {
            let distance = virus.position.distance(main.position);
            if bursts && distance < virus.radius + main_radius * 1.5 {
                avoid += (main.position - virus.position).normalized_or(WorldPoint::new(0.0, 1.0));
            }
            if closest_virus.is_none_or(|closest| distance < closest.distance(main.position)) {
                closest_virus = Some(virus.position);
            }
        });

        if let Some(threat) = nearest_threat {
            if character == Character::Aggressive
                && let Some(virus) = closest_virus
                && self.feed_shot_lines_up(main, virus, threat)
            {
                self.set_target(slot, virus);
                self.press_eject(slot);
                return;
            }
            let away = (flee + avoid * 0.5 + wall_push(main.position))
                .normalized_or(WorldPoint::new(1.0, 0.0));
            self.set_target(slot, main.position + away * FLEE_DISTANCE);
            return;
        }

        if let Some(prey) = best_prey {
            self.set_target(slot, around(main.position, prey.position, avoid));
            let reach = main_radius * SPLIT_REACH_RADII;
            if character == Character::Aggressive
                && pieces == 1
                && (main.mass * 0.5).outweighs(prey.mass)
                && prey.distance > main_radius
                && prey.distance < reach
            {
                self.press_split(slot);
            }
            return;
        }

        if let Some(food) = self.nearest_food(main.position, view.half_side * 0.6) {
            self.set_target(slot, around(main.position, food, avoid));
            return;
        }
        if old_target.is_none_or(|target| target.distance(main.position) < main_radius * 2.0) {
            let wander = self.random_point(WALL_MARGIN);
            self.set_target(slot, wander);
        }
    }

    /// Feeding a virus shoots a new one the way the blobs fly: worth it when the threat is big
    /// enough to burst, lies beyond the virus and the bot can spare the mass.
    fn feed_shot_lines_up(&self, main: Piece, virus: WorldPoint, threat: Seen) -> bool {
        if main.mass.get() < MIN_EJECT_MASS * 2.0 || threat.mass.get() < VIRUS_MASS * EAT_RATIO {
            return false;
        }
        if main.position.distance(virus) > FEED_REACH {
            return false;
        }
        let shot = (virus - main.position).normalized_or(WorldPoint::ZERO);
        let toward_threat = (threat.position - virus).normalized_or(WorldPoint::ZERO);
        shot.dot(toward_threat) > FEED_AIM
    }

    fn main_piece(&self, slot: PlayerSlot) -> Option<Piece> {
        let list = self.pieces.get(slot.index())?;
        list.iter()
            .filter_map(|index| self.cells.get(index))
            .filter(|cell| cell.is_alive())
            .max_by(|a, b| a.mass.get().total_cmp(&b.mass.get()))
            .map(|cell| Piece {
                position: cell.position,
                mass: cell.mass,
            })
    }

    fn nearest_food(&self, from: WorldPoint, reach: f32) -> Option<WorldPoint> {
        let mut nearest: Option<WorldPoint> = None;
        let mut nearest_distance = reach * reach;
        self.food_grid.for_each_near(from, reach, |index| {
            if let Some(food) = self.food.get(index)
                && !food.removed
            {
                let distance = food.position.distance_squared(from);
                if distance < nearest_distance {
                    nearest_distance = distance;
                    nearest = Some(food.position);
                }
            }
        });
        nearest
    }
}

/// `goal`, bent around the viruses `avoid` points away from (zero when there are none): away
/// from them and sideways, so a virus right on the way is passed rather than run from.
fn around(from: WorldPoint, goal: WorldPoint, avoid: WorldPoint) -> WorldPoint {
    if avoid == WorldPoint::ZERO {
        return goal;
    }
    let toward = (goal - from).normalized_or(WorldPoint::ZERO);
    let away = avoid.normalized_or(WorldPoint::ZERO);
    let mut side = WorldPoint::new(-away.y, away.x);
    if side.dot(toward) < 0.0 {
        side = side * -1.0;
    }
    let distance = goal.distance(from).max(FLEE_DISTANCE * 0.5);
    from + (toward + away + side).normalized_or(side) * distance
}

/// Points away from walls the position is close to, stronger the closer it is.
fn wall_push(position: WorldPoint) -> WorldPoint {
    let push = |coordinate: f32| {
        if coordinate < WALL_MARGIN {
            1.0 - coordinate / WALL_MARGIN
        } else if coordinate > MAP_SIDE - WALL_MARGIN {
            -(1.0 - (MAP_SIDE - coordinate) / WALL_MARGIN)
        } else {
            0.0
        }
    };
    WorldPoint::new(push(position.x), push(position.y))
}
