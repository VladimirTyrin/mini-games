<script setup lang="ts">
import { t } from "@/i18n";
</script>

<template>
  <h3>Goal</h3>
  <p>
    Fill every empty cell with a digit from 1 to 9 so that each <b>row</b>, each <b>column</b> and each of the
    nine 3×3 <b>boxes</b> holds every digit exactly once. Every puzzle has exactly one solution, and it can be
    found by reasoning alone, without guessing.
  </p>
  <h3>Playing</h3>
  <ul>
    <li>Pick a cell, then a digit. The bright digits are the puzzle's clues and cannot be changed.</li>
    <li>
      <b>{{ t.games.sudoku.board.notes }}</b> switches the digits to pencil marks: small candidates you keep
      in a cell while you think. Placing a digit wipes that digit from the notes of every cell in its row,
      column and box.
    </li>
    <li>
      The row, column and box of the picked cell are shaded, and so is every cell with the same digit. Under
      each digit the pad shows how many are still to place.
    </li>
    <li>
      <b>{{ t.games.sudoku.board.undo }}</b> takes moves back one at a time, notes included.
    </li>
  </ul>
  <h3>Checking</h3>
  <p>
    By default the grid is checked as on paper: only once every cell is filled, clashing digits (two equal
    ones in a row, column or box) turn red. With
    <b>{{ t.games.sudoku.settings.checking }}: {{ t.games.sudoku.checking.live }}</b> they turn red as soon as
    you place them. A full grid without clashes is solved.
  </p>
  <h3>Difficulty</h3>
  <ul>
    <li>
      <b>{{ t.games.sudoku.levels.easy }}</b> and <b>{{ t.games.sudoku.levels.medium }}</b>: a cell with one
      digit left, or a digit with one place left in a row, column or box, is always enough. Medium gives fewer
      clues.
    </li>
    <li>
      <b>{{ t.games.sudoku.levels.hard }}</b>: needs pairs and triples of candidates and digits locked into a
      line of a box.
    </li>
    <li>
      <b>{{ t.games.sudoku.levels.expert }}</b>: needs X-Wing, Swordfish or XY-Wing patterns.
    </li>
  </ul>
  <p>The clock runs while the game is on screen; the best time for each level is kept on this device.</p>
</template>
