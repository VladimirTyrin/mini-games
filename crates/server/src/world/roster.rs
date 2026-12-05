use mg_amoebae::{PlayerKindInfo, Standing, World};
use mg_protocol::proto;

/// Everyone by mass, heaviest first. `person_of` gives a person's identity by slot.
pub(super) fn roster<'a>(
    world: &World,
    standings: &[Standing],
    spectators: usize,
    person_of: impl Fn(usize) -> Option<&'a proto::Identity>,
) -> proto::WorldRoster {
    let players = standings
        .iter()
        .filter_map(|standing| {
            let info = world.player_info(standing.slot)?;
            let who = match info.kind {
                PlayerKindInfo::Person => {
                    proto::world_player::Who::Person(person_of(standing.slot.index())?.clone())
                }
                PlayerKindInfo::Bot { name } => {
                    proto::world_player::Who::BotName(u32::from(name.index()))
                }
            };
            Some(proto::WorldPlayer {
                slot: standing.slot.index() as u32,
                who: Some(who),
                hue: u32::from(info.hue.degrees()),
                score: standing.mass.get().round() as u32,
                in_play: info.life.is_alive(),
            })
        })
        .collect();
    proto::WorldRoster {
        players,
        spectators: u32::try_from(spectators).unwrap_or(u32::MAX),
    }
}
