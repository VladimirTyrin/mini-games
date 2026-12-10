import { describe, expect, it } from "vitest";

import { boxOf, cellInBox, moved, sees } from "./grid-geometry";

describe("sudoku grid geometry", () => {
  it("knows which cells see each other", () => {
    expect(sees(0, 8)).toBe(true); // row
    expect(sees(0, 72)).toBe(true); // column
    expect(sees(0, 20)).toBe(true); // box
    expect(sees(0, 30)).toBe(false);
    expect(sees(40, 40)).toBe(false);
  });

  it("walks boxes in reading order", () => {
    expect(cellInBox(0, 0)).toBe(0);
    expect(cellInBox(4, 4)).toBe(40);
    expect(cellInBox(8, 8)).toBe(80);
    expect(cellInBox(2, 3)).toBe(15);
    expect(boxOf(cellInBox(5, 7))).toBe(5);
  });

  it("moves the selection with wrap-around", () => {
    expect(moved(0, 0, -1)).toBe(8);
    expect(moved(0, -1, 0)).toBe(72);
    expect(moved(80, 1, 1)).toBe(0);
  });
});
