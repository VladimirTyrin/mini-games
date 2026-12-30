import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import DiceTray from "./DiceTray.vue";

const NOTHING_THROWN = {
  dice: [null, null, null, null, null] as (number | null)[],
  thrown: [] as number[],
  throwCount: 0,
  kept: new Set<number>(),
  sizePx: 40,
  speed: 1,
  faded: false,
  interactive: true,
  press: "keep" as const,
};

describe("DiceTray", () => {
  const animate = vi.fn();
  /** The places whose dice were set tumbling since the last look. */
  function tumbled(): number[] {
    const places = animate.mock.contexts.map((element) =>
      Number((element as HTMLElement).closest("button")?.dataset["testid"]?.split("-").at(-1)),
    );
    animate.mockClear();
    return [...new Set(places)].sort();
  }
  beforeEach(() => {
    HTMLElement.prototype.animate = animate;
  });
  afterEach(() => animate.mockClear());

  it("tumbles the dice of each throw, the very first included, and leaves the kept ones lying", async () => {
    const wrapper = mount(DiceTray, { props: NOTHING_THROWN });
    expect(tumbled()).toEqual([]);

    await wrapper.setProps({ dice: [1, 2, 3, 4, 5], thrown: [0, 1, 2, 3, 4], throwCount: 1 });
    expect(tumbled()).toEqual([0, 1, 2, 3, 4]);

    await wrapper.setProps({ dice: [1, 2, 6, 4, 6], thrown: [2, 4], throwCount: 2 });
    expect(tumbled()).toEqual([2, 4]);
  });

  it("does not replay the last throw for someone who opens the match in the middle", () => {
    mount(DiceTray, {
      props: { ...NOTHING_THROWN, dice: [1, 2, 3, 4, 5], thrown: [0, 1, 2, 3, 4], throwCount: 7 },
    });
    expect(tumbled()).toEqual([]);
  });
});
