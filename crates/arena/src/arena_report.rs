use std::fmt;

use mg_registry::GameKind;

use crate::bot_tally::BotTally;
use crate::duel_tally::DuelTally;
use crate::played_game::PlayedGame;

#[derive(Clone, Debug)]
pub struct ArenaReport {
    pub game: GameKind,
    pub games: u32,
    /// How many of the games differ. Deterministic bots repeat themselves, and a repeated game
    /// says nothing new.
    pub distinct_games: usize,
    pub seed: u64,
    /// In the order of the configuration.
    pub bots: Vec<BotTally>,
    /// `None` unless two bots played; unfinished games and a last round cut short are left out.
    pub duel: Option<DuelTally>,
    /// Frames of all games together.
    pub total_ticks: u64,
    pub replays_written: u32,
    /// Every game in order; empty when the run keeps no history.
    pub history: Vec<PlayedGame>,
}

impl ArenaReport {
    pub fn average_ticks(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.total_ticks as f64 / f64::from(self.games)
        }
    }
}

impl fmt::Display for ArenaReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{}: {} games ({} different), seed {}",
            self.game.info().id,
            self.games,
            self.distinct_games,
            self.seed
        )?;
        writeln!(
            f,
            "{:<12} {:>6} {:>6} {:>7} {:>11} {:>15} {:>10} {:>10}",
            "bot", "wins", "draws", "losses", "unfinished", "score", "mean move", "slowest"
        )?;
        for tally in &self.bots {
            let score = format!(
                "{:.1} % ± {:.1}",
                100.0 * tally.score(),
                100.0 * tally.score_margin()
            );
            writeln!(
                f,
                "{:<12} {:>6} {:>6} {:>7} {:>11} {:>15} {:>7} ms {:>7} ms",
                tally.bot.name,
                tally.wins,
                tally.draws,
                tally.losses,
                tally.unfinished,
                score,
                tally.thinking.mean().as_millis(),
                tally.thinking.slowest.as_millis(),
            )?;
        }
        if let (Some(duel), [first, second]) = (&self.duel, self.bots.as_slice()) {
            writeln!(
                f,
                "openings, each played from both seats: {} won by {}, {} shared, {} won by {}",
                duel.won_rounds,
                first.bot.name,
                duel.even_rounds,
                duel.lost_rounds,
                second.bot.name
            )?;
        }
        writeln!(f, "average length: {:.1} ticks", self.average_ticks())?;
        if self.replays_written > 0 {
            writeln!(f, "replays written: {}", self.replays_written)?;
        }
        Ok(())
    }
}
