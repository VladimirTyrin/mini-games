/** A bot that plays by a neural network: TicTacToe's `intuition`, Snake's `neural`. */
export type BotNetwork = "intuition" | "neural";

/** Messages between the page and the local-authority worker (binary protobuf payloads). */
export type ToWorker =
  | {
      type: "start";
      header: Uint8Array;
      seedHigh: number;
      seedLow: number;
      /** Seats whose secrets a spectator is shown; 0 when the person here plays. */
      watchedSeats: number;
      /** Of the bots at the table: each network is a download of its own. */
      botNetworks: BotNetwork[];
    }
  | { type: "submit"; requestId: number; slot: number; command: Uint8Array }
  | { type: "submitSecret"; requestId: number; slot: number; command: Uint8Array }
  | { type: "pause" }
  | { type: "resume" }
  | { type: "replay"; requestId: number }
  | { type: "stop" };

export type FromWorker =
  | { type: "frame"; frame: Uint8Array }
  | { type: "accepted"; requestId: number }
  /** Encoded `GameSeatSecret` of the player's seat. */
  | { type: "seatSecret"; secret: Uint8Array }
  /** Encoded `GameSeatSecret` of `slot`, for a spectator (games that show them). */
  | { type: "spectatorSecret"; slot: number; secret: Uint8Array }
  /** Encoded `Refusal`: why the rules (or a paused match) refused the command. */
  | { type: "rejected"; requestId: number; refusal: Uint8Array }
  | { type: "replay"; requestId: number; replay: Uint8Array | null }
  | { type: "ended" }
  /** The network of a bot at the table did not download; the match cannot start. */
  | { type: "botDownloadFailed"; message: string }
  | { type: "failed"; message: string };
