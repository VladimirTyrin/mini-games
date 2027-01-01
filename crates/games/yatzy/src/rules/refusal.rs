use std::fmt;

use mg_core::EnglishText;

/// Why a move is refused. Mirrored by `YatzyRefusal` in the game's proto file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    CategoryTaken,
    /// No five dice give these points in this category.
    ImpossiblePoints,
    NoThrowsLeft,
    /// Dice must be thrown (or entered) before they are scored.
    NoDiceYet,
    NothingToUndo,
    /// The last entry is another player's: only its author takes it back.
    NotYourEntry,
    // Input no honest client or authority sends: a command of another dice mode, a throw of no
    // dice, dice that do not fit the throw. Clients show it as a generic "not allowed".
    WrongDiceMode,
    NoDiceToThrow,
    FirstThrowTakesAllDice,
    NoThrowDue,
    KeptDiceChanged,
}

impl EnglishText for Refusal {
    fn english(self) -> &'static str {
        match self {
            Self::CategoryTaken => "this category is already filled",
            Self::ImpossiblePoints => "no dice give these points here",
            Self::NoThrowsLeft => "no throws left",
            Self::NoDiceYet => "throw the dice first",
            Self::NothingToUndo => "nothing to undo",
            Self::NotYourEntry => "the last entry is not yours",
            Self::WrongDiceMode => "this match is played with other dice",
            Self::NoDiceToThrow => "no dice to throw",
            Self::FirstThrowTakesAllDice => "the first throw takes all five dice",
            Self::NoThrowDue => "no throw is due",
            Self::KeptDiceChanged => "a die that was kept has changed",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.english())
    }
}
