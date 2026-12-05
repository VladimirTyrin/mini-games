#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Character {
    /// Eats, chases what it can catch whole, flees early; never splits.
    Cautious,
    /// Lets threats come closer, splits onto prey, and feeds viruses to burst bigger cells.
    Aggressive,
}
