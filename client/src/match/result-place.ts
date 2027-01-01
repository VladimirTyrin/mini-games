import { type InjectionKey, type Ref, inject, onBeforeUnmount, provide, ref, shallowRef, watch } from "vue";

export interface ResultPlace {
  /** The board's element for the result; `null`: docked over the bottom of the board. */
  readonly element: Ref<HTMLElement | null>;
  /** Little room, and the board itself shows the scores: only what it does not tell. */
  readonly isCompact: Ref<boolean>;
  /** The result stands in `element` now. */
  readonly isTaken: Ref<boolean>;
}

const resultPlaceKey: InjectionKey<ResultPlace> = Symbol("result-place");

const docked = (): ResultPlace => ({
  element: shallowRef(null),
  isCompact: ref(false),
  isTaken: ref(false),
});

/**
 * The match screen lets a board choose where the result shows. Without a choice it docks over the
 * bottom of the board.
 */
export function provideResultPlace(): void {
  provide(resultPlaceKey, docked());
}

/**
 * A board's element for the result, so that it covers nothing worth seeing. Returns whether the
 * result is in it: until then (the ending is still being shown) the board keeps what it had there.
 */
export function useResultPlace(
  element: Ref<HTMLElement | null>,
  isCompact: Ref<boolean>,
): Readonly<Ref<boolean>> {
  const place = inject(resultPlaceKey, null);
  if (!place) return ref(false);
  watch(element, (current) => (place.element.value = current), { immediate: true });
  watch(isCompact, (current) => (place.isCompact.value = current), { immediate: true });
  onBeforeUnmount(() => (place.element.value = null));
  return place.isTaken;
}

/** For the result: where the board on screen wants it. */
export function useChosenResultPlace(): ResultPlace {
  return inject(resultPlaceKey, null) ?? docked();
}
