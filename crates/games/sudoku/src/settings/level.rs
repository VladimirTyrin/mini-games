/// How hard the dealt puzzle is: the hardest solving technique it needs (see `Technique`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Singles only, with many clues.
    Easy,
    /// Singles only, as few clues as that allows.
    #[default]
    Medium,
    /// Needs locked candidates or naked and hidden pairs and triples.
    Hard,
    /// Needs fish (X-Wing, Swordfish) or an XY-Wing.
    Expert,
}

impl Level {
    pub const ALL: [Self; 4] = [Self::Easy, Self::Medium, Self::Hard, Self::Expert];
}
