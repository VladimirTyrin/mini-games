use mg_amoebae::{PlayerKindInfo, PlayerSlot, World};
use mg_protocol::proto;

/// Who holds `slot` now; `None` when nobody does.
pub(super) fn world_player<'a>(
    world: &World,
    slot: PlayerSlot,
    person_of: impl Fn(usize) -> Option<&'a proto::Identity>,
) -> Option<proto::WorldPlayer> {
    let info = world.player_info(slot)?;
    let who = match info.kind {
        PlayerKindInfo::Person => {
            proto::world_player::Who::Person(person_of(slot.index())?.clone())
        }
        PlayerKindInfo::Bot { name } => proto::world_player::Who::BotName(u32::from(name.index())),
    };
    Some(proto::WorldPlayer {
        slot: slot.index() as u32,
        who: Some(who),
        hue: u32::from(info.hue.degrees()),
    })
}

/// Everyone in the world, for a member that just joined.
pub(super) fn all_players<'a>(
    world: &World,
    person_of: impl Fn(usize) -> Option<&'a proto::Identity> + Copy,
) -> proto::WorldPlayers {
    proto::WorldPlayers {
        players: world
            .players()
            .filter_map(|slot| world_player(world, slot, person_of))
            .collect(),
    }
}

/// The `touched` slots as they are now, not as the events went: a slot someone entered and left
/// within one tick is reported empty, one that changed hands is reported with its newcomer.
pub(super) fn players_changed<'a>(
    world: &World,
    touched: &[PlayerSlot],
    person_of: impl Fn(usize) -> Option<&'a proto::Identity> + Copy,
) -> proto::WorldPlayersChanged {
    let mut changed = proto::WorldPlayersChanged::default();
    for &slot in touched {
        match world_player(world, slot, person_of) {
            Some(player) => changed.joined.push(player),
            None => changed.left.push(slot.index() as u32),
        }
    }
    changed
}
