//! The world actor driven command by command and tick by tick, without sockets.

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
    actor.handle(WorldCommand::Join {
        session: client.session.clone(),
        connection: client.connection,
        identity: proto::Identity::default(),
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
