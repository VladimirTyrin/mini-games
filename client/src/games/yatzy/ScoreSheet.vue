<script setup lang="ts">
import { computed } from "vue";

import { t } from "@/i18n";
import type { YatzyCategory, YatzyEntry, YatzySheet } from "@/proto/minigames/v2/yatzy_pb";

import { categoryHint, categoryName, faceOf, LOWER, LOWER_SIGNS, UPPER } from "./categories";
import DieFace from "./DieFace.vue";
import type { PlayerColumn } from "./player-column";
import PlayerToken from "./PlayerToken.vue";
import { type SheetLayout, SPLIT_GAP_PX, SPLIT_SUMMARY_ROWS } from "./sheet-layout";

type Part = "all" | "upper" | "lower" | "total";
type Row =
  { readonly kind: "line"; readonly category: YatzyCategory } | { readonly kind: "sum" | "bonus" | "total" };

const props = defineProps<{
  /** The whole table, or a piece of a split one: a half, or the total under both. */
  part: Part;
  layout: SheetLayout;
  players: readonly PlayerColumn[];
  sheets: readonly YatzySheet[];
  bonusFrom: number;
  /** Whose turn it is; `null` once the game is over. */
  current: number | null;
  /** The person here plays `current`: its free lines can be pressed. */
  canWrite: boolean;
  /** What the dice give in the free lines of `current`; `null`: nothing to show. */
  offers: ReadonlyMap<YatzyCategory, number> | null;
  /** What a press writes at once in lines written by hand. */
  presets: ReadonlyMap<YatzyCategory, number>;
  selected: YatzyCategory | null;
  lastEntry: YatzyEntry | null;
}>();
const emit = defineEmits<{
  pick: [category: YatzyCategory];
  /** A line already written was pressed. */
  pressWritten: [slot: number, category: YatzyCategory];
}>();

const line = (category: YatzyCategory): Row => ({ kind: "line", category });
const UPPER_ROWS: readonly Row[] = [...UPPER.map(line), { kind: "sum" }, { kind: "bonus" }];
const ROWS: Record<Part, readonly Row[]> = {
  all: [...UPPER_ROWS, ...LOWER.map(line), { kind: "total" }],
  upper: UPPER_ROWS,
  lower: LOWER.map(line),
  total: [{ kind: "total" }],
};
const rows = computed(() => ROWS[props.part]);
const text = computed(() => t.games.yatzy.board);

const columnsPx = computed(() => props.players.length * props.layout.columnPx);
/** The total spans both halves, its numbers under the columns of the right one. */
const labelPx = computed(() =>
  props.part === "total" ? props.layout.labelPx * 2 + columnsPx.value + SPLIT_GAP_PX : props.layout.labelPx,
);
/** Next to the total there is always room for its name. */
const labels = computed(() =>
  props.part === "total" && props.layout.labels === "badge" ? "full" : props.layout.labels,
);
const rowPx = (row: Row) =>
  props.layout.rowPx * (props.part === "upper" && row.kind !== "line" ? SPLIT_SUMMARY_ROWS : 1);

const written = computed(() =>
  props.sheets.map((sheet) => new Map(sheet.lines.map((entry) => [entry.category, entry.points]))),
);

function summary(row: Row, sheet: YatzySheet | undefined): string {
  if (!sheet) return "";
  if (row.kind === "sum") return String(sheet.upperSum);
  if (row.kind === "bonus") return sheet.bonus > 0 ? `+${sheet.bonus}` : "–";
  return String(sheet.total);
}
function rowName(row: Row): string {
  if (row.kind === "line") return categoryName(row.category);
  return text.value[row.kind];
}
function rowHint(row: Row): string {
  if (row.kind === "line") return categoryHint(row.category);
  return row.kind === "sum" ? text.value.bonusFrom(props.bonusFrom) : "";
}
const SUMMARY_SIGNS = { sum: "Σ", bonus: "+", total: "=" } as const;
const sign = (row: Row) => (row.kind === "line" ? LOWER_SIGNS[row.category] : SUMMARY_SIGNS[row.kind]);
const face = (row: Row) => (row.kind === "line" ? faceOf(row.category) : null);

const shownPoints = (category: YatzyCategory) => props.offers?.get(category) ?? props.presets.get(category);
const isLast = (slot: number, category: YatzyCategory) =>
  props.lastEntry?.slot === slot && props.lastEntry.category === category;
const cellFont = computed(() => Math.min(props.layout.rowPx * 0.42, props.layout.columnPx * 0.44, 22));

/** A generous guess (no measuring in a layout): wide letters count for more. */
const namePx = (player: PlayerColumn) => {
  const widths = Array.from(player.name, (letter) => (/[mwшщжюфымд@]/i.test(letter) ? 1 : 0.64));
  return widths.reduce((sum, width) => sum + width, 0) * headingFont.value + 4;
};
/** Names with their tokens when every column has the room, so that the heads look alike. */
const hasTokensAndNames = computed(() =>
  props.players.every((player) => namePx(player) + 30 <= props.layout.columnPx),
);
/** What fits over a column: both, the name, or the token alone. */
function heading(player: PlayerColumn): { token: boolean; name: boolean } {
  if (hasTokensAndNames.value) return { token: true, name: true };
  const fits = namePx(player) <= props.layout.columnPx;
  return { token: !fits, name: fits };
}
/** Two lines of a name must fit a low row, or it grows and the halves of the table differ. */
const nameFont = computed(() => Math.min(props.layout.fontPx, (props.layout.rowPx - 2) / 2.2));
const headingFont = computed(() => Math.min(props.layout.fontPx, 16));
</script>

<template>
  <table
    class="table-fixed border-separate border-spacing-0 overflow-hidden rounded-xl bg-panel leading-none"
    :style="{
      width: `${labelPx + columnsPx}px`,
      fontSize: `${layout.fontPx}px`,
    }"
  >
    <colgroup>
      <col :style="{ width: `${labelPx}px` }" />
      <col v-for="player in players" :key="player.slot" :style="{ width: `${layout.columnPx}px` }" />
    </colgroup>
    <thead v-if="part !== 'total'">
      <tr :style="{ height: `${layout.rowPx}px` }">
        <td class="border-b border-white/15 p-0" />
        <th
          v-for="player in players"
          :key="player.slot"
          scope="col"
          class="border-b border-l border-white/15 p-0 font-semibold"
          :class="[player.tone.text, player.slot === current ? player.tone.column : '']"
          :title="player.name"
        >
          <span
            class="flex items-center justify-center gap-1.5 whitespace-nowrap"
            :style="{ fontSize: `${headingFont}px` }"
          >
            <PlayerToken v-if="heading(player).token" :player="player" />
            <span :class="heading(player).name ? '' : 'sr-only'">{{ player.name }}</span>
          </span>
        </th>
      </tr>
    </thead>
    <tbody>
      <tr
        v-for="row in rows"
        :key="row.kind === 'line' ? row.category : row.kind"
        :style="{ height: `${rowPx(row)}px` }"
        :class="row.kind === 'line' ? '' : 'bg-white/6 font-semibold'"
      >
        <th
          scope="row"
          class="border-b border-white/8 p-0 text-left font-medium"
          :class="row.kind === 'line' ? 'text-gray-200' : 'text-gray-100'"
        >
          <span
            class="flex items-center gap-[0.55em]"
            :class="labels === 'badge' ? 'justify-center' : labels === 'full' ? 'pl-2.5' : 'pl-1.5'"
          >
            <template v-if="labels !== 'name'">
              <DieFace v-if="face(row) !== null" :face="face(row)" class="size-[1.55em] shrink-0" />
              <span
                v-else
                class="flex h-[1.55em] min-w-[1.9em] shrink-0 items-center justify-center rounded-md bg-white/10 px-[0.2em] text-[0.8em] font-semibold text-gray-300"
                aria-hidden="true"
                >{{ sign(row) }}</span
              >
            </template>
            <span
              class="min-w-0"
              :class="
                labels === 'badge'
                  ? 'sr-only'
                  : labels === 'full'
                    ? 'flex-1 whitespace-nowrap'
                    : 'leading-[1.1]'
              "
              :style="labels === 'name' ? { fontSize: `${nameFont}px` } : undefined"
              >{{ rowName(row) }}</span
            >
            <span
              v-if="layout.hints"
              class="pr-3 text-[0.75em] font-normal whitespace-nowrap text-gray-500"
              >{{ rowHint(row) }}</span
            >
          </span>
        </th>
        <td
          v-for="player in players"
          :key="player.slot"
          class="border-b border-l border-white/8 p-0 text-center tabular-nums"
          :class="[
            player.slot === current ? player.tone.column : '',
            sheets[player.slot]?.hasLeft ? 'opacity-40' : '',
          ]"
          :style="{ fontSize: `${cellFont}px` }"
        >
          <template v-if="row.kind !== 'line'">
            <span :class="row.kind === 'total' ? player.tone.text : 'text-gray-300'">{{
              summary(row, sheets[player.slot])
            }}</span>
          </template>
          <span
            v-else-if="written[player.slot]?.has(row.category)"
            class="flex touch-manipulation items-center justify-center rounded-md font-semibold select-none"
            :style="{ height: `${layout.rowPx - 1}px` }"
            :class="[
              written[player.slot]?.get(row.category) === 0 ? 'text-gray-500' : 'text-white',
              isLast(player.slot, row.category) ? 'yatzy-written ring-2 ring-white/40 ring-inset' : '',
            ]"
            :data-testid="`yatzy-written-${player.slot}-${row.category}`"
            @click="emit('pressWritten', player.slot, row.category)"
            >{{ written[player.slot]?.get(row.category) }}</span
          >
          <button
            v-else-if="player.slot === current && canWrite"
            type="button"
            class="size-full p-[2px]"
            :style="{ height: `${layout.rowPx - 1}px` }"
            :aria-label="
              shownPoints(row.category) !== undefined
                ? text.offer(categoryName(row.category), shownPoints(row.category) ?? 0)
                : text.freeLine(categoryName(row.category))
            "
            :aria-pressed="selected === row.category"
            :data-testid="`yatzy-line-${row.category}`"
            @click="emit('pick', row.category)"
          >
            <span
              class="flex size-full items-center justify-center rounded-md border transition-colors"
              :class="
                selected === row.category
                  ? 'border-emerald-300 bg-emerald-600 font-bold text-white'
                  : offers?.get(row.category)
                    ? 'border-emerald-400/40 bg-emerald-500/15 font-semibold text-emerald-200 hover:bg-emerald-500/35'
                    : 'border-dashed border-white/20 text-gray-500 hover:border-white/50 hover:bg-white/10'
              "
              >{{ shownPoints(row.category) ?? "" }}</span
            >
          </button>
          <span v-else-if="player.slot === current && offers?.has(row.category)" class="text-gray-500">{{
            offers.get(row.category)
          }}</span>
        </td>
      </tr>
    </tbody>
  </table>
</template>

<style scoped>
/* A number just written: seen from the corner of the eye, whoever wrote it. */
.yatzy-written {
  animation: yatzy-written 420ms ease-out;
}
@keyframes yatzy-written {
  from {
    transform: scale(1.7);
    opacity: 0;
  }
}
@media (prefers-reduced-motion: reduce) {
  .yatzy-written {
    animation: none;
  }
}
</style>
