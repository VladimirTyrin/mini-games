/// Where the dice are, and so what a player tells the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum DiceMode {
    /// On a real table: the players write ready points.
    #[default]
    WritePoints,
    /// On a real table: the players enter the five dice and the game counts.
    EnterDice,
    /// Thrown by the game.
    ThrowHere,
}

impl DiceMode {
    /// A real table is read by hand, so an entry may be wrong and can be taken back.
    pub(crate) fn has_real_dice(self) -> bool {
        self != Self::ThrowHere
    }

    pub(crate) fn code(self) -> u8 {
        match self {
            Self::WritePoints => 0,
            Self::EnterDice => 1,
            Self::ThrowHere => 2,
        }
    }
}
