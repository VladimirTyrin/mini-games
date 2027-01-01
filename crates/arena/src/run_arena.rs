use std::collections::{BTreeMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use mg_core::{Awaiting, Slot, Status};
use mg_protocol::proto;
use mg_registry::{BotOpening, CreateError, GameKind, SeatSpec, create_authority};
use prost::Message;

use crate::arena_bot::ArenaBot;
use crate::arena_config::ArenaConfig;
use crate::arena_error::ArenaError;
use crate::arena_report::ArenaReport;
use crate::bot_tally::{BotTally, SeatResult, seat_result};
use crate::duel_tally::DuelTally;
use crate::game_history::GameHistory;
use crate::game_seed::game_seed;
use crate::played_game::PlayedGame;
use crate::replay_writer::write_replay;
use crate::seating::Seating;
use crate::thinking_time::ThinkingTime;

const OPENING_BOT: &str = "random";

pub fn run_arena(config: &ArenaConfig) -> Result<ArenaReport, ArenaError> {
    let game = GameKind::of_settings(&config.settings).map_err(CreateError::from)?;
    let opening = match config.opening_moves {
        0 => None,
        moves => Some(BotOpening {
            bot: ArenaBot::find(game, OPENING_BOT)?.kind,
            moves,
        }),
    };
    let entrants: Vec<SeatSpec> = config
        .bots
        .iter()
        .map(|bot| match opening {
            None => SeatSpec::Bot(bot.kind),
            Some(opening) => SeatSpec::BotAfterOpening {
                bot: bot.kind,
                opening,
            },
        })
        .collect();
    // Fails fast on a bad setup instead of once per worker.
    create_authority(&config.settings, &entrants, config.seed)?;
    if let Some(dir) = &config.replays {
        std::fs::create_dir_all(dir).map_err(|source| ArenaError::WriteReplay {
            path: dir.clone(),
            source,
        })?;
    }

    let next_index = AtomicU64::new(0);
    let workers = config
        .threads
        .get()
        .min(usize::try_from(config.games).unwrap_or(usize::MAX))
        .max(1);
    let per_worker: Vec<Result<Vec<PlayedGame>, ArenaError>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| scope.spawn(|| play_games(config, &entrants, &next_index)))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });

    let mut report = ArenaReport {
        game,
        games: config.games,
        distinct_games: 0,
        seed: config.seed,
        bots: config.bots.iter().cloned().map(BotTally::new).collect(),
        duel: None,
        total_ticks: 0,
        replays_written: 0,
        history: Vec::new(),
    };
    let mut fingerprints = HashSet::new();
    let mut first_bot_rounds: BTreeMap<u32, Vec<SeatResult>> = BTreeMap::new();
    for played in per_worker {
        for game in played? {
            fingerprints.insert(game.fingerprint);
            report.total_ticks += game.length.get();
            report.replays_written += u32::from(game.replay_written);
            let seating = Seating::of_game(game.index, config.bots.len());
            if let Some(result) = result_of(&game, seating.slot_of_bot(0)) {
                first_bot_rounds
                    .entry(seating.round)
                    .or_default()
                    .push(result);
            }
            for (bot_index, tally) in report.bots.iter_mut().enumerate() {
                tally.record(result_of(&game, seating.slot_of_bot(bot_index)));
                tally.thinking.merge(&game.thinking[bot_index]);
            }
            if config.history == GameHistory::Keep {
                report.history.push(game);
            }
        }
    }
    report.distinct_games = fingerprints.len();
    if config.bots.len() == 2 {
        report.duel = Some(duel_tally(first_bot_rounds.values()));
    }
    report.history.sort_by_key(|game| game.index);
    Ok(report)
}

fn duel_tally<'a>(rounds: impl Iterator<Item = &'a Vec<SeatResult>>) -> DuelTally {
    let mut duel = DuelTally::default();
    for round in rounds.filter(|round| round.len() == 2) {
        duel.record(
            round
                .iter()
                .map(|result| match result {
                    SeatResult::Won => 2,
                    SeatResult::Drew => 1,
                    SeatResult::Lost => 0,
                })
                .sum(),
        );
    }
    duel
}

fn result_of(game: &PlayedGame, slot: Slot) -> Option<SeatResult> {
    game.outcome
        .as_ref()
        .map(|outcome| seat_result(outcome, slot))
}

/// Takes game indices until none are left. Which worker plays a game does not matter:
/// everything about it follows from its index.
fn play_games(
    config: &ArenaConfig,
    entrants: &[SeatSpec],
    next_index: &AtomicU64,
) -> Result<Vec<PlayedGame>, ArenaError> {
    let mut played = Vec::new();
    loop {
        let index = next_index.fetch_add(1, Ordering::Relaxed);
        let Some(index) = u32::try_from(index)
            .ok()
            .filter(|index| *index < config.games)
        else {
            return Ok(played);
        };
        played.push(play_game(config, entrants, index)?);
    }
}

fn play_game(
    config: &ArenaConfig,
    entrants: &[SeatSpec],
    index: u32,
) -> Result<PlayedGame, ArenaError> {
    let seating = Seating::of_game(index, entrants.len());
    let bots_by_slot: Vec<usize> = seating.bots_by_slot().collect();
    let seats: Vec<SeatSpec> = bots_by_slot
        .iter()
        .map(|&bot| entrants[bot].clone())
        .collect();
    let mut authority = create_authority(
        &config.settings,
        &seats,
        game_seed(config.seed, seating.round),
    )?;
    let mut thinking = vec![ThinkingTime::default(); seats.len()];
    let mut moves_made = vec![0_u32; seats.len()];
    while !authority.status().is_finished() && authority.next_tick() < config.max_ticks {
        let awaiting = authority.awaiting();
        let started = Instant::now();
        authority.run_bots();
        let move_time = started.elapsed();
        if let Awaiting::Turn(slot) = awaiting {
            let slot = slot.index();
            moves_made[slot] += 1;
            if moves_made[slot] > config.opening_moves {
                thinking[bots_by_slot[slot]].record(move_time);
            }
        }
        authority.seal_frame();
    }
    let outcome = match authority.status() {
        Status::Finished(outcome) => Some(outcome),
        Status::InProgress => None,
    };
    let mut replay_written = false;
    if let (Some(dir), Some(outcome)) = (&config.replays, &outcome)
        && seat_result(outcome, seating.slot_of_bot(0)) == SeatResult::Lost
    {
        write_replay(
            dir,
            config,
            index,
            &bots_by_slot,
            authority.as_ref(),
            outcome,
        )?;
        replay_written = true;
    }
    let frames = authority.compact_log();
    Ok(PlayedGame {
        index,
        length: authority.next_tick(),
        outcome,
        bots_by_slot,
        fingerprint: fingerprint(frames),
        frames: match config.history {
            GameHistory::Keep => frames.to_vec(),
            GameHistory::Discard => Vec::new(),
        },
        thinking,
        replay_written,
    })
}

fn fingerprint(frames: &[proto::TickFrame]) -> u64 {
    let mut hasher = DefaultHasher::new();
    for frame in frames {
        frame.encode_to_vec().hash(&mut hasher);
    }
    hasher.finish()
}
