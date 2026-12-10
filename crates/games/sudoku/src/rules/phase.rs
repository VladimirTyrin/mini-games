#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Before the first frame deals the puzzle.
    Dealing,
    Playing,
    /// Every cell filled and no conflict: with one solution, that is it.
    Solved,
    /// The player left.
    Abandoned,
}

impl Phase {
    pub fn is_over(self) -> bool {
        matches!(self, Self::Solved | Self::Abandoned)
    }
}
