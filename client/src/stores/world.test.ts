import { create, fromJsonString } from "@bufbuild/protobuf";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { FakeSocket } from "@/net/testing/fake-socket";
import { IdentityKind } from "@/proto/minigames/v2/identity_pb";
import { ClientMessageSchema, ServerMessageSchema } from "@/proto/minigames/v2/protocol_pb";
import { WorldRole } from "@/proto/minigames/v2/world_pb";

import { useConnectionStore } from "./connection";
import { useWorldStore } from "./world";

const me = { kind: IdentityKind.GUEST, id: "u_me", displayName: "Sam" };

async function signedIn(): Promise<FakeSocket> {
  useWorldStore();
  useConnectionStore().signInAsGuest("Sam");
  const socket = FakeSocket.opened[0];
  if (!socket) throw new Error("no socket opened");
  socket.accept();
  socket.push(
    create(ServerMessageSchema, {
      requestId: socket.lastRequestId(),
      message: { case: "welcome", value: { identity: me, resumeToken: "resume" } },
    }),
  );
  await vi.waitFor(() => expect(useConnectionStore().isSignedIn).toBe(true));
  return socket;
}

/** Client messages of `kind` sent so far. */
function sentOf(socket: FakeSocket, kind: string): number {
  return socket.sent
    .map((text) => fromJsonString(ClientMessageSchema, text))
    .filter((message) => message.message.case === kind).length;
}

function requestIdOf(socket: FakeSocket, kind: string): number {
  const found = socket.sent
    .map((text) => fromJsonString(ClientMessageSchema, text))
    .find((message) => message.message.case === kind);
  if (!found) throw new Error(`no ${kind} sent`);
  return found.requestId;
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

    socket.push(
      create(ServerMessageSchema, {
        requestId: requestIdOf(socket, "joinWorld"),
        message: { case: "worldJoined", value: { role: WorldRole.PLAYER, slot: 3 } },
      }),
    );
    await joining;
    expect(world.phase).toBe("outside");
    expect(sentOf(socket, "leaveWorld")).toBe(1);
  });

  it("asks to respawn once however often the button is pressed", async () => {
    const socket = await signedIn();
    const world = useWorldStore();
    void world.respawn();
    void world.respawn();
    expect(sentOf(socket, "respawn")).toBe(1);
    expect(world.respawning).toBe(true);
    socket.push(
      create(ServerMessageSchema, {
        requestId: requestIdOf(socket, "respawn"),
        message: { case: "ack", value: {} },
      }),
    );
    await vi.waitFor(() => expect(world.respawning).toBe(false));
  });
});
