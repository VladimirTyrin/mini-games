<script setup lang="ts">
import type { MessageInitShape } from "@bufbuild/protobuf";
import { computed, onBeforeUnmount, ref, watch } from "vue";

import { matchSeatNames } from "@/games/seat-names";
import { t } from "@/i18n";
import { useGameKeys } from "@/input/use-game-keys";
import { CommandRejectedError } from "@/match/command-rejected-error";
import type { MatchController } from "@/match/match-controller";
import { useResultPlace } from "@/match/result-place";
import type { YatzyCategory } from "@/proto/minigames/v2/yatzy_pb";
import { type YatzyCommandSchema, YatzyDiceMode, YatzyEndReason } from "@/proto/minigames/v2/yatzy_pb";
import { prefersReducedMotion } from "@/render/reduced-motion";
import { useElementSize } from "@/render/use-element-size";
import { useToastStore } from "@/stores/toasts";
import { refusalText } from "@/util/refusal-text";

import { LOWER, UPPER } from "./categories";
import DiceTray from "./DiceTray.vue";
import DieFace from "./DieFace.vue";
import { type PlayerColumn, seatTone } from "./player-column";
import PlayerToken from "./PlayerToken.vue";
import PointsPicker from "./PointsPicker.vue";
import { ROLL_SETTLED_MS } from "./roll-timing";
import ScoreSheet from "./ScoreSheet.vue";
import { type SheetLayout, sheetLayout, SPLIT_GAP_PX } from "./sheet-layout";
import { bestAlone, lastGame, recordGame } from "./stats";

const props = defineProps<{ controller: MatchController }>();
const toasts = useToastStore();

type Command = MessageInitShape<typeof YatzyCommandSchema>;
const DICE = 5;
const FACES = [1, 2, 3, 4, 5, 6] as const;
const LINES = UPPER.length + LOWER.length;
const GAP_PX = 12;
const REFUSAL_SHOWN_MS = 2_500;
/** Presses this close are one double press: on a written line it takes the line back. */
const DOUBLE_PRESS_MS = 400;
const LINE_ORDER = [...UPPER, ...LOWER];
const ARROWS = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"] as const;
type Arrow = (typeof ARROWS)[number];
/** From this width the controls stand beside the table and never over it. */
const BESIDE_FROM_PX = 600;
/** A phone held sideways: the result beside the table has to be short. */
const TIGHT_BELOW_PX = 480;
/** A narrower panel shows only the zero on the button that gives a line up. */
const GIVE_UP_NAMED_FROM_PX = 420;
/** The width of the dice tray in dice. */
const TRAY_WIDTH_IN_DICE = 7.5;

const view = computed(() => {
  const game = props.controller.current.value?.view.game;
  return game?.case === "yatzy" ? game.value : null;
});
const text = computed(() => t.games.yatzy.board);
const header = props.controller.source.header;
const players = computed<PlayerColumn[]>(() => {
  const names = matchSeatNames(header);
  return header.seats.map(({ slot, botKind }) => ({
    slot,
    name: names[slot] ?? t.match.player(slot + 1),
    isBot: botKind !== undefined,
    tone: seatTone(slot),
  }));
});
const nameOf = (slot: number) => players.value[slot]?.name ?? t.match.player(slot + 1);

const mode = computed(() => view.value?.diceMode ?? YatzyDiceMode.UNSPECIFIED);
const hasEnded = computed(() => view.value !== null && view.value.endReason !== YatzyEndReason.UNSPECIFIED);
const current = computed(() => view.value?.currentSlot ?? null);
const seatsHere = computed(() => props.controller.seatsHere);
/** The seat whose turn is played on this device now. */
const acting = computed(() =>
  current.value !== null && seatsHere.value.includes(current.value) ? current.value : null,
);
const undoSlot = computed(() => {
  const slot = view.value?.undoSlot;
  return slot !== undefined && seatsHere.value.includes(slot) ? slot : null;
});

// Dice on the table, and the hands that touch them.

/** The dice still tumble: what they give is not told before they lie. */
const rolling = ref(false);
let rollTimer: ReturnType<typeof setTimeout> | undefined;
watch(
  () => view.value?.throwCount,
  () => {
    clearTimeout(rollTimer);
    rolling.value = true;
    // Dice that only change still need a moment: a double press must not throw them twice.
    const settledMs = prefersReducedMotion()
      ? DOUBLE_PRESS_MS
      : ROLL_SETTLED_MS / props.controller.playbackRate;
    rollTimer = setTimeout(() => (rolling.value = false), settledMs);
  },
);
onBeforeUnmount(() => clearTimeout(rollTimer));

const kept = ref<ReadonlySet<number>>(new Set());
/** Real dice being entered; `null` once five lie on the table. */
const entered = ref<number[] | null>(null);
const picking = ref<YatzyCategory | null>(null);
/** The line the arrow keys stand on when points are written by hand. */
const cursor = ref<YatzyCategory | null>(null);
/** The next line pressed is given up for 0. */
const givesUp = ref(false);
/** Points typed on a keyboard so far. */
const typed = ref("");
const pending = ref<{ category: YatzyCategory; points: number } | null>(null);

function forgetPicks(): void {
  picking.value = null;
  pending.value = null;
  typed.value = "";
  givesUp.value = false;
}

const lies = computed(() => (view.value?.dice.length ?? 0) === DICE);
const linesWritten = computed(
  () => view.value?.sheets.reduce((sum, sheet) => sum + sheet.lines.length, 0) ?? 0,
);
watch(
  // By number, not the entry itself: every frame brings a new view, and one that changes nothing
  // here (a player leaves, a catch-up) must not wipe what is being entered.
  [current, lies, linesWritten],
  () => {
    if (!lies.value) kept.value = new Set();
    const enters = mode.value === YatzyDiceMode.ENTER_DICE && acting.value !== null;
    entered.value = enters && !lies.value ? [] : null;
    forgetPicks();
    cursor.value = null;
  },
  { immediate: true },
);

/** The last dice written down stay in sight, faded, until new ones are thrown. */
const showsOldDice = computed(
  () => !lies.value && entered.value === null && (view.value?.lastEntry?.dice.length ?? 0) === DICE,
);
const shownDice = computed<(number | null)[]>(() => {
  const dice = entered.value ?? (showsOldDice.value ? view.value?.lastEntry?.dice : view.value?.dice) ?? [];
  return Array.from({ length: DICE }, (_, place) => dice[place] ?? null);
});
const throwsHere = computed(() => mode.value === YatzyDiceMode.THROW_HERE);
const canThrow = computed(
  () =>
    throwsHere.value &&
    acting.value !== null &&
    (view.value?.throwsLeft ?? 0) > 0 &&
    !rolling.value &&
    kept.value.size < DICE,
);
const canKeep = computed(
  () =>
    throwsHere.value &&
    acting.value !== null &&
    lies.value &&
    (view.value?.throwsLeft ?? 0) > 0 &&
    !rolling.value,
);
const canFixDice = computed(() => mode.value === YatzyDiceMode.ENTER_DICE && acting.value !== null);

const offers = computed(() => {
  const lines = view.value?.offers ?? [];
  if (lines.length === 0 || rolling.value || entered.value !== null) return null;
  return new Map(lines.map((line) => [line.category, line.points]));
});
const writesPoints = computed(() => mode.value === YatzyDiceMode.WRITE_POINTS);
const canWrite = computed(() => acting.value !== null && (writesPoints.value || offers.value !== null));
/** A line that cannot be taken back is asked for twice: the game's own dice, or its last line. */
const isFinal = computed(() => {
  const inPlay = view.value?.sheets.filter((sheet) => !sheet.hasLeft) ?? [];
  const free = inPlay.reduce((sum, sheet) => sum + LINES - sheet.lines.length, 0);
  return throwsHere.value || free <= 1;
});
const pickablePoints = computed(
  () => view.value?.possiblePoints.find((line) => line.category === picking.value)?.points ?? [],
);

/** Lines written by hand that need no choice of points: they give one number, or are given up. */
const presets = computed<ReadonlyMap<YatzyCategory, number>>(() => {
  const lines = new Map<YatzyCategory, number>();
  if (acting.value === null) return lines;
  for (const { category, points } of view.value?.possiblePoints ?? []) {
    const [only, ...others] = givesUp.value ? [0] : points.filter((value) => value > 0);
    if (only !== undefined && others.length === 0) lines.set(category, only);
  }
  return lines;
});

const refusal = ref<string | null>(null);
let refusalTimer: ReturnType<typeof setTimeout> | undefined;
onBeforeUnmount(() => clearTimeout(refusalTimer));
function showRefusal(reason: string): void {
  clearTimeout(refusalTimer);
  refusal.value = reason;
  refusalTimer = setTimeout(() => (refusal.value = null), REFUSAL_SHOWN_MS);
}

/** What every command changes, and somebody else's leaving does not. */
const turnState = computed(() => {
  const game = view.value;
  return [current.value, linesWritten.value, game?.throwCount, game?.throwsLeft, game?.dice.join("")].join();
});
/**
 * From a command to the frame that answers it. Until then the screen is out of date: another
 * press would throw the dice again unseen, or write points of dice no longer there.
 */
const sending = ref(false);
watch(turnState, () => (sending.value = false), { flush: "sync" });

/** Sends `command` for `slot` unless the rules on screen refuse it, and then says why. */
function send(command: Command, slot: number | null): void {
  if (slot === null || sending.value) return;
  const init = { game: { case: "yatzy", value: command } } as const;
  const refused = props.controller.refusal(init, slot);
  if (refused !== null) {
    showRefusal(refusalText(refused));
    return;
  }
  sending.value = true;
  props.controller.submit(init, slot).catch((error: unknown) => {
    sending.value = false;
    // The screen can be a frame behind a quick second press; the authority's no is no news.
    if (!(error instanceof CommandRejectedError)) toasts.failure(error);
  });
}

function throwDice(): void {
  if (!canThrow.value || sending.value) return;
  const places = Array.from({ length: DICE }, (_, place) => place);
  pending.value = null;
  send(
    { command: { case: "throw", value: { places: places.filter((place) => !kept.value.has(place)) } } },
    acting.value,
  );
}

function pressDie(place: number): void {
  if (sending.value) return;
  if (canKeep.value) {
    const next = new Set(kept.value);
    if (!next.delete(place)) next.add(place);
    kept.value = next;
    pending.value = null;
  } else if (canFixDice.value) {
    const dice = entered.value ?? view.value?.dice ?? [];
    // Points picked for the five dice are not those of the corrected ones.
    forgetPicks();
    entered.value = dice.filter((_, index) => index !== place);
  }
}

function enterDie(face: number): void {
  if (sending.value || entered.value === null || entered.value.length >= DICE) return;
  const dice = [...entered.value, face];
  entered.value = dice;
  if (dice.length < DICE) return;
  if (dice.join() === view.value?.dice.join()) {
    entered.value = null; // The same dice again: nothing to tell the game.
    return;
  }
  send({ command: { case: "enterDice", value: { dice } } }, acting.value);
}

let wroteAt = Number.NEGATIVE_INFINITY;
function pickLine(category: YatzyCategory): void {
  if (!canWrite.value || sending.value) return;
  // The second tap of a double one lands on the line under the closed picker, in the column of
  // whoever is next.
  if (performance.now() - wroteAt < DOUBLE_PRESS_MS) return;
  if (cursor.value !== category) cursor.value = null;
  if (writesPoints.value) {
    const again = picking.value === category;
    const preset = presets.value.get(category);
    forgetPicks();
    if (again) return;
    if (preset !== undefined) pending.value = { category, points: preset };
    if (preset !== undefined && !isFinal.value) write();
    else picking.value = category;
    return;
  }
  const points = offers.value?.get(category);
  if (points === undefined) return;
  const confirmed = !isFinal.value || pending.value?.category === category;
  pending.value = { category, points };
  if (confirmed) write();
}

function pickPoints(points: number): void {
  if (picking.value === null) return;
  const confirmed = !isFinal.value || pending.value?.points === points;
  pending.value = { category: picking.value, points };
  if (confirmed) write();
}

function write(): void {
  const line = pending.value;
  if (!line) return;
  const { category, points } = line;
  wroteAt = performance.now();
  send(
    writesPoints.value
      ? { command: { case: "writePoints", value: { category, points } } }
      : { command: { case: "score", value: { category } } },
    acting.value,
  );
  forgetPicks();
}

function toggleGiveUp(): void {
  const next = !givesUp.value;
  forgetPicks();
  givesUp.value = next;
}

function undo(): void {
  if (undoSlot.value !== null) send({ command: { case: "undo", value: {} } }, undoSlot.value);
}

let lastPress: { slot: number; category: YatzyCategory; at: number } | null = null;
/** The table's own way to undo: the last number written, pressed twice. */
function pressWritten(slot: number, category: YatzyCategory): void {
  if (throwsHere.value || hasEnded.value || !seatsHere.value.includes(slot)) return;
  const at = performance.now();
  const isDouble =
    lastPress?.slot === slot && lastPress.category === category && at - lastPress.at <= DOUBLE_PRESS_MS;
  lastPress = isDouble ? null : { slot, category, at };
  if (!isDouble) return;
  const last = view.value?.lastEntry;
  if (undoSlot.value !== null && last?.slot === slot && last.category === category) undo();
  else showRefusal(text.value.onlyLastUndone);
}

const freeLines = computed(() => {
  const sheet = acting.value === null ? undefined : view.value?.sheets[acting.value];
  const written = new Set(sheet?.lines.map((line) => line.category));
  return sheet ? LINE_ORDER.filter((category) => !written.has(category)) : [];
});

/** The free line an arrow leads to from `from`; between the halves of a split table sideways. */
function lineTowards(arrow: Arrow, from: YatzyCategory | null): YatzyCategory | undefined {
  const free = freeLines.value;
  const down = arrow === "ArrowDown" || arrow === "ArrowRight";
  if (from === null) return down ? free[0] : free.at(-1);
  if (arrow === "ArrowUp" || arrow === "ArrowDown") {
    const next = free.indexOf(from) + (down ? 1 : -1);
    return free[(next + free.length) % free.length];
  }
  if (!layout.value.split || UPPER.includes(from) !== down) return from;
  const [here, there] = down ? [UPPER, LOWER] : [LOWER, UPPER];
  const row = here.indexOf(from);
  const distance = (category: YatzyCategory) => Math.abs(there.indexOf(category) - row);
  return (
    free
      .filter((category) => there.includes(category))
      .sort((left, right) => distance(left) - distance(right))[0] ?? from
  );
}

const picker = ref<InstanceType<typeof PointsPicker> | null>(null);
function movePoints(arrow: Arrow, category: YatzyCategory): void {
  const values = pickablePoints.value;
  const step = arrow === "ArrowUp" || arrow === "ArrowDown" ? (picker.value?.columns() ?? 1) : 1;
  const back = arrow === "ArrowUp" || arrow === "ArrowLeft";
  const from = pending.value ? values.indexOf(pending.value.points) : -1;
  // Giving the line up is the rarer wish: the first arrow lands on points.
  const to = from < 0 ? (back ? values.length - 1 : 1) : from + (back ? -step : step);
  const points = values[to];
  typed.value = "";
  if (points !== undefined) pending.value = { category, points };
}

function moveWithArrow(arrow: Arrow): boolean {
  if (sending.value) return true;
  if (picking.value !== null) {
    movePoints(arrow, picking.value);
    return true;
  }
  if (!canWrite.value) return false;
  const line = lineTowards(arrow, pending.value?.category ?? cursor.value);
  if (line === undefined) return false;
  if (writesPoints.value) cursor.value = line;
  else pending.value = { category: line, points: offers.value?.get(line) ?? 0 };
  return true;
}

/** Digits typed for the picked line; whatever cannot become its points starts anew. */
function typeDigit(digit: string): void {
  const category = picking.value;
  if (category === null) return;
  const starts = (value: string) => pickablePoints.value.some((points) => String(points).startsWith(value));
  typed.value = [typed.value + digit, digit].find(starts) ?? "";
  const points = Number(typed.value);
  pending.value = typed.value !== "" && pickablePoints.value.includes(points) ? { category, points } : null;
}

useGameKeys((key, event) => {
  if (key === "z" && undoSlot.value !== null) {
    undo();
    return true;
  }
  if (acting.value === null) return false;
  if (key === "Enter" && pending.value) {
    write();
    return true;
  }
  if (key === "Enter" && cursor.value !== null) {
    pickLine(cursor.value);
    return true;
  }
  if (key === "Escape" && (picking.value !== null || pending.value || givesUp.value)) {
    forgetPicks();
    return true;
  }
  const arrow = ARROWS.find((name) => name === key);
  // A line reached with Tab would take the Enter that writes what is being picked.
  if ((arrow || /^[0-9]$/.test(key)) && canWrite.value) blurFocused();
  if (arrow) return moveWithArrow(arrow);
  const digit = /^(?:Digit|Numpad)([0-9])$/.exec(event.code)?.[1];
  switch (mode.value) {
    case YatzyDiceMode.WRITE_POINTS:
      picking.value ??= digit === undefined ? null : cursor.value;
      if (digit === undefined || picking.value === null) return false;
      typeDigit(digit);
      return true;
    case YatzyDiceMode.ENTER_DICE:
      if (key === "Backspace") {
        pressDie((entered.value ?? view.value?.dice ?? []).length - 1);
        return true;
      }
      if (digit === undefined || digit < "1" || digit > "6") return false;
      enterDie(Number(digit));
      return true;
    default:
      if (key === " ") {
        throwDice();
        return true;
      }
      if (digit === undefined || digit < "1" || digit > "5" || !canKeep.value) return false;
      pressDie(Number(digit) - 1);
      return true;
  }
});
function blurFocused(): void {
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
}
/** A pressed button keeps the focus, and Space would press it again instead of throwing. */
function releaseFocus(event: MouseEvent): void {
  if (event.detail > 0) blurFocused();
}

// Alone, the best total on this device is what there is to beat.

const playsAlone = computed(() => players.value.length === 1 && seatsHere.value.length === 1);
const best = ref<number | null>(null);
watch(mode, (picked) => (best.value = bestAlone(picked)), { immediate: true });
const matchKey = `${header.matchId}:${header.startedAtUnixMs}`;
if (lastGame.value?.key !== matchKey || props.controller.source.kind === "replay") lastGame.value = null;
watch(
  () => view.value?.endReason,
  (reason, before) => {
    if (reason !== YatzyEndReason.SHEETS_FULL || before !== YatzyEndReason.UNSPECIFIED) return;
    if (playsAlone.value) recordGame(mode.value, matchKey, view.value?.sheets[0]?.total ?? 0);
  },
);

const turnText = computed(() => {
  if (hasEnded.value) return t.match.result.gameOver;
  if (playsAlone.value) {
    const turn = Math.min(LINES, (view.value?.sheets[0]?.lines.length ?? 0) + 1);
    return text.value.turnNumber(turn, LINES);
  }
  if (current.value === null) return "";
  const name = nameOf(current.value);
  // The owner of the device may play without a name; "Turn: You" would read oddly.
  const isMine = acting.value !== null && (seatsHere.value.length === 1 || name === t.common.youName);
  return isMine ? text.value.yourTurn : text.value.turnOf(name);
});
const hint = computed(() => {
  if (hasEnded.value) return "";
  if (acting.value === null) return "";
  if (givesUp.value) return text.value.hints.giveUp;
  if (writesPoints.value) return text.value.hints.writePoints;
  if (entered.value !== null) return text.value.hints.enterDice;
  if (!throwsHere.value) return text.value.hints.pickLine;
  if (rolling.value) return "";
  if (!lies.value) return best.value !== null && playsAlone.value ? text.value.best(best.value) : "";
  return (view.value?.throwsLeft ?? 0) > 0 ? text.value.hints.keepOrWrite : text.value.hints.pickLine;
});

// Layout: sizes come from the board's own box, so nothing measures itself.

const root = ref<HTMLElement | null>(null);
const rootSize = useElementSize(root);
const panel = ref<HTMLElement | null>(null);
const panelSize = useElementSize(panel);
const beside = computed(() => rootSize.value.width >= BESIDE_FROM_PX);
const gapPx = computed(() => (rootSize.value.width >= 1000 ? 28 : GAP_PX));
const panelWidthPx = computed(() => {
  const { width } = rootSize.value;
  return beside.value ? Math.round(Math.max(240, Math.min(560, width * 0.4))) : Math.min(width, 480);
});
const resultElement = ref<HTMLElement | null>(null);
/** A phone, upright or held sideways: the result keeps to what the table does not tell. */
const isTight = computed(() => !beside.value || rootSize.value.height < TIGHT_BELOW_PX);
const showsResult = useResultPlace(resultElement, isTight);
const layout = computed<SheetLayout>((before) => {
  const { width, height } = rootSize.value;
  const splitInPlay = showsResult.value ? before?.split : undefined;
  return beside.value
    ? sheetLayout(width - panelWidthPx.value - gapPx.value, height, players.value.length, splitInPlay)
    : sheetLayout(width, height - panelSize.value.height - GAP_PX, players.value.length, splitInPlay);
});
const dieSizePx = computed(() => {
  const byHeight = beside.value ? 72 : Math.max(36, rootSize.value.height * 0.085);
  return Math.floor(Math.min(panelWidthPx.value / TRAY_WIDTH_IN_DICE, byHeight));
});
const parts = computed(() =>
  layout.value.split ? (["upper", "lower", "total"] as const) : (["all"] as const),
);
</script>

<template>
  <div v-if="view" ref="root" class="relative flex min-h-0 items-center justify-center" @click="releaseFocus">
    <!-- Out of the flow: contents higher than the board would stretch it, and it would never shrink back. -->
    <div
      v-if="rootSize.width > 0"
      class="absolute flex"
      :class="beside ? 'flex-row items-start' : 'h-full flex-col items-center justify-between'"
      :style="{ gap: `${beside ? gapPx : GAP_PX}px` }"
    >
      <div
        class="grid shrink-0 grid-cols-[auto_auto]"
        :style="{ gap: `${SPLIT_GAP_PX}px` }"
        data-testid="yatzy-sheet"
      >
        <ScoreSheet
          v-for="part in parts"
          :key="part"
          :class="part === 'total' || part === 'all' ? 'col-span-2' : ''"
          :part="part"
          :layout="layout"
          :players="players"
          :sheets="view.sheets"
          :bonus-from="view.bonusFrom"
          :current="current"
          :can-write="canWrite"
          :offers="offers"
          :presets="presets"
          :selected="pending?.category ?? picking ?? cursor"
          :last-entry="view.lastEntry ?? null"
          @pick="pickLine"
          @press-written="pressWritten"
        />
      </div>

      <div
        ref="panel"
        class="flex shrink-0 flex-col gap-2.5"
        :class="beside && (writesPoints || hasEnded) ? 'overflow-y-auto' : ''"
        :style="{ width: `${panelWidthPx}px`, ...(beside ? { height: `${layout.heightPx}px` } : {}) }"
      >
        <!-- On a phone the result says it all, and the room is needed. -->
        <div v-if="!isTight || !showsResult" class="flex min-h-10 items-center gap-2.5">
          <PlayerToken
            v-if="current !== null && players[current] && !playsAlone"
            :player="players[current]!"
          />
          <div class="min-w-0 flex-1">
            <p class="leading-tight font-semibold break-words" :class="beside ? 'text-lg' : ''">
              {{ turnText }}
            </p>
            <p
              v-if="refusal ?? hint"
              class="text-xs leading-tight"
              :class="[refusal ? 'text-rose-300' : 'text-gray-400', beside ? 'sm:text-sm' : '']"
            >
              {{ refusal ?? hint }}
            </p>
          </div>
          <button
            v-if="writesPoints && seatsHere.length > 0 && !hasEnded"
            type="button"
            class="min-h-10 min-w-10 shrink-0 rounded-lg px-3 text-sm font-semibold whitespace-nowrap disabled:opacity-30"
            :class="
              givesUp
                ? 'bg-rose-600 text-white ring-2 ring-rose-300'
                : 'bg-rose-500/15 text-rose-200 hover:bg-rose-500/30'
            "
            :disabled="acting === null"
            :aria-pressed="givesUp"
            :aria-label="text.giveUp"
            :title="text.giveUp"
            data-testid="yatzy-give-up"
            @click="toggleGiveUp"
          >
            {{ panelWidthPx >= GIVE_UP_NAMED_FROM_PX ? text.giveUp : "0" }}
          </button>
          <button
            v-if="!throwsHere && seatsHere.length > 0 && !hasEnded"
            type="button"
            class="min-h-10 shrink-0 rounded-lg bg-panel-raised px-3 text-sm whitespace-nowrap hover:bg-white/15 disabled:opacity-30"
            :disabled="undoSlot === null"
            :title="text.undoWithKey"
            data-testid="yatzy-undo"
            @click="undo"
          >
            {{ `↶ ${text.undo}` }}
          </button>
        </div>

        <template v-if="!writesPoints && !showsResult">
          <DiceTray
            :dice="shownDice"
            :thrown="view.thrown"
            :throw-count="view.throwCount"
            :kept="kept"
            :size-px="dieSizePx"
            :speed="controller.playbackRate"
            :faded="showsOldDice"
            :interactive="canKeep || canFixDice"
            :press="canFixDice ? 'remove' : 'keep'"
            @press="pressDie"
          />
          <!-- One height whatever is in it, so that the table above does not jump. -->
          <div v-if="seatsHere.length > 0 && !hasEnded" class="flex h-12 items-stretch gap-2">
            <template v-if="throwsHere">
              <button
                type="button"
                class="flex min-w-0 flex-[1.3] items-center justify-center gap-2 rounded-xl px-2 leading-tight font-semibold whitespace-nowrap disabled:opacity-40 max-[359px]:text-sm"
                :class="pending ? 'bg-panel-raised hover:bg-white/15' : 'bg-emerald-600 hover:bg-emerald-500'"
                :disabled="!canThrow"
                data-testid="yatzy-throw"
                @click="throwDice"
              >
                <span>{{ lies && acting !== null ? text.throwAgain(DICE - kept.size) : text.throwAll }}</span>
                <span class="flex gap-1" role="img" :aria-label="text.throwsLeft(view.throwsLeft)">
                  <span
                    v-for="number in 3"
                    :key="number"
                    class="size-2 rounded-full"
                    :class="number <= view.throwsLeft ? 'bg-white' : 'bg-white/25'"
                  />
                </span>
              </button>
              <button
                v-if="pending"
                type="button"
                class="min-w-0 flex-1 rounded-xl bg-emerald-600 px-2 leading-tight font-semibold hover:bg-emerald-500"
                data-testid="yatzy-write"
                @click="write"
              >
                {{ text.write(pending.points) }}
              </button>
            </template>
            <template v-else-if="pending">
              <button
                type="button"
                class="min-w-0 flex-1 rounded-xl bg-emerald-600 px-2 leading-tight font-semibold hover:bg-emerald-500"
                data-testid="yatzy-write"
                @click="write"
              >
                {{ text.write(pending.points) }}
              </button>
            </template>
            <template v-else>
              <button
                v-for="face in FACES"
                :key="face"
                type="button"
                class="flex min-w-0 flex-1 items-center justify-center rounded-xl bg-panel-raised hover:bg-white/15 active:scale-95 disabled:opacity-30"
                :disabled="entered === null || entered.length >= DICE"
                :aria-label="text.enterDie(face)"
                :data-testid="`yatzy-face-${face}`"
                @click="enterDie(face)"
              >
                <DieFace :face="face" class="size-9" />
              </button>
            </template>
          </div>
        </template>

        <PointsPicker
          v-if="beside && picking !== null"
          ref="picker"
          :category="picking"
          :points="pickablePoints"
          :picked="pending?.points ?? null"
          @pick="pickPoints"
          @write="write"
          @close="forgetPicks"
        />
        <div v-if="hasEnded" ref="resultElement" />
      </div>
    </div>

    <!-- A phone has no room beside the table: the points come up over its lower part. -->
    <PointsPicker
      v-if="!beside && picking !== null"
      ref="picker"
      class="absolute inset-x-0 bottom-0 z-10"
      :category="picking"
      :points="pickablePoints"
      :picked="pending?.points ?? null"
      @pick="pickPoints"
      @write="write"
      @close="forgetPicks"
    />
  </div>
</template>
