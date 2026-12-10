use crate::rules::solver::Technique;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SolveOutcome {
    /// Solved by deduction alone, which also proves the solution unique.
    Solved { hardest: Technique },
    /// The allowed techniques ran out (or the clues have no solution).
    Stuck,
}
