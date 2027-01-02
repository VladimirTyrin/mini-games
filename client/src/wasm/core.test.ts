import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { create } from "@bufbuild/protobuf";
import { beforeAll, describe, expect, it } from "vitest";

import { GameCommandSchema } from "@/proto/minigames/v2/game_pb";
import { IdentityKind } from "@/proto/minigames/v2/identity_pb";
import { MatchHeaderSchema } from "@/proto/minigames/v2/match_pb";
import { NumbersMatchHintMode, NumbersMatchRefusal } from "@/proto/minigames/v2/numbers_match_pb";

import { Mirror, botKinds, botVersion, seaBattleFillFleet, seaBattleFleetDraftHints } from "./core";
import { initSync } from "./pkg/mg_wasm";

/** The real rules, compiled to WASM, as the page runs them. */
beforeAll(() => {
  initSync({ module: readFileSync(resolve(__dirname, "pkg/mg_wasm_bg.wasm")) });
});

function numbersMatch(): Mirror {
  return Mirror.forHeader(
    create(MatchHeaderSchema, {
      matchId: "m",
      settings: {
        game: { case: "numbersMatch", value: { refills: 5, hintMode: NumbersMatchHintMode.LIMITED } },
      },
      seats: [{ slot: 0, player: { kind: IdentityKind.GUEST, id: "me", displayName: "Me" } }],
    }),
  );
}

const refill = create(GameCommandSchema, {
  game: { case: "numbersMatch", value: { command: { case: "refill", value: {} } } },
});

describe("Mirror", () => {
  it("answers with the rules' own reason why a command would be refused", () => {
    const mirror = numbersMatch();
    const notDealt = { case: "numbersMatch", value: NumbersMatchRefusal.NOT_DEALT_YET };
    try {
      // Nothing is dealt before the authority's first frame.
      expect(mirror.refusalOf(0, refill)?.reason).toEqual(notDealt);
      const preview = mirror.preview(0, refill);
      expect(preview.kind === "refused" && preview.refusal.reason).toEqual(notDealt);
    } finally {
      mirror.free();
    }
  });
});

describe("botVersion", () => {
  it("is known for every bot", () => {
    const versions = botKinds("snake").map((kind) => botVersion("snake", kind));
    expect(versions).toHaveLength(5);
    expect(versions.every((version) => version > 0)).toBe(true);
  });
});

describe("seaBattleFleetDraftHints", () => {
  it("lights the cells the fleet's rules leave open", () => {
    const empty = seaBattleFleetDraftHints([]);
    expect(empty.open).toHaveLength(100);
    expect(empty.roomForTheRest).toBe(true);
    expect(empty.shipsToPlace.map((ship) => ship.length)).toEqual([4, 3, 3, 2, 2, 2, 1, 1, 1, 1]);

    // The whole fleet but a two-decker, with two lone decks too many: no room for a sixth.
    const cells: [number, number][] = [
      [1, 0],
      [2, 0],
      [6, 0],
      [0, 2],
      [1, 2],
      [2, 2],
      [4, 2],
      [5, 2],
      [7, 2],
      [9, 2],
      [3, 4],
      [4, 4],
      [5, 4],
      [6, 4],
      [9, 4],
      [2, 6],
      [3, 6],
      [4, 6],
      [8, 7],
    ];
    const hints = seaBattleFleetDraftHints(cells.map(([x, y]) => ({ x, y })));
    const open = hints.open.map((cell) => `${cell.x},${cell.y}`);
    expect(open).not.toContain("4,9");
    expect(open).toContain("8,8");
  });
});

describe("seaBattleFillFleet", () => {
  it("keeps the decks on the sea and places the rest", () => {
    const ships = seaBattleFillFleet([
      { x: 0, y: 0 },
      { x: 1, y: 0 },
    ]);
    expect(ships?.map((ship) => ship.length).sort()).toEqual([1, 1, 1, 1, 2, 2, 2, 3, 3, 4]);
    expect(ships).toContainEqual(
      expect.objectContaining({ bow: expect.objectContaining({ x: 0, y: 0 }), length: 2 }),
    );
    // A bent ship breaks the rules: nothing to fill in.
    expect(
      seaBattleFillFleet([
        { x: 0, y: 0 },
        { x: 1, y: 0 },
        { x: 1, y: 1 },
      ]),
    ).toBeNull();
  });
});
