import { beforeEach, describe, expect, it } from "vitest";

import { YatzyDiceMode } from "@/proto/minigames/v2/yatzy_pb";

import { bestAlone, lastGame, recordGame } from "./stats";

describe("the best game alone", () => {
  beforeEach(() => {
    localStorage.clear();
    lastGame.value = null;
  });

  it("is kept for each mode, and a lower total does not replace it", () => {
    recordGame(YatzyDiceMode.THROW_HERE, "a", 240);
    recordGame(YatzyDiceMode.THROW_HERE, "b", 200);
    recordGame(YatzyDiceMode.WRITE_POINTS, "c", 310);
    expect(bestAlone(YatzyDiceMode.THROW_HERE)).toBe(240);
    expect(bestAlone(YatzyDiceMode.WRITE_POINTS)).toBe(310);
  });

  it("counts a match once, however often its end is shown", () => {
    recordGame(YatzyDiceMode.THROW_HERE, "a", 240);
    recordGame(YatzyDiceMode.THROW_HERE, "a", 240);
    expect(lastGame.value?.bestBefore).toBeNull();
  });
});
