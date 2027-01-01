import { equals } from "@bufbuild/protobuf";

import { type BotKind, BotKindSchema } from "@/proto/minigames/v2/game_pb";

/** Who plays a local match: the people on this device (nobody when watching) and the bots. */
export interface LocalLineup {
  readonly watching: boolean;
  /**
   * The names of the others who play on this device beside its owner, as typed (a blank one shows
   * as "Player 2"); only in games people play on one device.
   */
  readonly people: readonly string[];
  readonly bots: readonly BotKind[];
}

export interface LineupLimits {
  readonly available: readonly BotKind[];
  readonly minPlayers: number;
  readonly maxPlayers: number;
}

/** The person alone, or against the first bot when the game needs two. */
export function defaultLineup(limits: LineupLimits): LocalLineup {
  const first = limits.available[0];
  return { watching: false, people: [], bots: first && limits.minPlayers > 1 ? [first] : [] };
}

/**
 * A remembered lineup made to fit the game as it is now: bots the game no longer has are dropped,
 * extra ones past its player limit too, and a lineup that still cannot play gives way to the
 * default.
 */
export function restoreLineup(saved: LocalLineup | null, limits: LineupLimits): LocalLineup {
  if (!saved) return defaultLineup(limits);
  const people = saved.people.slice(0, limits.maxPlayers - 1);
  const peopleSeats = saved.watching ? 0 : 1 + people.length;
  const bots = saved.bots
    .map((bot) => limits.available.find((kind) => equals(BotKindSchema, kind, bot)))
    .filter((bot): bot is BotKind => bot !== undefined)
    .slice(0, Math.max(0, limits.maxPlayers - peopleSeats));
  const players = peopleSeats + bots.length;
  const playable = players >= limits.minPlayers && players > 0 && (!saved.watching || bots.length > 0);
  return playable ? { watching: saved.watching, people, bots } : defaultLineup(limits);
}
