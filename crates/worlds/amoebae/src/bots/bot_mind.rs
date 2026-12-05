use crate::bots::{BotName, BotPlan, Character};

#[derive(Clone, Copy, Debug)]
pub(crate) struct BotMind {
    pub(crate) character: Character,
    pub(crate) name: BotName,
    pub(crate) plan: BotPlan,
}
