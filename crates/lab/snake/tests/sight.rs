//! Checks the sight against walking over the field cell by cell.

use mg_core::{CoreRng, Game, GameSettings, PlayerKind, PlayerSpec, Slot, Viewer};
use mg_snake::{
    DeadSnakeBehavior, Direction, Point, Settings, Snake, SnakeView, View, WallCollisionMode,
};
use mg_snake_lab::{SIGHT_SIDE, Sight, Turn};

const REACH: i32 = SIGHT_SIDE as i32 / 2;
const CLEARING: usize = 0;
const OWN_BODY: usize = 1;
const RIVAL_HEAD: usize = 2;
const FOOD: usize = 4;
const FOOD_THAT_WAY: usize = 5;

#[derive(Clone, Copy, Debug)]
struct Table {
    width: u32,
    height: u32,
    walls: WallCollisionMode,
    dead: DeadSnakeBehavior,
}

fn new_game(table: Table, seats: usize) -> Snake {
    let mut raw = Settings::default().to_raw();
    raw.field_width = table.width;
    raw.field_height = table.height;
    raw.wall_collision_mode = table.walls;
    raw.dead_snake_behavior = table.dead;
    raw.max_food_count = 3;
    let players = vec![
        PlayerSpec {
            kind: PlayerKind::Bot
        };
        seats
    ];
    Snake::new(&Settings::parse(raw).unwrap(), &players).unwrap()
}

fn step(view: &View, from: Point, direction: Direction) -> Option<Point> {
    let (x, y) = (i32::from(from.x), i32::from(from.y));
    let (x, y) = match direction {
        Direction::Up => (x, y - 1),
        Direction::Down => (x, y + 1),
        Direction::Left => (x - 1, y),
        Direction::Right => (x + 1, y),
    };
    let (width, height) = (i32::from(view.field_width), i32::from(view.field_height));
    let wraps = view.wall_collision_mode == WallCollisionMode::WrapAround;
    let is_inside = (0..width).contains(&x) && (0..height).contains(&y);
    (wraps || is_inside)
        .then(|| Point::new(x.rem_euclid(width) as u16, y.rem_euclid(height) as u16))
}

/// The cell `ahead` steps ahead of the snake and `right` to its right; `None` beyond a wall.
fn walk(view: &View, me: &SnakeView, ahead: i32, right: i32) -> Option<Point> {
    let mut at = me.body[0];
    for (steps, turn) in [(ahead, Turn::Straight), (right, Turn::Right)] {
        let mut direction = turn.from_heading(me.direction);
        if steps < 0 {
            direction = direction.opposite();
        }
        for _ in 0..steps.abs() {
            at = step(view, at, direction)?;
        }
    }
    Some(at)
}

fn clearing(view: &View, at: Point) -> usize {
    let lies = |snake: &&SnakeView| {
        snake.is_alive() || view.dead_snake_behavior == DeadSnakeBehavior::StayOnField
    };
    view.snakes
        .iter()
        .filter(lies)
        .filter_map(|snake| {
            let behind = snake.body.iter().position(|&part| part == at)?;
            Some(if snake.is_alive() {
                snake.body.len() - behind
            } else {
                255
            })
        })
        .max()
        .unwrap_or(0)
}

fn check(view: &View, slot: Slot) {
    let me = &view.snakes[slot.index()];
    let Some(sight) = Sight::of(view, slot) else {
        assert!(!me.is_alive());
        return;
    };
    let mut food_seen = Vec::new();
    for ahead in -REACH..=REACH {
        for right in -REACH..=REACH {
            let cell = ((REACH - ahead) * SIGHT_SIDE as i32 + REACH + right) as usize;
            let plane =
                |plane: usize| usize::from(sight.cells[plane * SIGHT_SIDE * SIGHT_SIDE + cell]);
            let Some(at) = walk(view, me, ahead, right) else {
                assert_eq!(plane(CLEARING), 255, "a wall {ahead} ahead, {right} right");
                continue;
            };
            assert_eq!(plane(CLEARING), clearing(view, at), "{at:?}");
            assert_eq!(plane(OWN_BODY) == 1, me.body.contains(&at), "{at:?}");
            let is_rival_head = view
                .snakes
                .iter()
                .any(|snake| snake.slot != slot && snake.is_alive() && snake.body[0] == at);
            assert_eq!(plane(RIVAL_HEAD) == 1, is_rival_head, "{at:?}");
            assert_eq!(plane(FOOD) == 1, view.food.contains(&at), "{at:?}");
            if plane(FOOD) == 1 {
                food_seen.push(at);
            }
        }
    }
    let hints = &sight.cells[FOOD_THAT_WAY * SIGHT_SIDE * SIGHT_SIDE..];
    let has_far_food = view.food.iter().any(|food| !food_seen.contains(food));
    assert_eq!(hints.contains(&1), has_far_food);
}

/// Random turns, away from what kills at once.
fn play_randomly(table: Table, seed: u64) -> usize {
    let mut rng = CoreRng::new(seed);
    let mut game = new_game(table, 3);
    let mut looks = 0;
    for _ in 0..150 {
        let view = game.view(Viewer::Spectator);
        if view.end.is_some() {
            break;
        }
        for slot in Slot::all(3) {
            check(&view, slot);
            looks += 1;
            let snake = &view.snakes[slot.index()];
            if !snake.is_alive() {
                continue;
            }
            let mut turns = Turn::ALL;
            rng.shuffle(&mut turns);
            let is_free = |turn: &Turn| {
                step(&view, snake.body[0], turn.from_heading(snake.direction))
                    .is_some_and(|at| clearing(&view, at) <= 1)
            };
            let turn = turns.into_iter().find(is_free).unwrap_or(Turn::Straight);
            if let Some(command) = turn.command(snake.direction) {
                assert_eq!(Turn::of_command(Some(&command), snake.direction), turn);
                game.apply_command(slot, &command).unwrap();
            }
        }
        for event in game.roll_world(&mut rng) {
            game.apply_world(&event).unwrap();
        }
        game.step();
    }
    looks
}

#[test]
fn a_snake_sees_the_field_around_it() {
    let mut looks = 0;
    for (seed, walls) in [WallCollisionMode::WrapAround, WallCollisionMode::Death]
        .into_iter()
        .cycle()
        .take(12)
        .enumerate()
    {
        let dead = if seed % 4 < 2 {
            DeadSnakeBehavior::Disappear
        } else {
            DeadSnakeBehavior::StayOnField
        };
        for (width, height) in [(15, 15), (10, 34), (40, 12)] {
            let table = Table {
                width,
                height,
                walls,
                dead,
            };
            looks += play_randomly(table, seed as u64);
        }
    }
    assert!(looks > 2_000, "only {looks} looks");
}
