#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RespawnRefusal {
    NoSuchPlayer,
    StillAlive,
    /// Bots respawn on their own.
    NotAPerson,
}

impl std::fmt::Display for RespawnRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            RespawnRefusal::NoSuchPlayer => "no such player",
            RespawnRefusal::StillAlive => "the player is still alive",
            RespawnRefusal::NotAPerson => "bots respawn on their own",
        })
    }
}

impl std::error::Error for RespawnRefusal {}
