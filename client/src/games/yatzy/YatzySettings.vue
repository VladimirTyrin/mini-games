<script setup lang="ts">
import { computed } from "vue";

import ChipsField from "@/components/form/ChipsField.vue";
import { useGameSettingsForm } from "@/components/form/settings-form";
import { t } from "@/i18n";
import type { GameSettings } from "@/proto/minigames/v2/game_pb";
import { YatzyDiceMode } from "@/proto/minigames/v2/yatzy_pb";

const settings = defineModel<GameSettings>({ required: true });
const form = useGameSettingsForm(settings, "yatzy");
const value = form.value;
const text = computed(() => t.games.yatzy.settings);
const modes = computed(() => [
  { mode: YatzyDiceMode.WRITE_POINTS, label: text.value.writePoints, help: text.value.writePointsHelp },
  { mode: YatzyDiceMode.ENTER_DICE, label: text.value.enterDice, help: text.value.enterDiceHelp },
  { mode: YatzyDiceMode.THROW_HERE, label: text.value.throwHere, help: text.value.throwHereHelp },
]);
// Chips: the names are too long for three segments on a phone.
const options = computed(() => modes.value.map(({ mode, label }) => ({ key: String(mode), label })));
const help = computed(() => modes.value.find(({ mode }) => mode === value.value?.diceMode)?.help);
</script>

<template>
  <div v-if="value" class="divide-y divide-white/5">
    <ChipsField
      :label="text.diceMode"
      :help="help"
      :options="options"
      :model-value="String(value.diceMode)"
      @update:model-value="$event !== null && form.update({ diceMode: Number($event) })"
    />
  </div>
</template>
