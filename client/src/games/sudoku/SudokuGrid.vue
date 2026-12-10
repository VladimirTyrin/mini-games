<script setup lang="ts">
import { computed } from "vue";

import { t } from "@/i18n";
import { type SudokuCell, SudokuCellKind } from "@/proto/minigames/v2/sudoku_pb";
import { prefersReducedMotion } from "@/render/reduced-motion";

import { cellInBox, columnOf, rowOf, sees } from "./grid-geometry";

const props = defineProps<{
  cells: readonly SudokuCell[];
  conflicts: ReadonlySet<number>;
  selected: number | null;
  /** Digit whose cells and notes stand out (the selected cell's, or the one last pressed). */
  highlightedDigit: number | null;
  lastChanged: number | null;
  /** Changes with every view, so the last change animates again. */
  serial: number;
  solved: boolean;
  interactive: boolean;
}>();
const emit = defineEmits<{ select: [cell: number] }>();

const BOXES = [0, 1, 2, 3, 4, 5, 6, 7, 8] as const;
const NOTE_DIGITS = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;
const animate = !prefersReducedMotion();

const notesByCell = computed(() => props.cells.map((cell) => new Set(cell.notes)));

function classes(index: number) {
  const cell = props.cells[index];
  const selected = props.selected;
  const digit = cell?.digit ?? 0;
  return {
    given: cell?.kind === SudokuCellKind.GIVEN,
    filled: cell?.kind === SudokuCellKind.FILLED,
    selected: index === selected,
    peer: selected !== null && sees(index, selected),
    "same-digit": digit !== 0 && digit === props.highlightedDigit && index !== selected,
    conflict: props.conflicts.has(index),
  };
}

function label(index: number): string {
  const cell = props.cells[index];
  const where = t.games.sudoku.board.cellLabel(rowOf(index) + 1, columnOf(index) + 1);
  if (!cell) return where;
  if (cell.digit !== 0) return `${where}: ${cell.digit}`;
  return cell.notes.length > 0 ? `${where}: ${t.games.sudoku.board.notesLabel(cell.notes.join(" "))}` : where;
}

function waveDelay(index: number): string {
  return `${(rowOf(index) + columnOf(index)) * 35}ms`;
}
</script>

<template>
  <div class="sudoku-grid" :class="{ solved: solved && animate }" role="grid">
    <div v-for="box in BOXES" :key="box" class="box">
      <button
        v-for="index in BOXES.map((position) => cellInBox(box, position))"
        :key="index"
        type="button"
        class="cell"
        :class="classes(index)"
        :style="{ '--wave-delay': waveDelay(index) }"
        :aria-label="label(index)"
        :aria-selected="index === selected"
        :disabled="!interactive"
        :data-testid="`sudoku-cell-${index}`"
        @click="emit('select', index)"
      >
        <span
          v-if="(cells[index]?.digit ?? 0) !== 0"
          :key="index === lastChanged && animate ? `changed-${serial}` : 'still'"
          class="digit"
          :class="{ popped: index === lastChanged && animate }"
          >{{ cells[index]?.digit }}</span
        >
        <span v-else-if="notesByCell[index]?.size" class="notes" aria-hidden="true">
          <span
            v-for="note in NOTE_DIGITS"
            :key="note"
            class="note"
            :class="{ lit: note === highlightedDigit }"
            >{{ notesByCell[index]?.has(note) ? note : "" }}</span
          >
        </span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.sudoku-grid {
  --line: #4b5563;
  --thin: 1px;
  --thick: 3px;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-template-rows: repeat(3, minmax(0, 1fr));
  gap: var(--thick);
  padding: var(--thick);
  aspect-ratio: 1;
  border-radius: 0.5rem;
  background: var(--line);
  container-type: inline-size;
  user-select: none;
  touch-action: manipulation;
}

.box {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-template-rows: repeat(3, minmax(0, 1fr));
  gap: var(--thin);
  background: #374151;
}

.cell {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 0;
  min-height: 0;
  background: var(--color-panel);
  color: #7dd3fc;
  font-size: calc(100cqi / 9 * 0.6);
  font-weight: 500;
  line-height: 1;
  transition: background-color 120ms ease;
}

.cell:disabled {
  cursor: default;
}

.cell.given {
  color: #f3f4f6;
  font-weight: 700;
}

.cell.peer {
  background: #253246;
}

.cell.same-digit {
  background: #1f4e46;
}

.cell.selected {
  background: #0f766e;
}

.cell.conflict {
  color: #fb7185;
}

.cell.conflict:not(.selected) {
  background: #4c1d2b;
}

.cell.given.conflict {
  color: #fecdd3;
}

.notes {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-template-rows: repeat(3, minmax(0, 1fr));
  width: 100%;
  height: 100%;
  padding: 6%;
}

.note {
  display: flex;
  align-items: center;
  justify-content: center;
  color: #9ca3af;
  font-size: calc(100cqi / 27 * 0.78);
  font-weight: 500;
}

.note.lit {
  color: #6ee7b7;
  font-weight: 800;
}

.digit.popped {
  animation: pop 180ms ease-out;
}

.solved .cell {
  animation: wave 600ms ease-in-out both;
  animation-delay: var(--wave-delay);
}

@keyframes pop {
  from {
    transform: scale(0.6);
    opacity: 0.4;
  }
}

@keyframes wave {
  50% {
    background: #047857;
    color: #ecfdf5;
  }
}
</style>
