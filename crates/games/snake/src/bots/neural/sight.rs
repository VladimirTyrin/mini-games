use mg_core::Slot;

use crate::model::{Direction, Point};
use crate::settings::{DeadSnakeBehavior, WallCollisionMode};
use crate::view::{SnakeView, View};

/// The snake sees a square of this side, its head in the middle.
pub const SIGHT_SIDE: usize = 21;
/// A byte per cell in each.
pub const PLANES: usize = 6;
pub const SIGHT_BYTES: usize = PLANES * SIGHT_SIDE * SIGHT_SIDE;
/// What does not belong to a cell: lengths, scores, rivals.
pub const NUMBERS: usize = 8;

const REACH: i32 = SIGHT_SIDE as i32 / 2;
/// The field as one snake sees it, turned so that it heads up. The square is the same whatever
/// the field's size; on a small field without walls the same cell shows up more than once, as it
/// does to a snake that goes round.
#[derive(Clone, Debug)]
pub struct Sight {
    pub cells: Box<[u8; SIGHT_BYTES]>,
    /// In [`Sight::ONE`]s; roughly between -1 and 1 each.
    pub numbers: [i32; NUMBERS],
}

#[derive(Clone, Copy, Debug)]
enum Plane {
    /// In how many ticks the cell is free of a body: 0 when it is now.
    Clearing,
    /// Of those, the snake's own.
    OwnBody,
    RivalHead,
    /// How many rivals' heads may be here next tick.
    Contested,
    Food,
    /// Food too far to see, at the edge of the sight nearest to it.
    FoodThatWay,
}

impl Sight {
    /// Of the numbers.
    pub const ONE: i32 = 1024;
    /// A wall, or the body of a dead snake.
    pub const NEVER_CLEARS: u8 = 255;

    /// `None` when nobody alive sits in `slot`.
    pub fn of(view: &View, slot: Slot) -> Option<Self> {
        let me = view.snakes.get(slot.index()).filter(|me| me.is_alive())?;
        let head = *me.body.first()?;
        let mut sight = Self {
            cells: Box::new([0; SIGHT_BYTES]),
            numbers: numbers(view, me),
        };
        let eye = Eye::new(view, head, me.direction);
        if !eye.wraps {
            sight.draw_walls(&eye);
        }
        for snake in &view.snakes {
            if !snake.is_alive() && view.dead_snake_behavior == DeadSnakeBehavior::Disappear {
                continue;
            }
            sight.draw_snake(&eye, snake, snake.slot == slot);
        }
        for &food in &view.food {
            let mut is_seen = false;
            eye.each_place(food, |cell| {
                is_seen = true;
                sight.set(Plane::Food, cell, 1);
            });
            if !is_seen {
                sight.set(Plane::FoodThatWay, eye.edge_towards(food), 1);
            }
        }
        Some(sight)
    }

    fn draw_walls(&mut self, eye: &Eye) {
        for cell in 0..SIGHT_SIDE * SIGHT_SIDE {
            if !eye.is_on_field(cell) {
                self.set(Plane::Clearing, cell, Self::NEVER_CLEARS);
            }
        }
    }

    fn draw_snake(&mut self, eye: &Eye, snake: &SnakeView, is_me: bool) {
        for (behind, &point) in snake.body.iter().enumerate() {
            let clearing = if snake.is_alive() {
                u8::try_from(snake.body.len() - behind).unwrap_or(Self::NEVER_CLEARS - 1)
            } else {
                Self::NEVER_CLEARS
            };
            eye.each_place(point, |cell| {
                self.set(Plane::Clearing, cell, clearing);
                self.set(Plane::OwnBody, cell, u8::from(is_me));
            });
        }
        if is_me || !snake.is_alive() {
            return;
        }
        let Some(&head) = snake.body.first() else {
            return;
        };
        eye.each_place(head, |cell| self.set(Plane::RivalHead, cell, 1));
        for direction in Direction::ALL {
            if direction.is_opposite(snake.direction) {
                continue;
            }
            eye.each_place(head, |cell| {
                if let Some(next) = eye.beside(cell, direction) {
                    self.add(Plane::Contested, next);
                }
            });
        }
    }

    fn set(&mut self, plane: Plane, cell: usize, value: u8) {
        if let Some(place) = self
            .cells
            .get_mut(plane as usize * SIGHT_SIDE * SIGHT_SIDE + cell)
        {
            *place = value;
        }
    }

    fn add(&mut self, plane: Plane, cell: usize) {
        if let Some(place) = self
            .cells
            .get_mut(plane as usize * SIGHT_SIDE * SIGHT_SIDE + cell)
        {
            *place = place.saturating_add(1);
        }
    }
}

fn numbers(view: &View, me: &SnakeView) -> [i32; NUMBERS] {
    const ONE: i32 = Sight::ONE;
    let rivals = || view.snakes.iter().filter(|snake| snake.slot != me.slot);
    let living = || rivals().filter(|snake| snake.is_alive());
    let length = |snake: &SnakeView| i32::try_from(snake.body.len()).unwrap_or(i32::MAX / ONE);
    let points = |snake: &SnakeView| i32::try_from(snake.total().get()).unwrap_or(i32::MAX);
    let longest = living().map(length).max().unwrap_or(0);
    let best = rivals().map(points).max().unwrap_or(0);
    let cells = i32::from(view.field_width) * i32::from(view.field_height);
    // The side of a square field as large, times `ONE`.
    let side = (i64::from(cells) * i64::from(ONE) * i64::from(ONE)).isqrt();
    let yes_or_no = |is_so: bool| if is_so { ONE } else { 0 };
    [
        length(me) * ONE / 30,
        longest * ONE / 30,
        i32::try_from(living().count()).unwrap_or(0) * ONE / 5,
        points(me).saturating_sub(best).clamp(-30, 30) * ONE / 10,
        yes_or_no(me.survival_bonus.get() > 0),
        length(me) * ONE / cells.max(1),
        i32::try_from(side / 20).unwrap_or(0) - ONE,
        yes_or_no(view.food.is_empty()),
    ]
}

/// Where the cells of the field are in the sight.
#[derive(Clone, Copy, Debug)]
struct Eye {
    head: Point,
    heading: Direction,
    width: i32,
    height: i32,
    wraps: bool,
}

/// Steps right and down, either on the field or in the sight.
#[derive(Clone, Copy, Debug)]
struct Offset {
    x: i32,
    y: i32,
}

impl Eye {
    fn new(view: &View, head: Point, heading: Direction) -> Self {
        Self {
            head,
            heading,
            width: i32::from(view.field_width),
            height: i32::from(view.field_height),
            wraps: view.wall_collision_mode == WallCollisionMode::WrapAround,
        }
    }

    /// Calls `place` with every cell of the sight that shows `point`.
    fn each_place(&self, point: Point, mut place: impl FnMut(usize)) {
        let dx = i32::from(point.x) - i32::from(self.head.x);
        let dy = i32::from(point.y) - i32::from(self.head.y);
        let places = |offset: i32, size: i32| {
            let (first, step) = if self.wraps {
                ((offset + REACH).rem_euclid(size) - REACH, size)
            } else {
                (offset, 2 * SIGHT_SIDE as i32 + size)
            };
            (first..=REACH).step_by(usize::try_from(step).unwrap_or(1))
        };
        for y in places(dy, self.height).filter(|y| *y >= -REACH) {
            for x in places(dx, self.width).filter(|x| *x >= -REACH) {
                place(cell_at(self.turned(Offset { x, y })));
            }
        }
    }

    /// Turned so that the snake heads up.
    fn turned(&self, Offset { x, y }: Offset) -> Offset {
        match self.heading {
            Direction::Up => Offset { x, y },
            Direction::Right => Offset { x: y, y: -x },
            Direction::Down => Offset { x: -x, y: -y },
            Direction::Left => Offset { x: -y, y: x },
        }
    }

    fn turned_back(&self, Offset { x, y }: Offset) -> Offset {
        match self.heading {
            Direction::Up => Offset { x, y },
            Direction::Right => Offset { x: -y, y: x },
            Direction::Down => Offset { x: -x, y: -y },
            Direction::Left => Offset { x: y, y: -x },
        }
    }

    fn is_on_field(&self, cell: usize) -> bool {
        let Offset { x, y } = self.turned_back(offset_of(cell));
        let on_field_x = (0..self.width).contains(&(i32::from(self.head.x) + x));
        let on_field_y = (0..self.height).contains(&(i32::from(self.head.y) + y));
        self.wraps || (on_field_x && on_field_y)
    }

    /// The cell of the sight one step in `direction` of the field.
    fn beside(&self, cell: usize, direction: Direction) -> Option<usize> {
        let step = match direction {
            Direction::Up => Offset { x: 0, y: -1 },
            Direction::Down => Offset { x: 0, y: 1 },
            Direction::Left => Offset { x: -1, y: 0 },
            Direction::Right => Offset { x: 1, y: 0 },
        };
        let (from, step) = (offset_of(cell), self.turned(step));
        let to = Offset {
            x: from.x + step.x,
            y: from.y + step.y,
        };
        (to.x.abs() <= REACH && to.y.abs() <= REACH).then(|| cell_at(to))
    }

    fn edge_towards(&self, point: Point) -> usize {
        let shortest = |from: u16, to: u16, size: i32| {
            let offset = i32::from(to) - i32::from(from);
            if self.wraps {
                (offset + size / 2).rem_euclid(size) - size / 2
            } else {
                offset
            }
        };
        let offset = self.turned(Offset {
            x: shortest(self.head.x, point.x, self.width),
            y: shortest(self.head.y, point.y, self.height),
        });
        cell_at(Offset {
            x: offset.x.clamp(-REACH, REACH),
            y: offset.y.clamp(-REACH, REACH),
        })
    }
}

/// Row-major; `offset` is within [`REACH`].
fn cell_at(offset: Offset) -> usize {
    let index = (offset.y + REACH) * SIGHT_SIDE as i32 + offset.x + REACH;
    usize::try_from(index).unwrap_or(0)
}

fn offset_of(cell: usize) -> Offset {
    Offset {
        x: (cell % SIGHT_SIDE) as i32 - REACH,
        y: (cell / SIGHT_SIDE) as i32 - REACH,
    }
}
