<script setup lang="ts">
import type { GamePlugin } from "@/games/game-plugin";
import { t } from "@/i18n";
import type { BotKind } from "@/proto/minigames/v2/game_pb";

/** What sets a game's bots apart, a phrase about each, folded until asked for. */
defineProps<{ plugin: GamePlugin; bots: readonly BotKind[] }>();
</script>

<template>
  <details class="group text-sm">
    <summary
      class="flex min-h-10 cursor-pointer list-none items-center gap-2 text-gray-400 hover:text-gray-200 [&::-webkit-details-marker]:hidden"
      data-testid="bot-guide"
    >
      <span
        class="flex size-5 shrink-0 items-center justify-center rounded-full bg-white/10 text-xs font-bold"
        aria-hidden="true"
        >?</span
      >
      {{ t.match.opponents.aboutBots }}
    </summary>
    <dl class="space-y-2 pt-1 pb-2 leading-snug">
      <div v-for="bot in bots" :key="plugin.botLabel(bot)">
        <dt class="font-medium text-gray-200">{{ plugin.botLabel(bot) }}</dt>
        <dd class="text-gray-400">{{ plugin.botNote?.(bot) }}</dd>
      </div>
    </dl>
  </details>
</template>
