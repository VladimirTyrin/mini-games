import type { GamePlugin } from "../game-plugin";
import { t } from "@/i18n";
import { SudokuChecking, SudokuPhase } from "@/proto/minigames/v2/sudoku_pb";

import { formatTime } from "./format-time";
import { levelLabel } from "./level-options";
import { lastSolve } from "./stats";
import Board from "./SudokuBoard.vue";
import HelpEn from "./SudokuHelp.en.vue";
import HelpRu from "./SudokuHelp.ru.vue";
import SudokuIcon from "./SudokuIcon.vue";
import SettingsForm from "./SudokuSettings.vue";

export const sudokuPlugin: GamePlugin = {
  id: "sudoku",
  settingsCase: "sudoku",
  get title() {
    return t.games.sudoku.title;
  },
  icon: "🔢",
  Icon: SudokuIcon,
  get tagline() {
    return t.games.sudoku.tagline;
  },
  SettingsForm,
  Board,
  Help: { en: HelpEn, ru: HelpRu },
  describeSettings(settings) {
    if (settings.game.case !== "sudoku") return [];
    const { level, checking } = settings.game.value;
    const facts = t.games.sudoku.facts;
    return [levelLabel(level).toLowerCase(), checking === SudokuChecking.LIVE ? facts.live : facts.whenFull];
  },
  botLabel: () => t.common.bot,
  controls: {
    get keyboard() {
      return t.games.sudoku.controls.keyboard;
    },
    get touch() {
      return t.games.sudoku.controls.touch;
    },
  },
  describeEnd(view) {
    if (view.game.case !== "sudoku" || view.game.value.phase !== SudokuPhase.SOLVED) return null;
    // Recorded by the board as the player solved it; a replay or a spectator has no time.
    const solve = lastSolve.value;
    const text = t.games.sudoku.end;
    if (!solve) return text.solved;
    return solve.newBest ? text.newBest(formatTime(solve.seconds)) : text.solvedIn(formatTime(solve.seconds));
  },
};
