<script setup lang="ts">
import { computed, ref } from "vue";

import { t } from "@/i18n";
import type { YatzyCategory } from "@/proto/minigames/v2/yatzy_pb";

import { categoryHint, categoryName } from "./categories";

/** The points a line can hold, to press one. */
defineProps<{
  category: YatzyCategory;
  points: readonly number[];
  /** Chosen, but still to be written: by keys, or in the last line of the game, which is final. */
  picked: number | null;
}>();
const emit = defineEmits<{ pick: [points: number]; write: []; close: [] }>();
const text = computed(() => t.games.yatzy.board);

const grid = ref<HTMLElement | null>(null);
defineExpose({
  /** How many values stand in a row now, for moving between the rows. */
  columns: () =>
    grid.value ? getComputedStyle(grid.value).gridTemplateColumns.split(" ").filter(Boolean).length : 1,
});
</script>

<template>
  <section
    class="space-y-2.5 rounded-2xl [@media(max-height:480px)]:space-y-1 bg-panel-raised p-3 shadow-xl ring-1 ring-white/10"
    data-testid="yatzy-points"
  >
    <header class="flex items-center gap-2">
      <h3 class="min-w-0 flex-1 leading-tight font-semibold">
        {{ categoryName(category) }}
        <span class="ml-1 text-sm font-normal text-gray-400">{{ categoryHint(category) }}</span>
      </h3>
      <button
        type="button"
        class="-m-1 flex size-10 shrink-0 items-center justify-center rounded-lg text-gray-400 hover:bg-white/10"
        :aria-label="t.common.close"
        @click="emit('close')"
      >
        ✕
      </button>
    </header>
    <div
      ref="grid"
      class="grid grid-cols-[repeat(auto-fill,minmax(2.2rem,1fr))] gap-1 sm:grid-cols-[repeat(auto-fill,minmax(2.75rem,1fr))] sm:gap-1.5 [@media(max-height:480px)]:grid-cols-[repeat(auto-fill,minmax(2.2rem,1fr))] [@media(max-height:480px)]:gap-1"
    >
      <button
        v-for="value in points"
        :key="value"
        type="button"
        class="h-10 rounded-lg text-base font-semibold sm:h-11 [@media(max-height:480px)]:h-9 tabular-nums active:scale-95"
        :class="
          value === picked
            ? 'bg-emerald-600 text-white ring-2 ring-emerald-300'
            : value === 0
              ? 'bg-rose-500/15 text-rose-200 hover:bg-rose-500/30'
              : 'bg-white/8 text-gray-100 hover:bg-white/18'
        "
        :data-testid="`yatzy-points-${value}`"
        @click="emit('pick', value)"
      >
        {{ value }}
      </button>
    </div>
    <button
      v-if="picked !== null"
      type="button"
      class="min-h-11 w-full rounded-xl bg-emerald-600 px-3 py-2 font-semibold hover:bg-emerald-500"
      data-testid="yatzy-write"
      @click="emit('write')"
    >
      {{ text.write(picked) }}
    </button>
  </section>
</template>
