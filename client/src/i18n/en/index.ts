import { common } from "./common";
import { errors } from "./errors";
import { refusals } from "./refusals";
import { app } from "./app";
import { home } from "./home";
import { settings } from "./settings";
import { friends } from "./friends";
import { replays } from "./replays";
import { online } from "./online";
import { lobby } from "./lobby";
import { setup } from "./setup";
import { match } from "./match";
import { amoebae } from "./amoebae";
import { snake } from "./games/snake";
import { tictactoe } from "./games/tictactoe";
import { stackAttack } from "./games/stack-attack";
import { puzzle2048 } from "./games/puzzle2048";
import { numbersMatch } from "./games/numbers-match";
import { wordHunt } from "./games/word-hunt";
import { checkers } from "./games/checkers";
import { seaBattle } from "./games/sea-battle";
import { sudoku } from "./games/sudoku";
import { yatzy } from "./games/yatzy";
// xtask:imports

/** The source of every text: Russian (and any language after it) has this shape. */
export const en = {
  common,
  errors,
  refusals,
  app,
  home,
  settings,
  friends,
  replays,
  online,
  lobby,
  setup,
  match,
  amoebae,
  games: {
    snake,
    tictactoe,
    stackAttack,
    puzzle2048,
    numbersMatch,
    wordHunt,
    checkers,
    seaBattle,
    sudoku,
    yatzy,
    // xtask:games
  },
};
