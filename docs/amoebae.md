# Amoebae (Амёбы)

An online-only persistent world in the "eat smaller cells, flee bigger ones" genre: our own
name, look and numbers. People join and leave at any time, death means playing again in the same
world, and bots keep it busy. English **Amoebae**, Russian **Амёбы**.

## Why not lockstep

Every other game runs through `mg-core` (`Game`, `Authority`, `Match`) and lockstep. A persistent
world does not fit it:

- every client would simulate the whole world (thousands of cells once players split);
- every client needs every player's input, so traffic grows as N²;
- the full state on every client means anyone could see the whole map;
- real-time matches pause when a seat disconnects; with many players someone always is;
- lobby → seats → match → result, and the 4 MB replay limit, do not fit an endless world;
- a match needs an ending; a persistent world has none, so death needs no special scoring.

So this is a second engine beside lockstep: the server alone runs the world and sends each
player only what is near them. There is no offline mode and no replay.

## Rules

- A square map (`MAP_SIDE`); food (bacteria) spawns to keep `FOOD_TARGET` pellets.
- A cell's radius is `RADIUS_PER_SQRT_MASS · √mass`; its speed falls as mass^0.35.
- A cell eats another of a different player when it is at least 1.25× heavier and covers the
  victim's centre and 60 % of its radius beyond it (`EAT_RATIO`, `COVER_SHARE`).
- A new cell spawns with mass 10 at the clearest of a few random points, protected for 3 s: it
  neither eats players nor can be eaten.
- Cells heavier than 400 lose 0.2 % of their mass a second, so a giant cannot sit still forever.
- **Split** halves every piece of at least 36 and shoots the half towards the target, up to 16
  pieces. Pieces push apart until their merge time (10 s plus a little per unit of mass), then
  the bigger of a pair absorbs the other once it covers its centre.
- **Eject** throws a blob of 12 from every piece of at least 32 (costing 16), at most every 3
  ticks. Anyone can eat it after a moment; one nobody eats dries up after a minute, and with 1000
  blobs about, a new one takes the place of the oldest.
- **Viruses** (25 by default, at most 40): a cell 1.25× heavier than a virus that covers it
  swallows it and bursts into as many pieces as it can still have. Smaller cells pass under. A
  virus fed seven blobs shoots a new virus the way the seventh blob flew (up to four shots a
  tick, each its own way).
- Only a player kills: death is "eaten by" someone. A person plays again with a button; bots
  respawn on their own after 2 s.

Every number lives in `crates/worlds/amoebae/src/tuning.rs`, to be tuned by playing.

## The world

- **One world**, at most 100 people (`MAX_PEOPLE`); the 101st gets `ERROR_CODE_WORLD_FULL`.
  Spectators have a cap of their own (`Limits::MAX_WORLD_SPECTATORS`, 50).
- **Bots** fill it to 20 players counting people (`TARGET_POPULATION`). A person arriving makes
  the lightest bot leave: at once while it weighs under 60, otherwise when it is eaten. Half the
  bots are cautious (eat, chase what they can swallow whole, flee early), half aggressive (let
  threats come closer, split onto prey, feed a virus to burst a bigger cell behind it). Bots think
  every 4 ticks, taking turns. Their names are indices into the client's list
  (`worlds/amoebae/bot-names.ts`): English names, the same in every language, so everyone sees a
  bot under the same name; the world sends no words.
- An empty world keeps living with its bots.
- A player who loses the connection keeps the cell, its pieces no longer steered, for `world_away_grace`
  (10 s). The client asks to join again after it reconnects, which takes the same cell back; a
  resume alone does not (a reloaded page may not want the world), so the cell goes when the grace
  runs out.
- A restart of the server resets the world. Nothing about it is stored.

## Simulation crate (`crates/worlds/amoebae`, `mg-amoebae`)

Pure: `World::step` advances one tick (25 per second), no IO and no clocks; randomness from the
world's own `CoreRng`. Floats (`f32`) are fine here: only the server runs it (see `AGENTS.md`).
The other coding rules hold: domain types (`Mass`, `WorldPoint`, `PlayerSlot`, `CellId`), typed
states (a cell's `CellFate`: alive, merged, eaten by a player, owner left), no panics reachable
from input (`WorldPoint::from_target_input` turns any integers into a valid target).

Everything is preallocated to its limit (cells, food, blobs, viruses, events), and three uniform
grids (cells, food, blobs; 64 × 64 buckets rebuilt in place by a counting sort) answer the
collision and visibility queries. A steady-state tick and the visibility queries allocate nothing;
`tests/no_allocations.rs` proves it with a counting allocator, with 0, 3 and 100 people.

Measured on the developer's machine (`cargo test -p mg-amoebae --release -- --ignored
--nocapture stress`), against a tick budget of 40 ms:

| World | Cells | Step, mean / worst | Reading every player's snapshot area |
|---|---|---|---|
| 20 bots | ~43 | 0.02 ms / 0.03 ms | 0.01 ms |
| 100 people, all split into 16 | ~1240 | 0.18 ms / 0.28 ms | 0.24 ms |

## Server (`crates/server/src/world`)

The **world actor** is one tokio task: a 25 Hz `interval` (late ticks skipped, not caught up),
each tick synchronous work. It is not a thread of its own: it costs a few per cent of one worker,
and a `std::thread` would not follow the tests' paused tokio clock. If ticks ever jitter in
production it can move to a runtime of its own.

- `JoinWorld` (player or spectator, or a switch between them; a spectator starts following the
  leader) and `LeaveWorld` go through the hub, which adds the session's identity and outbound
  queue, so a leave sent right after a join is handled after it and answered after it.
  `WorldInput`, `Respawn` and `SetWorldCamera` go from the connection straight to the world:
  inputs arrive at the tick rate. The world checks that each comes from the member's current
  connection and answers on the connection that asked; a message sent with request id 0 gets no
  answer.
- The hub tells the world about disconnects (`Detach`) and ended sessions (`Leave`) of every
  session; the world ignores those it does not know.
- Each tick every member gets a `WorldFrame` holding an `AmoebaeSnapshot` of its area: a player's view, the view of the
  player a spectator follows (the leader by default), or a spectator's free camera (any square up
  to the whole map with a margin). A spectator following a player who leaves falls back to the
  leader, not to whoever takes the slot next, and asking to follow a slot nobody holds (picked from
  a roster a moment old) follows the leader too. The area is the view grown by 15 % so nothing pops
  in at the screen's edge. Food shows at any zoom (from afar the client draws it as dots); a
  spectator with a view wider than 3000 units gets a frame every third tick, since a whole-map
  view is the biggest frame there is. Players get every frame, however wide their view.
- Who plays and how they rank travel apart, so that nothing grows with the square of the
  players: a list of everyone sent to everyone once a second weighed more than all the frames
  (1.3 MiB/s at 100 players, 12 MiB/s at 300, against 0.9 and 3.6 MiB/s of frames).
  - `WorldPlayers` (every slot's name or bot-name index and colour) goes to a member when it
    joins, then `WorldPlayersChanged` to everyone when someone comes or goes. A tick's changes
    report each touched slot as it is after the tick, not the events in turn: a slot someone
    entered and left is reported empty, one that changed hands is reported with its newcomer.
    The actor is one task and every member's messages share one queue, so a member always hears
    of a player before a frame shows them, and a full list on joining again (after a lost
    connection) replaces whatever the client knew.
  - `WorldStandings` (the best 20 by mass, how many are ranked, the spectator count) goes to
    everyone once a second, the same bytes for all, and to a member when it joins; a player's
    own place comes in every frame (`WorldFrame.place`).
- A player whose last piece was eaten gets `WorldPlayerOut` with `AmoebaeOut` (the eater's slot).
- The world reports its `WorldPopulation` (how many people play) to the hub at most once a second; the
  hub pushes the `WorldSummary` to connections that sent `WatchWorldSummary` (the app does after
  each sign-in; old network bots would choke on it and never ask), for the home screen.
- Accepted connections send without Nagle's algorithm (`TCP_NODELAY`): with it a frame written
  while the previous one was unacknowledged waited for nginx's delayed ACK, and frames came up to
  40 ms (a tick) late, a visible jerk. Measured through nginx with one client: frames late by
  37 ms at p99 with Nagle, 1.1 ms without.
- While anyone is in the world, it logs how long its ticks take once a window
  (`MG_WORLD_STATS_SECS`, 60 s by default): a `world ticks` line with the people, members and
  cells, the step and the whole tick (mean, p50, p99, max, in µs), late ticks (60 ms or more
  after the one before), the longest gap between ticks and the frames' bytes a second.

## Load test

`crates/server/examples/world_load.rs` plays the world with real WebSocket clients: each signs
in as a guest, joins as a player, steers the way the app does (20 inputs a second, a new random
point every 4 s), splits and ejects now and then, plays again a second after being eaten, and
decodes every frame; every client has a connection of its own. `--spectators N` adds spectators
with a free camera on the whole map, the biggest frames there are; `--url wss://...` runs it
against a deployed server. It prints, every 10 s, the frames and bytes received, the gaps between
a player's frames, how late frames come by their tick number (against the earliest), skipped
ticks and the ping round trip; clients send with `TCP_NODELAY`, as browsers do; the server's `world ticks` lines give the tick times.

```bash
MG_MAX_CONNECTIONS_PER_IP=500 MG_WORLD_STATS_SECS=10 MG_WORKER_THREADS=2 cargo run -p mg-server --release
cargo run -p mg-server --release --example world_load -- --clients 100 --seconds 150
cargo run -p mg-server --release --example world_load -- --clients 100 --spectators 50 --split-every-secs 2 --seconds 90
```

Measured on 6 December 2026 on the developer's laptop (Intel Core Ultra 9 275HX, Windows 11),
server and clients on the same machine, the server with 2 worker threads. CPU
is the server process's, as a share of one core, averaged over 5 s samples; memory is its working
set (private bytes in brackets).

| Load | Cells | Tick mean / p50 / p99 / max | Step mean / p99 | Frames out | CPU mean / worst 5 s | Memory |
|---|---|---|---|---|---|---|
| 20 bots, nobody in | ~45 | – | – | – | ~0 % | 10 MiB (14) |
| 100 players | ~125 | 0.30 / 0.28 / 0.50 / 0.66 ms | 0.06 / 0.13 ms | 2500/s, ~0.9 MiB/s | 6 % / 17 % | 29 MiB (42) |
| 100 players + 50 whole-map spectators | ~130 | 0.87 / 0.36 / 2.1 / 2.3 ms | 0.07 / 0.15 ms | 2900/s, ~4.3 MiB/s | 8 % / 17 % | 39 MiB (57) |

No tick was late and no client failed; every player got 25 frames a second, the ping round trip
stayed at 0.25 ms (p99 about 2 ms). Most of a tick is building and queueing the frames, not the
step. A whole-map frame is about 8 KiB and goes out every third tick, which is why the tick's p99
jumps with whole-map spectators while its median does not. On Windows the gaps between frames
come out as 31 and 47 ms in turn (its timers wake in steps of 15.6 ms), 40 ms on average; Linux
timers have no such steps. New players are small, so even frequent splitting kept the world at
about 130 cells; the simulation alone with ~1240 cells is in the table above.

Localhost hides the network: no TLS, no nginx, no real send queues. The numbers that count are
production's. **Production**, 6 December 2026 (build 438, a 1-vCPU KVM with 956 MB of memory, so
the server runs one worker thread), 100 clients over `wss://` from one machine about 140 ms away,
150 s (the per-address connection limit and guests were allowed for the run only):

| | Server | nginx (TLS, proxying) |
|---|---|---|
| Tick mean / p50 / p99 / max | 1.25 / 1.05 / 3.3–5.5 / 17 ms, no late tick | |
| Step mean / p99 | 0.16 / 0.6–1.1 ms | |
| CPU, share of the core | 12 % (idle: 0.5 %) | 13 % |
| Memory (RSS) | 26 MiB (idle: 8 MiB) | 27 MiB, unchanged |

The machine was 28 % busy (2 % idle), frames went out at ~800 KiB/s (6.5 Mbit/s), every client
got 25 frames a second with gaps of 40 ms at the median and about 100 ms at p99 (the internet's
jitter: the server's ticks were on time). Production ticks take about 4 times as long as the
laptop's, the server's CPU twice as much, and nginx spends as much CPU as the game itself.

**How many players** (the cap of 100 lifted locally; `PlayerSlot` holds up to 65535). The laptop,
the server on one worker thread as in production:

| Players | Tick mean / p99 | CPU | Memory | Clients' ping p50 / p99 |
|---|---|---|---|---|
| 100 | 0.32 / 0.52 ms | 6 % | 28 MiB | 0.4 / 2 ms |
| 256 | 0.9 / 1.2 ms | 19 % | 64 MiB | 0.7 / 6 ms |
| 400 | 1.5 / 1.9 ms | 33 % | 97 MiB | 1.1 / 9 ms |
| 700 | 2.9 / 4.1 ms | 55 % | 207 MiB | 2.9 / 55 ms |
| 1000 | 5.5 / 9–12 ms, late ticks | 80 % | 370 MiB | 10–30 / 230–750 ms |
| 1500 | 7.3 / 11–13 ms, late ticks | 90 % (saturated) | 670 MiB | 150 / 550 ms |

The server's CPU grows about linearly (~8 % of the laptop's core per 100 players); latency
explodes once the single worker is 70–80 % busy, because the world's tick and every connection
share it. In production the server costs about 12 % per 100 players and nginx about 13 % more
(per message more than per byte), so the one core is full at roughly 300–350 players and stays
comfortable up to about 200–250. Memory is not the limit there (~80 MiB at 300). What would raise
the ceiling: a second vCPU (the server uses `min(cores, 2)` workers, and nginx would get its own),
then cheaper inputs (they come as JSON, 20 a second per player).

## Protocol

Two levels, as with matches. `world.proto` has the messages every online world shares (join and
leave, input, camera, who plays, the standings, out of play, the frame, the home-screen summary); what belongs to
Amoebae travels inside them in `oneof game` and lives in `amoebae.proto` (`AmoebaeInput`,
`AmoebaeRules`, `AmoebaeOut`, `AmoebaeSnapshot`), the way `GameSettings` and `GameCommand` carry
each game in a match. `JoinWorld` and `WorldSummary` name the world (`WorldKind`).

World frames are the only **binary** WebSocket frames the server sends: protobuf with a schema,
not a hand-made format. Each kind of
object is a set of parallel packed arrays (`cell_ids`, `cell_x`, ...) in whole world units: the
most compact encoding, and the server refills the same prost structs per member each tick, so
building a snapshot allocates nothing once its arrays have grown. Each frame is split off the
member's own `BytesMut` and shares its memory; once the connection has sent the frame and let it
go, the buffer takes the memory back, so in steady state sending allocates nothing either (only a
frame still queued for a slow connection makes the next one allocate). `snapshot_tests.rs`
checks both. What still allocates on the network path: incoming frames and their JSON (inside
axum's WebSocket, at most the input rate), and the standings once a second. A custom native format
only if measurements ever demand it.

## Client

- Home: a section **Online worlds** with the Amoebae tile and the number playing, shown while the
  server answers (or while signed in).
- **Direct link**: `https://<site>/#/worlds/amoebae` (`worldLinkUrl`, on the site of the server
  the app talks to, so the Android app shares the web address). It opens the world's page: what
  the game is, how to play, and, for someone not signed in, "sign in to play" with the sign-in
  panel; signed in, Play or Watch. "Share a link" on that page opens the share sheet or copies
  the link. Only known world ids match the route (`WORLD_IDS`); others go home, and the old
  `#/world` redirects.
- `stores/world.ts` holds membership, who plays, the standings and a `SnapshotBuffer`; the canvas draws 2.5
  ticks behind the newest snapshot (or a gap and a half, when frames come further apart) on a
  clock set by the earliest arrivals, blending cells by id.
  No prediction of one's own cell.
- The camera fits the snapshot's square to the screen's longer side and eases its zoom.
- Look: amoebae in a Petri dish: wobbling translucent membranes with a drifting nucleus,
  bacteria for food, spiky purple viruses, the map's edge as the dish's glass wall.
- Coming back from the background: a phone keeps a backgrounded app's socket looking open while
  the server, its frames unread, has closed it. A page that turns visible after hearing nothing
  for longer than a ping interval reconnects at once (`Session`), the world screen says it is
  reconnecting while there is no connection, and frames that stop for 3 s while signed in make
  the store ask to join again (the server may have let the member go).
- Leaving while alive (the screen's back button, the system's, or Esc) asks first: the cell
  would be gone. A spectator or an eaten player leaves at once.
- The ⚙ menu in the world holds the device's settings: the mass written on one's own pieces
  (off or mine, as the server sends it per cell; stored in `prefs`).
- Painting is kept cheap for tablets: food is one path per colour, cells are flat fills with
  cached colour strings and tabled membranes, the dish pattern fills only what is on screen,
  names and colours come from plain arrays, and the canvas lowers its resolution from 2× when a
  frame takes over 8 ms to paint.
- Controls: the cell swims towards the mouse or the finger (lifted, it swims on to the last
  target); on touch screens a double tap splits towards the finger and a tap with two fingers
  ejects (held, it keeps ejecting); Space / W (by key position, any layout) and on-screen buttons split and eject. A press
  sends no target when no finger is on the field, so it does not turn the pieces. Ejects go no
  faster than the server takes them. Spectators drag to pan, scroll or pinch to zoom,
  double-click or double tap a cell to follow its player, pick one in the Online panel, or follow
  the leader.
- The **Online panel**: the best 20 by mass and the player's own place under them when it is
  lower, bots marked 🤖, a "Hide bots" switch; collapsed on
  phones, open on wide screens.
