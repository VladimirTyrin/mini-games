import { fromBinary } from "@bufbuild/protobuf";
import { defineStore } from "pinia";
import { computed, markRaw, ref, shallowRef, watch } from "vue";

import { t } from "@/i18n";
import { AmoebaeLife, type AmoebaeSelf, AmoebaeSnapshotSchema } from "@/proto/minigames/v2/amoebae_pb";
import {
  type WorldJoined,
  type WorldPlayer,
  WorldRole,
  type WorldSummary,
} from "@/proto/minigames/v2/world_pb";
import { SnapshotBuffer } from "@/worlds/amoebae/snapshot-buffer";

import { useConnectionStore } from "./connection";
import { useToastStore } from "./toasts";
import { errorMessage } from "@/util/error-message";

/** Where this device stands in the world. */
export type WorldPhase = "outside" | "joining" | "player" | "spectator";

/** What a spectator's camera does; a free camera is moved on the screen itself. */
export type SpectatorCamera = { kind: "leader" } | { kind: "follow"; slot: number } | { kind: "free" };

const DEFAULT_TICK_MS = 40;

/** The Amoebae world: membership, the roster, and the snapshots the screen draws from. */
export const useWorldStore = defineStore("world", () => {
  const connection = useConnectionStore();
  const toasts = useToastStore();

  const phase = ref<WorldPhase>("outside");
  const joined = shallowRef<WorldJoined | null>(null);
  const roster = shallowRef<WorldPlayer[]>([]);
  const spectators = ref(0);
  const summary = shallowRef<WorldSummary | null>(null);
  /** The slot of whoever ate the player, while the death screen shows. */
  const eatenBy = ref<number | null>(null);
  const own = shallowRef<AmoebaeSelf | null>(null);
  /** The heaviest this device was since it entered the world. */
  const best = ref(0);
  const camera = shallowRef<SpectatorCamera>({ kind: "leader" });
  /** Not reactive: the canvas reads it every frame. */
  const buffer = markRaw(new SnapshotBuffer(DEFAULT_TICK_MS));

  const tickMs = computed(() => 1000 / (joined.value?.ticksPerSecond || 25));
  const isDead = computed(() => phase.value === "player" && own.value?.life === AmoebaeLife.DEAD);
  const isProtected = computed(() => own.value?.life === AmoebaeLife.PROTECTED);
  const bySlot = computed(() => new Map(roster.value.map((player) => [player.slot, player])));

  function nameOf(slot: number): string {
    const player = bySlot.value.get(slot);
    if (player?.who.case === "person") return player.who.value.displayName;
    if (player?.who.case === "botName")
      return t.amoebae.botNames[player.who.value] ?? t.amoebae.unknownPlayer;
    return t.amoebae.unknownPlayer;
  }

  function accept(next: WorldJoined): void {
    joined.value = next;
    phase.value = next.role === WorldRole.PLAYER ? "player" : "spectator";
    if (next.role === WorldRole.SPECTATOR) camera.value = { kind: "leader" };
  }

  function reset(): void {
    phase.value = "outside";
    joined.value = null;
    roster.value = [];
    own.value = null;
    eatenBy.value = null;
    best.value = 0;
    buffer.clear();
  }

  let detach: (() => void)[] = [];
  watch(
    () => connection.session,
    (session) => {
      for (const off of detach) off();
      detach = [];
      if (!session) {
        reset();
        return;
      }
      detach.push(
        session.events.on("worldSummary", (next) => (summary.value = next)),
        session.events.on("worldJoined", (next) => {
          if (phase.value !== "outside") accept(next);
        }),
        session.events.on("worldRoster", (next) => {
          roster.value = next.players;
          spectators.value = next.spectators;
        }),
        session.events.on("worldDied", (died) => (eatenBy.value = died.eatenBySlot)),
        session.events.on("worldSnapshot", (bytes) => {
          if (phase.value === "outside") return;
          let snapshot;
          try {
            snapshot = fromBinary(AmoebaeSnapshotSchema, bytes);
          } catch {
            return;
          }
          buffer.push(snapshot, performance.now());
          own.value = snapshot.own ?? null;
          if (snapshot.own && snapshot.own.mass > best.value) best.value = snapshot.own.mass;
          if (snapshot.own && snapshot.own.life !== AmoebaeLife.DEAD) eatenBy.value = null;
        }),
        session.events.on("signedIn", () => {
          // Back after a lost connection: the server kept the cell for a while; asking again
          // gets it back, or a new one if it is gone.
          const role =
            phase.value === "player"
              ? WorldRole.PLAYER
              : phase.value === "spectator"
                ? WorldRole.SPECTATOR
                : null;
          if (role !== null) void join(role);
        }),
      );
    },
    { immediate: true },
  );

  async function join(role: WorldRole): Promise<void> {
    const wasOutside = phase.value === "outside";
    if (wasOutside) phase.value = "joining";
    try {
      const reply = await connection.requireSession().request({ case: "joinWorld", value: { role } });
      if (reply.case === "worldJoined") accept(reply.value);
    } catch (error) {
      if (wasOutside) phase.value = "outside";
      toasts.show(errorMessage(error));
    }
  }

  async function leave(): Promise<void> {
    if (phase.value === "outside") return;
    reset();
    await connection.session?.request({ case: "leaveWorld", value: {} }).catch(() => undefined);
  }

  function steer(targetX: number, targetY: number, split: boolean, eject: boolean): void {
    if (phase.value !== "player") return;
    connection.session?.send({
      case: "worldInput",
      value: { targetX: Math.round(targetX), targetY: Math.round(targetY), split, eject },
    });
  }

  async function respawn(): Promise<void> {
    eatenBy.value = null;
    await connection.session
      ?.request({ case: "respawn", value: {} })
      .catch((error) => toasts.show(errorMessage(error)));
  }

  function follow(next: SpectatorCamera): void {
    camera.value = next;
    if (next.kind === "free") return;
    // A slot nobody holds falls back to the leader on the server.
    const slot = next.kind === "follow" ? next.slot : 0xffff_ffff;
    connection.session?.send({
      case: "setWorldCamera",
      value: { camera: { case: "followSlot", value: slot } },
    });
  }

  /** A free camera's square, sent as the spectator pans and zooms. */
  function moveFreeCamera(centerX: number, centerY: number, halfSide: number): void {
    camera.value = { kind: "free" };
    connection.session?.send({
      case: "setWorldCamera",
      value: {
        camera: {
          case: "free",
          value: {
            centerX: Math.round(centerX),
            centerY: Math.round(centerY),
            halfSide: Math.round(halfSide),
          },
        },
      },
    });
  }

  return {
    phase,
    joined,
    roster,
    spectators,
    summary,
    eatenBy,
    own,
    best,
    camera,
    buffer,
    tickMs,
    isDead,
    isProtected,
    bySlot,
    nameOf,
    join,
    leave,
    steer,
    respawn,
    follow,
    moveFreeCamera,
  };
});
