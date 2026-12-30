use mg_core::StateHasher;

use crate::model::{Dice, DiceSet, Face};

/// The dice of the turn being played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Table {
    /// Nothing thrown (or told) yet.
    Empty,
    /// The player threw `thrown`; the authority has yet to say how they landed. `before`: the
    /// dice as they lay, `None` on the first throw of the turn.
    Rolling {
        before: Option<Dice>,
        thrown: DiceSet,
        throws: u8,
    },
    /// Dice to score: thrown here `throws` times this turn, or entered from a real table (0).
    Lying {
        dice: Dice,
        thrown: DiceSet,
        throws: u8,
    },
}

impl Table {
    /// Dice the player read off a real table.
    pub(crate) fn entered(dice: Dice) -> Self {
        Self::Lying {
            dice,
            thrown: DiceSet::NONE,
            throws: 0,
        }
    }

    pub(crate) fn dice(self) -> Option<Dice> {
        match self {
            Self::Lying { dice, .. } => Some(dice),
            Self::Empty | Self::Rolling { .. } => None,
        }
    }

    pub(crate) fn hash(self, hasher: &mut StateHasher) {
        let (code, dice, thrown, throws) = match self {
            Self::Empty => (0, None, DiceSet::NONE, 0),
            Self::Rolling {
                before,
                thrown,
                throws,
            } => (1, before, thrown, throws),
            Self::Lying {
                dice,
                thrown,
                throws,
            } => (2, Some(dice), thrown, throws),
        };
        hasher.u8(code);
        hash_dice(dice, hasher);
        hasher.u8(thrown.bits());
        hasher.u8(throws);
    }
}

pub(crate) fn hash_dice(dice: Option<Dice>, hasher: &mut StateHasher) {
    hasher.bool(dice.is_some());
    for face in dice.iter().flat_map(|dice| dice.0.iter()) {
        hasher.u32(Face::pips(*face));
    }
}
