//! The Amoebae world end to end: joining, snapshots, input, spectators, leaving and resuming.

mod support;

use std::time::Duration;

use mg_protocol::proto;
use mg_protocol::proto::client_message::Message as Request;
use mg_protocol::proto::server_message::Message as Reply;
use support::{TestServer, expect_error, expect_ok, quick_timing};

fn join(role: proto::WorldRole) -> Request {
    Request::JoinWorld(proto::JoinWorld { role: role as i32 })
}

fn joined(reply: Reply) -> proto::WorldJoined {
    match reply {
        Reply::WorldJoined(joined) => joined,
        other => panic!("expected WorldJoined, got {other:?}"),
    }
}

fn roster(message: &proto::ServerMessage) -> Option<proto::WorldRoster> {
    match &message.message {
        Some(Reply::WorldRoster(roster)) => Some(roster.clone()),
        _ => None,
    }
}

fn person_named(roster: &proto::WorldRoster, name: &str) -> Option<u32> {
    roster.players.iter().find_map(|player| match &player.who {
        Some(proto::world_player::Who::Person(identity)) if identity.display_name == name => {
            Some(player.slot)
        }
        _ => None,
    })
}

fn own_cell_x(snapshot: &proto::AmoebaeSnapshot, slot: u32) -> Option<u32> {
    snapshot
        .cell_owners
        .iter()
        .position(|&owner| owner == slot)
        .and_then(|index| snapshot.cell_x.get(index).copied())
}

#[tokio::test]
async fn a_player_joins_sees_the_world_and_steers() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let welcome = joined(ada.request(join(proto::WorldRole::Player)).await);
    assert_eq!(welcome.role, proto::WorldRole::Player as i32);
    assert_eq!(welcome.map_side, 6000);
    let slot = welcome.slot.expect("a player has a slot");

    let listed = ada.expect(roster).await;
    assert_eq!(person_named(&listed, "Ada"), Some(slot));
    assert!(
        listed
            .players
            .iter()
            .any(|player| matches!(player.who, Some(proto::world_player::Who::BotName(_))))
    );

    let first = ada.snapshot().await;
    let own = first.own.expect("a player sees itself");
    assert_eq!(own.slot, slot);
    assert_eq!(own.life, proto::AmoebaeLife::Protected as i32);
    assert!(!first.food_x.is_empty());
    let start_x = own_cell_x(&first, slot).expect("its own cell is in view");

    ada.send(Request::WorldInput(proto::WorldInput {
        target_x: 6000,
        target_y: first.cell_y[first.cell_owners.iter().position(|&o| o == slot).unwrap()] as i32,
        split: false,
        eject: false,
    }))
    .await;
    let mut moved = false;
    for _ in 0..50 {
        let snapshot = ada.snapshot().await;
        if own_cell_x(&snapshot, slot).is_some_and(|x| x > start_x + 20) {
            moved = true;
            break;
        }
        if own_cell_x(&snapshot, slot).is_none() {
            // Eaten by a bot meanwhile: steering was received all the same if it moved before.
            break;
        }
    }
    assert!(moved, "the cell swam towards the target");
}

#[tokio::test]
async fn a_spectator_has_no_cell_and_a_free_camera_may_show_the_whole_map() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut watcher = server.guest("Watcher").await.client;
    let welcome = joined(watcher.request(join(proto::WorldRole::Spectator)).await);
    assert_eq!(welcome.slot, None);
    let following = watcher.snapshot().await;
    assert!(following.own.is_none());
    assert!(!following.cell_ids.is_empty(), "the leader's surroundings");

    let reply = watcher
        .request(Request::SetWorldCamera(proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::Free(proto::FreeCamera {
                center_x: 3000,
                center_y: 3000,
                half_side: 1_000_000,
            })),
        }))
        .await;
    expect_ok(reply);
    let whole = loop {
        let snapshot = watcher.snapshot().await;
        if snapshot.view_half_side > 3000 {
            break snapshot;
        }
    };
    assert_eq!(
        whole.view_half_side, 4500,
        "clamped to the map with a margin"
    );
    assert!(whole.food_x.is_empty(), "food is left out of a wide view");
    assert!(!whole.virus_x.is_empty());

    // Spectators cannot steer or respawn.
    let refused = watcher.request(Request::Respawn(proto::Respawn {})).await;
    expect_error(refused, proto::ErrorCode::NotInWorld);
}

#[tokio::test]
async fn others_see_who_plays_and_a_leaver_is_gone_from_the_roster() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let mut bob = server.guest("Bob").await.client;
    joined(ada.request(join(proto::WorldRole::Player)).await);

    let summary = bob
        .expect(|message| match &message.message {
            Some(Reply::WorldSummary(summary)) if summary.people == 1 => Some(*summary),
            _ => None,
        })
        .await;
    assert_eq!(summary.spectators, 0);

    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    bob.expect(|message| roster(message).filter(|r| person_named(r, "Ada").is_some()))
        .await;
    expect_ok(ada.request(Request::LeaveWorld(proto::LeaveWorld {})).await);
    bob.expect(|message| roster(message).filter(|r| person_named(r, "Ada").is_none()))
        .await;
}

#[tokio::test]
async fn a_resume_takes_the_same_cell_back_and_a_long_absence_gives_it_up() {
    let server = TestServer::start_with(|config| {
        config.timing = quick_timing();
        config.timing.world_away_grace = Duration::from_millis(300);
    })
    .await;
    let signed_in = server.guest("Ada").await;
    let token = signed_in.welcome.resume_token.clone();
    let mut ada = signed_in.client;
    let slot = joined(ada.request(join(proto::WorldRole::Player)).await).slot;
    drop(ada);

    let mut again = server.client().await;
    again.hello_guest("Ada", &token).await.expect("resumed");
    let rejoined = again
        .expect(|message| match &message.message {
            Some(Reply::WorldJoined(joined)) => Some(*joined),
            _ => None,
        })
        .await;
    assert_eq!(rejoined.slot, slot, "the same cell");
    drop(again);

    let mut bob = server.guest("Bob").await.client;
    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    bob.expect(|message| roster(message).filter(|r| person_named(r, "Ada").is_none()))
        .await;
}

#[tokio::test]
async fn an_unknown_role_is_refused() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let reply = ada.request(join(proto::WorldRole::Unspecified)).await;
    expect_error(reply, proto::ErrorCode::InvalidRequest);
}
