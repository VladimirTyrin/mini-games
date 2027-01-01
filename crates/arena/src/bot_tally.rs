use mg_core::{Outcome, OutcomeKind, Slot};

use crate::arena_bot::ArenaBot;
use crate::thinking_time::ThinkingTime;

/// Results of one entrant over an arena run, whatever seats it sat in.
#[derive(Clone, Debug)]
pub struct BotTally {
    pub bot: ArenaBot,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub unfinished: u32,
    /// Measured, so unlike everything else it differs from run to run.
    pub thinking: ThinkingTime,
}

impl BotTally {
    pub(crate) fn new(bot: ArenaBot) -> Self {
        Self {
            bot,
            wins: 0,
            draws: 0,
            losses: 0,
            unfinished: 0,
            thinking: ThinkingTime::default(),
        }
    }

    pub(crate) fn record(&mut self, result: Option<SeatResult>) {
        match result {
            None => self.unfinished += 1,
            Some(SeatResult::Won) => self.wins += 1,
            Some(SeatResult::Drew) => self.draws += 1,
            Some(SeatResult::Lost) => self.losses += 1,
        }
    }

    pub fn finished(&self) -> u32 {
        self.wins + self.draws + self.losses
    }

    /// Share of the points, a draw being half a win: 0..=1.
    pub fn score(&self) -> f64 {
        if self.finished() == 0 {
            return 0.0;
        }
        (f64::from(self.wins) + f64::from(self.draws) / 2.0) / f64::from(self.finished())
    }

    /// Half the width of the 95 % confidence interval of [`Self::score`] (Wilson's, which stays
    /// honest near 0 and 1).
    pub fn score_margin(&self) -> f64 {
        const Z: f64 = 1.96;
        let games = f64::from(self.finished());
        if games == 0.0 {
            return 0.0;
        }
        let score = self.score();
        Z / (1.0 + Z * Z / games)
            * (score * (1.0 - score) / games + Z * Z / (4.0 * games * games)).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeatResult {
    Won,
    Drew,
    Lost,
}

pub(crate) fn seat_result(outcome: &Outcome, slot: Slot) -> SeatResult {
    match outcome.kind {
        OutcomeKind::Winner if outcome.winners.contains(&slot) => SeatResult::Won,
        OutcomeKind::Winner | OutcomeKind::Defeat => SeatResult::Lost,
        OutcomeKind::Draw => SeatResult::Drew,
        OutcomeKind::Victory => SeatResult::Won,
    }
}
