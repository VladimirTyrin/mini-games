use std::collections::HashMap;
use std::time::Duration;

use mg_amoebae::tuning::{
    EJECT_INTERVAL_TICKS, EJECTED_MASS, FOOD_RADIUS, MAP_SIDE, MAX_PEOPLE, MAX_PLAYERS,
    TICKS_PER_SECOND,
};
use mg_amoebae::{
    Mass, PlayerSlot, RespawnRefusal, Standing, ViewArea, World, WorldEvent, WorldPoint,
};
use mg_protocol::proto;
use mg_protocol::proto::server_message::Message;
use tokio::sync::mpsc;
use tokio::time::{Instant, MissedTickBehavior};

use super::camera::Camera;
use super::member::Member;
use super::member_role::MemberRole;
use super::players::{all_players, players_changed};
use super::presence::Presence;
use super::reply_to::ReplyTo;
use super::snapshot;
use super::standings::top_standings;
use super::tick_stats::{TickStats, TickTimes, WorldLoad};
use super::world_command::WorldCommand;
use super::world_role::WorldRole;
use crate::codec;
use crate::hub::{HubCommand, HubHandle};
use crate::ids::{ConnectionId, SessionId};
use crate::limits::Limits;
use crate::outbound::Outbound;
use crate::timing::Timing;

/// The standings go out this often.
const STANDINGS_EVERY_TICKS: u64 = TICKS_PER_SECOND as u64;

/// Owns the world and its members. Each tick is synchronous work: step the world, then build and
/// send every member's snapshot.
pub(crate) struct WorldActor {
    world: World,
    members: HashMap<SessionId, Member>,
    /// The identity of the person in each slot, for `WorldPlayers`.
    people: Vec<Option<proto::Identity>>,
    hub: HubHandle,
    timing: Timing,
    standings: Vec<Standing>,
    /// Slots someone entered or left this tick, each once.
    touched: Vec<PlayerSlot>,
    /// Each slot's place in the standings (from 1), for the frames.
    place_of: Vec<u32>,
    last_summary: proto::WorldPopulation,
    last_summary_sent: Option<Instant>,
    stats: TickStats,
}

impl WorldActor {
    pub(crate) fn new(seed: u64, hub: HubHandle, timing: Timing, stats_every: Duration) -> Self {
        Self {
            world: World::new(seed),
            members: HashMap::new(),
            people: vec![None; MAX_PLAYERS],
            hub,
            timing,
            standings: Vec::with_capacity(MAX_PLAYERS),
            touched: Vec::with_capacity(MAX_PLAYERS),
            place_of: vec![0; MAX_PLAYERS],
            last_summary: proto::WorldPopulation::default(),
            last_summary_sent: None,
            stats: TickStats::new(stats_every),
        }
    }

    pub(crate) async fn run(mut self, mut commands: mpsc::UnboundedReceiver<WorldCommand>) {
        let mut ticks = tokio::time::interval(Duration::from_secs(1) / TICKS_PER_SECOND);
        // A late tick is skipped rather than caught up in a burst: the world just moves on.
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                _ = ticks.tick() => self.tick(),
                command = commands.recv() => match command {
                    Some(WorldCommand::Stop) | None => return,
                    Some(command) => self.handle(command),
                },
            }
        }
    }

    pub(super) fn handle(&mut self, command: WorldCommand) {
        match command {
            WorldCommand::Join {
                session,
                connection,
                identity,
                outbound,
                request_id,
                role,
            } => self.join(session, connection, identity, outbound, request_id, role),
            WorldCommand::Leave { session, reply } => {
                self.leave(&session);
                if let Some(reply) = reply {
                    reply.send(&codec::reply(reply.request_id, Message::Ack(proto::Ack {})));
                }
            }
            WorldCommand::Detach {
                session,
                connection,
            } => self.detach(&session, connection),
            WorldCommand::Input {
                session,
                connection,
                input,
            } => self.input(&session, connection, &input),
            WorldCommand::Respawn {
                session,
                connection,
                reply,
            } => self.respawn(&session, connection, &reply),
            WorldCommand::SetCamera {
                session,
                connection,
                reply,
                camera,
            } => self.set_camera(&session, connection, &reply, camera),
            WorldCommand::Stop => {}
        }
    }

    #[cfg(test)]
    pub(super) fn member_role(&self, session: &SessionId) -> Option<MemberRole> {
        self.members.get(session).map(|member| member.role)
    }

    fn spectator_count(&self) -> usize {
        self.members
            .values()
            .filter(|member| matches!(member.role, MemberRole::Spectator(_)))
            .count()
    }

    fn join(
        &mut self,
        session: SessionId,
        connection: ConnectionId,
        identity: proto::Identity,
        outbound: Outbound,
        request_id: u32,
        role: WorldRole,
    ) {
        let current = self.members.get(&session).map(|member| member.role);
        let new_role = match (current, role) {
            (Some(MemberRole::Player(slot)), WorldRole::Player) => MemberRole::Player(slot),
            (_, WorldRole::Player) => match self.world.join_person() {
                Ok(slot) => MemberRole::Player(slot),
                Err(full) => {
                    return outbound.send(&codec::error(
                        request_id,
                        proto::ErrorCode::WorldFull,
                        full.to_string(),
                    ));
                }
            },
            (_, WorldRole::Spectator) => {
                let already_watching = matches!(current, Some(MemberRole::Spectator(_)));
                if !already_watching && self.spectator_count() >= Limits::MAX_WORLD_SPECTATORS {
                    return outbound.send(&codec::error(
                        request_id,
                        proto::ErrorCode::WorldFull,
                        "too many spectators",
                    ));
                }
                MemberRole::Spectator(Camera::Leader)
            }
        };
        if let Some(MemberRole::Player(old)) = current
            && new_role != MemberRole::Player(old)
        {
            self.remove_person(old);
        }
        if let MemberRole::Player(slot) = new_role
            && let Some(entry) = self.people.get_mut(slot.index())
        {
            *entry = Some(identity.clone());
        }
        let presence = Presence::Connected {
            connection,
            outbound: outbound.clone(),
        };
        match self.members.get_mut(&session) {
            Some(member) => {
                member.role = new_role;
                member.presence = presence;
                member.identity = identity;
            }
            None => {
                self.members
                    .insert(session, Member::new(identity, new_role, presence));
            }
        }
        outbound.send(&codec::reply(
            request_id,
            Message::WorldJoined(world_joined(new_role)),
        ));
        // Who holds every slot as of now. Anyone who entered or left since the last tick is
        // also in that tick's `WorldPlayersChanged`, which reports each slot as it then is: the
        // member hears of a player before any frame shows them, and the two always agree.
        let people = &self.people;
        let person_of = |slot: usize| people.get(slot).and_then(Option::as_ref);
        outbound.send(&codec::push(Message::WorldPlayers(all_players(
            &self.world,
            person_of,
        ))));
        // Fresh, so a newcomer finds itself ranked.
        self.world.standings(&mut self.standings);
        outbound.send(&codec::push(Message::WorldStandings(top_standings(
            &self.world,
            &self.standings,
            self.spectator_count(),
        ))));
    }

    fn remove_person(&mut self, slot: PlayerSlot) {
        self.world.leave(slot);
        if let Some(entry) = self.people.get_mut(slot.index()) {
            *entry = None;
        }
    }

    fn leave(&mut self, session: &SessionId) {
        let Some(member) = self.members.remove(session) else {
            return;
        };
        if let MemberRole::Player(slot) = member.role {
            self.remove_person(slot);
        }
    }

    fn detach(&mut self, session: &SessionId, connection: ConnectionId) {
        let Some(member) = self.members.get_mut(session) else {
            return;
        };
        if !member.presence.is_connection(connection) {
            return;
        }
        member.presence = Presence::Away {
            since: Instant::now(),
        };
        // An away player's pieces stop where they are instead of swimming on or gathering.
        if let MemberRole::Player(slot) = member.role {
            self.world.stop_steering(slot);
        }
    }

    /// The member's role if the command comes from its current connection.
    fn role_of(&self, session: &SessionId, connection: ConnectionId) -> Option<MemberRole> {
        self.members
            .get(session)
            .filter(|member| member.presence.is_connection(connection))
            .map(|member| member.role)
    }

    fn input(&mut self, session: &SessionId, connection: ConnectionId, input: &proto::WorldInput) {
        let Some(MemberRole::Player(slot)) = self.role_of(session, connection) else {
            return;
        };
        let Some(proto::world_input::Game::Amoebae(input)) = &input.game else {
            return;
        };
        if let Some(target) = &input.target {
            self.world
                .set_target(slot, WorldPoint::from_target_input(target.x, target.y));
        }
        if input.split {
            self.world.press_split(slot);
        }
        if input.eject {
            self.world.press_eject(slot);
        }
    }

    fn respawn(&mut self, session: &SessionId, connection: ConnectionId, reply: &ReplyTo) {
        let request_id = reply.request_id;
        let Some(MemberRole::Player(slot)) = self.role_of(session, connection) else {
            return reply.send(&codec::error(
                request_id,
                proto::ErrorCode::NotInWorld,
                "not a player",
            ));
        };
        let answer = match self.world.respawn(slot) {
            // A second tap that arrives after the first one respawned: the player is in, as asked.
            Ok(()) | Err(RespawnRefusal::StillAlive) => {
                codec::reply(request_id, Message::Ack(proto::Ack {}))
            }
            Err(refusal @ RespawnRefusal::NoSuchPlayer) => codec::error(
                request_id,
                proto::ErrorCode::NotInWorld,
                refusal.to_string(),
            ),
            Err(refusal @ RespawnRefusal::NotAPerson) => codec::error(
                request_id,
                proto::ErrorCode::InvalidRequest,
                refusal.to_string(),
            ),
        };
        reply.send(&answer);
    }

    fn set_camera(
        &mut self,
        session: &SessionId,
        connection: ConnectionId,
        reply: &ReplyTo,
        request: proto::SetWorldCamera,
    ) {
        let request_id = reply.request_id;
        let Some(MemberRole::Spectator(_)) = self.role_of(session, connection) else {
            return reply.send(&codec::error(
                request_id,
                proto::ErrorCode::NotInWorld,
                "not a spectator",
            ));
        };
        let Some(camera) = Camera::parse(request) else {
            return reply.send(&codec::error(
                request_id,
                proto::ErrorCode::InvalidRequest,
                "no camera given",
            ));
        };
        // A player picked from a roster a moment old may be gone: follow the leader, as for a
        // followed player who leaves, rather than whoever takes the slot next.
        let camera = match camera {
            Camera::Follow(slot) if self.world.player_info(slot).is_none() => Camera::Leader,
            camera => camera,
        };
        if let Some(member) = self.members.get_mut(session) {
            member.role = MemberRole::Spectator(camera);
        }
        reply.send(&codec::reply(request_id, Message::Ack(proto::Ack {})));
    }

    pub(super) fn tick(&mut self) {
        let started = Instant::now();
        self.drop_long_away();
        self.world.step();
        self.pass_on_events();
        let stepped = Instant::now();
        self.send_players_changed();
        self.world.standings(&mut self.standings);
        self.place_of.fill(0);
        for (index, standing) in self.standings.iter().enumerate() {
            if let Some(place) = self.place_of.get_mut(standing.slot.index()) {
                *place = u32::try_from(index + 1).unwrap_or(u32::MAX);
            }
        }
        if self.world.tick().0.is_multiple_of(STANDINGS_EVERY_TICKS) {
            self.send_standings();
        }
        let frame_bytes = self.send_snapshots();
        self.report_summary();
        let load = WorldLoad {
            people: self.world.people_count(),
            members: self.members.len(),
            cells: self.world.cell_count(),
        };
        let times = TickTimes {
            started,
            stepped,
            finished: Instant::now(),
        };
        self.stats.record(times, frame_bytes, load);
    }

    fn drop_long_away(&mut self) {
        let grace = self.timing.world_away_grace;
        let now = Instant::now();
        let gone: Vec<SessionId> = self
            .members
            .iter()
            .filter(|(_, member)| {
                matches!(member.presence, Presence::Away { since } if now.saturating_duration_since(since) >= grace)
            })
            .map(|(session, _)| session.clone())
            .collect();
        for session in gone {
            self.leave(&session);
        }
    }

    fn pass_on_events(&mut self) {
        for event in self.world.events() {
            match *event {
                WorldEvent::PlayerJoined { slot } => {
                    if !self.touched.contains(&slot) {
                        self.touched.push(slot);
                    }
                }
                WorldEvent::PlayerLeft { slot } => {
                    if !self.touched.contains(&slot) {
                        self.touched.push(slot);
                    }
                    // The slot may be taken by someone else at once: follow the leader instead.
                    for member in self.members.values_mut() {
                        if member.role == MemberRole::Spectator(Camera::Follow(slot)) {
                            member.role = MemberRole::Spectator(Camera::Leader);
                        }
                    }
                }
                WorldEvent::Eaten { victim, eater } => {
                    let died = codec::push(Message::WorldPlayerOut(proto::WorldPlayerOut {
                        game: Some(proto::world_player_out::Game::Amoebae(proto::AmoebaeOut {
                            eater_slot: eater.index() as u32,
                        })),
                    }));
                    for member in self.members.values() {
                        if member.role == MemberRole::Player(victim)
                            && let Some(outbound) = member.presence.outbound()
                        {
                            outbound.send(&died);
                        }
                    }
                }
            }
        }
        self.world.clear_events();
    }

    fn send_players_changed(&mut self) {
        if self.touched.is_empty() {
            return;
        }
        let people = &self.people;
        let person_of = |slot: usize| people.get(slot).and_then(Option::as_ref);
        let changed = players_changed(&self.world, &self.touched, person_of);
        self.touched.clear();
        self.broadcast(&codec::push(Message::WorldPlayersChanged(changed)));
    }

    fn send_standings(&mut self) {
        let standings = top_standings(&self.world, &self.standings, self.spectator_count());
        self.broadcast(&codec::push(Message::WorldStandings(standings)));
    }

    /// One encoding for every connected member.
    fn broadcast(&self, message: &proto::ServerMessage) {
        let encoded = codec::encode(message);
        for member in self.members.values() {
            if let Some(outbound) = member.presence.outbound() {
                outbound.send_encoded(encoded.clone());
            }
        }
    }

    fn send_snapshots(&mut self) -> usize {
        let mut sent = 0;
        let leader = self.standings.first().map(|standing| standing.slot);
        let world = &self.world;
        for member in self.members.values_mut() {
            let Some(outbound) = member.presence.outbound() else {
                continue;
            };
            let (area, own) = match member.role {
                MemberRole::Player(slot) => (view_of(world, Some(slot)), Some(slot)),
                MemberRole::Spectator(Camera::Free(area)) => (area, None),
                MemberRole::Spectator(Camera::Follow(slot)) => (
                    view_of(
                        world,
                        Some(slot)
                            .filter(|slot| world.status_of(*slot).is_some())
                            .or(leader),
                    ),
                    None,
                ),
                MemberRole::Spectator(Camera::Leader) => (view_of(world, leader), None),
            };
            let tick = world.tick().0;
            member.frame.place = own
                .and_then(|slot| self.place_of.get(slot.index()))
                .copied()
                .unwrap_or(0);
            // Players get every frame, however wide their view: they steer by it.
            if own.is_none() && !snapshot::frame_due(area, tick) {
                continue;
            }
            member.frame.tick = tick;
            if let Some(proto::world_frame::Game::Amoebae(snapshot)) = &mut member.frame.game {
                snapshot::fill(world, area, own, snapshot);
            }
            if let Some(frame) = snapshot::encode_frame(&member.frame, &mut member.encoded) {
                sent += frame.len();
                outbound.send_binary(frame);
            }
        }
        sent
    }

    fn report_summary(&mut self) {
        let summary = proto::WorldPopulation {
            world: proto::WorldKind::Amoebae as i32,
            people: u32::try_from(self.world.people_count()).unwrap_or(u32::MAX),
            spectators: u32::try_from(self.spectator_count()).unwrap_or(u32::MAX),
        };
        let now = Instant::now();
        let due = self.last_summary_sent.is_none_or(|sent| {
            now.saturating_duration_since(sent) >= self.timing.world_summary_every
        });
        if summary != self.last_summary && due {
            self.last_summary = summary;
            self.last_summary_sent = Some(now);
            self.hub.send(HubCommand::WorldPopulation(summary));
        }
    }
}

/// The player's view, or the whole map when there is nobody to follow.
fn view_of(world: &World, slot: Option<PlayerSlot>) -> ViewArea {
    slot.and_then(|slot| world.status_of(slot)).map_or(
        ViewArea {
            center: WorldPoint::new(MAP_SIDE * 0.5, MAP_SIDE * 0.5),
            half_side: MAP_SIDE * 0.5,
        },
        |status| status.view,
    )
}

fn world_joined(role: MemberRole) -> proto::WorldJoined {
    let (role, slot) = match role {
        MemberRole::Player(slot) => (WorldRole::Player, Some(slot.index() as u32)),
        MemberRole::Spectator(_) => (WorldRole::Spectator, None),
    };
    proto::WorldJoined {
        world: proto::WorldKind::Amoebae as i32,
        role: role.to_wire() as i32,
        slot,
        ticks_per_second: TICKS_PER_SECOND,
        max_people: MAX_PEOPLE as u32,
        game: Some(proto::world_joined::Game::Amoebae(proto::AmoebaeRules {
            map_side: MAP_SIDE as u32,
            food_radius: FOOD_RADIUS.round() as u32,
            ejected_radius: Mass::new(EJECTED_MASS).radius().round() as u32,
            eject_interval_ticks: EJECT_INTERVAL_TICKS as u32,
        })),
    }
}
