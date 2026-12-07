//! The Amoebae world end to end: joining, snapshots, input, spectators, leaving and resuming.

mod support;

use std::collections::BTreeMap;
use std::time::Duration;

use mg_protocol::proto;
use mg_protocol::proto::client_message::Message as Request;
use mg_protocol::proto::server_message::Message as Reply;
use support::{TestServer, expect_error, expect_ok, quick_timing};

fn join(role: proto::WorldRole) -> Request {
    Request::JoinWorld(proto::JoinWorld {
        world: proto::WorldKind::Amoebae as i32,
        role: role as i32,
    })
}

/// As the app does after signing in.
async fn watch_summary(client: &mut support::Client) {
    client
        .send(Request::WatchWorldSummary(proto::WatchWorldSummary {}))
        .await;
}

fn joined(reply: Reply) -> proto::WorldJoined {
    match reply {
        Reply::WorldJoined(joined) => joined,
        other => panic!("expected WorldJoined, got {other:?}"),
    }
}

/// Who holds each slot, as a client learns it from `WorldPlayers` (in full, on joining) and
/// `WorldPlayersChanged`.
#[derive(Default)]
struct PlayerBook {
    players: BTreeMap<u32, proto::WorldPlayer>,
    complete: bool,
}

impl PlayerBook {
    /// Whether the message told who plays.
    fn learn(&mut self, message: &proto::ServerMessage) -> bool {
        match &message.message {
            Some(Reply::WorldPlayers(all)) => {
                self.players = all.players.iter().map(|p| (p.slot, p.clone())).collect();
                self.complete = true;
                true
            }
            Some(Reply::WorldPlayersChanged(changed)) => {
                for slot in &changed.left {
                    self.players.remove(slot);
                }
                for player in &changed.joined {
                    self.players.insert(player.slot, player.clone());
                }
                true
            }
            _ => false,
        }
    }

    fn person_named(&self, name: &str) -> Option<u32> {
        self.players.values().find_map(|player| match &player.who {
            Some(proto::world_player::Who::Person(identity)) if identity.display_name == name => {
                Some(player.slot)
            }
            _ => None,
        })
    }

    fn has_bots(&self) -> bool {
        self.players
            .values()
            .any(|player| matches!(player.who, Some(proto::world_player::Who::BotName(_))))
    }
}

/// Reads messages, keeping `book` up to date, until it is complete and `done` holds.
async fn until_players(
    client: &mut support::Client,
    book: &mut PlayerBook,
    done: impl Fn(&PlayerBook) -> bool,
) {
    client
        .expect(|message| (book.learn(message) && book.complete && done(book)).then_some(()))
        .await;
}

fn standings(message: &proto::ServerMessage) -> Option<proto::WorldStandings> {
    match &message.message {
        Some(Reply::WorldStandings(standings)) => Some(standings.clone()),
        _ => None,
    }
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
    assert_eq!(welcome.world, proto::WorldKind::Amoebae as i32);
    let Some(proto::world_joined::Game::Amoebae(rules)) = welcome.game else {
        panic!("Amoebae rules");
    };
    assert_eq!(rules.map_side, 6000);
    let slot = welcome.slot.expect("a player has a slot");

    let mut book = PlayerBook::default();
    until_players(&mut ada, &mut book, |book| {
        book.person_named("Ada") == Some(slot)
    })
    .await;
    assert!(book.has_bots());
    let table = ada.expect(standings).await;
    assert!(table.players >= 2, "the bots and Ada");
    // A newcomer may not be in the top yet: its place comes in its frames.
    let place = ada.frame().await.place;
    assert!(
        (1..=table.players).contains(&place),
        "place {place} of {}",
        table.players
    );

    let first = ada.snapshot().await;
    let own = first.own.expect("a player sees itself");
    assert_eq!(own.slot, slot);
    assert_eq!(own.life, proto::AmoebaeLife::Protected as i32);
    assert!(!first.food_x.is_empty());
    let start_x = own_cell_x(&first, slot).expect("its own cell is in view");

    // Towards the farther wall, so the cell has room to swim whatever its spawn point.
    let east = start_x < 3000;
    ada.send(Request::WorldInput(proto::WorldInput {
        game: Some(proto::world_input::Game::Amoebae(proto::AmoebaeInput {
            target: Some(proto::AmoebaeTarget {
                x: if east { 6000 } else { 0 },
                y: first.cell_y[first.cell_owners.iter().position(|&o| o == slot).unwrap()] as i32,
            }),
            split: false,
            eject: false,
        })),
    }))
    .await;
    let mut moved = false;
    for _ in 0..50 {
        let snapshot = ada.snapshot().await;
        let swam = |x: u32| {
            if east {
                x > start_x + 20
            } else {
                x + 20 < start_x
            }
        };
        if own_cell_x(&snapshot, slot).is_some_and(swam) {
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
    assert!(!whole.food_x.is_empty(), "food shows from afar too");
    assert!(!whole.virus_x.is_empty());

    // Spectators cannot steer or respawn.
    let refused = watcher.request(Request::Respawn(proto::Respawn {})).await;
    expect_error(refused, proto::ErrorCode::NotInWorld);
}

#[tokio::test]
async fn others_see_who_plays_and_a_leaver_is_gone() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let mut bob = server.guest("Bob").await.client;
    watch_summary(&mut bob).await;
    joined(ada.request(join(proto::WorldRole::Player)).await);

    let summary = bob
        .expect(|message| match &message.message {
            Some(Reply::WorldSummary(summary)) => summary
                .worlds
                .iter()
                .find(|population| population.world == proto::WorldKind::Amoebae as i32)
                .filter(|population| population.people == 1)
                .copied(),
            _ => None,
        })
        .await;
    assert_eq!(summary.spectators, 0);

    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    let mut book = PlayerBook::default();
    until_players(&mut bob, &mut book, |book| {
        book.person_named("Ada").is_some()
    })
    .await;
    expect_ok(ada.request(Request::LeaveWorld(proto::LeaveWorld {})).await);
    until_players(&mut bob, &mut book, |book| {
        book.person_named("Ada").is_none()
    })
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

    // The client asks to be in the world again after a resume; the cell is still there.
    let mut again = server.client().await;
    again.hello_guest("Ada", &token).await.expect("resumed");
    let rejoined = joined(again.request(join(proto::WorldRole::Player)).await);
    assert_eq!(rejoined.slot, slot, "the same cell");
    drop(again);

    let mut bob = server.guest("Bob").await.client;
    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    let mut book = PlayerBook::default();
    until_players(&mut bob, &mut book, |book| {
        book.person_named("Ada").is_none()
    })
    .await;
}

#[tokio::test]
async fn a_resume_alone_does_not_bring_a_session_back_into_the_world() {
    // A reloaded page resumes the session but may not want the world: without a new JoinWorld
    // the cell goes when the grace runs out, and no snapshots reach the page meanwhile.
    let server = TestServer::start_with(|config| {
        config.timing = quick_timing();
        config.timing.world_away_grace = Duration::from_millis(300);
    })
    .await;
    let signed_in = server.guest("Ada").await;
    let token = signed_in.welcome.resume_token.clone();
    let mut ada = signed_in.client;
    joined(ada.request(join(proto::WorldRole::Player)).await);
    drop(ada);

    let mut reloaded = server.client().await;
    reloaded.hello_guest("Ada", &token).await.expect("resumed");
    let mut bob = server.guest("Bob").await.client;
    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    let mut book = PlayerBook::default();
    until_players(&mut bob, &mut book, |book| {
        book.person_named("Ada").is_none()
    })
    .await;
    // Joining now gets a new cell rather than the old one's snapshots having kept coming.
    let fresh = joined(reloaded.request(join(proto::WorldRole::Player)).await);
    assert!(fresh.slot.is_some());
}

#[tokio::test]
async fn leaving_right_after_joining_leaves() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let join_id = ada.send(join(proto::WorldRole::Player)).await;
    let leave_id = ada.send(Request::LeaveWorld(proto::LeaveWorld {})).await;
    joined(ada.reply_to(join_id).await);
    expect_ok(ada.reply_to(leave_id).await);

    let mut bob = server.guest("Bob").await.client;
    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    let mut book = PlayerBook::default();
    until_players(&mut bob, &mut book, |_| true).await;
    assert_eq!(book.person_named("Ada"), None);
}

#[tokio::test]
async fn an_unknown_world_is_refused() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let reply = ada
        .request(Request::JoinWorld(proto::JoinWorld {
            world: proto::WorldKind::Unspecified as i32,
            role: proto::WorldRole::Player as i32,
        }))
        .await;
    expect_error(reply, proto::ErrorCode::InvalidRequest);
}

#[tokio::test]
async fn an_unknown_role_is_refused() {
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut ada = server.guest("Ada").await.client;
    let reply = ada.request(join(proto::WorldRole::Unspecified)).await;
    expect_error(reply, proto::ErrorCode::InvalidRequest);
}

#[tokio::test]
async fn a_session_taken_over_by_another_tab_leaves_the_world_unless_that_tab_joins() {
    let server = TestServer::start_with(|config| {
        config.timing = quick_timing();
        config.timing.world_away_grace = Duration::from_millis(300);
    })
    .await;
    let signed_in = server.guest("Ada").await;
    let token = signed_in.welcome.resume_token.clone();
    let mut first_tab = signed_in.client;
    joined(first_tab.request(join(proto::WorldRole::Player)).await);

    // A second tab resumes the same session while the first is still connected.
    let mut second_tab = server.client().await;
    second_tab
        .hello_guest("Ada", &token)
        .await
        .expect("resumed");
    assert!(first_tab.closed().await, "the first tab is cut off");

    let mut bob = server.guest("Bob").await.client;
    joined(bob.request(join(proto::WorldRole::Spectator)).await);
    let mut book = PlayerBook::default();
    until_players(&mut bob, &mut book, |book| {
        book.person_named("Ada").is_none()
    })
    .await;
}

#[tokio::test]
async fn a_client_that_did_not_ask_gets_no_world_summary() {
    // Network bots built before worlds existed refuse messages they do not know.
    let server = TestServer::start_with(|config| config.timing = quick_timing()).await;
    let mut watcher = server.guest("Watcher").await.client;
    watch_summary(&mut watcher).await;
    let mut ada = server.guest("Ada").await.client;
    joined(ada.request(join(proto::WorldRole::Player)).await);
    let people = |count: u32| {
        move |message: &proto::ServerMessage| match &message.message {
            Some(Reply::WorldSummary(summary)) => summary
                .worlds
                .iter()
                .any(|population| population.people == count)
                .then_some(()),
            _ => None,
        }
    };
    watcher.expect(people(1)).await;

    let mut bot_like = server.client().await;
    let hello = proto::Hello {
        protocol_version: 2,
        client_version: "old bot".into(),
        credentials: Some(proto::hello::Credentials::Guest(proto::GuestCredentials {
            display_name: "Bot".into(),
        })),
        resume_token: String::new(),
    };
    let Reply::Welcome(_) = bot_like.request(Request::Hello(hello)).await else {
        panic!("signed in");
    };
    expect_ok(ada.request(Request::LeaveWorld(proto::LeaveWorld {})).await);
    // Once the watcher has the change, the hub has sent it to everyone it sends it to; a ping
    // answered after that shows what reached the bot meanwhile.
    watcher.expect(people(0)).await;
    let ping = bot_like
        .send(Request::Ping(proto::Ping { client_time_ms: 1 }))
        .await;
    loop {
        let message = bot_like.receive().await;
        assert!(
            !matches!(message.message, Some(Reply::WorldSummary(_))),
            "unexpected {message:?}"
        );
        if message.request_id == ping {
            break;
        }
    }
}
