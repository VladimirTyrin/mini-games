use crate::bots::{BotName, BotPlan, Character};
use crate::model::{Tick, WorldPoint};

#[derive(Clone, Copy, Debug)]
pub(crate) struct BotMind {
    pub(crate) character: Character,
    pub(crate) name: BotName,
    pub(crate) plan: BotPlan,
    /// Where the main piece was at the last look, to notice a bot that no longer gets anywhere.
    pub(crate) last_position: WorldPoint,
    /// Looks in a row that found it stuck short of its target.
    pub(crate) still_looks: u8,
    /// Until then it wanders to a random point instead of chasing (it was stuck).
    pub(crate) wander_until: Tick,
}

impl BotMind {
    pub(crate) fn new(character: Character, name: BotName) -> Self {
        Self {
            character,
            name,
            plan: BotPlan::Staying,
            last_position: WorldPoint::ZERO,
            still_looks: 0,
            wander_until: Tick(0),
        }
    }
}
