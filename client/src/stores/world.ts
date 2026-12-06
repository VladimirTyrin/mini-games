import { fromBinary } from "@bufbuild/protobuf";
import { defineStore } from "pinia";
import { computed, markRaw, ref, shallowRef, watch } from "vue";

import { t } from "@/i18n";
import { AmoebaeLife, type AmoebaeRules, type AmoebaeSelf } from "@/proto/minigames/v2/amoebae_pb";
import {
  WorldFrameSchema,
  type WorldJoined,
  WorldKind,
  type WorldPlayer,
  type WorldPopulation,
  type WorldStanding,
  WorldRole,
} from "@/proto/minigames/v2/world_pb";
import { BOT_NAMES } from "@/worlds/amoebae/bot-names";
import { SnapshotBuffer } from "@/worlds/amoebae/snapshot-buffer";

import { useConnectionStore } from "./connection";
import { useToastStore } from "./toasts";
import { RequestError } from "@/net/request-error";
import { errorMessage } from "@/util/error-message";

/** Where this device stands in the world. */
export type WorldPhase = "outside" | "joining" | "player" | "spectator";

/** What a spectator's camera does; a free camera is moved on the screen itself. */
export type SpectatorCamera = { kind: "leader" } | { kind: "follow"; slot: number } | { kind: "free" };

const DEFAULT_TICK_MS = 40;
/**
 * Frames come many times a second (every few ticks at the slowest). None for this long while
 * signed in means the server no longer counts this device in the world (it dropped a connection
 * that stopped reading): asking to join again takes the place back, or a new one.
 */
const NO_FRAMES_REJOIN_MS = 3_000;
const WATCH_FRAMES_EVERY_MS = 1_000;

/** The Amoebae world: membership, who plays, the standings, and the snapshots the screen draws from. */
export const useWorldStore = defineStore("world", () => {
  const connection = useConnectionStore();
  const toasts = useToastStore();

  const phase = ref<WorldPhase>("outside");
  const joined = shallowRef<WorldJoined | null>(null);
  /** Who holds each slot: the names and colours of everything drawn. */
  const players = shallowRef<ReadonlyMap<number, WorldPlayer>>(new Map());
  /** The best of the standings, best first: the Online panel. */
  const standings = shallowRef<WorldStanding[]>([]);
  /** How many players are ranked. */
  const playerCount = ref(0);
  const spectators = ref(0);
  /** The player's place in the standings, from 1; 0 for a spectator. */
  const place = ref(0);
  /** How many play in Amoebae; `null` until the server said. */
  const population = shallowRef<WorldPopulation | null>(null);
  /** Who ate the player, named when it happened: the eater may leave or the slot change hands. */
  const eatenBy = ref<string | null>(null);
  const own = shallowRef<AmoebaeSelf | null>(null);
  /** The heaviest this device was since it entered the world. */
  const best = ref(0);
  const camera = shallowRef<SpectatorCamera>({ kind: "leader" });
  /** Not reactive: the canvas reads it every frame. */
  const buffer = markRaw(new SnapshotBuffer(DEFAULT_TICK_MS));
  /** By `Date.now()`; a join counts as a frame, so the watch waits for the first one. */
  let lastFrameAt = 0;
  setInterval(watchFrames, WATCH_FRAMES_EVERY_MS);

  function watchFrames(): void {
    const role =
      phase.value === "player" ? WorldRole.PLAYER : phase.value === "spectator" ? WorldRole.SPECTATOR : null;
    if (role === null || !connection.isSignedIn) return;
    if (Date.now() - lastFrameAt < NO_FRAMES_REJOIN_MS) return;
    lastFrameAt = Date.now();
    void join(role);
  }

  const tickMs = computed(() => 1000 / (joined.value?.ticksPerSecond || 25));
  const rules = computed<AmoebaeRules | null>(() =>
    joined.value?.game.case === "amoebae" ? joined.value.game.value : null,
  );
  const isDead = computed(() => phase.value === "player" && own.value?.life === AmoebaeLife.DEAD);
  const isProtected = computed(() => own.value?.life === AmoebaeLife.PROTECTED);

  /** Whether `before` and `after` are the same player. */
  function sameOccupant(before: WorldPlayer | undefined, after: WorldPlayer | undefined): boolean {
    if (!before || !after) return false;
    if (before.who.case === "person" && after.who.case === "person")
      return before.who.value.id === after.who.value.id;
    if (before.who.case === "botName" && after.who.case === "botName")
      return before.who.value === after.who.value;
    return false;
  }

  function hueOf(slot: number): number | undefined {
    return players.value.get(slot)?.hue;
  }

  /** Puts `next` in place of who plays; a spectator whose player is gone follows the leader. */
  function replacePlayers(next: ReadonlyMap<number, WorldPlayer>): void {
    const followed = camera.value.kind === "follow" ? camera.value.slot : null;
    if (followed !== null && !sameOccupant(players.value.get(followed), next.get(followed))) {
      follow({ kind: "leader" });
    }
    players.value = next;
  }

  function nameOf(slot: number): string {
    const player = players.value.get(slot);
    if (player?.who.case === "person") return player.who.value.displayName;
    if (player?.who.case === "botName") return BOT_NAMES[player.who.value] ?? t.amoebae.unknownPlayer;
    return t.amoebae.unknownPlayer;
  }

  function accept(next: WorldJoined): void {
    joined.value = next;
    lastFrameAt = Date.now();
    // Frames from before (a lost connection) are not to be blended with the new ones.
    buffer.clear();
    phase.value = next.role === WorldRole.PLAYER ? "player" : "spectator";
    if (next.role === WorldRole.SPECTATOR) camera.value = { kind: "leader" };
  }

  function reset(): void {
    phase.value = "outside";
    joined.value = null;
    players.value = new Map();
    standings.value = [];
    playerCount.value = 0;
    place.value = 0;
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
      // Another server (or none): its count is not this one's.
      population.value = null;
      if (!session) {
        reset();
        return;
      }
      detach.push(
        session.events.on("worldSummary", (next) => {
          population.value = next.worlds.find((world) => world.world === WorldKind.AMOEBAE) ?? null;
        }),
        // Who plays: in full on joining, then as changes. Both come in order with the frames, and
        // a full list replaces everything, so a lost connection leaves nothing stale behind.
        session.events.on("worldPlayers", (all) => {
          if (phase.value === "outside") return;
          replacePlayers(new Map(all.players.map((player) => [player.slot, player])));
        }),
        session.events.on("worldPlayersChanged", (changed) => {
          if (phase.value === "outside") return;
          const next = new Map(players.value);
          for (const slot of changed.left) next.delete(slot);
          for (const player of changed.joined) next.set(player.slot, player);
          replacePlayers(next);
        }),
        session.events.on("worldStandings", (next) => {
          standings.value = next.top;
          playerCount.value = next.players;
          spectators.value = next.spectators;
        }),
        session.events.on("worldPlayerOut", (out) => {
          if (out.game.case === "amoebae") eatenBy.value = nameOf(out.game.value.eaterSlot);
        }),
        session.events.on("worldSnapshot", (bytes) => {
          if (phase.value === "outside") return;
          let frame;
          try {
            frame = fromBinary(WorldFrameSchema, bytes);
          } catch {
            return;
          }
          if (frame.game.case !== "amoebae") return;
          const snapshot = frame.game.value;
          buffer.push({ tick: frame.tick, snapshot }, performance.now());
          lastFrameAt = Date.now();
          place.value = frame.place;
          own.value = snapshot.own ?? null;
          if (snapshot.own && snapshot.own.mass > best.value) best.value = snapshot.own.mass;
          if (snapshot.own && snapshot.own.life !== AmoebaeLife.DEAD) eatenBy.value = null;
        }),
        session.events.on("signedIn", () => {
          // Asked anew on every connection, for the home screen.
          session.send({ case: "watchWorldSummary", value: {} });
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

  /** Bumped by every leave: a join answered after it must not put the player back in. */
  let membership = 0;

  async function join(role: WorldRole): Promise<void> {
    const wasOutside = phase.value === "outside";
    if (wasOutside) phase.value = "joining";
    const asked = membership;
    try {
      const reply = await connection
        .requireSession()
        .request({ case: "joinWorld", value: { world: WorldKind.AMOEBAE, role } });
      if (asked !== membership) return;
      if (reply.case === "worldJoined") accept(reply.value);
    } catch (error) {
      if (asked !== membership) return;
      // The server refused to take it back in its role (the world filled while this device was
      // away, say): back to the world's page rather than a frozen field. A refused switch of
      // roles keeps the role it has; a lost connection keeps everything for the next sign-in.
      const current = phase.value === "player" ? WorldRole.PLAYER : WorldRole.SPECTATOR;
      const refused = error instanceof RequestError && error.failure === "refused";
      if (wasOutside || (refused && role === current)) reset();
      toasts.show(errorMessage(error));
    }
  }

  async function leave(): Promise<void> {
    if (phase.value === "outside") return;
    membership += 1;
    reset();
    // The server handles it after any join sent before, so a join still on its way is undone.
    await connection.session?.request({ case: "leaveWorld", value: {} }).catch(() => undefined);
  }

  /** `target` null: the pieces keep going where they were (a press with no pointer on the field). */
  function steer(target: { x: number; y: number } | null, split: boolean, eject: boolean): void {
    if (phase.value !== "player") return;
    const aim = target ? { x: Math.round(target.x), y: Math.round(target.y) } : undefined;
    connection.session?.send({
      case: "worldInput",
      value: { game: { case: "amoebae", value: { target: aim, split, eject } } },
    });
  }

  /** A respawn on its way: the button waits for it instead of asking twice. */
  const respawning = ref(false);

  async function respawn(): Promise<void> {
    if (respawning.value) return;
    respawning.value = true;
    try {
      await connection.session?.request({ case: "respawn", value: {} });
      eatenBy.value = null;
    } catch (error) {
      toasts.show(errorMessage(error));
    } finally {
      respawning.value = false;
    }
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
    players,
    standings,
    playerCount,
    spectators,
    place,
    population,
    rules,
    eatenBy,
    own,
    best,
    camera,
    buffer,
    tickMs,
    isDead,
    isProtected,
    respawning,
    nameOf,
    hueOf,
    join,
    leave,
    steer,
    respawn,
    follow,
    moveFreeCamera,
  };
});
