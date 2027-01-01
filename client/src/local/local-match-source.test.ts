import { create, type MessageInitShape } from "@bufbuild/protobuf";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { BotKindSchema } from "@/proto/minigames/v2/game_pb";
import { MatchHeaderSchema } from "@/proto/minigames/v2/match_pb";
import { SnakeBotKind } from "@/proto/minigames/v2/snake_pb";
import { TicTacToeBotKind } from "@/proto/minigames/v2/tictactoe_pb";

import { LocalMatchSource } from "./local-match-source";
import type { BotNetwork, FromWorker, ToWorker } from "./worker-protocol";

/** Records what the source posts; the test plays the worker. */
class FakeWorker {
  static last: FakeWorker | null = null;
  readonly posted: ToWorker["type"][] = [];
  botNetworks: readonly BotNetwork[] | null = null;
  /** Whose the submitted commands were. */
  readonly submittedBy: number[] = [];
  onmessage: ((event: { data: FromWorker }) => void) | null = null;
  onerror: ((event: { message: string; preventDefault(): void }) => void) | null = null;
  constructor() {
    FakeWorker.last = this;
  }
  postMessage(message: ToWorker): void {
    this.posted.push(message.type);
    if (message.type === "submit") this.submittedBy.push(message.slot);
    if (message.type === "start") this.botNetworks = message.botNetworks;
  }
  reply(message: FromWorker): void {
    this.onmessage?.({ data: message });
  }
}

function source(seatsHere: readonly number[] = [0]): { match: LocalMatchSource; worker: FakeWorker } {
  const match = new LocalMatchSource(create(MatchHeaderSchema, { matchId: "local" }), seatsHere);
  const worker = FakeWorker.last;
  if (!worker) throw new Error("no worker");
  return { match, worker };
}

describe("LocalMatchSource", () => {
  beforeEach(() => {
    vi.stubGlobal("Worker", FakeWorker);
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("resumes at once, with no countdown", () => {
    const { match, worker } = source();
    const countdowns: number[] = [];
    match.on("resumed", ({ countdownMs }) => countdowns.push(countdownMs));

    match.setPaused("hidden", true);
    match.setPaused("hidden", false);

    expect(worker.posted).toEqual(["pause", "resume"]);
    expect(countdowns).toEqual([0]);
  });

  it("stays paused by the player when the app comes back from the background", () => {
    const { match, worker } = source();

    match.setPaused("player", true);
    match.setPaused("hidden", true);
    match.setPaused("hidden", false);
    expect(worker.posted).toEqual(["pause"]);

    match.setPaused("player", false);
    expect(worker.posted).toEqual(["pause", "resume"]);
  });

  it("plays each seat of a shared device in its own name, and no other seat", async () => {
    const { match, worker } = source([0, 1]);
    match.start();
    const undo = { game: { case: "yatzy", value: { command: { case: "undo", value: {} } } } } as const;

    void match.submit(undo, 1);
    void match.submit(undo, 0);

    expect(worker.submittedBy).toEqual([1, 0]);
    await expect(match.submit(undo, 2)).rejects.toThrow();
    // Nobody named: with two people here it is nobody's own.
    await expect(match.submit(undo)).rejects.toThrow();
  });

  it("takes no commands while paused", async () => {
    const { match, worker } = source();
    match.start();
    const turn = {
      game: { case: "snake", value: { command: { case: "turn", value: { direction: 1 } } } },
    } as const;

    match.setPaused("player", true);
    await expect(match.submit(turn)).rejects.toThrow("the game is paused");
    match.setPaused("player", false);
    void match.submit(turn);

    expect(worker.posted).toEqual(["start", "pause", "resume", "submit"]);
  });

  it("announces a resume without a countdown, so the board stops holding its input", () => {
    const { match } = source();
    const countdowns: number[] = [];
    match.on("resumed", ({ countdownMs }) => countdowns.push(countdownMs));

    match.setPaused("player", true);
    match.setPaused("player", false);

    expect(countdowns).toEqual([0]);
  });

  it("watching bots, takes no commands and passes on the seats' secrets it is shown", async () => {
    const match = new LocalMatchSource(create(MatchHeaderSchema, { matchId: "local", seats: [{}, {}] }), []);
    const worker = FakeWorker.last;
    if (!worker) throw new Error("no worker");
    const shown: number[] = [];
    match.on("spectatorSecret", ({ slot }) => shown.push(slot));
    match.start();

    await expect(match.submit({ game: { case: "snake", value: {} } })).rejects.toThrow("you are watching");
    worker.reply({ type: "spectatorSecret", slot: 1, secret: new Uint8Array() });

    expect(worker.posted).toEqual(["start"]);
    expect(shown).toEqual([1]);
  });

  it("settles what waits on a worker that broke down", async () => {
    const { match, worker } = source();
    const ended: unknown[] = [];
    match.on("ended", (result) => ended.push(result));
    const replay = match.replayFile();

    worker.onerror?.({ message: "worker script failed", preventDefault: () => undefined });

    await expect(replay).rejects.toThrow("worker script failed");
    expect(ended).toEqual([null]);
  });

  it("asks for a bot's network only when the bot is at the table, and once", () => {
    type Bot = NonNullable<MessageInitShape<typeof BotKindSchema>["game"]>;
    const starting = (...bots: Bot[]): readonly BotNetwork[] | null | undefined => {
      const header = create(MatchHeaderSchema, {
        seats: [{}, ...bots.map((game) => ({ botKind: { game } }))],
      });
      new LocalMatchSource(header, [0]).start();
      return FakeWorker.last?.botNetworks;
    };

    expect(starting({ case: "tictactoe", value: TicTacToeBotKind.STRONG })).toEqual([]);
    expect(starting({ case: "tictactoe", value: TicTacToeBotKind.INTUITION })).toEqual(["intuition"]);
    expect(starting({ case: "snake", value: SnakeBotKind.STRONG })).toEqual([]);
    const neural: Bot = { case: "snake", value: SnakeBotKind.NEURAL };
    expect(starting(neural, neural)).toEqual(["neural"]);
  });

  it("says that a bot did not download", () => {
    const { match, worker } = source();
    const failures: unknown[] = [];
    match.on("botDownloadFailed", (failure) => failures.push(failure));

    worker.reply({ type: "botDownloadFailed", message: "offline" });

    expect(failures).toHaveLength(1);
  });

  it("ends the match as aborted when the authority fails, instead of leaving an empty board", () => {
    const { match, worker } = source();
    const ended: unknown[] = [];
    match.on("ended", (result) => ended.push(result));

    worker.reply({ type: "failed", message: "wasm did not load" });

    expect(ended).toEqual([null]);
  });
});
