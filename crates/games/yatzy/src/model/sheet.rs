use mg_core::StateHasher;

use crate::model::{Category, Points};
use crate::rules::{UPPER_BONUS, UPPER_BONUS_FROM};

/// One player's column.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sheet {
    entries: [Option<Points>; Category::COUNT],
}

impl Sheet {
    pub(crate) fn get(&self, category: Category) -> Option<Points> {
        self.entries.get(category.index()).copied().flatten()
    }

    pub(crate) fn set(&mut self, category: Category, points: Option<Points>) {
        if let Some(entry) = self.entries.get_mut(category.index()) {
            *entry = points;
        }
    }

    pub(crate) fn free(&self) -> impl Iterator<Item = Category> + '_ {
        Category::ALL
            .into_iter()
            .filter(|category| self.get(*category).is_none())
    }

    pub(crate) fn is_full(&self) -> bool {
        self.entries.iter().all(Option::is_some)
    }

    fn sum_of(&self, categories: impl Iterator<Item = Category>) -> u32 {
        categories
            .filter_map(|category| self.get(category))
            .map(Points::get)
            .sum()
    }

    pub(crate) fn upper_sum(&self) -> u32 {
        self.sum_of(
            Category::ALL
                .into_iter()
                .filter(|category| category.upper_face().is_some()),
        )
    }

    pub(crate) fn bonus(&self) -> u32 {
        if self.upper_sum() >= UPPER_BONUS_FROM {
            UPPER_BONUS
        } else {
            0
        }
    }

    pub(crate) fn total(&self) -> u32 {
        self.sum_of(Category::ALL.into_iter()) + self.bonus()
    }

    pub(crate) fn hash(&self, hasher: &mut StateHasher) {
        for entry in &self.entries {
            hasher.bool(entry.is_some());
            hasher.u32(entry.map_or(0, Points::get));
        }
    }
}
