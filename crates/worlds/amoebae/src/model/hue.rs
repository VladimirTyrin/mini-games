/// A player's colour, degrees on the colour wheel (0..360).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hue(u16);

impl Hue {
    pub const FULL_TURN: u16 = 360;

    pub fn new(degrees: u16) -> Self {
        Self(degrees % Self::FULL_TURN)
    }

    pub fn degrees(self) -> u16 {
        self.0
    }
}
