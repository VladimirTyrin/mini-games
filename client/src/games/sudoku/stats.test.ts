import { beforeEach, describe, expect, it } from "vitest";

import { SudokuLevel } from "@/proto/minigames/v2/sudoku_pb";

import { lastSolve, recordSolve, statsFor } from "./stats";

describe("sudoku stats", () => {
  beforeEach(() => {
    localStorage.clear();
    lastSolve.value = null;
  });

  it("counts solves per level and keeps the best time", () => {
    expect(recordSolve(SudokuLevel.HARD, "a", 300.7)).toEqual({ key: "a", seconds: 300, newBest: true });
    expect(recordSolve(SudokuLevel.HARD, "b", 400).newBest).toBe(false);
    expect(recordSolve(SudokuLevel.HARD, "c", 200).newBest).toBe(true);
    expect(statsFor(SudokuLevel.HARD)).toEqual({ solved: 3, bestSeconds: 200 });
    expect(statsFor(SudokuLevel.EASY)).toEqual({ solved: 0, bestSeconds: null });
  });

  it("counts a solve shown again once", () => {
    recordSolve(SudokuLevel.EASY, "a", 100);
    recordSolve(SudokuLevel.EASY, "a", 120);
    expect(statsFor(SudokuLevel.EASY).solved).toBe(1);
  });
});
