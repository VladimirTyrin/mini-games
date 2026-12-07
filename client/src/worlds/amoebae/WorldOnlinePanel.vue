<script setup lang="ts">
import { computed, ref } from "vue";

import { t } from "@/i18n";
import { useWorldStore } from "@/stores/world";

const world = useWorldStore();

/** Wide screens have room for the list; phones keep the field clear until asked. */
const open = ref(window.matchMedia("(min-width: 1024px)").matches);
const hideBots = ref(false);

/** The top of the standings with who holds each place. */
const shown = computed(() =>
  world.standings
    .map((standing, index) => ({
      standing,
      rank: index + 1,
      isBot: world.players.get(standing.slot)?.who.case === "botName",
    }))
    .filter(({ isBot }) => !hideBots.value || !isBot),
);
const ownSlot = computed(() => world.joined?.slot);
/** The player's own place, under the list when the top does not include it. */
const ownPlaceBelow = computed(() =>
  world.phase === "player" &&
  world.place > 0 &&
  !world.standings.some((standing) => standing.slot === ownSlot.value)
    ? world.place
    : null,
);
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
      <span class="tabular-nums text-gray-300">{{ t.amoebae.panel.count(world.playerCount) }}</span>
      <span aria-hidden="true" class="text-gray-400">{{ open ? "▴" : "▾" }}</span>
    </button>
    <template v-if="open">
      <label class="flex items-center gap-2 border-t border-white/5 px-3 py-1.5 text-gray-300">
        <input v-model="hideBots" type="checkbox" class="accent-emerald-500" data-testid="world-hide-bots" />
        {{ t.amoebae.panel.hideBots }}
      </label>
      <ol class="min-h-0 overflow-y-auto overscroll-contain border-t border-white/5 py-1">
        <li v-for="{ standing, rank, isBot } in shown" :key="standing.slot">
          <button
            type="button"
            class="flex w-full items-start gap-2 px-3 py-1 text-left hover:bg-white/5"
            :class="{
              'bg-emerald-500/15': standing.slot === ownSlot,
              'bg-sky-500/15': standing.slot === watching,
              'cursor-default': world.phase !== 'spectator',
            }"
            @click="pick(standing.slot)"
          >
            <span class="w-6 shrink-0 text-right tabular-nums text-gray-400">{{ rank }}</span>
            <span
              class="mt-1 size-3 shrink-0 rounded-full"
              :style="{
                background: `hsl(${world.hueOf(standing.slot) ?? 200} 70% 55%)`,
                opacity: standing.inPlay ? 1 : 0.35,
              }"
            />
            <span
              class="min-w-0 flex-1 [overflow-wrap:anywhere]"
              :class="{ 'text-gray-500': !standing.inPlay }"
            >
              {{ world.nameOf(standing.slot) }}
              <span v-if="isBot" :title="t.amoebae.panel.bot">{{ "🤖" }}</span>
              <span v-if="standing.slot === ownSlot" class="text-emerald-300"
                >({{ t.amoebae.panel.you }})</span
              >
            </span>
            <span class="shrink-0 tabular-nums text-gray-300">{{ standing.score }}</span>
          </button>
        </li>
      </ol>
      <p
        v-if="ownPlaceBelow !== null"
        class="border-t border-white/5 bg-emerald-500/15 px-3 py-1.5 text-emerald-200"
        data-testid="world-own-place"
      >
        {{ t.amoebae.panel.ownPlace(ownPlaceBelow, world.playerCount) }}
      </p>
      <p v-if="world.spectators > 0" class="border-t border-white/5 px-3 py-1.5 text-gray-400">
        {{ t.amoebae.panel.spectators(world.spectators) }}
      </p>
    </template>
  </section>
</template>
