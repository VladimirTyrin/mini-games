/// When the grid shows conflicts: equal digits in one row, column or box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Checking {
    /// As on paper: only once every cell is filled.
    #[default]
    WhenFull,
    /// As soon as a digit is placed.
    Live,
}
