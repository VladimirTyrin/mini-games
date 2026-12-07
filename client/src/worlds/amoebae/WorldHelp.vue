<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";

import { t } from "@/i18n";
import { useBackHandler } from "@/platform/back-navigation";

const emit = defineEmits<{ close: [] }>();

function close(): void {
  // Space would press the "?" button again were focus left on it, instead of splitting.
  if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
  emit("close");
}

useBackHandler(close);

function onKey(event: KeyboardEvent): void {
  if (event.key !== "Escape") return;
  event.preventDefault();
  event.stopImmediatePropagation();
  close();
}
const gotIt = ref<HTMLButtonElement | null>(null);
onMounted(() => {
  window.addEventListener("keydown", onKey, { capture: true });
  // Keyboard focus moves into the dialog; the screen behind is inert while it is open.
  gotIt.value?.focus();
});
onBeforeUnmount(() => window.removeEventListener("keydown", onKey, { capture: true }));
</script>

<template>
  <div
    class="fixed inset-0 z-50 flex touch-none items-end justify-center overscroll-none bg-gray-950/60 sm:items-center sm:p-4"
    role="dialog"
    aria-modal="true"
    :aria-label="t.amoebae.help.title"
    @click.self="close"
  >
    <div
      class="flex max-h-[92svh] w-full max-w-lg touch-auto flex-col rounded-t-2xl bg-panel shadow-xl ring-1 ring-white/10 sm:rounded-2xl"
    >
      <header class="flex items-center gap-3 border-b border-white/5 px-4 py-3">
        <span aria-hidden="true" class="text-2xl">{{ "🦠" }}</span>
        <h2 class="min-w-0 flex-1 text-lg font-semibold">{{ t.amoebae.help.title }}</h2>
        <button
          type="button"
          class="rounded px-2 py-1 text-lg hover:bg-panel-raised"
          :aria-label="t.common.close"
          @click="close"
        >
          ✕
        </button>
      </header>
      <div class="min-h-0 flex-1 space-y-2 overflow-y-auto overscroll-contain px-4 py-3 text-gray-200">
        <p v-for="rule in t.amoebae.help.rules" :key="rule">{{ rule }}</p>
        <h3 class="pt-2 font-semibold text-white">{{ t.amoebae.help.controls }}</h3>
        <p>{{ t.amoebae.help.controlsDesktop }}</p>
        <p>{{ t.amoebae.help.controlsTouch }}</p>
        <p>{{ t.amoebae.help.controlsWatching }}</p>
      </div>
      <div
        class="border-t border-white/5 p-3"
        style="padding-bottom: max(0.75rem, env(safe-area-inset-bottom))"
      >
        <button
          ref="gotIt"
          type="button"
          class="h-11 w-full rounded-xl bg-emerald-600 font-semibold hover:bg-emerald-500"
          @click="close"
        >
          {{ t.amoebae.help.gotIt }}
        </button>
      </div>
    </div>
  </div>
</template>
