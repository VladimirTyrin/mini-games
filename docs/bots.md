# Bots

Every bot, wherever it runs, plays on the same Rust core as the server:

| What | Where | Rules from |
|------|-------|------------|
| Built-in bots (`minimax`, `random`, `efficient`) | `crates/games/*/src/bots` | the game crate; run by the authority (server, browser, arena) |
| Learned bots for TicTacToe (`lines`, `zero`, `policy`) | `crates/lab/tictactoe`, trained by `ml/tictactoe` | the game crate; the arena only |
| Snake's `neural` with its network before rounding (`policy`), and the games it learns in | `crates/lab/snake`, trained by `ml/snake` | the game crate; the arena only |
| Local tournaments | `crates/arena` (`mg-arena`) | registry authority |
| Rust network bots | `crates/bot-sdk` (`mg-bot-sdk`) | registry / typed mirror of the server's frames |

## Arena

```bash
cargo run --release -p mg-arena -- --game tictactoe --bots strong,minimax --games 300 \
    --opening-moves 2 --seed 2027 --report screens-out/arena.html
```

```text
tictactoe: 300 games (298 different), seed 2027
bot            wins  draws  losses  unfinished           score  mean move    slowest
strong          242      0      58           0    80.7 % ± 4.5      55 ms     267 ms
minimax          58      0     242           0    19.3 % ± 4.5      58 ms     241 ms
openings, each played from both seats: 92 won by strong, 58 shared, 0 won by minimax
average length: 28.4 ticks
```

- Bots change seats from game to game. A round is as many games as there are bots, all on one
  seed (so with one opening and one first player), with every bot once in every seat.
- `--opening-moves N`: the game's `random` bot makes the first N moves of every seat. Bots that
  use no randomness need it: without an opening they repeat one game for each side to start,
  however many games you ask for ("different" in the first line counts them).
- An opening often decides the game for a side (in TicTacToe the first player wins 90 % of
  `strong` against itself), so for two bots the line about openings says more than the score:
  a bot wins an opening when it scores more than half of its two games.
- The margin is the 95 % confidence interval. Times are measured with all threads busy, so they
  are longer than a move takes alone; work budgets, not time, limit the bots.
- `--report FILE` writes one self-contained HTML page: the results, every game of the run and,
  for TicTacToe, its moves on the board (arrows step through moves and games, space plays).
- `--bots` lists one bot per seat (names: the game's bot kinds and its learned bots, e.g.
  `minimax`, `strong`, `intuition`, `random` for TicTacToe, `efficient`, `random`, `careful`, `strong`, `neural` for Snake: Careful
  also keeps off cells another head may enter and out of pockets shorter than itself, and breaks
  ties at random, so two of them cannot mirror each other forever).
- Snake's `strong` plays each of its moves against every move of the two nearest rivals on copies
  of the game and judges the outcome by a race for the field (every head spreads at once through
  cells that are free by the time it gets there), so it sees a pocket being closed before it is.
  It plays for points: food first, as long as it stays out of danger. Alone on the field it goes
  for the nearest food it can eat and still get back to its tail afterwards (played out on a copy
  of the game), and otherwise heads for its tail the longest way round, which opens the pockets
  its own body makes: on 12x12 it fills 134–141 of the 141 free cells. Every Snake bot that is the
  last snake standing and ahead claims victory. Against three others of a kind (200 games a row)
  it won 85–87 % against careful bots, 90–94 % against efficient and 99 % against random ones;
  among nine mixed bots on 30x30, 87 %:

  ```bash
  cargo run --release -p mg-arena -- --game snake --bots strong,careful,careful,careful --games 200
  ```
- Results depend only on `--seed`: round `i` uses a seed derived from the base seed and `i`, so
  `--threads N` changes speed, not results.
- `--settings-json` takes protobuf JSON of `GameSettings`; the default is the game's own
  settings (15x15 TicTacToe, five in a row, which makes minimax slow). For a quick run:
  `--settings-json '{"tictactoe":{"fieldWidth":3,"fieldHeight":3,"winCount":3,"firstPlayer":"TIC_TAC_TOE_FIRST_PLAYER_MODE_RANDOM"}}'`.
- `--replays DIR` writes `.mgreplay` files of the games the first bot lost; open them in the web
  client's replay viewer.
- `--max-ticks` (default 100000) ends real-time games that never finish; they count as
  unfinished.

## Versions

Every built-in bot has a version, one number that grows by one (`HasBots::bot_version`). A match
keeps the versions of its bots (`MatchSeat.bot_version`), so a replay says who exactly played:
"Bots: Neural bot v1, Strong bot v1" under the replay's controls. Replays from before versions, and
the arena's learned bots (named by their network's file, `policy@net.bin`), have none.

**Raise the version whenever a bot starts to play differently**, above all after training a network
further, and write down here what changed. A change that only makes it faster is not one. For the
two networks a test reminds of it (`another_network_is_another_version`): it knows the network's
hash and fails when the file changes. For the other bots only this rule does.

| Bot | Version | Since | What changed |
|---|---|---|---|
| Snake `neural` | 1 | 2027-01-02 | The first one players meet. Eleven hours of training, the last seven of them on fields of every size against one to nine rivals; 72 % of duels won against `strong` v1 |
| TicTacToe `intuition` | 2 | 2027-01-02 | Five more rounds of play with itself (20,000 games, 400 visits a move instead of 200), and the last rule written by hand is gone: it no longer checks for a line to complete or to block. Scores 34 % against `strong` v1; its network scores 57 % against the one of v1 |
| TicTacToe `intuition` | 1 | 2027-01-01 | Taught by 30,000 games of `strong`, then six rounds of play with itself (24,000 games); scores 28 % against `strong` v1 |
| every other bot | 1 | 2027-01-02 | As they were when versions began |

## TicTacToe's `strong` bot

`crates/games/tictactoe/src/bots/strong`. It thinks as long as `minimax` (`STRONG_BOT_BUDGET`,
under 100 ms a move in a native release build).

- `ThreatBoard` keeps, for every cell and side, how many windows (places for a winning line) a
  mark there would complete or leave one or two marks short, updated with every move. The
  evaluation, the move order and all the threats below are read from it. It works for any board
  and line length.
- `FourAttack` looks for a win by fours alone. Every answer to a four is forced, so it sees such
  wins far beyond the depth of the main search.
- `StrongSearch` is an iterative-deepening alpha-beta search with a transposition table, null
  windows and late move reductions, 8–9 plies deep on 15×15. Against a threatened open four it
  tries only the moves that answer it; forced replies cost no depth.

From an empty board it beats `minimax` from either seat. From random openings of two moves a
side it has yet to lose an opening (see the run above); it loses single games as the second
player, where the opening favours the first. Eight times the budget raised its share of wins as
the second player from about 65 % to 77 %, so a better evaluation is likely to help more than
speed.

## TicTacToe's `intuition` bot

`crates/games/tictactoe/src/bots/intuition`. It plays what a small neural network likes at first
sight, without looking ahead: 2 ms a move natively, about 7 ms in WASM on a laptop. It needs no
graphics card: only training does.

- The network (`models/intuition.bin`, 213 KB) is the policy part of `zero`'s (below) in whole
  numbers, a byte per weight. So it plays the same everywhere, and a game crate stays free of
  floats. `ml/tictactoe/quantize.py` makes it. `policy` in the arena is the same network before
  rounding: 400 games gave `intuition` 49 % ± 4.9 against it.
- There are no rules beside the network, not even to complete a line or to block one. Version 1 had
  that check, and it turned out to add nothing: with it and without it the bot scored the same
  against `strong` and `minimax`, on 10×10, 15×15 and 20×20. Left alone, the network of version 1
  completed its own five 561 times out of 562 and blocked the other side's 2088 times out of 2098.
- It picks at random among the cells the network finds at least half as likely as its favourite,
  so its games do not repeat.
- It plays only five in a row (`HasBots::can_bot_play`), on a board of any size, though it was
  trained on 15×15.

The server and the arena have the network built in (`bundled-bots` of `mg-registry`). The browser
fetches it when a match with the bot starts (`local-authority.worker.ts`): `HasBots::is_bot_loaded`
is false until then, and such a match is refused. The file's name has the hash of its contents.
The browser and the service worker (`bot-networks` in `vite.config.ts`) keep it, so it also plays
offline, and a release downloads it again only when the network changed. The Android app has it in
its bundle.

## TicTacToe bots that learned to play

`crates/lab/tictactoe` holds them with their trained models (`models/`), `ml/tictactoe` the
trainers. They know the 15×15 board with five in a row and play only in the arena:

```bash
cargo run --release -p mg-arena -- --game tictactoe --bots zero-long,strong --games 100 \
    --opening-moves 2 --seed 2027 --report screens-out/arena.html
```

| Bot | What it is | Time per move |
|-----|------------|---------------|
| `lines` | the search of `strong` with a learned evaluation: a weight for each of the 16,384 patterns of seven cells in a line | as `strong` |
| `zero` | tree search guided by a neural network, as in AlphaZero (`TreeSearch`), 100 visits | about 0.1 s |
| `zero-long` | the same with 800 visits | about 0.8 s |
| `policy` | the move the network likes best, no search at all: `intuition` before rounding | 1–3 ms |

Random openings of two moves a side, every opening from both seats:

| Match | Games | Score of the first | Openings won, shared, lost |
|-------|------:|--------------------|----------------------------|
| `zero-long` – `strong` | 100 | 71 % ± 8.8 | 21, 29, 0 |
| `zero` – `strong` | 200 | 62 % ± 6.7 | 24, 76, 0 |
| `lines` – `strong` | 200 | 46 % ± 6.8 | 6, 79, 15 |
| `intuition` – `strong` | 400 | 34 % ± 4.6 | 8, 122, 70 |
| `zero` – `minimax` | 100 | 82 % ± 7.5 | 32, 18, 0 |
| `lines` – `minimax` | 100 | 77 % ± 8.2 | 27, 23, 0 |
| `intuition` – `minimax` | 200 | 68 % ± 6.4 | 41, 55, 4 |

So the network with a tree search beats `strong`, though it takes some three times longer over a
move, and beats `minimax` without searching at all. Play with itself did that: taught by the games
of `strong` alone, `zero` scored 45 % against it and `intuition` 17 %; after six rounds (24,000
games, about 45 minutes) 56 % and 28 %, after five more with deeper searches what the table says.

The network is small (215,506 weights, five residual blocks of 48 channels) and runs on the
processor, about 1 ms per position. It says how promising every cell is and who is likely to
win. `TreeSearch` does not leave forced play to it: `TacticalBoard` finds wins by chains of fours
and forced blocks exactly, with the code of `strong`.

### Training

Needs an NVIDIA card. Keep the environment and the games outside the repository.

```bash
pip install -r ml/tictactoe/requirements.txt \
    --index-url https://download.pytorch.org/whl/cu130 --extra-index-url https://pypi.org/simple
# 30,000 games of `strong` against itself, about 4 minutes on 24 threads.
cargo run --release -p mg-tictactoe-lab --bin tictactoe-selfplay -- \
    --games 30000 --seed 100 --out strong.bin
python ml/tictactoe/train_lines.py strong.bin --out crates/lab/tictactoe/models/lines.bin
python ml/tictactoe/train_net.py strong.bin --out net.bin --minutes 8
cp net.bin crates/lab/tictactoe/models/net.bin
```

- Games start with 1–6 random moves, and 4 % of the later ones are random too, so the bots also
  learn positions a good player would not get into. The trainers hold out every twentieth game and
  print how well they do on those.
- `improve.py` takes it from there: the network plays itself through the tree search, learns from
  where the search went and who won, and plays again. `tictactoe-selfplay` runs a thousand games
  side by side and has `judge.py` judge their positions together on the card, 86,000 a second
  on an RTX 5080 Laptop:

  ```bash
  cargo build --release -p mg-tictactoe-lab
  python ml/tictactoe/improve.py net.pt --selfplay target/release/tictactoe-selfplay \
      --work-dir rounds --old-games strong.bin --rounds 6
  # Then deeper searches, learning from the network's own games only; about an hour.
  python ml/tictactoe/improve.py rounds/net6.pt --selfplay target/release/tictactoe-selfplay \
      --work-dir rounds --first-round 7 --rounds 5 --visits 400 --rate 6e-4
  ```
- `zero@rounds/net11.bin` in the arena's `--bots` is `zero` with that network, so networks can play
  each other (`policy` and `zero-long` take one too).
- A new network goes into the game with

  ```bash
  python ml/tictactoe/quantize.py net.pt strong.bin --out crates/games/tictactoe/models/intuition.bin
  ```

  and a new version of the bot (see [Versions](#versions)). The games show it how large the numbers
  inside the network get. Then play `intuition,policy` in the
  arena, and `the_network_in_the_game_is_the_trained_one` checks that both files are of one network.
- The shape of the network is written in `train_net.py`, in `net.rs` and in `policy_net.rs`; a file of another
  size is refused.

## Snake's `neural` bot

`crates/games/snake/src/bots/neural`: a snake that learned to play, on any settings. `ml/snake` holds
its trainers.

```bash
cargo run --release -p mg-arena -- --game snake --bots neural,strong,strong,strong --games 200
```

A small network (387,028 weights, a third of a millisecond a move) steers by what the snake sees
right now: no search, no copies of the game. It sees a square of 21×21 cells around its head, turned
so that the snake always heads up (`Sight`): in how many ticks each cell clears, its own body, rivals'
heads and where they may go, food; and a few numbers, such as its length and its lead. It answers
with left, straight on or right. Only ending a match already won is written by hand.

Like `intuition`'s, the network (`models/neural.bin`, 381 KB) is in whole numbers, a byte per weight
(`mg_core::small_net`), and the browser fetches it when the bot first plays. `policy` in the arena is
the same network before rounding (`crates/lab/snake`): it turns otherwise once in fifty moves, where two turns look
about as good.

The network in the repository learned for eleven hours and is stronger than `strong`, the best of the
built-in bots, which looks ahead. One of its tricks: when it is ahead on points, it rams the rival's
head; both die, and the points decide (24 % of the duels it wins against `strong`).

| Against | Games won | An equal would win |
|---|---|---|
| three `careful` | 97 % ± 2.5 of 200 | 25 % |
| three `strong` | 49 % ± 4.9 of 400 | 25 % |
| one `strong` | 72 % ± 2.8 of 1000 | 50 % |

On other settings, against `strong`, beside what it won before the last seven hours (`policy`, the
same games for both):

| Settings | Games won | Before | An equal would win |
|---|---|---|---|
| duel, walls | 80 % ± 5.5 of 200 | 65 % | 50 % |
| duel, 10×10 | 42 % ± 6.8 of 200 | 27 % | 50 % |
| duel, 10×10, walls | 57 % ± 6.8 of 200 | 36 % | 50 % |
| duel, 25×25 | 60 % ± 9.4 of 100 | 59 % | 50 % |
| duel, five pieces of food | 66 % ± 6.5 of 200 | 55 % | 50 % |
| three rivals, dead snakes stay | 40 % ± 6.9 of 200 | 35 % | 25 % |
| nine rivals, 25×25, five pieces of food | 20 % ± 7.8 of 100 | 17 % | 10 % |

### Training

```bash
cargo build --release -p mg-snake-lab
# First it learns to turn as `strong` does, then plays itself and the built-in bots (PPO).
python ml/snake/train.py imitate --gym target/release/snake-gym --out taught.pt --minutes 1.3
python ml/snake/train.py play --start taught.pt --gym target/release/snake-gym --out first.pt --minutes 60
# Then mostly against `strong`, in games long enough to see how they end.
python ml/snake/train.py play --start first.pt --gym target/release/snake-gym --out second.pt --minutes 180 \
  --with-bots 80 --longest-game 6000
# Then the same for a night, with one to ten snakes at a table and more of the small fields.
python ml/snake/train.py play --start second.pt --gym target/release/snake-gym --out net.pt --minutes 403 \
  --with-bots 80 --longest-game 6000
python ml/snake/exam.py net.pt --gym target/release/snake-gym
python ml/snake/export.py net.pt crates/lab/snake/models/net.bin
python ml/snake/quantize.py net.pt crates/games/snake/models/neural.bin --gym target/release/snake-gym
```

- A new network in the game is a new version of the bot: see [Versions](#versions).
- `snake-gym` plays a thousand games side by side and talks to the trainer through its input and
  output; the trainer gets through about 2.5 million turns a minute on an RTX 5080 Laptop. Half of the
  tables have other settings than the game's own: field size, walls, dead snakes, food.
- The hour won 18 % of games against three `strong`, the three hours after it 40 %. Their exams, every
  half an hour from the first: 29, 36, 37, 46, 48, 47 %. The night made it 49 % and helped most in
  duels and on small fields; its last hour changed nothing the arena could tell.
- One hour more, with two thirds of the tables on other settings, more of them small, and rewards
  counted from further ahead (a discount of 0.998 instead of 0.995), made it worse: 64 % of duels
  against `strong` instead of 73 % in the same games, and no gain on small fields. Version 1 stayed.
- The reward is mostly for winning; a little for food and for outliving others, and dying costs.
- `exam.py` is a quick check that calls long games off, so the arena has the last word.
  `policy@net.bin` there is the bot with that network.
- The shape of the network is written in `net.py`, in `net.rs` and in `steering_net.rs`; a file of another size is refused.

## Rust network bots (`mg-bot-sdk`)

A `BotSession` signs in with a bot key, hosts or joins a lobby and plays matches. It mirrors
every match with the core (the server's frames, catch-ups after a gap, desync or reconnect) and
asks a `Strategy` for commands once per new state.

Network bots cannot send private commands yet (Sea Battle's fleet): in Sea Battle the server places
a random fleet for them when the time to place runs out, so such a match starts after 90 s (see
[tech_debt.md](tech_debt.md)).

```rust
use mg_bot_sdk::{BotConfig, BotSession, LobbySetup, ViewBot, ViewStrategy};
use mg_core::Slot;
use mg_protocol::proto;

struct FirstFreeCell;

impl ViewStrategy for FirstFreeCell {
    fn decide(&mut self, view: &proto::GameView, me: Slot) -> Option<proto::GameCommand> {
        // Read the rendered view; return None when it is not your turn.
        todo!()
    }
}

let mut session = BotSession::connect(BotConfig::new("ws://127.0.0.1:5000/ws", key)).await?;
let header = session.host_match(&LobbySetup { /* settings, seats, built-in opponents */ }).await?;
let summary = session.play_match(header, &mut ViewBot(FirstFreeCell)).await?;
```

- `ViewStrategy` sees what a player sees (`GameView`); `ViewBot` adapts it to any game.
- `BuiltinBot<G>` plays with one of the game's own bots over the network (needs the concrete
  game type for its full state; `TypedMirror<G>` provides it).
- Implement `Strategy` directly for your own mirror type.
- Flows: `host_match` (create, add built-in bots, wait for every seat to be taken and ready,
  start), `create_lobby` + `start_when_ready`, `join_match(lobby_id)`, `wait_for_match`.
- `play_match` submits at most one command per state and waits until the server has
  sealed it into a frame before asking again (the server acknowledges a command before the
  frame with it arrives). Commands are not sent during a pause or the resume countdown.
- A dropped connection is resumed with the resume token (`ReconnectPolicy`: immediate retry,
  then exponential backoff); the server pushes a catch-up and the match continues.
  `ERROR_CODE_SIGNED_IN_ELSEWHERE` and server shutdown end the session.
- Only `ws://` URLs for now (no TLS in the SDK yet).

Example: `crates/bot-sdk/examples/network_bot.rs`.

```bash
MG_BOT_KEY=secret cargo run -p mg-bot-sdk --example network_bot -- \
    --url ws://127.0.0.1:5000/ws --game tictactoe --bot minimax --opponents random --matches 3
```

## Bot keys on the server

Network bots sign in with `Hello { bot_client { key } }`. The server knows only SHA-256 hashes:

```bash
# Make a key and its hash.
key=$(openssl rand -hex 24)
hash=$(printf %s "$key" | sha256sum | cut -d' ' -f1)
# Server: MG_BOT_KEYS=name:hash,name2:hash2 (or --bot-keys).
MG_BOT_KEYS="alpha:$hash" cargo run -p mg-server
```

The bot appears online under `name`; a second sign-in with the same key takes the session over
(the first connection gets `ERROR_CODE_SIGNED_IN_ELSEWHERE`). Removing a key from
`MG_BOT_KEYS`, or giving the name a new key, also revokes the session tokens issued for the old
one (a token names the key it was issued for).
