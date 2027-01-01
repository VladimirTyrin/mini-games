# Yatzy

Yatzy by house rules, for one to four players, in `crates/games/yatzy`. The core throws the dice,
or only keeps the table for people who throw real ones.

## Rules

- A turn is up to three throws of five dice; any of them may be thrown again. Then one free line
  of the player's own column is written, in any order. A line that nothing suits is given up for 0.
- The lines:

  | Line | Gives |
  |---|---|
  | Ones … Sixes | the sum of the dice with that number |
  | Sum, Bonus | 35 more once the six lines above make 63 or more |
  | Pair, Two pairs, Three of a kind, Four of a kind | the sum of **all five** dice |
  | Full house | 25 |
  | Small straight (any four in a row) | 30 |
  | Large straight | 40 |
  | Yatzy | 50 |
  | Chance | the sum of all five dice |

- Two pairs and a full house take two different numbers (4-4-4-4-2 is not two pairs, 4-4-4-4-4 is
  no full house). A second Yatzy gives nothing extra.
- Seat 0 starts. The highest total wins; equal ones share the win, and it is a draw when all are
  equal. Alone there is nobody to beat but one's best total.
- A player who leaves is passed over; the last one left wins.

## Where the dice are

The only setting, `DiceMode`:

| Mode | A turn | Bots |
|---|---|---|
| Write points (default) | real dice; a line and its points are written. Points the line cannot give are refused (`possible_points`) | no |
| Enter dice | real dice; the five faces are entered and the core counts | no |
| Throw here | `Throw(places)`, answered by the authority's `DiceLanded` | yes |

With real dice the last entry can be taken back by whoever made it (`Undo`), also when the next
player is already on, and then the one before it. Not once the match has ended, so the client asks
twice for the last line; in "Throw here" it asks twice for every line. The state does not depend
on the mode, so switching it inside a match could be added.

`settle_ms` makes bots and replays wait until the dice have landed on screen (a faster replay rolls them faster) (`docs/architecture.md`).

## Bots

Medium and Hard find the best of the 32 ways to throw again exactly, for each of the 252 hands a
turn can hold, from the last throw back to the first (`throw_planner.rs`). They differ in what a
hand is worth:

| Bot | Plays | Average alone |
|---|---|---|
| Easy | collects the number it has most of, stops at a full house or better, half the time writes the first line that comes to mind | about 203 |
| Medium | for the points written this turn | 261 |
| Hard | also for what the free lines and the bonus are still worth | about 302 |

The best possible average is 305.3: these rules alone were solved exactly, over every set of free
lines and upper sum. The full solution is far too large to ship, so `sheet_value.rs` keeps 36
numbers fitted to it: what each free line still brings, and what the bonus is worth by how far the
upper lines are ahead of three dice of every number or behind it. Bots do not look at the
opponents' totals. A whole game takes a bot about a millisecond natively.

## Several people on one device

`GamePlugin.sharesDevice`: the setup screen adds people by name, and the match runs with several
seats played here (`MatchSource.seatsHere`). The board acts for the seat on turn, and the result
names the winner. The names are remembered on the device with the rest of the lineup. Online every
player has a device of their own, in all three modes.

## Client

- The whole table is always on screen. From 600 px of width the dice, the points and the result
  stand beside it and never over it; on a phone the result takes the place of the dice under it,
  without the scores the table shows (`result-place.ts`), and only the points of a line come up
  over its lower part. Where 19 rows would be too low to tap, the lower half of the table goes beside
  the upper one, and the total under both (`sheet-layout.ts`).
- Dice are cubes drawn with CSS transforms (`DieCube.vue`). A throw tumbles them for about a
  second, one landing after another; what they give shows once they lie. A lying die shows only the face
  that counts. With reduced motion they
  just change.
- Writing points by hand, a line that can give one number only (full house, straights, Yatzy) is
  written with one press; the others ask for the points. The 0 button gives up the line pressed
  next.
- Undo: the button, Z, or a double press on the number written last.
- Keyboard: arrows pick a free line (and the points, once asked for), Enter writes; Space throws,
  1–5 keep a die; with real dice 1–6 enter faces, Backspace removes the last, digits type points.
- The best total alone is kept on the device for each mode (`stats.ts`).
