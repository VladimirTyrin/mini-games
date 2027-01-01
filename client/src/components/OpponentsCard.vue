<script setup lang="ts">
import { computed, nextTick, ref } from "vue";

import Avatar from "@/components/Avatar.vue";
import BotGuide from "@/components/BotGuide.vue";
import type { GamePlugin } from "@/games/game-plugin";
import { t } from "@/i18n";
import type { BotKind } from "@/proto/minigames/v2/game_pb";
import { useConnectionStore } from "@/stores/connection";

/**
 * Who plays a local match. The owner of this device holds the first seat, then the others who play
 * on it (in games that share a device), then the bots; when watching, the bots play alone.
 */
const bots = defineModel<BotKind[]>({ required: true });
const watching = defineModel<boolean>("watching", { default: false });
/** The names of the others on this device, as typed. */
const people = defineModel<string[]>("people", { default: () => [] });
const props = defineProps<{
  plugin: GamePlugin;
  available: readonly BotKind[];
  minPlayers: number;
  maxPlayers: number;
}>();

const connection = useConnectionStore();
/** The signed-in account when there is one (with its avatar), otherwise the guest name. */
const me = computed(() => {
  const identity = connection.identity;
  return {
    name: connection.playerName,
    avatarUrl: identity?.avatarUrl ?? "",
    playerId: identity?.id ?? "",
  };
});

const players = computed(() => (watching.value ? 0 : 1 + people.value.length) + bots.value.length);
const canAdd = computed(() => props.available.length > 0 && players.value < props.maxPlayers);
const canAddPerson = computed(
  () => props.plugin.sharesDevice === true && !watching.value && players.value < props.maxPlayers,
);
const canRemove = computed(() => players.value > props.minPlayers);
const hasChoice = computed(() => props.available.length > 1);

function add(): void {
  const first = props.available[0];
  if (first) bots.value = [...bots.value, first];
}

function replace(index: number, event: Event): void {
  const kind = props.available[(event.target as HTMLSelectElement).selectedIndex];
  if (kind) bots.value = bots.value.map((bot, position) => (position === index ? kind : bot));
}

/** Watching needs bots enough to play: at least the game's minimum, and one. */
function toggleWatching(): void {
  // The model reads the parent's value until it comes back: decide on the new one.
  const watchingNow = !watching.value;
  watching.value = watchingNow;
  if (!watchingNow) return;
  const first = props.available[0];
  const missing = Math.min(props.maxPlayers, Math.max(1, props.minPlayers)) - bots.value.length;
  if (first && missing > 0) bots.value = [...bots.value, ...Array<BotKind>(missing).fill(first)];
}

const peopleList = ref<HTMLElement | null>(null);

async function addPerson(): Promise<void> {
  people.value = [...people.value, ""];
  await nextTick();
  // The name is the next thing to type; a blank one plays as "Player 2".
  [...(peopleList.value?.querySelectorAll("input") ?? [])].at(-1)?.focus();
}

function rename(index: number, event: Event): void {
  const name = (event.target as HTMLInputElement).value;
  people.value = people.value.map((person, position) => (position === index ? name : person));
}

function removePerson(index: number): void {
  people.value = people.value.filter((_, position) => position !== index);
}

function remove(index: number): void {
  bots.value = bots.value.filter((_, position) => position !== index);
}
</script>

<template>
  <section class="space-y-2 rounded-2xl bg-panel p-4">
    <header class="flex min-h-7 items-center justify-between gap-2">
      <h2 class="font-semibold">{{ t.match.opponents.title }}</h2>
      <div class="flex items-center gap-2 text-xs">
        <span
          v-if="players === 1 && !watching"
          class="rounded-full bg-sky-500/20 px-2 py-0.5 font-medium text-sky-200"
        >
          {{ t.match.opponents.solo }}
        </span>
        <span class="tabular-nums text-gray-400">{{
          t.match.opponents.playerCount(players, maxPlayers)
        }}</span>
      </div>
    </header>
    <!-- As in a lobby: a spectator holds no seat in the list, and is named under it. -->
    <div v-if="!watching" class="flex h-12 items-center gap-3 rounded-lg bg-panel-raised/50 px-3">
      <Avatar :url="me.avatarUrl" :name="me.name" :player-id="me.playerId || undefined" />
      <span class="min-w-0 flex-1 truncate">
        {{ me.name }} <span class="text-sm text-gray-400">({{ t.common.you }})</span>
      </span>
    </div>
    <div v-if="!watching && people.length" ref="peopleList" class="space-y-2">
      <div v-for="(person, index) in people" :key="index" class="flex items-center gap-2">
        <label
          class="flex h-12 min-w-0 flex-1 items-center gap-3 rounded-lg bg-panel-raised px-3 focus-within:ring-1 focus-within:ring-emerald-500/60"
        >
          <Avatar url="" :name="person || String(index + 2)" :player-id="`here-${index + 1}`" />
          <input
            :value="person"
            class="h-full min-w-0 flex-1 bg-transparent outline-none placeholder:text-gray-500"
            :placeholder="t.match.player(index + 2)"
            :aria-label="t.match.opponents.nameOf(index + 2)"
            maxlength="24"
            autocomplete="off"
            enterkeyhint="done"
            data-testid="person-name"
            @input="rename(index, $event)"
            @keydown.enter="($event.target as HTMLInputElement).blur()"
          />
        </label>
        <button
          type="button"
          class="flex size-11 shrink-0 items-center justify-center rounded-lg text-lg text-gray-400 hover:bg-rose-500/15 hover:text-rose-300"
          :aria-label="t.match.opponents.remove(person || t.match.player(index + 2))"
          @click="removePerson(index)"
        >
          ✕
        </button>
      </div>
    </div>
    <div v-for="(bot, index) in bots" :key="index" class="flex items-center gap-2">
      <label
        class="relative flex h-12 min-w-0 flex-1 items-center gap-3 rounded-lg bg-panel-raised px-3"
        :class="hasChoice ? 'cursor-pointer hover:bg-white/10' : ''"
      >
        <Avatar url="" :name="plugin.botLabel(bot)" bot />
        <span class="flex-1 truncate">{{ plugin.botLabel(bot) }}</span>
        <span v-if="hasChoice" class="text-gray-400" aria-hidden="true">{{ "▾" }}</span>
        <!-- The native picker sits invisibly over the row: phones get their own wheel or sheet.
             Its list gets explicit colours: some browsers (the desktop app's) open it white
             despite the dark colour scheme. -->
        <select
          v-if="hasChoice"
          class="absolute inset-0 cursor-pointer bg-[#1f2937] text-[#f3f4f6] opacity-0"
          :aria-label="t.match.opponents.opponent(index + 1)"
          @change="replace(index, $event)"
        >
          <option
            v-for="kind in available"
            :key="plugin.botLabel(kind)"
            class="bg-[#1f2937] text-[#f3f4f6]"
            :selected="plugin.botLabel(kind) === plugin.botLabel(bot)"
          >
            {{ plugin.botLabel(kind) }}
          </option>
        </select>
      </label>
      <button
        type="button"
        class="flex size-11 shrink-0 items-center justify-center rounded-lg text-lg text-gray-400 hover:bg-rose-500/15 hover:text-rose-300"
        :aria-label="t.match.opponents.remove(plugin.botLabel(bot))"
        :disabled="!canRemove"
        @click="remove(index)"
      >
        ✕
      </button>
    </div>
    <button
      v-if="canAddPerson"
      type="button"
      class="flex h-12 w-full items-center justify-center gap-2 rounded-lg border border-dashed border-white/20 text-emerald-300 hover:border-emerald-400/60 hover:bg-emerald-500/5"
      data-testid="add-person"
      @click="addPerson"
    >
      + {{ t.match.opponents.addPerson }}
    </button>
    <button
      v-if="canAdd"
      type="button"
      class="flex h-12 w-full items-center justify-center gap-2 rounded-lg border border-dashed border-white/20 text-emerald-300 hover:border-emerald-400/60 hover:bg-emerald-500/5"
      data-testid="add-opponent"
      @click="add"
    >
      + {{ plugin.sharesDevice ? t.match.opponents.addBot : t.match.opponents.add }}
    </button>
    <BotGuide v-if="hasChoice" :plugin="plugin" :bots="available" />
    <p v-if="watching" class="pt-1 text-xs text-gray-400">
      {{ t.match.opponents.watching }} {{ me.name }} <span class="text-sky-300">({{ t.common.you }})</span>
    </p>
    <button
      v-if="available.length"
      type="button"
      class="min-h-10 rounded bg-panel-raised px-4 py-2 text-sm whitespace-nowrap"
      @click="toggleWatching"
    >
      {{ watching ? t.match.takeSeat : t.match.watchInstead }}
    </button>
  </section>
</template>
