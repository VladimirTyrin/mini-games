use std::time::Duration;

use mg_amoebae::tuning::TICKS_PER_SECOND;
use tokio::time::Instant;

/// A tick starting this much later than the one before (the period is 40 ms) counts as late.
const LATE_GAP: Duration = Duration::from_millis(60);

/// When one tick's parts ended.
#[derive(Clone, Copy, Debug)]
pub(super) struct TickTimes {
    pub(super) started: Instant,
    /// The world stepped and its events passed on.
    pub(super) stepped: Instant,
    /// Every frame built and queued.
    pub(super) finished: Instant,
}

/// Who the window's last tick served, for the log line.
#[derive(Clone, Copy, Debug)]
pub(super) struct WorldLoad {
    pub(super) people: usize,
    pub(super) members: usize,
    pub(super) cells: usize,
}

/// How long ticks take, gathered over a window and logged at its end while anyone is in the
/// world. The sample buffers are allocated once for a whole window, so recording allocates
/// nothing.
#[derive(Debug)]
pub(super) struct TickStats {
    every: Duration,
    window_started: Instant,
    previous_start: Option<Instant>,
    step_micros: Vec<u32>,
    tick_micros: Vec<u32>,
    longest_gap: Duration,
    late_ticks: u32,
    frame_bytes: u64,
}

impl TickStats {
    pub(super) fn new(every: Duration) -> Self {
        let capacity = usize::try_from(every.as_secs().saturating_add(1))
            .unwrap_or(usize::MAX)
            .saturating_mul(TICKS_PER_SECOND as usize);
        Self {
            every,
            window_started: Instant::now(),
            previous_start: None,
            step_micros: Vec::with_capacity(capacity),
            tick_micros: Vec::with_capacity(capacity),
            longest_gap: Duration::ZERO,
            late_ticks: 0,
            frame_bytes: 0,
        }
    }

    pub(super) fn record(&mut self, times: TickTimes, frame_bytes: usize, load: WorldLoad) {
        if let Some(previous) = self.previous_start {
            let gap = times.started.saturating_duration_since(previous);
            self.longest_gap = self.longest_gap.max(gap);
            if gap >= LATE_GAP {
                self.late_ticks += 1;
            }
        }
        self.previous_start = Some(times.started);
        // A window longer than planned (a stalled runtime) keeps the samples it has room for.
        if self.tick_micros.len() < self.tick_micros.capacity() {
            self.step_micros.push(micros(
                times.stepped.saturating_duration_since(times.started),
            ));
            self.tick_micros.push(micros(
                times.finished.saturating_duration_since(times.started),
            ));
        }
        self.frame_bytes += frame_bytes as u64;
        if times
            .finished
            .saturating_duration_since(self.window_started)
            >= self.every
        {
            if load.members > 0 {
                self.log(times.finished, load);
            }
            self.start_window(times.finished);
        }
    }

    fn log(&mut self, now: Instant, load: WorldLoad) {
        let seconds = now
            .saturating_duration_since(self.window_started)
            .as_secs_f64()
            .max(0.001);
        let step = Summary::of(&mut self.step_micros);
        let tick = Summary::of(&mut self.tick_micros);
        tracing::info!(
            people = load.people,
            members = load.members,
            cells = load.cells,
            ticks = self.tick_micros.len(),
            step_mean_us = step.mean,
            step_p99_us = step.p99,
            step_max_us = step.max,
            tick_mean_us = tick.mean,
            tick_p50_us = tick.p50,
            tick_p99_us = tick.p99,
            tick_max_us = tick.max,
            late_ticks = self.late_ticks,
            longest_gap_ms = self.longest_gap.as_millis(),
            frames_kib_per_s = (self.frame_bytes as f64 / seconds / 1024.0).round(),
            "world ticks"
        );
    }

    fn start_window(&mut self, now: Instant) {
        self.window_started = now;
        self.step_micros.clear();
        self.tick_micros.clear();
        self.longest_gap = Duration::ZERO;
        self.late_ticks = 0;
        self.frame_bytes = 0;
    }
}

fn micros(duration: Duration) -> u32 {
    u32::try_from(duration.as_micros()).unwrap_or(u32::MAX)
}

#[derive(Debug, Default)]
struct Summary {
    mean: u64,
    p50: u32,
    p99: u32,
    max: u32,
}

impl Summary {
    /// Sorts the samples in place.
    fn of(samples: &mut [u32]) -> Self {
        if samples.is_empty() {
            return Self::default();
        }
        samples.sort_unstable();
        let at = |share: usize| {
            samples
                .get((samples.len() * share / 100).min(samples.len() - 1))
                .copied()
                .unwrap_or(0)
        };
        let total: u64 = samples.iter().map(|&sample| u64::from(sample)).sum();
        Self {
            mean: total / samples.len() as u64,
            p50: at(50),
            p99: at(99),
            max: samples.last().copied().unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Summary;

    #[test]
    fn summarises_samples_in_any_order() {
        let mut samples: Vec<u32> = (1..=100).rev().collect();
        let summary = Summary::of(&mut samples);
        assert_eq!(summary.mean, 50);
        assert_eq!(summary.p50, 51);
        assert_eq!(summary.p99, 100);
        assert_eq!(summary.max, 100);
        let empty = Summary::of(&mut []);
        assert_eq!(empty.max, 0);
    }
}
