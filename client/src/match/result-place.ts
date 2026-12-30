import { type InjectionKey, type Ref, inject, onBeforeUnmount, provide, shallowRef, watch } from "vue";

const resultPlaceKey: InjectionKey<Ref<HTMLElement | null>> = Symbol("result-place");

/**
 * The match screen lets a board choose where the result shows. Without a choice it docks over the
 * bottom of the board.
 */
export function provideResultPlace(): void {
  provide(resultPlaceKey, shallowRef(null));
}

/** A board's element for the result, so that it covers nothing worth seeing; `null`: docked. */
export function useResultPlace(element: Ref<HTMLElement | null>): void {
  const place = inject(resultPlaceKey, null);
  if (!place) return;
  watch(element, (current) => (place.value = current), { immediate: true });
  onBeforeUnmount(() => (place.value = null));
}

/** Where the board on screen wants the result; `null`: docked over its bottom. */
export function useChosenResultPlace(): Readonly<Ref<HTMLElement | null>> {
  return inject(resultPlaceKey, null) ?? shallowRef(null);
}
