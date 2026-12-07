<script setup lang="ts">
import { t } from "@/i18n";
import { snakeSurvivalBonus } from "@/wasm/core";
</script>

<template>
  <h3>Goal</h3>
  <p>
    Score the most points. Each apple is a point, and the snake that outlives all the others gets
    {{ snakeSurvivalBonus() }} more. The best total wins, even if its snake has crashed by then.
  </p>
  <h3>Rules</h3>
  <ul>
    <li>Your snake never stops: you only choose where it turns. It cannot turn straight back.</li>
    <li>Each apple makes it one cell longer and is worth a point.</li>
    <li>
      Hitting yourself or another snake ends your run. So does a wall, unless the walls are set to
      <b>{{ t.games.snake.settings.wallsWrap }}</b>: then you come out on the other side.
    </li>
    <li>Two heads meeting head-on both crash.</li>
    <li>When you are out, you can watch the others to the end.</li>
    <li>
      The last snake left plays on for points. Once it is ahead, it can end the match with
      <b>{{ t.games.snake.board.claimVictory }}</b>.
    </li>
    <li>When snakes fill the whole field and no apple is left, the match ends. Alone, that's a win.</li>
  </ul>
  <h3>Your snake</h3>
  <p>
    A white ring marks your snake's head for the first seconds of a match; your colour is in the scoreboard.
  </p>
</template>
