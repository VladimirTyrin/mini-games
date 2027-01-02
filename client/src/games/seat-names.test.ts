import { create } from "@bufbuild/protobuf";
import { describe, expect, it } from "vitest";

import { IdentityKind } from "@/proto/minigames/v2/identity_pb";
import { MatchHeaderSchema } from "@/proto/minigames/v2/match_pb";
import { SnakeBotKind } from "@/proto/minigames/v2/snake_pb";

import { botVersions, matchSeatNames } from "./seat-names";

describe("botVersions", () => {
  const seat = (slot: number, kind: SnakeBotKind, botVersion?: number) => ({
    slot,
    botKind: { game: { case: "snake" as const, value: kind } },
    botVersion,
  });
  const versionsOf = (seats: ReturnType<typeof seat>[]) =>
    botVersions(
      create(MatchHeaderSchema, { settings: { game: { case: "snake", value: {} } }, seats: [{}, ...seats] }),
    );

  it("names every make of bot at the table once, and no person", () => {
    const seats = [
      seat(1, SnakeBotKind.NEURAL, 2),
      seat(2, SnakeBotKind.STRONG, 1),
      seat(3, SnakeBotKind.NEURAL, 2),
    ];
    expect(versionsOf(seats)).toEqual(["Neural bot\u00a0v2", "Strong bot\u00a0v1"]);
  });

  it("says nothing of bots in replays from before versions", () => {
    expect(versionsOf([seat(1, SnakeBotKind.NEURAL)])).toEqual([]);
  });
});

describe("matchSeatNames", () => {
  it("names bots by their level and their number among the bots, people by their name", () => {
    const bot = (slot: number, kind: SnakeBotKind) => ({
      slot,
      player: { kind: IdentityKind.BUILT_IN_BOT, id: `bot-${slot}`, displayName: `Bot ${slot}` },
      botKind: { game: { case: "snake" as const, value: kind } },
    });
    const header = create(MatchHeaderSchema, {
      settings: { game: { case: "snake", value: {} } },
      seats: [
        { slot: 0, player: { kind: IdentityKind.GUEST, id: "me", displayName: "Alice" } },
        bot(1, SnakeBotKind.EFFICIENT),
        bot(2, SnakeBotKind.CAREFUL),
      ],
    });

    expect(matchSeatNames(header)).toEqual(["Alice", "Efficient bot 1", "Careful bot 2"]);
  });
});
