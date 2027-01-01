<script setup lang="ts">
import { computed } from "vue";

import BotIcon from "@/components/BotIcon.vue";

import type { PlayerColumn } from "./player-column";

const props = defineProps<{ player: PlayerColumn }>();
const initial = computed(() => Array.from(props.player.name.trim())[0]?.toUpperCase() ?? "?");
</script>

<template>
  <span
    class="inline-flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-bold text-white select-none"
    :class="player.tone.token"
    aria-hidden="true"
  >
    <BotIcon v-if="player.isBot" class="size-4" />
    <template v-else>{{ initial }}</template>
  </span>
</template>
