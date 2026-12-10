# Sudoku

A single-player 9×9 Sudoku in `crates/games/sudoku`. Two settings: the **level** (Easy, Medium,
Hard, Expert) and **checking**: when clashes show (as on paper, once every cell is filled; or at
once). Online it is a one-seat lobby; others can only watch.

## Rules

- The authority deals the clues in the first frame (`SudokuPuzzleDealt`: 81 values, 0 for a
  blank). The game refuses clues that clash; their number and uniqueness are the generator's.
- The player places a digit in any cell that is not a clue (replacing what is there), erases a
  digit or the notes of a cell, toggles pencil notes in an empty cell, and undoes moves (up to
  `UNDO_DEPTH` = 200; older ones are forgotten, which bounds the state).
- Placing a digit strikes it from the notes of the 20 cells it sees; Undo puts them back.
- **Solved**: every cell filled and no two equal digits in a row, column or box. No solution is
  kept anywhere: a puzzle has exactly one, so a full grid without clashes is it. So there is no
  authority secret, and the view says where the clashes are (`conflicts`) only when the checking
  setting shows them.
- Leaving abandons the puzzle (a defeat).

## Generator and levels

`rules/generator.rs`, run in `roll_world`:

1. A random complete grid: backtracking, fewest candidates first, digits in random order (with a
   fixed pattern grid as a fallback if a step budget ran out, which does not happen in practice).
2. Clues are taken away in pairs symmetric about the centre, in random order, as long as the rest
   stays solvable by the level's techniques. Solving by deduction alone proves the solution
   unique, so no separate solution count is needed. Easy stops at 38 clues; the others go as far
   as they can (about 28).
3. The result is rated by the hardest technique it needs, the solver always taking the simplest
   one that makes progress (`rules/solver`):

   | Level | Techniques it may (and, but for Easy, does) need |
   |---|---|
   | Easy, Medium | naked and hidden singles |
   | Hard | locked candidates (pointing, claiming), naked and hidden pairs and triples |
   | Expert | X-Wing, Swordfish, XY-Wing |

   A Hard or Expert attempt that turns out easier is thrown away and another made (up to 200 and
   300 attempts; the hardest one found is taken if none fits, which did not happen in 200 seeds).

Native timings (`cargo test -p mg-sudoku --release -- --ignored --nocapture timing`): Easy and
Medium well under a millisecond, Hard about 5 ms on average (40 ms at worst), Expert about 14 ms
(85 ms at worst); the browser's WASM is a few times slower.

## Client

- Tap a cell, then a digit (keyboard: arrows, 1–9, Shift+1–9 for a note, N for notes mode,
  Backspace, Z for Undo). Tapping the digit a cell already holds erases it.
- The picked cell's row, column and box are shaded, as are cells and notes with the same digit;
  the pad shows how many of each digit are left and fades a digit once all nine are placed.
- The grid goes beside the controls or above them, whichever leaves it larger.
- The clock is the client's: it runs while the puzzle is on screen and being played (not in a
  hidden tab), only for the player, not in replays. Solved count and best time per level are
  kept on the device (`games/sudoku/stats.ts`); the result says the time and a new best.
