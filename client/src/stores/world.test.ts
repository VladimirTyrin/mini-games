import { create, fromJsonString } from "@bufbuild/protobuf";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { FakeSocket } from "@/net/testing/fake-socket";
import { IdentityKind } from "@/proto/minigames/v2/identity_pb";
import { ClientMessageSchema, ErrorCode, ServerMessageSchema } from "@/proto/minigames/v2/protocol_pb";
import { WorldRole } from "@/proto/minigames/v2/world_pb";

import { setLocale } from "@/i18n";

import { useConnectionStore } from "./connection";
import { useWorldStore } from "./world";

const me = { kind: IdentityKind.GUEST, id: "u_me", displayName: "Sam" };

/** Signed in as a guest; resolves once the session says so (no polling). */
async function signedIn(): Promise<FakeSocket> {
  useWorldStore();
  const connection = useConnectionStore();
  connection.signInAsGuest("Sam");
  const socket = FakeSocket.opened[0];
  const session = connection.session;
  if (!socket || !session) throw new Error("no socket opened");
  const welcomed = new Promise<void>((resolve) => session.events.on("signedIn", () => resolve()));
  socket.accept();
  socket.push(
    create(ServerMessageSchema, {
      requestId: socket.lastRequestId(),
      message: { case: "welcome", value: { identity: me, resumeToken: "resume" } },
    }),
  );
  await welcomed;
  return socket;
}

function sentOf(socket: FakeSocket, kind: string) {
  return socket.sent
    .map((text) => fromJsonString(ClientMessageSchema, text))
    .filter((message) => message.message.case === kind);
}

function lastRequestIdOf(socket: FakeSocket, kind: string): number {
  const found = sentOf(socket, kind).at(-1);
  if (!found) throw new Error(`no ${kind} sent`);
  return found.requestId;
}

function answerJoin(socket: FakeSocket, role: WorldRole): void {
  socket.push(
    create(ServerMessageSchema, {
      requestId: lastRequestIdOf(socket, "joinWorld"),
      message: { case: "worldJoined", value: { role, slot: role === WorldRole.PLAYER ? 3 : undefined } },
    }),
  );
}

async function playing(socket: FakeSocket): Promise<void> {
  const joining = useWorldStore().join(WorldRole.PLAYER);
  answerJoin(socket, WorldRole.PLAYER);
  await joining;
}

describe("world store", () => {
  beforeEach(() => {
    FakeSocket.opened = [];
    vi.stubGlobal("WebSocket", FakeSocket);
    localStorage.clear();
    setActivePinia(createPinia());
  });

  afterEach(() => vi.unstubAllGlobals());

  it("stays out when the answer to a join comes after leaving", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    const joining = world.join(WorldRole.PLAYER);
    expect(world.phase).toBe("joining");
    void world.leave();
    expect(world.phase).toBe("outside");

    answerJoin(socket, WorldRole.PLAYER);
    await joining;
    expect(world.phase).toBe("outside");
    expect(sentOf(socket, "leaveWorld")).toHaveLength(1);
  });

  it("asks to respawn once however often the button is pressed", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    const first = world.respawn();
    void world.respawn();
    expect(sentOf(socket, "respawn")).toHaveLength(1);
    expect(world.respawning).toBe(true);
    socket.push(
      create(ServerMessageSchema, {
        requestId: lastRequestIdOf(socket, "respawn"),
        message: { case: "ack", value: {} },
      }),
    );
    await first;
    expect(world.respawning).toBe(false);
  });

  it("goes back to the world's page when the server refuses to take it back", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    await playing(socket);
    const rejoining = world.join(WorldRole.PLAYER);
    socket.push(
      create(ServerMessageSchema, {
        requestId: lastRequestIdOf(socket, "joinWorld"),
        message: { case: "error", value: { code: ErrorCode.WORLD_FULL } },
      }),
    );
    await rejoining;
    expect(world.phase).toBe("outside");
  });

  it("keeps its place when the connection drops while asking to be taken back", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    await playing(socket);
    const rejoining = world.join(WorldRole.PLAYER);
    socket.close();
    await rejoining;
    expect(world.phase).toBe("player");
  });

  it("stops following a player whose slot someone else takes", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    const joining = world.join(WorldRole.SPECTATOR);
    answerJoin(socket, WorldRole.SPECTATOR);
    await joining;
    const roster = (id: string) =>
      create(ServerMessageSchema, {
        message: {
          case: "worldRoster",
          value: {
            players: [{ slot: 4, who: { case: "person", value: { ...me, id } }, inPlay: true }],
          },
        },
      });
    socket.push(roster("u_ada"));
    world.follow({ kind: "follow", slot: 4 });
    socket.push(roster("u_ada"));
    expect(world.camera).toEqual({ kind: "follow", slot: 4 });
    socket.push(roster("u_bob"));
    expect(world.camera).toEqual({ kind: "leader" });
  });

  it("names a bot the same in every language", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    socket.push(
      create(ServerMessageSchema, {
        message: {
          case: "worldRoster",
          value: { players: [{ slot: 2, who: { case: "botName", value: 12 }, inPlay: true }] },
        },
      }),
    );
    setLocale("ru");
    const russian = world.nameOf(2);
    setLocale("en");
    expect(world.nameOf(2)).toBe(russian);
    expect(russian).toBe("Gloop");
  });

  it("asks to join again when the frames stop while connected", async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "Date"] });
    try {
      const socket = await signedIn();
      const world = useWorldStore();
      const joining = world.join(WorldRole.SPECTATOR);
      answerJoin(socket, WorldRole.SPECTATOR);
      await joining;
      expect(sentOf(socket, "joinWorld")).toHaveLength(1);
      // No frame comes: the server no longer has this device in the world.
      await vi.advanceTimersByTimeAsync(4_000);
      expect(sentOf(socket, "joinWorld")).toHaveLength(2);
    } finally {
      vi.useRealTimers();
    }
  });
});
