import { create } from "@bufbuild/protobuf";
import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it } from "vitest";

import { type BotKind, BotKindSchema } from "@/proto/minigames/v2/game_pb";
import { SnakeBotKind } from "@/proto/minigames/v2/snake_pb";
import { usePrefsStore } from "@/stores/prefs";

import { type LineupLimits, restoreLineup } from "./local-lineup";

const snakeBot = (kind: SnakeBotKind): BotKind =>
  create(BotKindSchema, { game: { case: "snake", value: kind } });
const efficient = snakeBot(SnakeBotKind.EFFICIENT);
const random = snakeBot(SnakeBotKind.RANDOM);
const careful = snakeBot(SnakeBotKind.CAREFUL);

const snake: LineupLimits = { available: [efficient, random, careful], minPlayers: 1, maxPlayers: 4 };
const labels = (bots: readonly BotKind[]) => bots.map((bot) => bot.game.value);

describe("restoreLineup", () => {
  it("gives the remembered bots and watching back", () => {
    const lineup = restoreLineup({ watching: true, bots: [careful, random, careful] }, snake);
    expect(lineup.watching).toBe(true);
    expect(labels(lineup.bots)).toEqual([SnakeBotKind.CAREFUL, SnakeBotKind.RANDOM, SnakeBotKind.CAREFUL]);
  });

  it("starts with the default when nothing was remembered", () => {
    expect(restoreLineup(null, snake)).toEqual({ watching: false, bots: [] });
    const duel = { available: [efficient], minPlayers: 2, maxPlayers: 2 };
    expect(labels(restoreLineup(null, duel).bots)).toEqual([SnakeBotKind.EFFICIENT]);
  });

  it("drops bots the game no longer has", () => {
    const lineup = restoreLineup(
      { watching: false, bots: [random, careful] },
      { ...snake, available: [careful] },
    );
    expect(labels(lineup.bots)).toEqual([SnakeBotKind.CAREFUL]);
  });

  it("keeps no more players than the game takes", () => {
    const lineup = restoreLineup({ watching: false, bots: [efficient, random, careful, careful] }, snake);
    expect(lineup.bots).toHaveLength(3);
  });

  it("falls back to the default when what is left cannot play", () => {
    const watchingNobody = restoreLineup(
      { watching: true, bots: [random] },
      { ...snake, available: [careful] },
    );
    expect(watchingNobody).toEqual({ watching: false, bots: [] });
  });
});

describe("the remembered lineup", () => {
  beforeEach(() => {
    localStorage.clear();
    setActivePinia(createPinia());
  });

  it("outlives a restart of the app, per game", async () => {
    usePrefsStore().rememberLineup("snake", { watching: true, bots: [careful, efficient] });
    await Promise.resolve();
    setActivePinia(createPinia());
    const prefs = usePrefsStore();
    const lineup = prefs.lastLineup("snake");
    expect(lineup?.watching).toBe(true);
    expect(labels(lineup?.bots ?? [])).toEqual([SnakeBotKind.CAREFUL, SnakeBotKind.EFFICIENT]);
    expect(prefs.lastLineup("checkers")).toBeNull();
  });
});
