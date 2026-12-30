use std::collections::BTreeMap;

use super::HandId;
use crate::model::{Category, DICE, Dice, Face, Points};
use crate::rules::{every_throw, points_for};

/// How many dice show each number: what the bots plan with, since places do not matter.
type FaceCounts = [u8; 6];

/// Every hand of up to five dice (462 of them) and how they lead to one another, worked out once
/// for a bot: planning a turn is then plain array arithmetic, fast enough for a phone.
#[derive(Debug)]
pub(crate) struct HandTable {
    ids: BTreeMap<FaceCounts, HandId>,
    /// For hands short of five dice, the fullest first: the hand each face added makes.
    short: Vec<ShortHand>,
    full: Vec<FullHand>,
}

#[derive(Debug)]
pub(crate) struct ShortHand {
    pub(crate) id: HandId,
    pub(crate) grown: [HandId; 6],
}

#[derive(Debug)]
pub(crate) struct FullHand {
    pub(crate) id: HandId,
    pub(crate) points: [Points; Category::COUNT],
    /// Every hand that may be kept of this one, itself included.
    pub(crate) keepable: Vec<HandId>,
}

impl HandTable {
    pub(crate) fn new() -> Self {
        let mut ids = BTreeMap::new();
        for dice in every_throw() {
            for kept in kept_hands(dice) {
                let next = HandId(u16::try_from(ids.len()).unwrap_or(u16::MAX));
                ids.entry(kept).or_insert(next);
            }
        }
        let id_of = |counts: &FaceCounts| ids.get(counts).copied().unwrap_or(HandId(0));
        let full = every_throw()
            .map(|dice| {
                let mut keepable: Vec<HandId> = kept_hands(dice).map(|kept| id_of(&kept)).collect();
                keepable.sort_unstable_by_key(|id| id.0);
                keepable.dedup();
                FullHand {
                    id: id_of(&counts_of(dice.0)),
                    points: Category::ALL.map(|category| points_for(category, dice)),
                    keepable,
                }
            })
            .collect();
        let mut hands: Vec<(usize, FaceCounts)> = ids
            .keys()
            .map(|counts| (counts.iter().copied().map(usize::from).sum(), *counts))
            .filter(|(size, _)| *size < DICE)
            .collect();
        hands.sort_unstable_by_key(|(size, _)| std::cmp::Reverse(*size));
        let short = hands
            .iter()
            .map(|(_, counts)| ShortHand {
                id: id_of(counts),
                grown: Face::ALL.map(|face| id_of(&with(*counts, face))),
            })
            .collect();
        Self { ids, short, full }
    }

    pub(crate) fn len(&self) -> usize {
        self.ids.len()
    }

    pub(crate) fn short_hands(&self) -> &[ShortHand] {
        &self.short
    }

    pub(crate) fn full_hands(&self) -> &[FullHand] {
        &self.full
    }

    pub(crate) fn id_of(&self, faces: impl IntoIterator<Item = Face>) -> Option<HandId> {
        self.ids.get(&counts_of(faces)).copied()
    }
}

fn with(mut counts: FaceCounts, face: Face) -> FaceCounts {
    if let Some(count) = counts.get_mut(face as usize) {
        *count += 1;
    }
    counts
}

fn counts_of(faces: impl IntoIterator<Item = Face>) -> FaceCounts {
    faces.into_iter().fold(FaceCounts::default(), with)
}

/// What is left of `dice` for each of the 32 choices of dice to keep.
fn kept_hands(dice: Dice) -> impl Iterator<Item = FaceCounts> {
    (0..1_u32 << DICE).map(move |choice| {
        counts_of(
            dice.0
                .into_iter()
                .enumerate()
                .filter(|(place, _)| choice & (1 << place) != 0)
                .map(|(_, face)| face),
        )
    })
}
