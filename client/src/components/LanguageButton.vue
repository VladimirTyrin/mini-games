<script setup lang="ts">
import { computed } from "vue";

import { LANGUAGE_NAMES, LOCALES, locale, setLocale } from "@/i18n";

/** Shows the language a press switches to. */
const next = computed(() => LOCALES[(LOCALES.indexOf(locale.value) + 1) % LOCALES.length] ?? "en");

// Clicked with the mouse, it lets the focus go (as How to play does): a game's Space is not a press.
function switchLanguage(event: MouseEvent): void {
  if (event.detail > 0 && event.currentTarget instanceof HTMLElement) event.currentTarget.blur();
  setLocale(next.value);
}
</script>

<template>
  <button
    type="button"
    class="flex size-8 shrink-0 items-center justify-center rounded-full border border-white/15 text-xs font-semibold text-gray-300 uppercase hover:bg-panel-raised hover:text-white"
    :lang="next"
    :aria-label="LANGUAGE_NAMES[next]"
    :title="LANGUAGE_NAMES[next]"
    data-testid="switch-language"
    @click="switchLanguage"
  >
    {{ next }}
  </button>
</template>
