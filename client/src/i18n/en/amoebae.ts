import { pluralEn } from "../plural";

/** The Amoebae world: an online-only persistent world. */
export const amoebae = {
  title: "Amoebae",
  tagline: "An endless world: eat smaller cells, flee bigger ones",
  playing: (people: number) =>
    people === 0 ? "Only bots right now" : `${people} ${pluralEn(people, "person plays", "people play")}`,
  /** By the ways of signing in this server offers (the sign-in panel below shows the same). */
  signInToPlay: {
    guestOrGoogle: "Sign in to play — as a guest or with Google",
    guest: "Sign in as a guest to play",
    google: "Sign in with Google to play",
    unknown: "Sign in to play",
  },
  shareLink: "Share a link",
  shareText: "Play Amoebae with me",
  linkCopied: "Link copied",
  play: "Play",
  watch: "Watch",
  intro: "Everyone shares one world. Grow by eating food and smaller cells; bigger ones eat you.",
  mass: (mass: number) => `Mass ${mass}`,
  best: (mass: number) => `Best ${mass}`,
  protectedHint: "Protected for a moment",
  reconnecting: "Connection lost — reconnecting…",
  split: "Split",
  eject: "Eject",
  /** The space bar, as a key hint on the Split button. */
  spaceKey: "Space",
  leave: {
    title: "Leave the world?",
    message: "Your amoeba will be gone.",
  },
  settings: {
    title: "Settings",
    mass: "Mass on the cells",
    massChoice: { off: "Off", own: "Mine" },
  },
  died: {
    title: "You were eaten",
    eatenBy: (name: string) => `Eaten by ${name}`,
    respawn: "Play again",
    watch: "Watch instead",
    leave: "Leave the world",
  },
  panel: {
    title: "Online",
    count: (count: number) => `${count}`,
    hideBots: "Hide bots",
    show: "Show who plays",
    hide: "Hide the list",
    spectators: (count: number) => `${count} ${pluralEn(count, "spectator", "spectators")}`,
    you: "you",
    /** The player's own place when it is not in the top shown. */
    ownPlace: (place: number, count: number) => `You: ${place} of ${count}`,
    bot: "bot",
  },
  spectating: {
    following: (name: string) => `Watching ${name}`,
    freeCamera: "Free camera",
    followLeader: "Follow the leader",
    zoomIn: "Zoom in",
    zoomOut: "Zoom out",
    play: "Play",
  },
  help: {
    title: "How to play Amoebae",
    rules: [
      "Your amoeba swims towards the pointer, or towards your finger on a touch screen.",
      "Eat the food to grow. A cell a quarter heavier than another can swallow it by covering it.",
      "The bigger you are, the slower you swim and the more you see. Heavy cells slowly lose mass.",
      "Split to shoot half of each piece forward — to catch someone, or to escape. Pieces merge back after a while.",
      "Eject throws a little of your mass. Feed it to others, or to a spiky virus: fed enough, the virus shoots a new one.",
      "A big cell that swallows a virus bursts into many pieces. Small cells can hide under viruses.",
      "New cells are protected for a few seconds. Eaten? Play again at once.",
    ],
    controls: "Controls",
    controlsDesktop:
      "Mouse to steer · Space to split · W to eject · Eaten: Enter to play again, W to watch, Esc to leave",
    controlsTouch:
      "Touch the field to steer · double tap to split · tap with two fingers to eject, hold them to keep ejecting · or use the buttons",
    controlsWatching:
      "Watching: drag to look around · scroll or pinch to zoom · double-click or double tap a cell to follow its player, or pick one in the list",
    gotIt: "Got it",
  },
  unknownPlayer: "Someone",
};
