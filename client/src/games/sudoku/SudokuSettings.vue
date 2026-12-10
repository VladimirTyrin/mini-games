<script setup lang="ts">
import { computed } from "vue";

import ChipsField from "@/components/form/ChipsField.vue";
import SegmentedField from "@/components/form/SegmentedField.vue";
import { useGameSettingsForm } from "@/components/form/settings-form";
import { t } from "@/i18n";
import type { GameSettings } from "@/proto/minigames/v2/game_pb";

import { checkingOptions, levelOptions } from "./level-options";

const settings = defineModel<GameSettings>({ required: true });
const form = useGameSettingsForm(settings, "sudoku");
const value = form.value;
const text = computed(() => t.games.sudoku.settings);
// Chips: four levels keep their names on a 320 px phone, where segments would cut them.
const levels = computed(() =>
  levelOptions().map((option) => ({ key: String(option.value), label: option.label })),
);
const checkings = computed(() => checkingOptions());
</script>

<template>
  <div v-if="value" class="divide-y divide-white/5">
    <ChipsField
      :label="text.level"
      :help="text.levelHelp"
      :options="levels"
      :model-value="String(value.level)"
      @update:model-value="$event !== null && form.update({ level: Number($event) })"
    />
    <SegmentedField
      :label="text.checking"
      :help="text.checkingHelp"
      :options="checkings"
      :model-value="value.checking"
      @update:model-value="form.update({ checking: $event })"
    />
  </div>
</template>
