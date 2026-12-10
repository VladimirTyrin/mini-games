use crate::rules::solver::Tier;

/// The deductions the grader knows, simplest first: the solver always takes the simplest one
/// that makes progress, so the hardest one it needed rates the puzzle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Technique {
    NakedSingle,
    HiddenSingle,
    LockedCandidates,
    NakedPair,
    HiddenPair,
    NakedTriple,
    HiddenTriple,
    XWing,
    XyWing,
    Swordfish,
}

impl Technique {
    pub(crate) const ALL: [Self; 10] = [
        Self::NakedSingle,
        Self::HiddenSingle,
        Self::LockedCandidates,
        Self::NakedPair,
        Self::HiddenPair,
        Self::NakedTriple,
        Self::HiddenTriple,
        Self::XWing,
        Self::XyWing,
        Self::Swordfish,
    ];

    pub(crate) fn tier(self) -> Tier {
        match self {
            Self::NakedSingle | Self::HiddenSingle => Tier::Singles,
            Self::LockedCandidates
            | Self::NakedPair
            | Self::HiddenPair
            | Self::NakedTriple
            | Self::HiddenTriple => Tier::Intermediate,
            Self::XWing | Self::XyWing | Self::Swordfish => Tier::Advanced,
        }
    }
}
