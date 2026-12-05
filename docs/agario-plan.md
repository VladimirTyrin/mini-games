# Amoebae (Амёбы) — plan

Status: design agreed, built on `feature/amoebas` (merged into master when the owner says). This
file is the hand-off for whoever continues the work; read `AGENTS.md` and `docs/architecture.md`
first.

An original game in the "eat smaller cells, avoid bigger ones" genre: our own name, look and
numbers, not a copy of any existing game. English name **Amoebae**, Russian **Амёбы**.

## Decision: a persistent world, not a lockstep game

The game is a persistent world: people join and leave at any time, death means respawning in the
same world. It does **not** go through `mg-core` (`Game`, `Authority`, `Match`) and does not live
in `crates/games/*`. Why lockstep does not fit:

- every client would simulate the whole world (thousands of cells once players split);
- every client needs every player's input, so traffic grows as N²;
- the full state on every client means anyone can see the whole map, which breaks the game;
- online real-time matches pause when a seat disconnects; with many players someone always is;
- the lobby → seats → match → result model and the 4 MB replay limit do not fit an endless world;
- a match needs an ending, and with an ending a death either removes the player for the rest of
  it or makes the scoring strange. A persistent world has no ending, so neither problem arises.

So this is a second engine beside lockstep: the server is the only source of truth and sends
each player only what is near them.

**Online only.** There is no offline mode: the simulation never runs in the browser, and the
crate is not required to build for `wasm32`.

## Agreed decisions

- First release ships every rule at once: movement, food, eating, spawn protection, decay,
  respawn, split (up to 16 pieces) with merging, eject mass, viruses.
- **One world**, at most 100 people; the 101st is refused with "world full" (a second instance
  comes when it is needed).
- **Bots** keep the world at 20 players counting people: a person arriving makes one bot leave
  (at once if it is small, otherwise when it is eaten). Bots have different characters: cautious
  ones eat and flee; aggressive ones also split to catch prey and feed viruses at bigger cells.
  Bots carry a name from a list and a 🤖 mark on their cell and in the top.
- An empty world (no people) keeps living with its bots. One constant; the owner may change this.
- **No records** in the database: the screen shows current mass, the session's best and the
  world's top 10. Nothing new is stored, so the privacy pages do not change.
- Names on cells: the player's `display_name`.
- **Tick 25 Hz, a snapshot to every player every tick.**
- **Hard CPU and memory optimisation** in the simulation and on the server:
  - steady-state tick and snapshot building allocate nothing — a test with a counting allocator
    in CI proves it;
  - a local benchmark (100 people + 20 bots, everyone split) with its numbers in the docs; no time
    budget in CI (runners are noisy).
- **Snapshots are binary protobuf** frames on the WebSocket, described in `proto/` (a schema, not
  a hand-made format). Prost message structs are reused per client so encoding does not allocate;
  names go once (on join / when a player appears), snapshots carry ids. A custom native format
  only if measurements demand it later. Input and rare messages (join, leave, top) stay JSON.
- **Client**: on the home screen a new section "Online worlds" with the Amoebae tile and the
  number playing, shown only while connected to the server. Desktop: the amoeba swims towards the
  cursor, Space splits, W ejects, the same as on-screen buttons. Touch: it swims towards the
  finger; split and eject buttons bottom right (≥ 64 px). The look is "amoebae in a Petri dish":
  translucent wobbling membranes with a nucleus, food as bacteria, the map edge as the dish wall.
- **"Online" panel** on the world screen: everyone in the world (people and bots, with mass and
  the 🤖 mark), with a "hide bots" switch. Collapsed by default on phones, expanded on wide
  screens.
- **Spectators**: one can join the world as a spectator. A spectator has no cell and does not
  count towards the 100 people (spectators have a cap of their own); the camera follows a player
  (the leader by default, or whoever is picked in the Online panel) and the snapshot covers that
  player's view. "Play" from there turns the spectator into a player. A spectator may also
  take a **free camera**: pan anywhere and zoom in or out at will, up to the whole map. The
  snapshot then covers the camera's square; when it is wide enough that food would be a pixel or
  two, food is left out of the snapshot (the client draws none), which keeps a whole-map view
  cheap.

## Architecture

### Simulation crate

- `crates/worlds/amoebae` (`mg-amoebae`). Pure: `World::step(&mut self, ...)`, no IO, no clocks;
  randomness from `mg_core::CoreRng` owned by the world and seeded by the caller, so tests are
  reproducible.
- Floats (`f32`) are allowed here (no lockstep, no cross-client determinism). This exception is
  recorded in `AGENTS.md` next to the lockstep invariants, so nobody "fixes" it or copies it into
  a game crate.
- The other coding rules still apply: domain types (`CellId`, `Mass`, `WorldPoint`...), typed
  errors, parse-don't-validate for input, no panics reachable from input, one type per file.
- Flat storage with preallocated capacity (cells, food, viruses, ejected blobs); a uniform spatial
  grid rebuilt in place every tick for collisions and area-of-interest queries.

### Server

- A `World` actor, beside the match actor: one tokio task ticking at 25 Hz on tokio's clock, so
  server tests control time as they do for matches. A tick is synchronous work (no `await` in
  the middle). Not a thread of its own: the measured cost (0.2 ms a tick at the worst, plus
  snapshot encoding) is a few per cent of one worker, and a `std::thread` would not follow the
  tests' paused clock. If ticks ever jitter in production, it moves to a runtime of its own.
- No lobby and no seats: `JoinWorld` / `LeaveWorld` go through the hub.
- Disconnect: the cell stays a few seconds, then leaves. A resume within that window (existing
  resume tokens) takes the same cell back. No pauses, no drop votes.
- Input: the target point (world coordinates) plus split / eject; the latest value wins, no
  queue. Rate-limited with the existing `token_bucket`; the client sends no faster than the tick.
- Output, per client: a binary snapshot of its area of interest (its viewport plus a margin, which
  grows with its mass) every tick; the top 10 once a second.
- `ServerUpdating` / restarts: a restart resets the world; the world screen shows the notice too
  (online play only, as for matches).

### Protocol

- New messages in `proto/minigames/v2/` (`world.proto` for join/leave/input/top, `amoebae.proto`
  for the snapshot), new cases in `ClientMessage` / `ServerMessage`. `npx buf lint ../proto` must
  pass. `connection.rs` learns to send binary frames for snapshots.
- Food changes rarely compared with cells: send it as deltas (spawned / eaten) within the area
  of interest if measurements show it matters.

### Client

- `client/src/worlds/amoebae/` and a `WorldSource` beside `MatchSource`; `MatchController`
  (mirror, catch-up, desync) does not apply.
- Canvas renderer; draws ~100 ms behind the server and interpolates between snapshots. No
  prediction of one's own cell at first.
- Camera on one's own cells, zooming out as mass grows.
- Check every screen with `tools/screens/fit.mjs`, both languages.
- Texts from the dictionaries (`client/src/i18n`, English and Russian), help pages in both.
- No replays, no match result or series.

## Rules

- A bounded square map; food spawns to keep a target count.
- A cell's radius grows as √mass; its speed falls with mass.
- A cell eats another when it has ≥ 1.25× the mass and covers the other's centre; own pieces
  merge instead once their cooldown ends, and push apart before.
- Spawn with a small mass, away from big cells, with a few seconds of protection.
- Mass above a threshold slowly decays, so a giant cannot sit still forever.
- Split: every piece big enough halves and shoots its half towards the target, up to 16 pieces.
- Eject: a piece big enough throws a small blob of mass forward; anyone can eat it.
- Viruses: a big cell that covers one bursts into many pieces; a virus fed with ejected blobs
  grows and, when full, shoots a new virus in the direction it was fed from.
- Death → the respawn button; nothing else is lost.

All numbers (map size, speeds, ratios, decay) start as constants in the simulation crate and get
tuned by playing.

## Order of work

1. Simulation crate with all rules and tests (movement, eating, spawn, decay, split, merge,
   eject, viruses, area-of-interest queries, zero allocations per tick) and the benchmark.
2. Bots in the crate (characters: cautious and aggressive).
3. Proto messages and the `World` actor; server integration tests in `crates/server/tests`.
4. Client: home-screen section, world screen, renderer, controls, help, i18n.
5. Docs: `docs/architecture.md` (the second engine), `README.md` (the game list), this file
   replaced by a rules page like `docs/checkers.md`.
