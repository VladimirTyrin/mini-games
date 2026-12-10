use crate::rules::solver::{Candidates, SolveOutcome, Technique, Tier};

impl Candidates {
    /// Solves by the techniques of `tier` and below, always the simplest that makes progress.
    /// Each step places a digit or strikes a candidate, so it ends within 81 × 9 steps.
    pub(crate) fn solve_logically(&mut self, tier: Tier) -> SolveOutcome {
        let mut hardest = Technique::NakedSingle;
        loop {
            if self.is_solved() {
                return SolveOutcome::Solved { hardest };
            }
            if self.is_broken() {
                return SolveOutcome::Stuck;
            }
            let used = Technique::ALL
                .into_iter()
                .filter(|technique| technique.tier() <= tier)
                .find(|technique| self.apply(*technique));
            match used {
                Some(technique) => hardest = hardest.max(technique),
                None => return SolveOutcome::Stuck,
            }
        }
    }

    fn apply(&mut self, technique: Technique) -> bool {
        match technique {
            Technique::NakedSingle => self.naked_singles(),
            Technique::HiddenSingle => self.hidden_singles(),
            Technique::LockedCandidates => self.locked_candidates(),
            Technique::NakedPair => self.naked_subsets(2),
            Technique::HiddenPair => self.hidden_subsets(2),
            Technique::NakedTriple => self.naked_subsets(3),
            Technique::HiddenTriple => self.hidden_subsets(3),
            Technique::XWing => self.fish(2),
            Technique::XyWing => self.xy_wing(),
            Technique::Swordfish => self.fish(3),
        }
    }
}
