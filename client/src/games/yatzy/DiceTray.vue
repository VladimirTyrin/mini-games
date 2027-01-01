<script setup lang="ts">
import { computed, ref, watch } from "vue";

import { t } from "@/i18n";

import DieCube from "./DieCube.vue";

/** The five places dice lie in, and which of them were thrown last. */
const props = defineProps<{
  /** By place; `null`: no die there (yet). */
  dice: readonly (number | null)[];
  /** The places of the last throw. */
  thrown: readonly number[];
  /** A new number is a new throw. */
  throwCount: number;
  /** Places that stay for the next throw. */
  kept: ReadonlySet<number>;
  sizePx: number;
  /** How many times faster than usual dice roll: a replay's speed. */
  speed: number;
  /** Shown for reference (already written down), not in play. */
  faded: boolean;
  interactive: boolean;
  /** What pressing a die does, for screen readers and the look: keep it, or take it away. */
  press: "keep" | "remove";
}>();
const emit = defineEmits<{ press: [place: number] }>();

/** The throw each place last took part in: its die tumbles when this changes. */
const rollKeys = ref<number[]>(props.dice.map(() => 0));
const wasThrownFromHand = ref(false);
watch(
  () => props.throwCount,
  (count) => {
    wasThrownFromHand.value = props.thrown.length === props.dice.length;
    rollKeys.value = rollKeys.value.map((key, place) => (props.thrown.includes(place) ? count : key));
  },
);
const orderOf = computed(() => new Map(props.thrown.map((place, order) => [place, order])));

const text = computed(() => t.games.yatzy.board);
const labelOf = (face: number, place: number) =>
  props.kept.has(place) ? text.value.keptDie(face) : text.value.die(face);
</script>

<template>
  <div
    class="flex justify-center rounded-2xl bg-[radial-gradient(ellipse_at_top,#1d5c46,#123a2d)] shadow-inner ring-1 ring-black/30"
    :style="{ gap: `${sizePx * 0.18}px`, padding: `${sizePx * 0.3}px ${sizePx * 0.22}px` }"
  >
    <button
      v-for="(face, place) in dice"
      :key="place"
      type="button"
      class="relative flex items-center justify-center rounded-xl transition-[transform,background-color,box-shadow] duration-150 disabled:opacity-100"
      :class="[
        kept.has(place) ? '-translate-y-[6%] bg-amber-300/25 ring-2 ring-amber-300' : 'ring-1 ring-white/10',
        face === null ? 'bg-black/15' : '',
        interactive && face !== null ? '' : 'cursor-default',
      ]"
      :style="{ width: `${sizePx * 1.26}px`, height: `${sizePx * 1.36}px` }"
      :disabled="!interactive || face === null"
      :aria-label="face === null ? text.noDie : labelOf(face, place)"
      :aria-pressed="press === 'keep' && interactive ? kept.has(place) : undefined"
      :data-testid="`yatzy-die-${place}`"
      @click="emit('press', place)"
    >
      <DieCube
        v-if="face !== null"
        :face="face"
        :size-px="sizePx"
        :speed="speed"
        :roll-key="rollKeys[place] ?? 0"
        :order="orderOf.get(place) ?? 0"
        :from-hand="wasThrownFromHand"
        class="transition-opacity duration-300"
        :class="faded ? 'opacity-45' : ''"
      />
    </button>
  </div>
</template>
