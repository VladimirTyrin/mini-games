// Every screen of the app as a player reaches it: a route, then what they click (page JS, may
// await). Buttons are found by `data-testid`, never by their text, so one scenario drives every
// language. `inGame`: a game or a dialog over one (also checked on phones held sideways);
// `needsServer`: online screens, which need the server (the app's /ws) as well. `reached`: a page
// expression true once the scenario got where it meant to (a click on a button that is not there
// does nothing, and the check would then look at the wrong screen); the visit fails otherwise.

import { readFileSync } from "node:fs";

const click = (testId) =>
  `document.querySelector('[data-testid="${testId}"]')?.click()`;
const wait = (ms) => `await new Promise((r) => setTimeout(r, ${ms}))`;
/** Waits until `selector` is on the page (up to `ms`), then goes on either way. */
const waitFor = (selector, ms = 5000) =>
  `for (let waited = 0; waited < ${ms} && !document.querySelector(${JSON.stringify(selector)}); waited += 100) ${wait(100)}`;
const play = `${click("play")}; ${wait(1500)};`;
const key = (name) =>
  `window.dispatchEvent(new KeyboardEvent('keydown', { key: '${name}' })); ${wait(250)}`;
const openHelp = `${click("how-to-play")}; ${wait(600)};`;
const present = (selector) =>
  `!!document.querySelector(${JSON.stringify(selector)})`;
const absent = (selector) =>
  `!document.querySelector(${JSON.stringify(selector)})`;
const freeCell = '[data-testid="tictactoe-cell"]:not(:disabled)';

/** A guest's name typed as a player would (Vue listens to `input`), then Play as guest. */
const signInAsGuest = [
  waitFor('[data-testid="guest-name"]'),
  `{ const field = document.querySelector('[data-testid="guest-name"]'); if (field) { field.value = "Alexandra"; field.dispatchEvent(new Event("input")); } }`,
  wait(100),
  click("play-as-guest"),
];

/** Yatzy's modes, by their value in `YatzyDiceMode`. */
const YATZY_WRITE_POINTS = 1;
const YATZY_ENTER_DICE = 2;
const YATZY_THROW_HERE = 3;
const yatzyMode = (mode) => `${click(`chip-${mode}`)}; ${wait(200)}`;

/** What a player does to get into each game's match. */
const GAME_STARTS = {
  snake: [
    click("add-opponent"),
    click("add-opponent"),
    wait(200),
    play,
    wait(4500),
  ],
  tictactoe: [
    play,
    `document.querySelector('${freeCell}')?.click()`,
    wait(1200),
  ],
  stack_attack: [play, wait(4500)],
  puzzle2048: [
    play,
    ...["ArrowLeft", "ArrowUp", "ArrowRight", "ArrowDown"].map(key),
  ],
  numbers_match: [play, wait(500)],
  // Words of the interface's language, which the game defaults to.
  word_hunt: [
    play,
    `for (const letter of localStorage.getItem("mini-games.locale") === "ru" ? "книга" : "crane") { [...document.querySelectorAll("button")].find((b) => b.textContent.trim().toLowerCase() === letter)?.click(); ${wait(120)}; }`,
    wait(1200),
  ],
  checkers: [play, wait(1500)],
  sea_battle: [
    play,
    click("fleet-random"),
    wait(300),
    click("fleet-ready"),
    wait(1500),
    `for (let i = 0; i < 12; i++) { const open = [...(document.querySelectorAll('[role=grid]')[0]?.querySelectorAll('button:not(:disabled)') ?? [])]; open[(i * 37) % Math.max(1, open.length)]?.click(); ${wait(500)}; }`,
  ],
  // A digit placed, a cell of notes, another cell picked: every kind of cell on screen.
  sudoku: [
    play,
    waitFor('[data-testid="sudoku-digit-1"]'),
    `{ const open = [...document.querySelectorAll('[data-testid^="sudoku-cell-"]')].filter((cell) => cell.textContent.trim() === ""); const press = (id) => document.querySelector(\`[data-testid="\${id}"]\`)?.click(); open[0]?.click(); press("sudoku-digit-4"); ${wait(200)}; open[1]?.click(); press("sudoku-notes"); for (const digit of [1, 2, 7]) { press(\`sudoku-digit-\${digit}\`); ${wait(100)}; } press("sudoku-notes"); open[2]?.click(); }`,
    wait(400),
  ],
  // Dice in the app, a person and two bots: thrown, some kept, a line picked to be written.
  yatzy: [
    yatzyMode(YATZY_THROW_HERE),
    wait(200),
    click("add-person"),
    wait(150),
    click("add-opponent"),
    wait(150),
    click("add-opponent"),
    wait(150),
    play,
    click("yatzy-throw"),
    wait(1400),
    click("yatzy-die-1"),
    click("yatzy-die-3"),
    wait(100),
    `document.querySelector('[data-testid="yatzy-line-15"]')?.click()`,
    wait(400),
  ],
};

/** Another person on this device, named as typed on the setup screen. */
const addPerson = (name) =>
  `${click("add-person")}; ${wait(150)}; { const field = [...document.querySelectorAll('[data-testid="person-name"]')].at(-1); if (field) { field.value = "${name}"; field.dispatchEvent(new Event("input")); } } ${wait(100)}`;
const threeMorePeople = ["Юля", "Вова", "Alexandra"].map(addPerson);
/**
 * Every line of the sheet written, `turns` of them, each with the last of its possible points.
 * Slow enough not to be taken for double presses (`DOUBLE_PRESS_MS` in YatzyBoard.vue).
 */
const writeYatzyLines = (turns) =>
  `for (let turn = 0; turn < ${turns}; turn++) { document.querySelector('[data-testid^="yatzy-line-"]')?.click(); ${wait(60)}; [...document.querySelectorAll('[data-testid^="yatzy-points-"]')].at(-1)?.click(); ${wait(60)}; ${click("yatzy-write")}; ${wait(420)}; }`;

/** Snakes of every bot; after a change to the rules, play one anew (`mg-arena --replays`). */
const REPLAY = readFileSync(
  new URL("snake.mgreplay", import.meta.url),
).toString("base64");
/** Picks the file as a player would in the dialog the page cannot drive. */
const openReplay = `{ const bytes = Uint8Array.from(atob("${REPLAY}"), (char) => char.charCodeAt(0)); const files = new DataTransfer(); files.items.add(new File([bytes], "snake.mgreplay")); const input = document.querySelector('input[type="file"]'); if (input) { input.files = files.files; input.dispatchEvent(new Event("change")); } }`;

const GAMES = Object.keys(GAME_STARTS);

export const SCENARIOS = [
  { id: "home", route: "/", steps: [wait(800)], reached: present("main") },
  { id: "settings", route: "/settings", steps: [wait(800)] },
  {
    id: "settings-open",
    route: "/settings",
    steps: [
      wait(800),
      click("change-language"),
      click("server-settings"),
      wait(300),
    ],
    reached: present("form input"),
  },
  { id: "friends", route: "/friends", steps: [wait(800)] },
  {
    id: "sign-in",
    route: "/online",
    needsServer: true,
    steps: [waitFor('[data-testid="guest-name"]'), wait(300)],
    reached: present('[data-testid="guest-name"]'),
  },
  {
    id: "online",
    route: "/online",
    needsServer: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="create-lobby"]'),
      wait(500),
    ],
    reached: present('[data-testid="create-lobby"]'),
  },
  {
    id: "lobby",
    route: "/online",
    needsServer: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="create-lobby"]'),
      click("create-lobby"),
      waitFor('[data-testid="add-bot"]'),
      click("add-bot"),
      wait(400),
      click("add-bot"),
      wait(800),
    ],
    reached: present('[data-testid="add-bot"]'),
  },
  {
    // What sets the bots apart, unfolded.
    id: "lobby-bots",
    route: "/online",
    needsServer: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="create-lobby"]'),
      click("create-lobby"),
      waitFor('[data-testid="bot-guide"]'),
      click("bot-guide"),
      wait(300),
    ],
    reached: present("details[open]"),
  },
  {
    // A direct link opened by someone not signed in: what the game is, and sign in to play.
    id: "world-link",
    route: "/worlds/amoebae",
    needsServer: true,
    steps: [waitFor('[data-testid="guest-name"]'), wait(300)],
    reached: present('[data-testid="world-intro"]'),
  },
  {
    id: "world-intro",
    route: "/worlds/amoebae",
    needsServer: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="world-join-player"]'),
      wait(300),
    ],
    reached: present('[data-testid="world-join-player"]'),
  },
  {
    id: "world",
    route: "/worlds/amoebae",
    needsServer: true,
    inGame: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="world-join-player"]'),
      click("world-join-player"),
      waitFor('[data-testid="world"]'),
      wait(1500),
    ],
    reached: present('[data-testid="world-split"]'),
  },
  {
    id: "world-spectator",
    route: "/worlds/amoebae",
    needsServer: true,
    inGame: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="world-join-spectator"]'),
      click("world-join-spectator"),
      waitFor('[data-testid="world-spectating"]'),
      wait(1500),
    ],
    reached: present('[data-testid="world-spectating"]'),
  },
  {
    id: "world-settings",
    route: "/worlds/amoebae",
    needsServer: true,
    inGame: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="world-join-player"]'),
      click("world-join-player"),
      waitFor('[data-testid="world"]'),
      wait(800),
      click("world-settings"),
      wait(300),
    ],
    reached: present('[data-testid="world-settings-panel"]'),
  },
  {
    id: "help-world",
    route: "/worlds/amoebae",
    needsServer: true,
    inGame: true,
    steps: [
      ...signInAsGuest,
      waitFor('[data-testid="world-join-player"]'),
      click("world-join-player"),
      waitFor('[data-testid="world"]'),
      wait(800),
      openHelp,
    ],
    reached: present("[role=dialog]"),
  },
  ...GAMES.map((game) => ({
    id: `setup-${game}`,
    route: `/play/${game}`,
    steps: [wait(800)],
    reached: present('[data-testid="play"]'),
  })),
  ...GAMES.map((game) => ({
    id: game,
    route: `/play/${game}`,
    inGame: true,
    steps: GAME_STARTS[game],
    reached: absent('[data-testid="play"]'),
  })),
  // What sets the bots apart, unfolded.
  ...["snake", "tictactoe", "checkers", "sea_battle"].map((game) => ({
    id: `setup-${game}-bots`,
    route: `/play/${game}`,
    steps: [wait(800), click("bot-guide"), wait(200)],
    reached: present("details[open]"),
  })),
  {
    id: "sea_battle-placing",
    route: "/play/sea_battle",
    inGame: true,
    steps: [play, click("fleet-random"), wait(400)],
    reached: present('[data-testid="fleet-ready"]'),
  },
  {
    id: "setup-yatzy-people",
    route: "/play/yatzy",
    steps: [wait(800), ...threeMorePeople],
    reached: present('[data-testid="person-name"]'),
  },
  {
    // Points written by hand, four people on one device, the points of a line open.
    id: "yatzy-points",
    route: "/play/yatzy",
    inGame: true,
    steps: [
      ...threeMorePeople,
      play,
      writeYatzyLines(21),
      click("yatzy-line-15"),
      wait(400),
    ],
    reached: present('[data-testid="yatzy-points"]'),
  },
  {
    // Real dice entered: what each line gives.
    id: "yatzy-dice",
    route: "/play/yatzy",
    inGame: true,
    steps: [
      yatzyMode(YATZY_ENTER_DICE),
      addPerson("Юля"),
      play,
      ...[3, 3, 3, 5, 5].map(
        (face) => `${click(`yatzy-face-${face}`)}; ${wait(60)}`,
      ),
      wait(500),
    ],
    reached: present('[data-testid="yatzy-line-11"]'),
  },
  {
    id: "yatzy-result",
    route: "/play/yatzy",
    inGame: true,
    steps: [addPerson("Юля"), play, writeYatzyLines(30), wait(1500)],
    reached: present('[data-testid="match-result"]'),
  },
  ...GAMES.map((game) => ({
    id: `help-${game}`,
    route: `/play/${game}`,
    inGame: true,
    steps: [...GAME_STARTS[game], openHelp],
    reached: present("[role=dialog]"),
  })),
  {
    id: "replay",
    route: "/",
    inGame: true,
    steps: [
      waitFor('input[type="file"]'),
      openReplay,
      waitFor('[data-testid="replay-bots"]'),
      wait(1500),
    ],
    reached: present('[data-testid="replay-bots"]'),
  },
  {
    // The result over a game: a TicTacToe against a bot played out by taking the first free cell.
    id: "result",
    route: "/play/tictactoe",
    inGame: true,
    steps: [
      play,
      `for (let move = 0; move < 30 && !document.querySelector('[data-testid="match-result"]'); move++) { document.querySelector('${freeCell}')?.click(); ${wait(700)}; }`,
      wait(1500),
    ],
    reached: present('[data-testid="match-result"]'),
  },
];
