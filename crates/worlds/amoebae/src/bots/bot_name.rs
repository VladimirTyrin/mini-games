use crate::tuning::BOT_NAME_COUNT;

/// Index into the client's list of bot names (in every language): the world sends no words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BotName(u8);

impl BotName {
    pub fn new(index: u8) -> Option<Self> {
        (index < BOT_NAME_COUNT).then_some(Self(index))
    }

    pub fn index(self) -> u8 {
        self.0
    }
}
