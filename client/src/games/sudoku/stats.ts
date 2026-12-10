import { shallowRef } from "vue";

import { storage } from "@/platform/storage";
import type { SudokuLevel } from "@/proto/minigames/v2/sudoku_pb";

const KEY = "mini-games.sudoku.stats.v1";

/** One level's results on this device. */
export interface LevelStats {
  solved: number;
  /** Seconds; `null` before the first solve. */
  bestSeconds: number | null;
}

/** The solve this device recorded last, for the result to tell. */
export interface RecordedSolve {
  /** Unique per match (see `matchKey`), so a solve shown again is not counted again. */
  readonly key: string;
  readonly seconds: number;
  readonly newBest: boolean;
}

type StatsByLevel = Partial<Record<SudokuLevel, LevelStats>>;

/** Set by `recordSolve`; the result reads it while the match it names is on screen. */
export const lastSolve = shallowRef<RecordedSolve | null>(null);

function load(): StatsByLevel {
  try {
    const raw = storage.get(KEY);
    return raw ? (JSON.parse(raw) as StatsByLevel) : {};
  } catch {
    return {};
  }
}

export function statsFor(level: SudokuLevel): LevelStats {
  return load()[level] ?? { solved: 0, bestSeconds: null };
}

/** Counts a solved puzzle once per `key`; returns what was recorded. */
export function recordSolve(level: SudokuLevel, key: string, seconds: number): RecordedSolve {
  if (lastSolve.value?.key === key) return lastSolve.value;
  const all = load();
  const stats = all[level] ?? { solved: 0, bestSeconds: null };
  const rounded = Math.floor(seconds);
  const newBest = stats.bestSeconds === null || rounded < stats.bestSeconds;
  all[level] = { solved: stats.solved + 1, bestSeconds: newBest ? rounded : stats.bestSeconds };
  storage.set(KEY, JSON.stringify(all));
  lastSolve.value = { key, seconds: rounded, newBest };
  return lastSolve.value;
}
