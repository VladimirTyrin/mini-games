import type { Component } from "vue";

import type { BotKind, GameSettings, GameView } from "@/proto/minigames/v2/game_pb";
import type { Locale } from "@/i18n";
import { prefersTouch } from "@/input/prefers-touch";

export type SettingsCase = NonNullable<GameSettings["game"]["case"]>;

/**
 * Everything the UI needs to know about one game. Rules, limits and validation come from the
 * WASM core; a plugin only renders and maps input to commands.
 *
 * - `SettingsForm` — props `{ modelValue: GameSettings }`, emits `update:modelValue`; rendered
 *   inside `SettingsEditor`, builds its rows from `components/form` with
 *   `useGameSettingsForm` (limits and errors from the core).
 * - `Board` — props `{ controller: MatchController }`; renders `controller.current` (and
 *   interpolates from `controller.previous` for real-time games) and calls
 *   `controller.submit(...)` for input. F9 is not a game key: it pauses a local real-time
 *   match (`MatchView`), as Escape does there.
 */
export interface GamePlugin {
  /** Core game id (`GameInfo.id`). */
  id: string;
  settingsCase: SettingsCase;
  title: string;
  /** Emoji shown where the game has no `Icon` (e.g. a freshly scaffolded game). */
  icon: string;
  /** The game's picture in lists and headers (square SVG). */
  Icon?: Component;
  tagline: string;
  SettingsForm: Component;
  Board: Component;
  /**
   * "How to play": the goal and the rules, no props; the controls are added from `controls`. One
   * page per language, written out whole rather than pieced together from dictionary fragments, so
   * a game without a page in some language does not compile.
   */
  Help: Record<Locale, Component>;
  /** The help opens by itself before the first match on this device (a game that needs it). */
  opensHelpFirstTime?: true;
  /**
   * Short human-readable facts for lobby cards, e.g. "15×15", "5 in a row". `seats`: taken seats
   * when known (a lobby), so facts that only apply alone or in a group fit.
   */
  describeSettings(settings: GameSettings, seats?: number): string[];
  botLabel(kind: BotKind): string;
  /** Whether bots can play a match with these settings; without it they always can. */
  takesBots?(settings: GameSettings): boolean;
  /** Several people may play on one device, passing it round: the board plays every seat here. */
  sharesDevice?: true;
  /** How to play, shown under the board and on the setup screen; see `controlsHintFor`. */
  controls: ControlsHint;
  /**
   * Starting settings when none are remembered, from the core's defaults (Word Hunt's word list
   * in the interface's language). Applied before `narrowScreenSettings`.
   */
  defaultSettings?(defaults: GameSettings): GameSettings;
  /** Starting settings on a phone when none are remembered; the core defaults otherwise. */
  narrowScreenSettings?(defaults: GameSettings): GameSettings;
  /**
   * The settings a match starting now uses, from the ones picked on the setup screen (Word Hunt
   * gives the word of the day today's date). Applied to every local start, Play again included.
   */
  settingsForNewMatch?(settings: GameSettings): GameSettings;
  /** Why the match in `view` ended ("Crushed by a falling crate"), shown with the result. */
  describeEnd?(view: GameView): string | null;
  /** How a seat's score in the result of `view` is made up ("12 + 10"), shown before it. */
  scoreNote?(view: GameView, slot: number): string | null;
}

export interface ControlsHint {
  readonly keyboard: string;
  readonly touch: string;
}

/** The hint for the device at hand. */
export function controlsHintFor(plugin: GamePlugin): string {
  return prefersTouch() ? plugin.controls.touch : plugin.controls.keyboard;
}
