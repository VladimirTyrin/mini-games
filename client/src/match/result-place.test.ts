import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";
import { defineComponent, h, nextTick, ref, shallowRef } from "vue";

import { provideResultPlace, type ResultPlace, useChosenResultPlace, useResultPlace } from "./result-place";

describe("the place of the result", () => {
  it("is the board's own while the board is there, and the board learns when it is taken", async () => {
    let place!: ResultPlace;
    let isTaken!: Readonly<{ value: boolean }>;
    const element = shallowRef<HTMLElement | null>(null);
    const hasBoard = ref(true);
    const Board = defineComponent(() => {
      isTaken = useResultPlace(element, ref(true));
      return () => null;
    });
    const Result = defineComponent(() => {
      place = useChosenResultPlace();
      return () => null;
    });
    const wrapper = mount(
      defineComponent(() => {
        provideResultPlace();
        return () => [hasBoard.value ? h(Board) : null, h(Result)];
      }),
    );
    expect(place.element.value).toBeNull();

    element.value = document.createElement("div");
    await nextTick();
    expect(place.element.value).toBe(element.value);
    expect(place.isCompact.value).toBe(true);
    expect(isTaken.value).toBe(false);
    place.isTaken.value = true;
    expect(isTaken.value).toBe(true);

    hasBoard.value = false;
    await nextTick();
    expect(place.element.value).toBeNull();
    wrapper.unmount();
  });
});
