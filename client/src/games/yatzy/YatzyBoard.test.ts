import { create } from "@bufbuild/protobuf";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick, ref, shallowRef } from "vue";

import type { MatchController } from "@/match/match-controller";
import { MatchHeaderSchema } from "@/proto/minigames/v2/match_pb";
import { YatzyCategory, YatzyDiceMode, type YatzyView, YatzyViewSchema } from "@/proto/minigames/v2/yatzy_pb";

import { LOWER, UPPER } from "./categories";
import YatzyBoard from "./YatzyBoard.vue";

vi.mock("@/render/use-element-size", () => ({
  useElementSize: () => ref({ width: 1200, height: 900 }),
}));

const ALL = [...UPPER, ...LOWER];
const FIXED = new Map([
  [YatzyCategory.FULL_HOUSE, 25],
  [YatzyCategory.SMALL_STRAIGHT, 30],
  [YatzyCategory.LARGE_STRAIGHT, 40],
  [YatzyCategory.YATZY, 50],
]);

/** Two people on this device, points written by hand; the first has written `written`. */
function writePointsView(written: readonly YatzyCategory[], currentSlot: number) {
  const last = written.at(-1);
  return create(YatzyViewSchema, {
    diceMode: YatzyDiceMode.WRITE_POINTS,
    sheets: [{ lines: written.map((category) => ({ category, points: 5 })) }, {}],
    currentSlot,
    possiblePoints: ALL.map((category) => {
      const only = FIXED.get(category);
      return { category, points: only === undefined ? [0, 5, 6, 7, 12] : [0, only] };
    }),
    lastEntry: last === undefined ? undefined : { slot: 0, category: last, points: 5 },
    undoSlot: last === undefined ? undefined : 0,
    bonusFrom: 63,
  });
}

describe("YatzyBoard, points written by hand", () => {
  const submit = vi.fn(() => Promise.resolve());
  let wrapper: ReturnType<typeof mount>;

  const current = shallowRef<unknown>(null);

  let clock = 0;
  /** A frame arrives `afterMs` later, and the board shows `view`. */
  async function show(view: YatzyView, afterMs = 1_000): Promise<void> {
    clock += afterMs;
    current.value = { view: { game: { case: "yatzy", value: view } }, at: 0 };
    await nextTick();
  }
  function open(view: YatzyView): void {
    void show(view);
    const controller = {
      current,
      seatsHere: [0, 1],
      playbackRate: 1,
      source: { header: create(MatchHeaderSchema, { matchId: "m", seats: [{ slot: 0 }, { slot: 1 }] }) },
      submit,
      refusal: () => null,
    };
    wrapper = mount(YatzyBoard, {
      props: { controller: controller as unknown as MatchController },
      attachTo: document.body,
    });
  }
  const press = (id: string) => wrapper.get(`[data-testid="${id}"]`).trigger("click");
  async function type(...keys: string[]): Promise<void> {
    for (const key of keys) {
      const code = /^\d$/.test(key) ? `Digit${key}` : key;
      window.dispatchEvent(new KeyboardEvent("keydown", { key, code }));
      await nextTick();
    }
  }
  /** What was sent, and for which seat. */
  const sent = () =>
    submit.mock.calls.map((call) => {
      const [init, slot] = call as unknown as [{ game: { value: { command: unknown } } }, number];
      return { slot, command: init.game.value.command };
    });
  const wrote = (category: YatzyCategory, points: number, slot = 0) => ({
    slot,
    command: { case: "writePoints", value: { category, points } },
  });

  beforeEach(() => {
    setActivePinia(createPinia());
    submit.mockClear();
    vi.spyOn(performance, "now").mockImplementation(() => clock);
  });
  afterEach(() => {
    wrapper.unmount();
    vi.restoreAllMocks();
  });

  it("writes a line that gives one number with one press, and asks for the points of others", async () => {
    open(writePointsView([], 0));
    await press(`yatzy-line-${YatzyCategory.LARGE_STRAIGHT}`);
    expect(sent()).toEqual([wrote(YatzyCategory.LARGE_STRAIGHT, 40)]);

    submit.mockClear();
    await show(writePointsView([YatzyCategory.LARGE_STRAIGHT], 0));
    await press(`yatzy-line-${YatzyCategory.CHANCE}`);
    expect(sent()).toEqual([]);
    await press("yatzy-points-12");
    expect(sent()).toEqual([wrote(YatzyCategory.CHANCE, 12)]);
  });

  it("gives up the line pressed after the zero button, and only that one", async () => {
    open(writePointsView([], 0));
    await press("yatzy-give-up");
    await press(`yatzy-line-${YatzyCategory.YATZY}`);
    await show(writePointsView([YatzyCategory.ONES], 0));
    await press(`yatzy-line-${YatzyCategory.YATZY}`);
    expect(sent()).toEqual([wrote(YatzyCategory.YATZY, 0), wrote(YatzyCategory.YATZY, 50)]);
  });

  it("asks twice for the last line of the game, which cannot be taken back", async () => {
    const view = writePointsView(
      ALL.filter((category) => category !== YatzyCategory.YATZY),
      0,
    );
    for (const other of view.sheets.slice(1)) other.hasLeft = true;
    open(view);
    await press(`yatzy-line-${YatzyCategory.YATZY}`);
    expect(sent()).toEqual([]);
    await press("yatzy-write");
    expect(sent()).toEqual([wrote(YatzyCategory.YATZY, 50)]);
  });

  it("does not write a line for the next person with the second tap of a double one", async () => {
    open(writePointsView([], 0));
    await press(`yatzy-line-${YatzyCategory.CHANCE}`);
    await press("yatzy-points-12");
    await show(writePointsView([YatzyCategory.CHANCE], 1), 50);
    await press(`yatzy-line-${YatzyCategory.YATZY}`);
    expect(sent()).toEqual([wrote(YatzyCategory.CHANCE, 12)]);
  });

  it("does not write the line the arrows stood on once another is picked with the mouse", async () => {
    open(writePointsView([YatzyCategory.ONES], 0));
    await type("ArrowUp", "ArrowUp"); // Chance, Yatzy.
    await press(`yatzy-line-${YatzyCategory.CHANCE}`);
    await type("Enter");
    expect(sent()).toEqual([]);
  });

  it("takes the last number back on a double press, for the person who wrote it", async () => {
    open(writePointsView([YatzyCategory.ONES, YatzyCategory.TWOS], 1));
    await press(`yatzy-written-0-${YatzyCategory.TWOS}`);
    expect(sent()).toEqual([]);
    await press(`yatzy-written-0-${YatzyCategory.TWOS}`);
    expect(sent()).toEqual([{ slot: 0, command: { case: "undo", value: {} } }]);
  });

  it("leaves an earlier number alone and says why", async () => {
    open(writePointsView([YatzyCategory.ONES, YatzyCategory.TWOS], 1));
    await press(`yatzy-written-0-${YatzyCategory.ONES}`);
    await press(`yatzy-written-0-${YatzyCategory.ONES}`);
    expect(sent()).toEqual([]);
    expect(wrapper.text()).toContain("Only the last line written can be undone");
  });

  it("is played with the arrows and Enter, past the lines already written", async () => {
    open(writePointsView([YatzyCategory.TWOS], 0));
    await type("ArrowDown", "ArrowDown", "Enter"); // Ones, then Threes: Twos is written.
    await type("ArrowRight", "ArrowRight", "Enter"); // 5, then 6.
    expect(sent()).toEqual([wrote(YatzyCategory.THREES, 6)]);

    submit.mockClear();
    await show(writePointsView([YatzyCategory.TWOS, YatzyCategory.THREES], 0));
    await type("ArrowUp", "ArrowUp", "Enter"); // Chance, Yatzy.
    expect(sent()).toEqual([wrote(YatzyCategory.YATZY, 50)]);
  });

  it("takes points typed for the line the arrows stand on", async () => {
    open(writePointsView([], 0));
    await type("ArrowUp", "1", "2", "Enter");
    expect(sent()).toEqual([wrote(YatzyCategory.CHANCE, 12)]);
  });

  it("keeps the points being picked when a frame changes nothing here", async () => {
    open(writePointsView([YatzyCategory.ONES], 0));
    await press(`yatzy-line-${YatzyCategory.CHANCE}`);
    await show(writePointsView([YatzyCategory.ONES], 0));
    expect(wrapper.find('[data-testid="yatzy-points-12"]').exists()).toBe(true);
  });

  it("throws the dice once for a double press, however late the answer comes", async () => {
    const throwing = (dice: number[], throwsLeft: number, throwCount: number) =>
      create(YatzyViewSchema, {
        diceMode: YatzyDiceMode.THROW_HERE,
        sheets: [{}, {}],
        currentSlot: 0,
        dice,
        thrown: dice.map((_, place) => place),
        throwsLeft,
        throwCount,
      });
    open(throwing([], 3, 0));
    await press("yatzy-throw");
    await press("yatzy-throw");
    // Someone else leaves: a frame, but not the answer.
    const left = throwing([], 3, 0);
    for (const other of left.sheets.slice(1)) other.hasLeft = true;
    await show(left);
    await press("yatzy-throw");
    expect(submit).toHaveBeenCalledTimes(1);

    await show(throwing([1, 2, 3, 4, 5], 2, 1));
    await press("yatzy-throw"); // Still rolling.
    expect(submit).toHaveBeenCalledTimes(1);
  });

  it("writes typed points when the line was opened from the keyboard and still has the focus", async () => {
    open(writePointsView([], 0));
    const line = wrapper.get(`[data-testid="yatzy-line-${YatzyCategory.CHANCE}"]`);
    (line.element as HTMLElement).focus();
    await line.trigger("click", { detail: 0 });
    await type("1", "2");
    expect(document.activeElement).toBe(document.body);
    await type("Enter");
    expect(sent()).toEqual([wrote(YatzyCategory.CHANCE, 12)]);
  });

  it("forgets the points picked for five dice when one of them is corrected", async () => {
    const written = ALL.filter((category) => category !== YatzyCategory.CHANCE);
    open(
      create(YatzyViewSchema, {
        diceMode: YatzyDiceMode.ENTER_DICE,
        sheets: [{ lines: written.map((category) => ({ category, points: 0 })) }],
        currentSlot: 0,
        dice: [6, 6, 6, 6, 6],
        offers: [{ category: YatzyCategory.CHANCE, points: 30 }],
      }),
    );
    await press(`yatzy-line-${YatzyCategory.CHANCE}`);
    expect(wrapper.find('[data-testid="yatzy-write"]').exists()).toBe(true);
    await press("yatzy-die-0");
    expect(wrapper.find('[data-testid="yatzy-write"]').exists()).toBe(false);
    await press("yatzy-face-5");
    expect(sent()).toEqual([{ slot: 0, command: { case: "enterDice", value: { dice: [6, 6, 6, 6, 5] } } }]);
  });
});
