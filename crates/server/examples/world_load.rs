//! Load on the Amoebae world: many guests playing at once over real WebSockets against a running
//! server. Each joins as a player, steers the way the app does (at most 20 inputs a second),
//! splits and ejects now and then, and plays again after being eaten; spectators watch the whole map. It decodes every frame and
//! reports, per window, the frames and bytes received, the gaps between frames and the ping round
//! trip. The server logs its own tick times (`world ticks`). See `docs/amoebae.md`, "Load test".
//!
//! ```text
//! MG_MAX_CONNECTIONS_PER_IP=500 MG_WORLD_STATS_SECS=10 cargo run -p mg-server --release
//! cargo run -p mg-server --release --example world_load -- --clients 100 --seconds 120
//! ```

#![allow(clippy::print_stdout)]

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use clap::Parser;
use futures_util::{SinkExt, StreamExt};
use mg_protocol::proto;
use mg_protocol::proto::client_message::Message as Request;
use mg_protocol::proto::server_message::Message as Reply;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use tokio::net::TcpStream;
use tokio::time::{Instant, MissedTickBehavior};
use tokio_tungstenite::tungstenite::Message as WsMessage;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async_with_config};

/// The map's side, in world units (`mg_amoebae::tuning::MAP_SIDE`).
const MAP_SIDE: f64 = 6000.0;
const PING_EVERY: Duration = Duration::from_secs(2);
const RESPAWN_AFTER: Duration = Duration::from_secs(1);
/// A player steers towards a new random point this often.
const RETARGET_EVERY: Duration = Duration::from_secs(4);

#[derive(Parser, Debug)]
struct Args {
    #[arg(long, default_value = "ws://127.0.0.1:5000/ws")]
    url: String,
    #[arg(long, default_value_t = 100)]
    clients: usize,
    /// Spectators besides the players, each with a free camera on the whole map: the biggest
    /// frames there are (a frame every third tick).
    #[arg(long, default_value_t = 0)]
    spectators: usize,
    /// How long the load runs once every client has connected.
    #[arg(long, default_value_t = 120)]
    seconds: u64,
    #[arg(long, default_value_t = 10)]
    report_secs: u64,
    /// Clients connect this far apart, so the server sees a ramp rather than one burst.
    #[arg(long, default_value_t = 30)]
    connect_every_ms: u64,
    /// The app sends at most 20 a second, while the target moves.
    #[arg(long, default_value_t = 20)]
    inputs_per_second: u32,
    /// Each player splits about this often (on average; 0 never).
    #[arg(long, default_value_t = 8.0)]
    split_every_secs: f64,
    /// Each player ejects about this often (on average; 0 never).
    #[arg(long, default_value_t = 4.0)]
    eject_every_secs: f64,
}

#[derive(Debug, thiserror::Error)]
enum LoadError {
    #[error("websocket")]
    WebSocket(#[from] tokio_tungstenite::tungstenite::Error),
    #[error("json")]
    Json(#[from] serde_json::Error),
    #[error("the server closed the connection")]
    Closed,
    #[error("refused: {0:?}")]
    Refused(proto::ErrorResponse),
    #[error("unexpected reply: {0:?}")]
    Unexpected(Box<Reply>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Player,
    Spectator,
}

/// What the clients saw since the last report.
#[derive(Debug, Default)]
struct Window {
    frames: u64,
    frame_bytes: u64,
    spectator_frames: u64,
    spectator_frame_bytes: u64,
    frame_gaps_us: Vec<u32>,
    /// How much later than the earliest frame, by tick number, each frame arrived: lateness
    /// that gaps between frames blur (a late frame makes one long gap and one short).
    frame_lateness_us: Vec<u32>,
    skipped_ticks: u64,
    /// JSON messages (rosters, pongs...): everything but the frames.
    text_bytes: u64,
    round_trips_us: Vec<u32>,
    deaths: u64,
    most_cells_in_a_frame: usize,
}

#[derive(Debug, Default)]
struct Shared {
    window: Mutex<Window>,
    in_world: AtomicUsize,
    failed: AtomicUsize,
}

impl Shared {
    fn window(&self) -> std::sync::MutexGuard<'_, Window> {
        self.window.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

struct Client {
    socket: Socket,
    next_request: u32,
}

impl Client {
    async fn send(&mut self, message: Request) -> Result<u32, LoadError> {
        let request_id = self.next_request;
        self.next_request += 1;
        let envelope = proto::ClientMessage {
            request_id,
            message: Some(message),
        };
        let text = serde_json::to_string(&envelope)?;
        self.socket.send(WsMessage::Text(text.into())).await?;
        Ok(request_id)
    }

    /// Sends and waits for the answer, skipping everything else.
    async fn request(&mut self, message: Request) -> Result<Reply, LoadError> {
        let request_id = self.send(message).await?;
        loop {
            match self.socket.next().await {
                None | Some(Ok(WsMessage::Close(_))) => return Err(LoadError::Closed),
                Some(Err(error)) => return Err(error.into()),
                Some(Ok(WsMessage::Text(text))) => {
                    let reply: proto::ServerMessage = serde_json::from_str(text.as_str())?;
                    if reply.request_id != request_id {
                        continue;
                    }
                    return match reply.message {
                        Some(Reply::Error(error)) => Err(LoadError::Refused(error)),
                        Some(other) => Ok(other),
                        None => Err(LoadError::Closed),
                    };
                }
                Some(Ok(_)) => {}
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let args = Arc::new(Args::parse());
    let shared = Arc::new(Shared::default());
    let started = Instant::now();
    let everyone = args.clients + args.spectators;
    let connect_every = Duration::from_millis(args.connect_every_ms);
    let ramp = connect_every * u32::try_from(everyone).unwrap_or(u32::MAX);
    let deadline = started + ramp + Duration::from_secs(args.seconds);

    let mut players = Vec::with_capacity(everyone);
    for index in 0..everyone {
        let role = if index < args.clients {
            Role::Player
        } else {
            Role::Spectator
        };
        let (args, shared) = (Arc::clone(&args), Arc::clone(&shared));
        let connect_at = started + connect_every * u32::try_from(index).unwrap_or(u32::MAX);
        players.push(tokio::spawn(async move {
            tokio::time::sleep_until(connect_at).await;
            if let Err(error) = play(index, role, &args, &shared, started, deadline).await {
                shared.failed.fetch_add(1, Ordering::Relaxed);
                let _ignored = writeln!(std::io::stderr(), "client {index}: {error}");
            }
        }));
    }

    let mut reports = tokio::time::interval_at(
        started + Duration::from_secs(args.report_secs),
        Duration::from_secs(args.report_secs),
    );
    let mut window_started = started;
    loop {
        tokio::select! {
            now = reports.tick() => {
                report(&shared, now.saturating_duration_since(started), now.saturating_duration_since(window_started));
                window_started = now;
            }
            () = tokio::time::sleep_until(deadline) => break,
        }
    }
    for player in players {
        let _finished = player.await;
    }
}

async fn play(
    index: usize,
    role: Role,
    args: &Args,
    shared: &Shared,
    started: Instant,
    deadline: Instant,
) -> Result<(), LoadError> {
    // Browsers send with TCP_NODELAY; without it a ping right after an input waits for an ACK.
    let (socket, _handshake) = connect_async_with_config(args.url.as_str(), None, true).await?;
    let mut client = Client {
        socket,
        next_request: 1,
    };
    let hello = proto::Hello {
        protocol_version: 2,
        client_version: "world-load".into(),
        credentials: Some(proto::hello::Credentials::Guest(proto::GuestCredentials {
            display_name: format!("Load {index:03}"),
        })),
        resume_token: String::new(),
    };
    match client.request(Request::Hello(hello)).await? {
        Reply::Welcome(_) => {}
        other => return Err(LoadError::Unexpected(Box::new(other))),
    }
    let join = proto::JoinWorld {
        world: proto::WorldKind::Amoebae as i32,
        role: match role {
            Role::Player => proto::WorldRole::Player,
            Role::Spectator => proto::WorldRole::Spectator,
        } as i32,
    };
    match client.request(Request::JoinWorld(join)).await? {
        Reply::WorldJoined(_) => {}
        other => return Err(LoadError::Unexpected(Box::new(other))),
    }
    if role == Role::Spectator {
        let whole_map = proto::FreeCamera {
            center_x: (MAP_SIDE / 2.0) as i32,
            center_y: (MAP_SIDE / 2.0) as i32,
            half_side: (MAP_SIDE * 0.75) as u32,
        };
        let camera = proto::SetWorldCamera {
            camera: Some(proto::set_world_camera::Camera::Free(whole_map)),
        };
        client.request(Request::SetWorldCamera(camera)).await?;
    }
    shared.in_world.fetch_add(1, Ordering::Relaxed);
    let result = play_until(&mut client, role, args, shared, started, deadline, index).await;
    shared.in_world.fetch_sub(1, Ordering::Relaxed);
    result?;
    client
        .send(Request::LeaveWorld(proto::LeaveWorld {}))
        .await?;
    client.socket.close(None).await?;
    Ok(())
}

async fn play_until(
    client: &mut Client,
    role: Role,
    args: &Args,
    shared: &Shared,
    started: Instant,
    deadline: Instant,
    index: usize,
) -> Result<(), LoadError> {
    let mut rng = StdRng::seed_from_u64(index as u64);
    let input_every = Duration::from_secs(1) / args.inputs_per_second.max(1);
    let chance = |every_secs: f64| {
        if every_secs > 0.0 {
            (input_every.as_secs_f64() / every_secs).min(1.0)
        } else {
            0.0
        }
    };
    let (split_chance, eject_chance) =
        (chance(args.split_every_secs), chance(args.eject_every_secs));
    let mut inputs = tokio::time::interval(input_every);
    inputs.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut pings = tokio::time::interval(PING_EVERY);
    let mut target = random_point(&mut rng);
    let mut retarget_at = Instant::now() + RETARGET_EVERY;
    let mut last_frame: Option<Instant> = None;
    let mut last_tick: Option<u64> = None;
    let mut schedule: Option<TickSchedule> = None;
    let mut respawn_at: Option<Instant> = None;

    loop {
        tokio::select! {
            () = tokio::time::sleep_until(deadline) => return Ok(()),
            now = inputs.tick(), if role == Role::Player => {
                if now >= retarget_at {
                    target = random_point(&mut rng);
                    retarget_at = now + RETARGET_EVERY;
                }
                let input = proto::AmoebaeInput {
                    target: Some(target),
                    split: rng.random_bool(split_chance),
                    eject: rng.random_bool(eject_chance),
                };
                let input = proto::WorldInput {
                    game: Some(proto::world_input::Game::Amoebae(input)),
                };
                // Request id 0: the app sends inputs without asking for an answer.
                let envelope = proto::ClientMessage { request_id: 0, message: Some(Request::WorldInput(input)) };
                let text = serde_json::to_string(&envelope)?;
                client.socket.send(WsMessage::Text(text.into())).await?;
            }
            _ = pings.tick() => {
                // The server only echoes the number: microseconds give a finer round trip.
                let sent = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
                client.send(Request::Ping(proto::Ping { client_time_ms: sent })).await?;
            }
            () = sleep_until_some(respawn_at) => {
                respawn_at = None;
                client.send(Request::Respawn(proto::Respawn {})).await?;
            }
            message = client.socket.next() => match message {
                None | Some(Ok(WsMessage::Close(_))) => return Err(LoadError::Closed),
                Some(Err(error)) => return Err(error.into()),
                Some(Ok(WsMessage::Binary(bytes))) => {
                    let now = Instant::now();
                    let frame: proto::WorldFrame = match prost::Message::decode(bytes.as_ref()) {
                        Ok(frame) => frame,
                        Err(_) => continue,
                    };
                    let cells = match &frame.game {
                        Some(proto::world_frame::Game::Amoebae(snapshot)) => snapshot.cell_ids.len(),
                        None => 0,
                    };
                    let mut window = shared.window();
                    window.most_cells_in_a_frame = window.most_cells_in_a_frame.max(cells);
                    if role == Role::Spectator {
                        window.spectator_frames += 1;
                        window.spectator_frame_bytes += bytes.len() as u64;
                        continue;
                    }
                    window.frames += 1;
                    window.frame_bytes += bytes.len() as u64;
                    if let Some(last) = last_frame {
                        window.frame_gaps_us.push(micros(now.saturating_duration_since(last)));
                    }
                    last_frame = Some(now);
                    if let Some(last) = last_tick {
                        window.skipped_ticks += frame.tick.saturating_sub(last + 1);
                    }
                    last_tick = Some(frame.tick);
                    let lateness = match schedule {
                        Some(base) => base.lateness(frame.tick, now),
                        None => None,
                    };
                    match lateness {
                        Some(late) => window.frame_lateness_us.push(micros(late)),
                        // The first frame, or one earlier than any before: the new baseline.
                        None => {
                            schedule = Some(TickSchedule { tick: frame.tick, at: now });
                            window.frame_lateness_us.push(0);
                        }
                    }
                }
                Some(Ok(WsMessage::Text(text))) => {
                    shared.window().text_bytes += text.len() as u64;
                    let message: proto::ServerMessage = serde_json::from_str(text.as_str())?;
                    match message.message {
                        Some(Reply::Pong(pong)) => {
                            let now = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX);
                            let trip = now.saturating_sub(pong.client_time_ms);
                            shared.window().round_trips_us.push(u32::try_from(trip).unwrap_or(u32::MAX));
                        }
                        Some(Reply::WorldPlayerOut(_)) => {
                            shared.window().deaths += 1;
                            respawn_at = Some(Instant::now() + RESPAWN_AFTER);
                        }
                        _ => {}
                    }
                }
                Some(Ok(_)) => {}
            },
        }
    }
}

/// When a tick's frame arrived, the earliest of all by tick number.
#[derive(Clone, Copy, Debug)]
struct TickSchedule {
    tick: u64,
    at: Instant,
}

impl TickSchedule {
    const TICK: Duration = Duration::from_millis(40);

    /// `None` when the frame came earlier than this schedule expects.
    fn lateness(self, tick: u64, arrived: Instant) -> Option<Duration> {
        let ticks = u32::try_from(tick.checked_sub(self.tick)?).ok()?;
        let expected = self.at + Self::TICK * ticks;
        arrived.checked_duration_since(expected)
    }
}

async fn sleep_until_some(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at).await,
        None => std::future::pending().await,
    }
}

fn random_point(rng: &mut StdRng) -> proto::AmoebaeTarget {
    proto::AmoebaeTarget {
        x: rng.random_range(0.0..MAP_SIDE) as i32,
        y: rng.random_range(0.0..MAP_SIDE) as i32,
    }
}

fn micros(duration: Duration) -> u32 {
    u32::try_from(duration.as_micros()).unwrap_or(u32::MAX)
}

fn report(shared: &Shared, since_start: Duration, window_length: Duration) {
    let mut window = std::mem::take(&mut *shared.window());
    let seconds = window_length.as_secs_f64().max(0.001);
    let in_world = shared.in_world.load(Ordering::Relaxed);
    let gaps = Percentiles::of(&mut window.frame_gaps_us);
    let lateness = Percentiles::of(&mut window.frame_lateness_us);
    let trips = Percentiles::of(&mut window.round_trips_us);
    let frames_per_second = window.frames as f64 / seconds;
    let spectating = format!(
        "  spectators' frames {:>4.0}/s {:>6.0} KiB/s",
        window.spectator_frames as f64 / seconds,
        window.spectator_frame_bytes as f64 / seconds / 1024.0,
    );
    println!(
        "{:>4}s  in world {in_world:>3}  failed {:>2}  players' frames {:>6.0}/s {:>7.0} KiB/s  text {:>7.0} KiB/s  \
         gap p50 {:>5.1} p99 {:>5.1} max {:>6.1} ms  late p50 {:>5.1} p99 {:>5.1} max {:>6.1} ms           skipped ticks {:>3}  ping p50 {:>5.2} p99 {:>6.2} max {:>6.2} ms  \
         deaths {:>3}  most cells in a frame {:>4}{}",
        since_start.as_secs(),
        shared.failed.load(Ordering::Relaxed),
        frames_per_second,
        window.frame_bytes as f64 / seconds / 1024.0,
        window.text_bytes as f64 / seconds / 1024.0,
        gaps.p50 / 1000.0,
        gaps.p99 / 1000.0,
        gaps.max / 1000.0,
        lateness.p50 / 1000.0,
        lateness.p99 / 1000.0,
        lateness.max / 1000.0,
        window.skipped_ticks,
        trips.p50 / 1000.0,
        trips.p99 / 1000.0,
        trips.max / 1000.0,
        window.deaths,
        window.most_cells_in_a_frame,
        if window.spectator_frames > 0 {
            spectating.as_str()
        } else {
            ""
        },
    );
}

#[derive(Debug, Default)]
struct Percentiles {
    p50: f64,
    p99: f64,
    max: f64,
}

impl Percentiles {
    fn of(samples: &mut [u32]) -> Self {
        samples.sort_unstable();
        let at = |share: usize| {
            samples
                .get((samples.len() * share / 100).min(samples.len().saturating_sub(1)))
                .map_or(0.0, |&sample| f64::from(sample))
        };
        Self {
            p50: at(50),
            p99: at(99),
            max: samples.last().map_or(0.0, |&sample| f64::from(sample)),
        }
    }
}
