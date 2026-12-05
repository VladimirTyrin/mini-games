<script setup lang="ts">
import { computed, ref } from "vue";

import { t } from "@/i18n";
import { useWorldStore } from "@/stores/world";

const world = useWorldStore();

/** Wide screens have room for the list; phones keep the field clear until asked. */
const open = ref(window.matchMedia("(min-width: 1024px)").matches);
const hideBots = ref(false);

const shown = computed(() =>
  world.roster
    .map((player, index) => ({ player, rank: index + 1 }))
    .filter(({ player }) => !hideBots.value || player.who.case !== "botName"),
);
const ownSlot = computed(() => world.joined?.slot);
const watching = computed(() => (world.camera.kind === "follow" ? world.camera.slot : null));

function pick(slot: number): void {
  if (world.phase === "spectator") world.follow({ kind: "follow", slot });
}
</script>

<template>
  <section
    class="pointer-events-auto flex max-h-full w-64 max-w-[calc(100vw-1.5rem)] flex-col rounded-xl bg-gray-950/70 text-sm shadow-lg ring-1 ring-white/10 backdrop-blur"
    data-testid="world-online"
  >
    <button
      type="button"
      class="flex items-center gap-2 px-3 py-2 text-left font-semibold"
      :aria-expanded="open"
      :aria-label="open ? t.amoebae.panel.hide : t.amoebae.panel.show"
      data-testid="world-online-toggle"
      @click="open = !open"
    >
      <span class="size-2 shrink-0 rounded-full bg-emerald-400" />
      <span class="flex-1">{{ t.amoebae.panel.title }}</span>
      <span class="tabular-nums text-gray-300">{{ t.amoebae.panel.count(world.roster.length) }}</span>
      <span aria-hidden="true" class="text-gray-400">{{ open ? "▴" : "▾" }}</span>
    </button>
    <template v-if="open">
      <label class="flex items-center gap-2 border-t border-white/5 px-3 py-1.5 text-gray-300">
        <input v-model="hideBots" type="checkbox" class="accent-emerald-500" data-testid="world-hide-bots" />
        {{ t.amoebae.panel.hideBots }}
      </label>
      <ol class="min-h-0 overflow-y-auto overscroll-contain border-t border-white/5 py-1">
        <li v-for="{ player, rank } in shown" :key="player.slot">
          <button
            type="button"
            class="flex w-full items-start gap-2 px-3 py-1 text-left hover:bg-white/5"
            :class="{
              'bg-emerald-500/15': player.slot === ownSlot,
              'bg-sky-500/15': player.slot === watching,
              'cursor-default': world.phase !== 'spectator',
            }"
            @click="pick(player.slot)"
          >
            <span class="w-6 shrink-0 text-right tabular-nums text-gray-400">{{ rank }}</span>
            <span
              class="mt-1 size-3 shrink-0 rounded-full"
              :style="{ background: `hsl(${player.hue} 70% 55%)`, opacity: player.inPlay ? 1 : 0.35 }"
            />
            <span
              class="min-w-0 flex-1 [overflow-wrap:anywhere]"
              :class="{ 'text-gray-500': !player.inPlay }"
            >
              {{ world.nameOf(player.slot) }}
              <span v-if="player.who.case === 'botName'" :title="t.amoebae.panel.bot">{{ "🤖" }}</span>
              <span v-if="player.slot === ownSlot" class="text-emerald-300">({{ t.amoebae.panel.you }})</span>
            </span>
            <span class="shrink-0 tabular-nums text-gray-300">{{ player.score }}</span>
          </button>
        </li>
      </ol>
      <p v-if="world.spectators > 0" class="border-t border-white/5 px-3 py-1.5 text-gray-400">
        {{ t.amoebae.panel.spectators(world.spectators) }}
      </p>
    </template>
  </section>
</template>
