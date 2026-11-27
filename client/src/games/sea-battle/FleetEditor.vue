<script setup lang="ts">
import { computed, ref, watch } from "vue";

import ConfirmDialog from "@/components/ConfirmDialog.vue";
import { t } from "@/i18n";
import type { MatchController } from "@/match/match-controller";
import { useToastStore } from "@/stores/toasts";
import { seaBattleFillFleet, seaBattleFleetDraftHints } from "@/wasm/core";

import SeaGrid from "./SeaGrid.vue";
import ShipPip from "./ShipPip.vue";
import {
  type CellPoint,
  cellAt,
  cellIndex,
  cellsOf,
  type EditorShip,
  fromWire,
  toWire,
} from "./fleet-editor";

const props = defineProps<{
  controller: MatchController;
  /** Online, the time left to place before the server places a random fleet; `null` without a limit. */
  secondsLeft: number | null;
}>();
const toasts = useToastStore();
const texts = computed(() => t.games.seaBattle.fleetEditor);

/** The game's own random fleet: the rules, not the page, know what a fleet is. */
function randomFleet(): EditorShip[] {
  const command = props.controller.defaultSecretCommand();
  if (command?.game.case !== "seaBattle") return [];
  const placement = command.game.value.command;
  return placement.case === "placeFleet" ? placement.value.ships.map(fromWire) : [];
}

/** The cells the player has filled, by index. */
const filled = ref<ReadonlySet<number>>(new Set());
const sending = ref(false);
/** Whether the player tapped any of the ships on the sea, so a random fleet would throw work away. */
const isPlacedByHand = ref(false);
const confirmingRandom = ref(false);
/** The rules found no way to fill in the rest around the decks on the sea as they are now. */
const fillFailed = ref(false);
watch(filled, () => {
  fillFailed.value = false;
});

/** The rules' reading of the sea: which cells may take a deck, the ships, room for the rest. */
const draft = computed(() => seaBattleFleetDraftHints([...filled.value].map(cellAt)));
const ships = computed(() => draft.value.ships.map(fromWire));
const allowed = computed(() => new Set(draft.value.open.map(cellIndex)));
/** Nothing is lit while the fleet is on its way: no cell takes taps then. */
const hints = computed(() => (sending.value ? new Set<number>() : allowed.value));
const tappable = computed(() =>
  sending.value ? new Set<number>() : new Set([...filled.value, ...allowed.value]),
);
const placement = computed(() => ({
  game: {
    case: "seaBattle" as const,
    value: { command: { case: "placeFleet" as const, value: { ships: ships.value.map(toWire) } } },
  },
}));
const isComplete = computed(() => props.controller.secretRefusal(placement.value) === null);

/** A tap fills a free cell or clears a filled one, which shortens or splits its ship. */
function tap(cell: CellPoint): void {
  const index = cellIndex(cell);
  const next = new Set(filled.value);
  if (next.has(index)) next.delete(index);
  else if (allowed.value.has(index)) next.add(index);
  else return;
  filled.value = next;
  isPlacedByHand.value = true;
}

function askRandom(): void {
  if (isPlacedByHand.value && filled.value.size > 0) confirmingRandom.value = true;
  else shuffle();
}

function shuffle(): void {
  confirmingRandom.value = false;
  filled.value = cellsOf(randomFleet());
  isPlacedByHand.value = false;
}

/** The decks on the sea stay; the rules place the rest of the fleet around them. */
function fillRest(): void {
  const fleet = seaBattleFillFleet([...filled.value].map(cellAt));
  if (fleet === null) fillFailed.value = true;
  else filled.value = cellsOf(fleet.map(fromWire));
}

function clear(): void {
  filled.value = new Set();
  isPlacedByHand.value = false;
}

/** Seconds before the limit at which a complete fleet on screen is sent for the player. */
const SEND_BEFORE_LIMIT_S = 2;
let isSentForPlayer = false;

// A fleet the player finished but did not send is theirs, not a random one. Sent once: by a clock
// that is off, the server may have placed a random fleet already, and saying so would only confuse.
watch([() => props.secondsLeft, isComplete], ([left, complete]) => {
  if (isSentForPlayer || left === null || left > SEND_BEFORE_LIMIT_S || !complete) return;
  isSentForPlayer = true;
  void send("quiet");
});

async function send(onFailure: "toast" | "quiet"): Promise<void> {
  if (!isComplete.value || sending.value) return;
  sending.value = true;
  try {
    // Stays sending once accepted: the editor goes away with the frame that says so.
    await props.controller.submitSecret(placement.value);
  } catch (error) {
    sending.value = false;
    if (onFailure === "toast") toasts.failure(error);
  }
}
</script>

<template>
  <div class="flex w-full flex-col items-center gap-3">
    <div :style="{ width: 'min(92vw, 54dvh, 560px)' }">
      <SeaGrid
        :label="t.games.seaBattle.board.yourFleet"
        :ships="ships"
        :tappable="tappable"
        :hints="hints"
        @tap="tap"
      />
    </div>
    <div class="flex flex-wrap justify-center gap-1.5" :aria-label="texts.shipsToPlace">
      <ShipPip
        v-for="(ship, index) in draft.shipsToPlace"
        :key="index"
        :length="ship.length"
        :look="ship.isPlaced ? 'solid' : 'outline'"
        size="medium"
      />
    </div>
    <p v-if="!draft.roomForTheRest" class="text-center text-sm text-amber-300">
      {{ texts.noRoom }}
    </p>
    <p v-else-if="fillFailed" class="text-center text-sm text-amber-300">
      {{ texts.cannotFill }}
    </p>
    <!-- On short screens the buttons need the room more than the hint does. -->
    <p class="text-center text-sm text-gray-400 [@media(max-height:620px)]:hidden">{{ texts.hint }}</p>
    <div class="flex flex-wrap justify-center gap-3">
      <button
        type="button"
        class="rounded-lg border border-white/15 px-4 py-2 text-sm font-medium text-gray-200 hover:bg-white/5"
        :disabled="sending"
        data-testid="fleet-random"
        @click="askRandom"
      >
        {{ texts.random }}
      </button>
      <button
        type="button"
        class="rounded-lg border border-white/15 px-4 py-2 text-sm font-medium text-gray-200 hover:bg-white/5 disabled:opacity-40"
        :disabled="sending || filled.size === 0 || isComplete || !draft.roomForTheRest || fillFailed"
        data-testid="fleet-fill"
        @click="fillRest"
      >
        {{ texts.fillRest }}
      </button>
      <button
        type="button"
        class="rounded-lg border border-white/15 px-4 py-2 text-sm font-medium text-gray-200 hover:bg-white/5"
        :disabled="sending || filled.size === 0"
        @click="clear"
      >
        {{ texts.clear }}
      </button>
      <button
        type="button"
        class="rounded-lg bg-emerald-600 px-6 py-2 text-sm font-medium text-white hover:bg-emerald-500 disabled:opacity-40"
        :disabled="!isComplete || sending"
        data-testid="fleet-ready"
        @click="send('toast')"
      >
        {{ texts.ready }}
      </button>
    </div>
    <ConfirmDialog
      v-if="confirmingRandom"
      :title="texts.randomQuestion"
      :message="texts.randomReplaces"
      :confirm-label="texts.random"
      :cancel-label="texts.keepMine"
      @confirm="shuffle"
      @cancel="confirmingRandom = false"
    />
  </div>
</template>
