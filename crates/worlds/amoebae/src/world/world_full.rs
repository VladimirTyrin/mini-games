#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldFull;

impl std::fmt::Display for WorldFull {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the world is full")
    }
}

impl std::error::Error for WorldFull {}
