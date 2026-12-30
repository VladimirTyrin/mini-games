<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";

import { prefersReducedMotion } from "@/render/reduced-motion";

import DieFace from "./DieFace.vue";
import { ROLL_MS, ROLL_STAGGER_MS } from "./roll-timing";

/**
 * A die that tumbles in three dimensions each time `rollKey` changes and comes to lie with `face`
 * straight to the player: any other face in sight could be taken for the one that counts.
 */
const props = defineProps<{
  face: number;
  sizePx: number;
  speed: number;
  /** Changes with every throw of this die. */
  rollKey: number;
  /** Its turn among the dice thrown together: they land one after another. */
  order: number;
  /** From the hand rather than off the table: it flies in from the side. */
  fromHand: boolean;
}>();

const body = ref<HTMLElement | null>(null);
const cube = ref<HTMLElement | null>(null);
const shadow = ref<HTMLElement | null>(null);

/** Where each face sits on the cube, and how to turn the cube to bring it to the front. */
const FACES = [
  { face: 1, place: "", x: 0, y: 0 },
  { face: 2, place: "rotateX(90deg)", x: -90, y: 0 },
  { face: 3, place: "rotateY(90deg)", x: 0, y: -90 },
  { face: 4, place: "rotateY(-90deg)", x: 0, y: 90 },
  { face: 5, place: "rotateX(-90deg)", x: 90, y: 0 },
  { face: 6, place: "rotateY(180deg)", x: 0, y: 180 },
] as const;

const rest = computed(() => FACES.find((side) => side.face === props.face) ?? FACES[0]);
const turned = (x: number, y: number) => `rotateX(${x}deg) rotateY(${y}deg)`;
/** Dice thrown by hand never lie in a row. */
const lean = ref(0);

const random = (low: number, high: number) => low + Math.random() * (high - low);

function roll(): void {
  if (!body.value || !cube.value || !shadow.value) return;
  lean.value = random(-9, 9);
  if (prefersReducedMotion()) return;
  const timing = {
    duration: ROLL_MS / props.speed,
    delay: (props.order * ROLL_STAGGER_MS) / props.speed,
    fill: "backwards",
  } as const;
  const { x, y } = rest.value;
  const spin = (turns: number) => (Math.random() < 0.5 ? -1 : 1) * 360 * turns;
  cube.value.animate(
    [
      { transform: turned(x + spin(2) + random(-60, 60), y + spin(1) + random(-60, 60)) },
      { transform: turned(x, y) },
    ],
    { ...timing, easing: "cubic-bezier(0.2, 0.65, 0.3, 1)" },
  );
  const size = props.sizePx;
  const drift = random(-0.15, 0.15) * size;
  const start = props.fromHand
    ? { transform: `translate(${-1.6 * size}px, ${-1.1 * size}px) scale(1.25)`, opacity: 0 }
    : { transform: "translate(0, 0) scale(1)", opacity: 1 };
  body.value.animate(
    [
      { ...start, offset: 0, easing: "ease-out" },
      {
        transform: `translate(${drift}px, ${-0.75 * size}px) scale(1.18)`,
        opacity: 1,
        offset: 0.3,
        easing: "ease-in",
      },
      { transform: "translate(0, 0) scale(1)", offset: 0.55, easing: "ease-out" },
      { transform: `translate(0, ${-0.22 * size}px) scale(1.04)`, offset: 0.7, easing: "ease-in" },
      { transform: "translate(0, 0) scale(1)", offset: 0.84, easing: "ease-out" },
      { transform: `translate(0, ${-0.05 * size}px) scale(1)`, offset: 0.92, easing: "ease-in" },
      { transform: "translate(0, 0) scale(1)", offset: 1 },
    ],
    timing,
  );
  // The higher the die, the wider and fainter its shadow.
  shadow.value.animate(
    [
      { transform: "scale(1.2)", opacity: 0.15, offset: 0 },
      { transform: "scale(1.45)", opacity: 0.18, offset: 0.3 },
      { transform: "scale(1)", opacity: 1, offset: 0.55 },
      { transform: "scale(1.12)", opacity: 0.6, offset: 0.7 },
      { transform: "scale(1)", opacity: 1, offset: 0.84 },
      { transform: "scale(1)", opacity: 1, offset: 1 },
    ],
    timing,
  );
}

watch(() => props.rollKey, roll, { flush: "post" });
// The first throw of a match brings the dice with it: there was no die here to see the key change.
onMounted(() => {
  if (props.rollKey > 0) roll();
});
</script>

<template>
  <span
    class="relative block"
    :style="{ width: `${sizePx}px`, height: `${sizePx}px`, perspective: `${sizePx * 5}px` }"
  >
    <span
      ref="shadow"
      class="absolute inset-x-[4%] bottom-[-10%] h-[26%] rounded-[50%] bg-black/45 blur-[3px]"
      aria-hidden="true"
    />
    <span ref="body" class="absolute inset-0 block transform-3d">
      <span
        class="absolute inset-0 block transform-3d"
        :style="{
          transform: `translateZ(${sizePx * -0.5}px) rotateZ(${lean}deg)`,
        }"
      >
        <span
          ref="cube"
          class="absolute inset-0 block transform-3d"
          :style="{ transform: turned(rest.x, rest.y) }"
        >
          <!-- A smaller cube inside fills the gaps the rounded corners leave. -->
          <span
            v-for="side in FACES"
            :key="`core-${side.face}`"
            class="absolute inset-[9%] block bg-[#d9d0ba]"
            :style="{ transform: `${side.place} translateZ(${sizePx * 0.41}px)` }"
          />
          <span
            v-for="side in FACES"
            :key="side.face"
            class="absolute inset-0 block rounded-[19%] bg-linear-to-br from-[#fffdf6] to-[#ece4d0] shadow-[inset_0_-0.18em_0.12em_-0.04em_rgb(120_100_60/0.35),inset_0_0.08em_0.06em_rgb(255_255_255/0.9)] transition-[filter] duration-300 backface-hidden"
            :style="{
              transform: `${side.place} translateZ(${sizePx * 0.5}px)`,
              fontSize: `${sizePx * 0.4}px`,
              filter: side.face === face ? 'none' : 'brightness(0.84)',
            }"
          >
            <DieFace :face="side.face" bare class="size-full" />
          </span>
        </span>
      </span>
    </span>
  </span>
</template>
