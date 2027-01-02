use mg_core::{Bot, BotVersion, HasBots};

use crate::bots::neural::{NeuralBot, neural_net};
use crate::bots::{CarefulBot, EfficientBot, RandomBot, StrongBot};
use crate::game::Snake;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BotKind {
    /// Greedy step towards the nearest food.
    Efficient,
    /// Uniformly random safe direction.
    Random,
    /// Efficient, but keeps off cells another head may enter and out of pockets too small.
    Careful,
    /// Tries its moves against the nearest rivals' and races them for the field (see
    /// `StrongBot`).
    Strong,
    /// Steers by what it sees around its head, as its neural network learned to.
    Neural,
}

impl HasBots for Snake {
    type BotKind = BotKind;

    const BOT_KINDS: &'static [BotKind] = &[
        BotKind::Efficient,
        BotKind::Random,
        BotKind::Careful,
        BotKind::Strong,
        BotKind::Neural,
    ];

    fn make_bot(kind: BotKind) -> Box<dyn Bot<Self>> {
        match kind {
            BotKind::Efficient => Box::new(EfficientBot),
            BotKind::Random => Box::new(RandomBot),
            BotKind::Careful => Box::new(CarefulBot),
            BotKind::Strong => Box::new(StrongBot),
            BotKind::Neural => Box::new(NeuralBot),
        }
    }

    fn bot_version(kind: BotKind) -> BotVersion {
        match kind {
            BotKind::Efficient
            | BotKind::Random
            | BotKind::Careful
            | BotKind::Strong
            | BotKind::Neural => BotVersion::new(1),
        }
    }

    fn is_bot_loaded(kind: BotKind) -> bool {
        match kind {
            BotKind::Neural => neural_net().is_some(),
            BotKind::Efficient | BotKind::Random | BotKind::Careful | BotKind::Strong => true,
        }
    }

    /// One node per food item scanned and per direction checked (max food is 50); Careful also
    /// one per cell of the pocket it measures, up to its own length, for each of three steps.
    fn default_bot_budget(kind: BotKind) -> u64 {
        match kind {
            BotKind::Efficient => 64,
            BotKind::Random => 8,
            BotKind::Careful => 4_096,
            BotKind::Strong => 200_000,
            // It does not search.
            BotKind::Neural => 0,
        }
    }
}
