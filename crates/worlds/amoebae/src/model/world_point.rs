use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

use crate::tuning::MAP_SIDE;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldPoint {
    pub x: f32,
    pub y: f32,
}

impl WorldPoint {
    pub const ZERO: WorldPoint = WorldPoint { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// A target from untrusted integer coordinates: never NaN, and clamped to the map plus a
    /// margin, so pointing past the wall still steers along it.
    pub fn from_target_input(x: i32, y: i32) -> Self {
        const REACH: f32 = MAP_SIDE * 0.5;
        Self {
            x: (x as f32).clamp(-REACH, MAP_SIDE + REACH),
            y: (y as f32).clamp(-REACH, MAP_SIDE + REACH),
        }
    }

    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn distance_squared(self, other: WorldPoint) -> f32 {
        (self - other).length_squared()
    }

    pub fn distance(self, other: WorldPoint) -> f32 {
        (self - other).length()
    }

    pub fn dot(self, other: WorldPoint) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// The unit vector along `self`, or `fallback` when `self` is too short to have a direction.
    pub fn normalized_or(self, fallback: WorldPoint) -> WorldPoint {
        let length = self.length();
        if length > 1e-3 {
            self * (1.0 / length)
        } else {
            fallback
        }
    }

    pub(crate) fn from_angle(radians: f32) -> WorldPoint {
        WorldPoint::new(radians.cos(), radians.sin())
    }

    /// Keeps a circle of `radius` inside the map (its centre at least, for a circle wider than
    /// the map).
    pub(crate) fn clamped_into_map(self, radius: f32) -> WorldPoint {
        let margin = radius.clamp(0.0, MAP_SIDE * 0.5);
        WorldPoint::new(
            self.x.clamp(margin, MAP_SIDE - margin),
            self.y.clamp(margin, MAP_SIDE - margin),
        )
    }
}

impl Add for WorldPoint {
    type Output = WorldPoint;
    fn add(self, other: WorldPoint) -> WorldPoint {
        WorldPoint::new(self.x + other.x, self.y + other.y)
    }
}

impl AddAssign for WorldPoint {
    fn add_assign(&mut self, other: WorldPoint) {
        self.x += other.x;
        self.y += other.y;
    }
}

impl Sub for WorldPoint {
    type Output = WorldPoint;
    fn sub(self, other: WorldPoint) -> WorldPoint {
        WorldPoint::new(self.x - other.x, self.y - other.y)
    }
}

impl SubAssign for WorldPoint {
    fn sub_assign(&mut self, other: WorldPoint) {
        self.x -= other.x;
        self.y -= other.y;
    }
}

impl Mul<f32> for WorldPoint {
    type Output = WorldPoint;
    fn mul(self, factor: f32) -> WorldPoint {
        WorldPoint::new(self.x * factor, self.y * factor)
    }
}
