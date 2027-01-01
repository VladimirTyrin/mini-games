import { shallowRef } from "vue";

import { storage } from "@/platform/storage";
import type { YatzyDiceMode } from "@/proto/minigames/v2/yatzy_pb";

const KEY = "mini-games.yatzy.best.v1";

/** The last game played alone to the end on this device, for the result to tell. */
export interface RecordedGame {
  /** Unique per match, so a result shown again is not a new record. */
  readonly key: string;
  readonly total: number;
  /** The best before this game; `null` for the first one. */
  readonly bestBefore: number | null;
}

/** Set by `recordGame`; the result reads it while the match it names is on screen. */
export const lastGame = shallowRef<RecordedGame | null>(null);

type Bests = Partial<Record<YatzyDiceMode, number>>;

function load(): Bests {
  try {
    const raw = storage.get(KEY);
    return raw ? (JSON.parse(raw) as Bests) : {};
  } catch {
    return {};
  }
}

/** The best total alone on this device: apart for each mode, as only one deals the dice itself. */
export function bestAlone(mode: YatzyDiceMode): number | null {
  return load()[mode] ?? null;
}

export function recordGame(mode: YatzyDiceMode, key: string, total: number): void {
  if (lastGame.value?.key === key) return;
  const bestBefore = bestAlone(mode);
  if (bestBefore === null || total > bestBefore)
    storage.set(KEY, JSON.stringify({ ...load(), [mode]: total }));
  lastGame.value = { key, total, bestBefore };
}
