import { describe, expect, it } from "vitest";

import { sheetLayout, SPLIT_GAP_PX } from "./sheet-layout";

/** The room for the sheet on the screens of AGENTS.md, about: width, height. */
const ROOMS = [
  [296, 330],
  [351, 420],
  [369, 610],
  [388, 680],
  [600, 320],
  [470, 900],
  [670, 650],
  [780, 930],
  [860, 1300],
] as const;

describe("sheetLayout", () => {
  it("keeps the whole table inside its room for one to four players on every screen", () => {
    for (const [width, height] of ROOMS) {
      for (const seats of [1, 2, 3, 4]) {
        const layout = sheetLayout(width, height, seats);
        const half = layout.labelPx + seats * layout.columnPx;
        const wide = layout.split ? half * 2 + SPLIT_GAP_PX : half;
        const where = `${width}x${height}, ${seats} players`;
        expect(wide, where).toBeLessThanOrEqual(width);
        expect(layout.heightPx, where).toBeLessThanOrEqual(height);
        expect(layout.columnPx, where).toBeGreaterThanOrEqual(27);
      }
    }
  });

  it("puts the halves side by side where one column of rows would be too low to tap", () => {
    expect(sheetLayout(351, 420, 2).split).toBe(true);
    expect(sheetLayout(369, 680, 2).split).toBe(false);
  });

  it("does not rearrange a finished table when the result takes some of its room", () => {
    expect(sheetLayout(369, 680, 2, false).split).toBe(false);
    expect(sheetLayout(369, 540, 2, false).split).toBe(false);
    expect(sheetLayout(369, 680, 2, true).split).toBe(true);
    // Unless its rows could not be read any more.
    expect(sheetLayout(369, 300, 2, false).split).toBe(true);
  });

  it("names the rows in full where there is room", () => {
    expect(sheetLayout(780, 930, 2)).toMatchObject({ labels: "full", hints: true });
    expect(sheetLayout(296, 330, 4).labels).toBe("badge");
  });
});
