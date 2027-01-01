import type { MessageInitShape } from "@bufbuild/protobuf";

import type {
  GameCommandSchema,
  GameSeatSecret,
  GameSecretCommandSchema,
} from "@/proto/minigames/v2/game_pb";
import type {
  MatchCatchUp,
  MatchHeader,
  MatchPause,
  MatchResult,
  TickFrame,
} from "@/proto/minigames/v2/match_pb";

export type GameCommandInit = MessageInitShape<typeof GameCommandSchema>;
export type GameSecretCommandInit = MessageInitShape<typeof GameSecretCommandSchema>;

export interface MatchSourceEvents {
  frame: TickFrame;
  /** Full history; replaces everything applied so far. */
  catchUp: MatchCatchUp;
  /** Every seat the match now waits for; replaces the previous list. */
  paused: MatchPause[];
  resumed: { countdownMs: number };
  /** `null`: the authority aborted the match (no result, no replay). */
  ended: MatchResult | null;
  /** Local matches only: a bot at the table needs a download that failed, so nothing will start. */
  botDownloadFailed: null;
  /** Replays only: frames now come this many times as fast as the game's own tick. */
  rate: number;
  /** What this seat may see of the game's secret (its own fleet), whenever it changes. */
  seatSecret: GameSeatSecret;
  /** A seat's secret for spectators, in games that show it to them (Sea Battle's fleets). */
  spectatorSecret: { readonly slot: number; readonly secret: GameSeatSecret };
}

export type MatchSourceKind =
  /** Server authority. */
  | "online"
  /** In-browser authority (no other humans). */
  | "local"
  /** Pre-recorded frames. */
  | "replay";

/**
 * Where lockstep frames come from. The match screen only talks to this interface, so online,
 * offline and replay playback share one code path.
 */
export interface MatchSource {
  readonly kind: MatchSourceKind;
  readonly header: MatchHeader;
  /** Seat of this client; `null` for observers, replays and people sharing this device. */
  readonly mySlot: number | null;
  /**
   * Every seat played from this device: one's own, several when people pass one phone round, none
   * for observers and replays.
   */
  readonly seatsHere: readonly number[];
  on<K extends keyof MatchSourceEvents>(
    event: K,
    handler: (payload: MatchSourceEvents[K]) => void,
  ): () => void;
  /** Starts delivering events; call after subscribing. */
  start(): void;
  /**
   * Rejects with `CommandRejectedError` when the authority refuses the command. `slot`: whose
   * command it is when several seats are played here (one of `seatsHere`); one's own otherwise.
   */
  submit(command: GameCommandInit, slot?: number): Promise<void>;
  /**
   * A private command (a fleet): only the authority sees it. Rejects with
   * `CommandRejectedError` when the authority refuses it.
   */
  submitSecret(command: GameSecretCommandInit): Promise<void>;
  requestCatchUp(): void;
  /** Replays only: at normal speed the frame just shown (dice rolling) plays out this long. */
  holdNextFrame?(ms: number): void;
  voteDrop(slot: number): Promise<void>;
  leave(): void;
  /** Encoded ReplayFile, when available. */
  replayFile(): Promise<Uint8Array | null>;
}
