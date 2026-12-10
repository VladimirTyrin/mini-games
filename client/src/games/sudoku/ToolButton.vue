<script setup lang="ts">
defineProps<{
  /** Visible caption under the icon. */
  caption: string;
  /** Tooltip and accessible name; may mention the keyboard shortcut. */
  label: string;
  icon: string;
  disabled?: boolean;
  /** A toggle that is on. */
  active?: boolean;
  testid: string;
}>();
const emit = defineEmits<{ press: [] }>();
</script>

<template>
  <button
    type="button"
    class="flex min-w-0 flex-1 flex-col items-center gap-1 rounded-lg px-1 py-1.5 transition-transform active:scale-95 disabled:opacity-30"
    :class="active ? 'bg-emerald-700 text-white' : 'bg-panel-raised text-gray-200'"
    :title="label"
    :aria-label="label"
    :aria-pressed="active === undefined ? undefined : active"
    :disabled="disabled"
    :data-testid="testid"
    @click="emit('press')"
  >
    <span class="text-xl leading-none" aria-hidden="true">{{ icon }}</span>
    <span class="text-xs font-medium" aria-hidden="true">{{ caption }}</span>
  </button>
</template>
