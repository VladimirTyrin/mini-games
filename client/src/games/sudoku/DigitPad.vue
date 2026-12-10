<script setup lang="ts">
import { t } from "@/i18n";

defineProps<{
  /** placed[digit - 1]: cells holding the digit. */
  placed: readonly number[];
  highlightedDigit: number | null;
  notesMode: boolean;
  disabled: boolean;
  /** Three rows of three beside the grid, or one row under it. */
  layout: "row" | "block";
}>();
const emit = defineEmits<{ press: [digit: number] }>();

const DIGITS = [1, 2, 3, 4, 5, 6, 7, 8, 9] as const;
</script>

<template>
  <div class="pad" :class="layout">
    <button
      v-for="digit in DIGITS"
      :key="digit"
      type="button"
      class="digit-button"
      :class="{ notes: notesMode, lit: digit === highlightedDigit }"
      :disabled="disabled || (placed[digit - 1] ?? 0) >= 9"
      :aria-label="t.games.sudoku.board.digitLabel(digit, Math.max(0, 9 - (placed[digit - 1] ?? 0)))"
      :data-testid="`sudoku-digit-${digit}`"
      @click="emit('press', digit)"
    >
      <span class="value">{{ digit }}</span>
      <span class="left" aria-hidden="true">{{ Math.max(0, 9 - (placed[digit - 1] ?? 0)) }}</span>
    </button>
  </div>
</template>

<style scoped>
.pad {
  display: grid;
  gap: 0.375rem;
  width: 100%;
}

.pad.row {
  grid-template-columns: repeat(9, minmax(0, 1fr));
}

.pad.block {
  grid-template-columns: repeat(3, minmax(0, 1fr));
  grid-template-rows: repeat(3, minmax(0, 1fr));
  aspect-ratio: 1;
}

.digit-button {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 0.125rem;
  min-width: 0;
  border-radius: 0.5rem;
  background: var(--color-panel-raised);
  color: #e0f2fe;
  transition:
    transform 80ms ease,
    background-color 120ms ease;
  touch-action: manipulation;
}

.row .digit-button {
  height: clamp(3rem, 7dvh, 4.25rem);
}

.digit-button:active:not(:disabled) {
  transform: scale(0.94);
}

.digit-button.lit {
  background: #1f4e46;
}

.digit-button.notes {
  color: #a7f3d0;
}

.digit-button:disabled {
  opacity: 0.3;
}

.value {
  font-size: 1.5rem;
  font-weight: 600;
  line-height: 1;
}

.block {
  container-type: inline-size;
}

.block .value {
  font-size: clamp(1rem, 11cqi, 2.25rem);
}

.notes .value {
  font-size: 1.125rem;
}

.left {
  font-size: 0.6875rem;
  color: #9ca3af;
  line-height: 1;
}
</style>
