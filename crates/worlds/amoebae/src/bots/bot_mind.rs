use crate::bots::{BotName, Character};

#[derive(Clone, Copy, Debug)]
pub(crate) struct BotMind {
    pub(crate) character: Character,
    pub(crate) name: BotName,
    /// Told to make room for a person: does not respawn and goes once small or eaten.
    pub(crate) leaving: bool,
}
