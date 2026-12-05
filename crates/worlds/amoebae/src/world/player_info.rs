use crate::bots::BotName;
use crate::model::Hue;
use crate::world::Life;

/// What clients need to know about a player besides their cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerInfo {
    pub kind: PlayerKindInfo,
    pub hue: Hue,
    pub life: Life,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerKindInfo {
    /// The server knows the person's name; the world does not.
    Person,
    Bot {
        name: BotName,
    },
}
