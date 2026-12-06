use mg_amoebae::{Standing, World};
use mg_protocol::proto;

/// How many of the best the Online panel lists.
pub(super) const TOP_STANDINGS: usize = 20;

/// The best `TOP_STANDINGS` of `standings` (heaviest first), the same message for everyone.
pub(super) fn top_standings(
    world: &World,
    standings: &[Standing],
    spectators: usize,
) -> proto::WorldStandings {
    proto::WorldStandings {
        top: standings
            .iter()
            .take(TOP_STANDINGS)
            .map(|standing| proto::WorldStanding {
                slot: standing.slot.index() as u32,
                score: standing.mass.get().round() as u32,
                in_play: world
                    .player_info(standing.slot)
                    .is_some_and(|info| info.life.is_alive()),
            })
            .collect(),
        players: u32::try_from(standings.len()).unwrap_or(u32::MAX),
        spectators: u32::try_from(spectators).unwrap_or(u32::MAX),
    }
}
