<script setup lang="ts">
import type { MessageInitShape } from "@bufbuild/protobuf";
import { computed, onBeforeUnmount, ref, watch } from "vue";

import { t } from "@/i18n";
import { useGameKeys } from "@/input/use-game-keys";
import { CommandRejectedError } from "@/match/command-rejected-error";
import type { MatchController } from "@/match/match-controller";
import { useElementSize } from "@/render/use-element-size";
import { SudokuCellKind, type SudokuCommandSchema, SudokuPhase } from "@/proto/minigames/v2/sudoku_pb";
import { useToastStore } from "@/stores/toasts";
import { refusalText } from "@/util/refusal-text";

import DigitPad from "./DigitPad.vue";
import { formatTime } from "./format-time";
import { moved } from "./grid-geometry";
import { levelLabel } from "./level-options";
import { lastSolve, type LevelStats, recordSolve, statsFor } from "./stats";
import SudokuGrid from "./SudokuGrid.vue";
import ToolButton from "./ToolButton.vue";
import { useElapsedSeconds } from "./use-elapsed-seconds";

const props = defineProps<{ controller: MatchController }>();
const toasts = useToastStore();

type Command = MessageInitShape<typeof SudokuCommandSchema>;
const UNDO: Command = { command: { case: "undo", value: {} } };
const REFUSAL_SHOWN_MS = 2_500;
/** About what the controls take under the grid; only for choosing the layout. */
const PANEL_BELOW_ESTIMATE_PX = 200;

const GAP_PX = 12;
const root = ref<HTMLElement | null>(null);
const rootSize = useElementSize(root);
const panel = ref<HTMLElement | null>(null);
const panelSize = useElementSize(panel);
const panelTop = ref<HTMLElement | null>(null);
const panelTopSize = useElementSize(panelTop);

const view = computed(() => {
  const game = props.controller.current.value?.view.game;
  return game?.case === "sudoku" ? game.value : null;
});
const serial = computed(() => props.controller.current.value?.at ?? 0);
const isPlayer = computed(
  () => props.controller.mySlot !== null && props.controller.source.kind !== "replay",
);
const canPlay = computed(() => isPlayer.value && view.value?.phase === SudokuPhase.PLAYING);
const conflicts = computed(() => new Set(view.value?.conflicts ?? []));
// Beside or below the controls, whichever leaves the grid larger.
const sideBySide = computed(() => {
  const { width, height } = rootSize.value;
  const panelBeside = Math.min(352, Math.max(192, width * 0.32));
  const beside = Math.min(height, width - panelBeside - GAP_PX);
  const below = Math.min(width, height - PANEL_BELOW_ESTIMATE_PX - GAP_PX);
  return beside > below;
});
// Sizes come from the board's own box, never from what it holds, so nothing measures itself:
// the grid takes what the controls leave, beside them or above them.
const gridSizePx = computed(() => {
  const { width, height } = rootSize.value;
  const room = sideBySide.value
    ? Math.min(height, width - panelSize.value.width - GAP_PX)
    : Math.min(width, height - panelSize.value.height - GAP_PX);
  return Math.max(0, Math.floor(room));
});
/** Beside the grid the pad is square, as large as the panel's width and the height allow. */
const padSizePx = computed(() => {
  const room = Math.min(panelSize.value.width, rootSize.value.height - panelTopSize.value.height - 8);
  return Math.max(0, Math.floor(room));
});

const selected = ref<number | null>(null);
const notesMode = ref(false);
/** The digit last pressed, highlighted while the selected cell has none of its own. */
const pickedDigit = ref<number | null>(null);
const selectedCell = computed(() =>
  selected.value === null ? null : (view.value?.cells[selected.value] ?? null),
);
const highlightedDigit = computed(() => {
  const digit = selectedCell.value?.digit ?? 0;
  return digit !== 0 ? digit : pickedDigit.value;
});
const canUndo = computed(() => canPlay.value && (view.value?.canUndo ?? false));
const canErase = computed(() => {
  const cell = selectedCell.value;
  return canPlay.value && cell !== null && cell.kind !== SudokuCellKind.GIVEN;
});

// Time and records belong to the player solving it, never to a replay or a spectator.
const elapsed = useElapsedSeconds(computed(() => canPlay.value && !props.controller.paused.value));
const settings = computed(() => {
  const game = props.controller.source.header.settings?.game;
  return game?.case === "sudoku" ? game.value : null;
});
const levelStats = ref<LevelStats | null>(settings.value ? statsFor(settings.value.level) : null);
const solveKey = computed(() => {
  const header = props.controller.source.header;
  return `${header.matchId}:${header.startedAtUnixMs}`;
});
// The result tells the time of the solve on screen only, not one left over from another match.
if (lastSolve.value?.key !== solveKey.value) lastSolve.value = null;
watch(
  () => view.value?.phase,
  (phase, before) => {
    const level = settings.value?.level;
    if (phase !== SudokuPhase.SOLVED || before !== SudokuPhase.PLAYING) return;
    if (!isPlayer.value || level === undefined) return;
    recordSolve(level, solveKey.value, elapsed.value);
    levelStats.value = statsFor(level);
    selected.value = null;
    pickedDigit.value = null;
  },
);

const refusal = ref<string | null>(null);
let refusalTimer: ReturnType<typeof setTimeout> | undefined;
onBeforeUnmount(() => clearTimeout(refusalTimer));
function showRefusal(text: string): void {
  clearTimeout(refusalTimer);
  refusal.value = text;
  refusalTimer = setTimeout(() => (refusal.value = null), REFUSAL_SHOWN_MS);
}

const status = computed(() => {
  const current = view.value;
  const text = t.games.sudoku.board;
  if (refusal.value) return { text: refusal.value, tone: "text-rose-300" };
  switch (current?.phase) {
    case SudokuPhase.SOLVED:
      return { text: text.solved, tone: "text-emerald-300" };
    case SudokuPhase.ABANDONED:
      return { text: text.abandoned, tone: "text-gray-400" };
    case SudokuPhase.PLAYING: {
      if (current.conflicts.length === 0) return null;
      const full = current.cells.every((cell) => cell.digit !== 0);
      return { text: full ? text.fullWithClashes : text.clashes, tone: "text-rose-300" };
    }
    default:
      return { text: text.dealing, tone: "text-gray-400" };
  }
});

const best = computed(() => {
  const stats = levelStats.value;
  if (!stats || stats.bestSeconds === null) return null;
  return t.games.sudoku.board.best(formatTime(stats.bestSeconds));
});

/** Sends `command` unless the rules on screen refuse it, in which case the reason shows. */
function send(command: Command): void {
  if (!canPlay.value) return;
  const init = { game: { case: "sudoku", value: command } } as const;
  const refused = props.controller.refusal(init);
  if (refused !== null) {
    showRefusal(refusalText(refused));
    return;
  }
  props.controller.submit(init).catch((error: unknown) => {
    // The screen can be a frame behind a quick second press; the authority's no is no news.
    if (!(error instanceof CommandRejectedError)) toasts.failure(error);
  });
}

function select(cell: number): void {
  selected.value = selected.value === cell ? null : cell;
  pickedDigit.value = null;
}

function pressDigit(digit: number, asNote = notesMode.value): void {
  pickedDigit.value = digit;
  const cell = selected.value;
  const content = selectedCell.value;
  if (cell === null || content === null || content.kind === SudokuCellKind.GIVEN) return;
  if (asNote) {
    send({ command: { case: "toggleNote", value: { cell, digit } } });
  } else if (content.kind === SudokuCellKind.FILLED && content.digit === digit) {
    send({ command: { case: "erase", value: { cell } } });
  } else {
    send({ command: { case: "place", value: { cell, digit } } });
  }
}

function erase(): void {
  const cell = selected.value;
  if (cell !== null && canErase.value) send({ command: { case: "erase", value: { cell } } });
}

function undo(): void {
  if (canUndo.value) send(UNDO);
}

const ARROWS: Record<string, readonly [number, number]> = {
  ArrowUp: [-1, 0],
  ArrowDown: [1, 0],
  ArrowLeft: [0, -1],
  ArrowRight: [0, 1],
};

useGameKeys(
  (key, event) => {
    // Observers and replays: the keys belong to the replay bar.
    if (!isPlayer.value) return false;
    const arrow = ARROWS[key];
    if (arrow) {
      selected.value = moved(selected.value ?? 40, arrow[0], arrow[1]);
      pickedDigit.value = null;
      return true;
    }
    if (event.repeat) return false;
    // By place, so Shift (a note) and other layouts still give the digit.
    const digit = /^(?:Digit|Numpad)([1-9])$/.exec(event.code)?.[1];
    if (digit) {
      pressDigit(Number(digit), event.shiftKey !== notesMode.value);
      return true;
    }
    switch (key) {
      case "Backspace":
      case "Delete":
      case "0":
        erase();
        return true;
      case "n":
        notesMode.value = !notesMode.value;
        return true;
      case "z":
        undo();
        return true;
      case "Escape":
        selected.value = null;
        return true;
      default:
        return false;
    }
  },
  { allowRepeat: true },
);
</script>

<template>
  <div
    v-if="view"
    ref="root"
    class="flex min-h-0 items-center justify-center"
    :class="sideBySide ? 'flex-row' : 'flex-col'"
    :style="{ gap: `${GAP_PX}px` }"
  >
    <SudokuGrid
      class="shrink-0"
      :style="{ width: `${gridSizePx}px` }"
      :cells="view.cells"
      :conflicts="conflicts"
      :selected="selected"
      :highlighted-digit="highlightedDigit"
      :last-changed="view.lastChanged ?? null"
      :serial="serial"
      :solved="view.phase === SudokuPhase.SOLVED"
      :interactive="canPlay"
      @select="select"
    />
    <div
      ref="panel"
      class="flex shrink-0 flex-col gap-2"
      :class="sideBySide ? 'w-[clamp(12rem,32%,22rem)]' : ''"
      :style="sideBySide ? {} : { width: `max(${gridSizePx}px, min(100%, 20rem))` }"
    >
      <div ref="panelTop" class="flex flex-col gap-2">
        <div class="flex items-baseline justify-between gap-3 text-sm">
          <span class="font-medium text-gray-300">{{ levelLabel(view.level) }}</span>
          <span
            v-if="isPlayer"
            class="font-mono text-base text-gray-100 tabular-nums"
            :aria-label="t.games.sudoku.board.timerLabel"
            data-testid="sudoku-timer"
            >{{ formatTime(elapsed) }}</span
          >
          <span class="text-gray-400">{{ isPlayer ? (best ?? "") : "" }}</span>
        </div>
        <p class="min-h-5 text-center text-sm leading-5 font-medium" :class="status?.tone">
          {{ status?.text ?? "" }}
        </p>
        <div v-if="isPlayer" class="flex gap-2">
          <ToolButton
            :caption="t.games.sudoku.board.undo"
            :label="t.games.sudoku.board.undoWithKey"
            icon="↶"
            :disabled="!canUndo"
            testid="sudoku-undo"
            @press="undo"
          />
          <ToolButton
            :caption="t.games.sudoku.board.erase"
            :label="t.games.sudoku.board.eraseWithKey"
            icon="⌫"
            :disabled="!canErase"
            testid="sudoku-erase"
            @press="erase"
          />
          <ToolButton
            :caption="t.games.sudoku.board.notes"
            :label="t.games.sudoku.board.notesWithKey"
            icon="✎"
            :active="notesMode"
            :disabled="!canPlay"
            testid="sudoku-notes"
            @press="notesMode = !notesMode"
          />
        </div>
      </div>
      <DigitPad
        v-if="isPlayer"
        class="self-center"
        :style="sideBySide ? { width: `${padSizePx}px` } : {}"
        :placed="view.placed"
        :highlighted-digit="highlightedDigit"
        :notes-mode="notesMode"
        :disabled="!canPlay"
        :layout="sideBySide ? 'block' : 'row'"
        @press="pressDigit"
      />
    </div>
  </div>
</template>
