<script setup lang="ts">
import GameIcon from "@/components/GameIcon.vue";
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";

import AppHeader from "@/components/AppHeader.vue";
import HowToPlay from "@/components/HowToPlay.vue";
import HowToPlayButton from "@/components/HowToPlayButton.vue";
import OpponentsCard from "@/components/OpponentsCard.vue";
import SettingsEditor from "@/components/SettingsEditor.vue";
import { pluginById } from "@/games";
import { controlsHintFor } from "@/games/game-plugin";
import { initialSettings } from "@/games/initial-settings";
import { findBot } from "@/games/find-bot";
import { restoreLineup } from "@/games/local-lineup";
import { t } from "@/i18n";
import type { BotKind } from "@/proto/minigames/v2/game_pb";
import { type LocalSeat, useMatchStore } from "@/stores/match";
import { useConnectionStore } from "@/stores/connection";
import { usePrefsStore } from "@/stores/prefs";
import { type SettingsProblem, botKinds, botKindsForSettings, gameCatalog } from "@/wasm/core";

const props = defineProps<{ gameId: string }>();
const router = useRouter();
const prefs = usePrefsStore();
const connection = useConnectionStore();
const match = useMatchStore();

const plugin = pluginById(props.gameId);
const info = gameCatalog().find((game) => game.id === props.gameId);
const settings = ref(plugin ? initialSettings(plugin, prefs.lastSettings(props.gameId)) : null);
const availableBots: BotKind[] = info?.hasBots ? botKinds(props.gameId) : [];
// The bots and the watching choice come back as the player left them, fitted to the game now.
const lineup = restoreLineup(prefs.lastLineup(props.gameId), {
  available: availableBots,
  minPlayers: info?.minPlayers ?? 1,
  maxPlayers: info?.maxPlayers ?? 1,
});
const pickedBots = ref<BotKind[]>([...lineup.bots]);
/** The others who play on this device, by name. */
const people = ref<string[]>([...lineup.people]);
const problem = ref<SettingsProblem | null>(null);
const helpOpen = ref(false);

// Remembered as they change, not only on Play: leaving the screen (or an app update reloading
// it) keeps what the player picked.
watch(settings, (picked) => {
  if (plugin && picked) prefs.rememberSettings(props.gameId, picked);
});

const prefersWatching = ref(lineup.watching);
watch([pickedBots, prefersWatching, people], () => {
  prefs.rememberLineup(props.gameId, {
    watching: prefersWatching.value,
    people: people.value,
    bots: pickedBots.value,
  });
});
const usableBots = computed(() => (settings.value ? botKindsForSettings(settings.value) : availableBots));
/** Watching: no seat for the people here, the bots play alone. */
const watching = computed({
  get: () => prefersWatching.value && usableBots.value.length > 0,
  set: (picked) => (prefersWatching.value = picked),
});
/**
 * A picked bot that cannot play with these settings gives its seat to one that can, if there is
 * one, and takes it back once it can again.
 */
const bots = computed({
  get: () => {
    const taken = watching.value ? 0 : 1 + people.value.length;
    return pickedBots.value
      .map((bot) => findBot(usableBots.value, bot) ?? usableBots.value[0])
      .filter((bot) => bot !== undefined)
      .slice(0, (info?.maxPlayers ?? 1) - taken);
  },
  set: (picked) => (pickedBots.value = picked),
});
const seats = computed<LocalSeat[]>(() => [
  ...(watching.value ? [] : [connection.givenName, ...people.value.map((name) => name.trim())]).map(
    (name) => ({ bot: null, name }),
  ),
  ...bots.value.map((bot) => ({ bot })),
]);
const seatCountOk = computed(() => !!info && seats.value.length >= info.minPlayers);

function start(): void {
  if (!plugin || !settings.value) return;
  prefs.rememberSettings(props.gameId, settings.value);
  match.startLocal(settings.value, seats.value);
}
</script>

<template>
  <AppHeader :title="plugin?.title ?? t.setup.unknownGame" back="/">
    <HowToPlayButton v-if="plugin" @open="helpOpen = true" />
  </AppHeader>
  <HowToPlay v-if="helpOpen && plugin" :plugin="plugin" @close="helpOpen = false" />
  <main
    v-if="plugin && info && settings"
    class="mx-auto w-full max-w-lg flex-1 space-y-4 p-4 max-[359px]:p-3"
  >
    <section class="rounded-2xl bg-panel px-4 pt-4 max-[359px]:px-3">
      <header class="flex items-start gap-3 border-b border-white/5 pb-3">
        <GameIcon :plugin="plugin" class="size-12 text-3xl" />
        <div class="min-w-0">
          <h2 class="font-semibold leading-tight">{{ plugin.tagline }}</h2>
          <p class="mt-1 text-xs leading-snug text-gray-400">{{ controlsHintFor(plugin) }}</p>
          <button
            type="button"
            class="mt-2 inline-flex min-h-9 items-center gap-2 rounded-full bg-emerald-600/15 px-3 text-sm font-medium whitespace-nowrap text-emerald-300 ring-1 ring-emerald-500/40 hover:bg-emerald-600/25"
            @click="helpOpen = true"
          >
            <span
              class="flex size-5 items-center justify-center rounded-full bg-emerald-500/25 text-xs font-bold"
              aria-hidden="true"
              >?</span
            >
            {{ t.match.howToPlay.button }}
          </button>
        </div>
      </header>
      <SettingsEditor
        v-model="settings"
        :plugin="plugin"
        :seats="seats.length"
        :audience="watching ? 'watching' : 'local'"
        @validity="problem = $event"
      />
    </section>
    <OpponentsCard
      v-if="availableBots.length || plugin.sharesDevice"
      v-model="bots"
      v-model:people="people"
      v-model:watching="watching"
      :plugin="plugin"
      :available="usableBots"
      :min-players="info.minPlayers"
      :max-players="info.maxPlayers"
    />
    <!-- Pinned to the bottom of the screen: on a phone the settings are taller than the screen,
         and Play must not need a scroll. The fade shows that more scrolls beneath it. -->
    <div
      class="sticky z-10 -mx-4 bg-linear-to-t from-surface from-70% to-transparent px-4 pt-4 pb-3 max-[359px]:-mx-3 max-[359px]:px-3"
      style="bottom: env(safe-area-inset-bottom)"
    >
      <button
        class="h-13 w-full rounded-xl bg-emerald-600 text-lg font-semibold shadow-lg shadow-black/40 hover:bg-emerald-500 disabled:bg-emerald-900 disabled:text-white/60"
        data-testid="play"
        :disabled="!!problem || !seatCountOk"
        @click="start"
      >
        {{ seatCountOk ? t.common.play : t.setup.needsPlayers(info.minPlayers) }}
      </button>
    </div>
    <button class="h-11 w-full text-sm text-gray-400 hover:text-gray-200" @click="router.push('/online')">
      {{ t.setup.playWithPeople }} →
    </button>
  </main>
</template>
