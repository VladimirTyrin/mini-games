use crate::tuning::{FOOD_TARGET, TARGET_POPULATION, VIRUS_TARGET};

/// How full the world keeps itself. Tests lower these to watch one rule at a time.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Targets {
    pub(crate) population: usize,
    pub(crate) food: usize,
    pub(crate) viruses: usize,
}

impl Targets {
    pub(crate) const FULL: Targets = Targets {
        population: TARGET_POPULATION,
        food: FOOD_TARGET,
        viruses: VIRUS_TARGET,
    };
}
