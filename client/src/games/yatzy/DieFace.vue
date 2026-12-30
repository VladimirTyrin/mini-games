<script setup lang="ts">
import { computed } from "vue";

/** One face, flat: `null` draws an empty die. `bare`: the pips only, on whatever is behind. */
const props = defineProps<{ face: number | null; bare?: boolean }>();

const PIPS: Record<number, readonly (readonly [number, number])[]> = {
  1: [[50, 50]],
  2: [
    [28, 28],
    [72, 72],
  ],
  3: [
    [26, 26],
    [50, 50],
    [74, 74],
  ],
  4: [
    [28, 28],
    [72, 28],
    [28, 72],
    [72, 72],
  ],
  5: [
    [27, 27],
    [73, 27],
    [50, 50],
    [27, 73],
    [73, 73],
  ],
  6: [
    [28, 24],
    [72, 24],
    [28, 50],
    [72, 50],
    [28, 76],
    [72, 76],
  ],
};
/** As on Asian dice. */
const isRed = computed(() => props.face === 1 || props.face === 4);
const pips = computed(() => (props.face === null ? [] : (PIPS[props.face] ?? [])));
</script>

<template>
  <svg viewBox="0 0 100 100" aria-hidden="true">
    <rect
      v-if="!bare"
      x="3"
      y="3"
      width="94"
      height="94"
      rx="20"
      fill="#f6f1e4"
      stroke="#cfc6b0"
      stroke-width="3"
    />
    <circle
      v-for="([x, y], index) in pips"
      :key="index"
      :cx="x"
      :cy="y"
      :r="face === 1 ? 13 : 9.5"
      :fill="isRed ? '#c2413b' : '#26231d'"
    />
  </svg>
</template>
