use std::path::Path;

use mg_core::{Clock, Outcome, Slot};
use mg_protocol::{REPLAY_FORMAT_VERSION, outcome_to_wire, proto, slot_to_wire};
use mg_registry::{DynAuthority, bot_version, create_mirror_from_header};
use prost::Message;

use crate::arena_bot::BotSource;
use crate::arena_config::ArenaConfig;
use crate::arena_error::ArenaError;

/// Writes finished game `index` as `<game>-<index>.mgreplay` into `dir`.
pub(crate) fn write_replay(
    dir: &Path,
    config: &ArenaConfig,
    index: u32,
    bots_by_slot: &[usize],
    authority: &dyn DynAuthority,
    outcome: &Outcome,
) -> Result<(), ArenaError> {
    let game_id = authority.kind().info().id;
    let header = header(config, index, bots_by_slot, authority)?;
    let has_learned_bots = header.seats.iter().any(|seat| seat.bot_kind.is_none());
    let frames = if has_learned_bots {
        hashed_for_players(&header, authority.compact_log())?
    } else {
        authority.compact_log().to_vec()
    };
    let file = proto::ReplayFile {
        format_version: REPLAY_FORMAT_VERSION,
        header: Some(header),
        frames,
        end_tick: authority.next_tick().get(),
        result: Some(outcome_to_wire(outcome)),
    };
    let path = dir.join(format!("{game_id}-{index:05}.mgreplay"));
    std::fs::write(&path, file.encode_to_vec())
        .map_err(|source| ArenaError::WriteReplay { path, source })
}

/// Players of the replay know no kind for a learned bot and seat it as a person. Games may count
/// that into the state (Snake does), so the state hashes are taken anew, with the seats they see.
fn hashed_for_players(
    header: &proto::MatchHeader,
    frames: &[proto::TickFrame],
) -> Result<Vec<proto::TickFrame>, ArenaError> {
    let mut mirror = create_mirror_from_header(header)?;
    let mut hashed = Vec::with_capacity(frames.len());
    for frame in frames {
        while mirror.next_tick().get() < frame.tick {
            let empty = proto::TickFrame {
                tick: mirror.next_tick().get(),
                ..Default::default()
            };
            mirror.apply_frame(&empty)?;
        }
        let mut frame = frame.clone();
        let had_hash = frame.state_hash.take().is_some();
        mirror.apply_frame(&frame)?;
        frame.state_hash = had_hash.then(|| mirror.state_hash());
        hashed.push(frame);
    }
    Ok(hashed)
}

fn header(
    config: &ArenaConfig,
    index: u32,
    bots_by_slot: &[usize],
    authority: &dyn DynAuthority,
) -> Result<proto::MatchHeader, ArenaError> {
    let seats = Slot::all(config.bots.len())
        .zip(bots_by_slot.iter().map(|&bot| &config.bots[bot]))
        .map(|(slot, bot)| {
            let seat = proto::MatchSeat {
                slot: slot_to_wire(slot),
                player: Some(proto::Identity {
                    kind: proto::IdentityKind::BuiltInBot as i32,
                    id: format!("bot-{}", slot.get()),
                    display_name: bot.name.clone(),
                    avatar_url: String::new(),
                }),
                ..Default::default()
            };
            Ok(match bot.source {
                BotSource::BuiltIn(kind) => proto::MatchSeat {
                    bot_kind: Some(kind),
                    bot_version: bot_version(authority.kind(), &kind)?.get().into(),
                    ..seat
                },
                BotSource::Lab { .. } => seat,
            })
        })
        .collect::<Result<_, ArenaError>>()?;
    let tick_ms = match authority.clock() {
        Clock::Realtime { tick_ms } => tick_ms,
        Clock::TurnBased => 0,
    };
    Ok(proto::MatchHeader {
        match_id: format!("arena-{}-{index}", config.seed),
        settings: Some(config.settings),
        seats,
        tick_ms,
        engine_version: env!("CARGO_PKG_VERSION").to_owned(),
        started_at_unix_ms: 0,
        // Bots send their private commands at once.
        secret_setup_ms: 0,
    })
}
