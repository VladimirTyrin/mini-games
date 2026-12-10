import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick, ref } from "vue";

import { useElapsedSeconds } from "./use-elapsed-seconds";

describe("useElapsedSeconds", () => {
  beforeEach(() => vi.useFakeTimers({ toFake: ["setInterval", "clearInterval", "performance"] }));
  afterEach(() => vi.useRealTimers());

  it("counts only while running", async () => {
    const running = ref(true);
    const { vm } = mount(
      defineComponent({
        setup: () => ({ seconds: useElapsedSeconds(running) }),
        render: () => h("div"),
      }),
    );
    vi.advanceTimersByTime(3_100);
    expect(vm.seconds).toBe(3);
    running.value = false;
    await nextTick();
    vi.advanceTimersByTime(10_000);
    expect(vm.seconds).toBe(3);
    running.value = true;
    await nextTick();
    vi.advanceTimersByTime(2_000);
    expect(vm.seconds).toBe(5);
  });
});
