import { onBeforeUnmount, type Ref, ref, watch } from "vue";

const TICK_MS = 250;

/**
 * Seconds counted while `running` is true and the page is visible: a puzzle left in a hidden tab
 * or a phone in a pocket does not run its time up.
 */
export function useElapsedSeconds(running: Ref<boolean>): Ref<number> {
  const seconds = ref(0);
  let accumulatedMs = 0;
  let since: number | null = null;
  const counting = () => running.value && document.visibilityState === "visible";
  const sync = () => {
    const now = performance.now();
    if (since !== null) accumulatedMs += now - since;
    since = counting() ? now : null;
    seconds.value = Math.floor(accumulatedMs / 1000);
  };
  const timer = setInterval(sync, TICK_MS);
  document.addEventListener("visibilitychange", sync);
  watch(running, sync, { immediate: true });
  onBeforeUnmount(() => {
    clearInterval(timer);
    document.removeEventListener("visibilitychange", sync);
  });
  return seconds;
}
