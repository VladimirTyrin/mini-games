import { describe, expect, it } from "vitest";

import { DOUBLE_TAP_MS, DoubleTap, TouchGestures } from "./touch-gestures";

describe("touch gestures", () => {
  it("steer with one finger and split on a double tap", () => {
    const gestures = new TouchGestures();
    expect(gestures.down(1, 100, 100, 0)).toBe("steer");
    expect(gestures.up(1)).toBe(true);
    expect(gestures.down(2, 110, 105, 200)).toBe("split");
    gestures.up(2);
    // A third tap starts over rather than splitting again.
    expect(gestures.down(3, 110, 105, 300)).toBe("steer");
  });

  it("does not take two slow or distant taps for a double tap", () => {
    const gestures = new TouchGestures();
    gestures.down(1, 100, 100, 0);
    gestures.up(1);
    expect(gestures.down(2, 100, 100, DOUBLE_TAP_MS + 1)).toBe("steer");
    gestures.up(2);
    expect(gestures.down(3, 300, 300, DOUBLE_TAP_MS + 50)).toBe("steer");
  });

  it("ejects with a second finger while the first keeps steering", () => {
    const gestures = new TouchGestures();
    gestures.down(1, 100, 100, 0);
    expect(gestures.down(2, 300, 300, 1000)).toBe("eject");
    expect(gestures.ejecting).toBe(true);
    expect(gestures.isSteering(1)).toBe(true);
    expect(gestures.isSteering(2)).toBe(false);
    expect(gestures.up(2)).toBe(false);
    expect(gestures.ejecting).toBe(false);
  });
});

describe("double tap", () => {
  it("is two quick taps in one place, and a third starts over", () => {
    const taps = new DoubleTap();
    expect(taps.tap(10, 10, 0)).toBe(false);
    expect(taps.tap(12, 11, 100)).toBe(true);
    expect(taps.tap(12, 11, 150)).toBe(false);
    expect(taps.tap(200, 200, 200)).toBe(false);
  });
});
