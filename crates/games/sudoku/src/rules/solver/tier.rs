use crate::settings::Level;

/// Groups of techniques, one per step of difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Tier {
    Singles,
    Intermediate,
    Advanced,
}

impl Tier {
    /// The hardest techniques a puzzle of `level` may need (and, but for Easy, does need).
    pub(crate) fn of(level: Level) -> Self {
        match level {
            Level::Easy | Level::Medium => Self::Singles,
            Level::Hard => Self::Intermediate,
            Level::Expert => Self::Advanced,
        }
    }
}
