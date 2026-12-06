//! The world actor driven command by command and tick by tick, without sockets.

use std::collections::BTreeMap;
use std::time::Duration;

use mg_protocol::proto;
use mg_protocol::proto::server_message::Message;
use tokio::sync::mpsc;

use super::ReplyTo;
use super::camera::Camera;
use super::member_role::MemberRole;
use super::world_actor::WorldActor;
use super::world_command::WorldCommand;
use super::world_role::WorldRole;
use crate::hub::HubHandle;
use crate::ids::{ConnectionId, SessionId};
use crate::limits::Limits;
use crate::outbound::{Outbound, OutboundReceiver};
use crate::outbound_frame::OutboundFrame;
use crate::timing::Timing;

fn actor() -> WorldActor {
    // The hub hears world summaries; nobody listens here.
    let (sender, _ignored) = mpsc::unbounded_channel();
    WorldActor::new(
        1,
        HubHandle::new(sender),
        Timing::default(),
        Duration::from_secs(60),
    )
}

struct Client {
    session: SessionId,
    connection: ConnectionId,
    outbound: Outbound,
    receiver: OutboundReceiver,
}

fn client() -> Client {
    let connection = ConnectionId::next();
    let (outbound, receiver) = Outbound::channel(connection);
    Client {
        session: SessionId::random(),
        connection,
        outbound,
        receiver,
    }
}

fn join(actor: &mut WorldActor, client: &Client, role: WorldRole) {
    join_as(actor, client, role, "");
}

fn join_as(actor: &mut WorldActor, client: &Client, role: WorldRole, name: &str) {
    actor.handle(WorldCommand::Join {
        session: client.session.clone(),
        connection: client.connection,
        identity: proto::Identity {
            display_name: name.into(),
            ..proto::Identity::default()
        },
        outbound: client.outbound.clone(),
        request_id: 1,
        role,
    });
}

/// Text messages queued for the client, binary frames skipped.
fn messages(client: &mut Client) -> Vec<proto::ServerMessage> {
    let mut found = Vec::new();
    while let Some(frame) = client.receiver.try_next() {
        if let Some(text) = frame.as_text() {
            found.push(serde_json::from_str(text).unwrap());
        }
    }
    found
}

fn binary_frames(client: &mut Client) -> usize {
    let mut count = 0;
    while let Some(frame) = client.receiver.try_next() {
        if matches!(frame, OutboundFrame::Binary(_)) {
            count += 1;
        }
    }
    count
}

/// Everything queued for the client, in order.
enum Queued {
    Text(proto::ServerMessage),
    Frame(proto::WorldFrame),
}

fn queued(client: &mut Client) -> Vec<Queued> {
    let mut found = Vec::new();
    while let Some(frame) = client.receiver.try_next() {
        match frame {
            OutboundFrame::Binary(bytes) => {
                found.push(Queued::Frame(prost::Message::decode(bytes).unwrap()));
            }
            text => found.push(Queued::Text(
                serde_json::from_str(text.as_text().unwrap()).unwrap(),
            )),
        }
    }
    found
}

/// Who holds each slot, as a client learns it.
#[derive(Default)]
struct PlayerBook(BTreeMap<u32, String>);

impl PlayerBook {
    fn learn(&mut self, message: &proto::ServerMessage) {
        let name = |player: &proto::WorldPlayer| match &player.who {
            Some(proto::world_player::Who::Person(identity)) => identity.display_name.clone(),
            Some(proto::world_player::Who::BotName(index)) => format!("bot {index}"),
            None => String::new(),
        };
        match &message.message {
            Some(Message::WorldPlayers(all)) => {
                self.0 = all.players.iter().map(|p| (p.slot, name(p))).collect();
            }
            Some(Message::WorldPlayersChanged(changed)) => {
                for slot in &changed.left {
                    self.0.remove(slot);
                }
                for player in &changed.joined {
                    self.0.insert(player.slot, name(player));
                }
            }
            _ => {}
        }
    }

    fn slot_of(&self, name: &str) -> Option<u32> {
        self.0
            .iter()
            .find(|(_, held)| *held == name)
            .map(|(slot, _)| *slot)
    }
}

fn player_slot(actor: &WorldActor, client: &Client) -> u32 {
    match role(actor, client) {
        MemberRole::Player(slot) => slot.index() as u32,
        MemberRole::Spectator(_) => panic!("a player"),
    }
}

fn error_code(message: &proto::ServerMessage) -> Option<i32> {
    match &message.message {
        Some(Message::Error(error)) => Some(error.code),
        _ => None,
    }
}

fn role(actor: &WorldActor, client: &Client) -> MemberRole {
    actor.member_role(&client.session).expect("a member")
}

#[test]
fn switching_to_spectator_respects_the_spectator_cap() {
    let mut actor = actor();
    let spectators: Vec<Client> = (0..Limits::MAX_WORLD_SPECTATORS)
        .map(|_| client())
        .collect();
    for spectator in &spectators {
        join(&mut actor, spectator, WorldRole::Spectator);
    }
    let mut player = client();
    join(&mut actor, &player, WorldRole::Player);
    messages(&mut player);

    join(&mut actor, &player, WorldRole::Spectator);
    let refused = messages(&mut player);
    assert_eq!(
        error_code(&refused[0]),
        Some(proto::ErrorCode::WorldFull as i32)
    );
    assert!(
        matches!(role(&actor, &player), MemberRole::Player(_)),
        "still playing"
    );
}

#[test]
fn a_spectator_joining_again_follows_the_leader() {
    let mut actor = actor();
    let player = client();
    join(&mut actor, &player, WorldRole::Player);
    let MemberRole::Player(slot) = role(&actor, &player) else {
        panic!("a player");
    };
    let watcher = client();
    join(&mut actor, &watcher, WorldRole::Spectator);
    actor.handle(WorldCommand::SetCamera {
        session: watcher.session.clone(),
        connection: watcher.connection,
        reply: ReplyTo {
            request_id: 2,
            outbound: watcher.outbound.clone(),
        },
        camera: proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::FollowSlot(
                slot.index() as u32
            )),
        },
    });
    assert!(matches!(
        role(&actor, &watcher),
        MemberRole::Spectator(Camera::Follow(_))
    ));
    join(&mut actor, &watcher, WorldRole::Spectator);
    assert_eq!(
        role(&actor, &watcher),
        MemberRole::Spectator(Camera::Leader)
    );
}

#[test]
fn a_spectator_whose_player_leaves_follows_the_leader_not_the_next_in_the_slot() {
    let mut actor = actor();
    let player = client();
    join(&mut actor, &player, WorldRole::Player);
    let MemberRole::Player(slot) = role(&actor, &player) else {
        panic!("a player");
    };
    let watcher = client();
    join(&mut actor, &watcher, WorldRole::Spectator);
    actor.handle(WorldCommand::SetCamera {
        session: watcher.session.clone(),
        connection: watcher.connection,
        reply: ReplyTo {
            request_id: 2,
            outbound: watcher.outbound.clone(),
        },
        camera: proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::FollowSlot(
                slot.index() as u32
            )),
        },
    });
    actor.handle(WorldCommand::Leave {
        session: player.session.clone(),
        reply: None,
    });
    actor.tick();
    assert_eq!(
        role(&actor, &watcher),
        MemberRole::Spectator(Camera::Leader)
    );
}

#[test]
fn requests_are_answered_on_the_connection_that_sent_them_and_fire_and_forget_is_not() {
    let mut actor = actor();
    let mut outsider = client();
    for request_id in [0, 7] {
        actor.handle(WorldCommand::Respawn {
            session: outsider.session.clone(),
            connection: outsider.connection,
            reply: ReplyTo {
                request_id,
                outbound: outsider.outbound.clone(),
            },
        });
    }
    let answers = messages(&mut outsider);
    assert_eq!(answers.len(), 1, "only the request with an id is answered");
    assert_eq!(answers[0].request_id, 7);
    assert_eq!(
        error_code(&answers[0]),
        Some(proto::ErrorCode::NotInWorld as i32)
    );
}

#[test]
fn a_whole_map_view_gets_a_frame_every_third_tick() {
    let mut actor = actor();
    let mut watcher = client();
    join(&mut actor, &watcher, WorldRole::Spectator);
    actor.handle(WorldCommand::SetCamera {
        session: watcher.session.clone(),
        connection: watcher.connection,
        reply: ReplyTo {
            request_id: 0,
            outbound: watcher.outbound.clone(),
        },
        camera: proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::Free(proto::FreeCamera {
                center_x: 3000,
                center_y: 3000,
                half_side: 100_000,
            })),
        },
    });
    for _ in 0..9 {
        actor.tick();
    }
    assert_eq!(binary_frames(&mut watcher), 3);
}

#[test]
fn following_a_slot_nobody_holds_follows_the_leader() {
    let mut actor = actor();
    let watcher = client();
    join(&mut actor, &watcher, WorldRole::Spectator);
    actor.handle(WorldCommand::SetCamera {
        session: watcher.session.clone(),
        connection: watcher.connection,
        reply: ReplyTo {
            request_id: 0,
            outbound: watcher.outbound.clone(),
        },
        camera: proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::FollowSlot(119)),
        },
    });
    assert_eq!(
        role(&actor, &watcher),
        MemberRole::Spectator(Camera::Leader)
    );
}

#[test]
fn a_newcomer_hears_of_every_player_before_any_frame_shows_them() {
    let mut actor = actor();
    let ada = client();
    join_as(&mut actor, &ada, WorldRole::Player, "Ada");
    actor.tick();
    // Bob joins between ticks, and Cat right after him, before the world has stepped.
    let bob = client();
    join_as(&mut actor, &bob, WorldRole::Player, "Bob");
    let mut cat = client();
    join_as(&mut actor, &cat, WorldRole::Spectator, "Cat");
    actor.tick();

    let mut book = PlayerBook::default();
    let mut frames = 0;
    for item in queued(&mut cat) {
        match item {
            Queued::Text(message) => book.learn(&message),
            Queued::Frame(_) => {
                frames += 1;
                assert!(book.slot_of("Ada").is_some() && book.slot_of("Bob").is_some());
            }
        }
    }
    assert!(frames > 0);
    assert_eq!(book.slot_of("Bob"), Some(player_slot(&actor, &bob)));
}

#[test]
fn a_slot_that_changes_hands_between_ticks_is_reported_with_its_newcomer() {
    let mut actor = actor();
    let mut watcher = client();
    join_as(&mut actor, &watcher, WorldRole::Spectator, "Watcher");
    let ada = client();
    join_as(&mut actor, &ada, WorldRole::Player, "Ada");
    actor.tick();
    let mut book = PlayerBook::default();
    for item in queued(&mut watcher) {
        if let Queued::Text(message) = item {
            book.learn(&message);
        }
    }
    let slot = book.slot_of("Ada").expect("Ada listed");

    actor.handle(WorldCommand::Leave {
        session: ada.session.clone(),
        reply: None,
    });
    let bob = client();
    join_as(&mut actor, &bob, WorldRole::Player, "Bob");
    assert_eq!(player_slot(&actor, &bob), slot, "Bob takes Ada's slot");
    actor.tick();
    for item in queued(&mut watcher) {
        if let Queued::Text(message) = item {
            book.learn(&message);
        }
    }
    assert_eq!(book.slot_of("Bob"), Some(slot));
    assert_eq!(book.slot_of("Ada"), None);
}

#[test]
fn someone_who_comes_and_goes_within_a_tick_is_reported_gone() {
    let mut actor = actor();
    let mut watcher = client();
    join_as(&mut actor, &watcher, WorldRole::Spectator, "Watcher");
    actor.tick();
    let ada = client();
    join_as(&mut actor, &ada, WorldRole::Player, "Ada");
    actor.handle(WorldCommand::Leave {
        session: ada.session.clone(),
        reply: None,
    });
    actor.tick();
    let mut book = PlayerBook::default();
    for item in queued(&mut watcher) {
        if let Queued::Text(message) = item {
            book.learn(&message);
        }
    }
    assert_eq!(book.slot_of("Ada"), None);
}

#[test]
fn frames_carry_a_players_place_and_none_for_a_spectator() {
    let mut actor = actor();
    let mut ada = client();
    join_as(&mut actor, &ada, WorldRole::Player, "Ada");
    let mut watcher = client();
    join_as(&mut actor, &watcher, WorldRole::Spectator, "Watcher");
    actor.tick();
    let place_in = |client: &mut Client| {
        queued(client)
            .into_iter()
            .find_map(|item| match item {
                Queued::Frame(frame) => Some(frame.place),
                Queued::Text(_) => None,
            })
            .expect("a frame")
    };
    assert!(place_in(&mut ada) >= 1);
    assert_eq!(place_in(&mut watcher), 0);
}
