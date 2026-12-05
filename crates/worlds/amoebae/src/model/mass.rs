use std::ops::{Add, AddAssign, Mul, Sub};

use crate::tuning::{
    EAT_RATIO, MAX_CELL_MASS, RADIUS_PER_SQRT_MASS, SPEED_AT_UNIT_MASS, SPEED_MASS_EXPONENT,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Mass(f32);

impl Mass {
    pub(crate) const ZERO: Mass = Mass(0.0);

    pub(crate) const fn new(value: f32) -> Self {
        Self(value)
    }

    pub fn get(self) -> f32 {
        self.0
    }

    pub fn radius(self) -> f32 {
        self.0.max(0.0).sqrt() * RADIUS_PER_SQRT_MASS
    }

    /// World units per second.
    pub(crate) fn speed(self) -> f32 {
        SPEED_AT_UNIT_MASS / self.0.max(1.0).powf(SPEED_MASS_EXPONENT)
    }

    pub(crate) fn outweighs(self, victim: Mass) -> bool {
        self.0 >= victim.0 * EAT_RATIO
    }

    pub(crate) fn capped(self) -> Self {
        Self(self.0.min(MAX_CELL_MASS))
    }
}

impl Add for Mass {
    type Output = Mass;
    fn add(self, other: Mass) -> Mass {
        Mass(self.0 + other.0)
    }
}

impl AddAssign for Mass {
    fn add_assign(&mut self, other: Mass) {
        self.0 += other.0;
    }
}

impl Sub for Mass {
    type Output = Mass;
    fn sub(self, other: Mass) -> Mass {
        Mass(self.0 - other.0)
    }
}

impl Mul<f32> for Mass {
    type Output = Mass;
    fn mul(self, factor: f32) -> Mass {
        Mass(self.0 * factor)
    }
}
