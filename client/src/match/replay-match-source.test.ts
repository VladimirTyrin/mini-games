import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { create, toBinary } from "@bufbuild/protobuf";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";

import { GameCommandSchema } from "@/proto/minigames/v2/game_pb";
import { IdentityKind } from "@/proto/minigames/v2/identity_pb";
import { MatchHeaderSchema } from "@/proto/minigames/v2/match_pb";
import { NumbersMatchHintMode } from "@/proto/minigames/v2/numbers_match_pb";
import { YatzyDiceMode } from "@/proto/minigames/v2/yatzy_pb";
import { initSync, LocalHost } from "@/wasm/pkg/mg_wasm";

import { MatchController } from "./match-controller";
import { ReplayMatchSource } from "./replay-match-source";

beforeAll(() => {
  initSync({ module: readFileSync(resolve(__dirname, "../wasm/pkg/mg_wasm_bg.wasm")) });
});

function recordedReplay(): Uint8Array {
  const header = create(MatchHeaderSchema, {
    matchId: "m",
    settings: {
      game: { case: "numbersMatch", value: { refills: 5, hintMode: NumbersMatchHintMode.LIMITED } },
    },
    seats: [{ slot: 0, player: { kind: IdentityKind.GUEST, id: "me", displayName: "Me" } }],
  });
  const host = new LocalHost(toBinary(MatchHeaderSchema, header), 1, 2);
  try {
    host.sealFrame();
    return host.replayFile();
  } finally {
    host.free();
  }
}

/** Yatzy in the app: the dice thrown twice in a row. */
function replayOfTwoThrows(): Uint8Array {
  const header = create(MatchHeaderSchema, {
    matchId: "m",
    settings: { game: { case: "yatzy", value: { diceMode: YatzyDiceMode.THROW_HERE } } },
    seats: [{ slot: 0, player: { kind: IdentityKind.GUEST, id: "me", displayName: "Me" } }],
  });
  const host = new LocalHost(toBinary(MatchHeaderSchema, header), 1, 2);
  const throwAll = create(GameCommandSchema, {
    game: {
      case: "yatzy",
      value: { command: { case: "throw", value: { places: [0, 1, 2, 3, 4] } } },
    },
  });
  try {
    for (let turn = 0; turn < 2; turn++) {
      expect(host.submit(0, toBinary(GameCommandSchema, throwAll))).toBeUndefined();
      host.sealFrame();
    }
    return host.replayFile();
  } finally {
    host.free();
  }
}

describe("ReplayMatchSource", () => {
  afterEach(() => vi.useRealTimers());

  it("hands its file to a board that reads ahead in it", async () => {
    const bytes = recordedReplay();

    await expect(new ReplayMatchSource(bytes).replayFile()).resolves.toEqual(bytes);
  });

  it("shows the next throw only once the dice of the last one lie, at any speed", () => {
    vi.useFakeTimers();
    const source = new ReplayMatchSource(replayOfTwoThrows());
    const controller = new MatchController(source);
    const throwsShown = () => {
      const game = controller.current.value?.view.game;
      return game?.case === "yatzy" ? game.value.throwCount : null;
    };
    // The core lets 1,250 ms pass after a throw.
    for (const [speed, stillRolling] of [
      [100, 1_000],
      [400, 250],
    ] as const) {
      source.setSpeed(speed);
      source.restart();
      while (throwsShown() === 0) vi.advanceTimersByTime(10);
      vi.advanceTimersByTime(stillRolling);
      expect(throwsShown()).toBe(1);
      vi.advanceTimersByTime(stillRolling);
      expect(throwsShown()).toBe(2);
    }
    controller.dispose();
  });

  it("stops when paused, also after a restart while it was playing", () => {
    vi.useFakeTimers();
    const source = new ReplayMatchSource(replayOfTwoThrows());
    source.start();
    source.restart();
    source.pause();
    vi.advanceTimersByTime(10_000);
    expect(source.current).toBe(0);
  });
});
