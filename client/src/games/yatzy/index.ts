import type { GamePlugin } from "../game-plugin";
import { t } from "@/i18n";
import { YatzyBotKind, YatzyDiceMode, YatzyEndReason } from "@/proto/minigames/v2/yatzy_pb";

import { lastGame } from "./stats";
import Board from "./YatzyBoard.vue";
import HelpEn from "./YatzyHelp.en.vue";
import HelpRu from "./YatzyHelp.ru.vue";
import YatzyIcon from "./YatzyIcon.vue";
import SettingsForm from "./YatzySettings.vue";

export const yatzyPlugin: GamePlugin = {
  id: "yatzy",
  settingsCase: "yatzy",
  get title() {
    return t.games.yatzy.title;
  },
  icon: "🎲",
  Icon: YatzyIcon,
  get tagline() {
    return t.games.yatzy.tagline;
  },
  SettingsForm,
  Board,
  Help: { en: HelpEn, ru: HelpRu },
  sharesDevice: true,
  // A bot has no hands for real dice.
  takesBots: (settings) =>
    settings.game.case === "yatzy" && settings.game.value.diceMode === YatzyDiceMode.THROW_HERE,
  describeSettings(settings) {
    if (settings.game.case !== "yatzy") return [];
    const facts = t.games.yatzy.facts;
    switch (settings.game.value.diceMode) {
      case YatzyDiceMode.ENTER_DICE:
        return [facts.enterDice];
      case YatzyDiceMode.THROW_HERE:
        return [facts.throwHere];
      default:
        return [facts.writePoints];
    }
  },
  botLabel(kind) {
    if (kind.game.case !== "yatzy") return t.common.bot;
    const bots = t.games.yatzy.bots;
    switch (kind.game.value) {
      case YatzyBotKind.HARD:
        return bots.hard;
      case YatzyBotKind.MEDIUM:
        return bots.medium;
      default:
        return bots.easy;
    }
  },
  controls: {
    get keyboard() {
      return t.games.yatzy.controls.keyboard;
    },
    get touch() {
      return t.games.yatzy.controls.touch;
    },
  },
  describeEnd(view) {
    if (view.game.case !== "yatzy") return null;
    const text = t.games.yatzy.end;
    if (view.game.value.endReason === YatzyEndReason.OTHERS_LEFT) return text.othersLeft;
    // Recorded by the board, for a game played alone to its end; nothing for a replay.
    const game = lastGame.value;
    if (!game) return null;
    if (game.bestBefore === null) return text.firstGame(game.total);
    return game.total > game.bestBefore
      ? text.newBest(game.total, game.bestBefore)
      : text.best(game.bestBefore);
  },
};
