import { fromJsonString, toJsonString } from "@bufbuild/protobuf";
import { defineStore } from "pinia";
import { ref, watch } from "vue";

import type { LocalLineup } from "@/games/local-lineup";
import { BotKindSchema, type GameSettings, GameSettingsSchema } from "@/proto/minigames/v2/game_pb";
import { defaultServerUrl } from "@/platform/server-url";
import { storage } from "@/platform/storage";

const KEY = "mini-games.prefs.v2";

interface StoredPrefs {
  serverUrl?: string;
  guestName?: string;
  sessionToken?: string;
  /** Protobuf JSON of the last settings used per game id. */
  settings?: Record<string, string>;
  /** The last local lineup per game id: watching or not, the names of the others on this device, and the bots as protobuf JSON. */
  lineups?: Record<string, StoredLineup>;
  debugMessages?: boolean;
  amoebaeMass?: AmoebaeMassDisplay;
}

/** Whose mass Amoebae writes on the cells: nobody's, or one's own pieces'. */
export type AmoebaeMassDisplay = "off" | "own";

interface StoredLineup {
  watching: boolean;
  /** Missing in lineups stored before games were shared on one device. */
  people?: string[];
  bots: string[];
}

function load(): StoredPrefs {
  const raw = storage.get(KEY);
  if (!raw) return {};
  try {
    const parsed: unknown = JSON.parse(raw);
    return typeof parsed === "object" && parsed !== null ? (parsed as StoredPrefs) : {};
  } catch {
    return {};
  }
}

/** Device-local preferences. */
export const usePrefsStore = defineStore("prefs", () => {
  const stored = load();
  const serverUrl = ref(stored.serverUrl ?? defaultServerUrl());
  const guestName = ref(stored.guestName ?? "");
  /** Signed session from a Google sign-in; lets the app skip Google on the next start. */
  const sessionToken = ref(stored.sessionToken ?? "");
  const settingsJson = ref<Record<string, string>>(stored.settings ?? {});
  const lineupsJson = ref<Record<string, StoredLineup>>(stored.lineups ?? {});
  const debugMessages = ref(stored.debugMessages ?? false);
  const amoebaeMass = ref<AmoebaeMassDisplay>(stored.amoebaeMass === "off" ? "off" : "own");

  watch(
    [serverUrl, guestName, sessionToken, settingsJson, lineupsJson, debugMessages, amoebaeMass],
    () => {
      const next: StoredPrefs = {
        serverUrl: serverUrl.value,
        guestName: guestName.value,
        sessionToken: sessionToken.value,
        settings: settingsJson.value,
        lineups: lineupsJson.value,
        debugMessages: debugMessages.value,
        amoebaeMass: amoebaeMass.value,
      };
      storage.set(KEY, JSON.stringify(next));
    },
    { deep: true },
  );

  function lastSettings(gameId: string): GameSettings | null {
    const json = settingsJson.value[gameId];
    if (!json) return null;
    try {
      return fromJsonString(GameSettingsSchema, json);
    } catch {
      return null;
    }
  }

  function rememberSettings(gameId: string, settings: GameSettings): void {
    settingsJson.value = { ...settingsJson.value, [gameId]: toJsonString(GameSettingsSchema, settings) };
  }

  /** As stored; the bots this build cannot read are left out (`restoreLineup` fits the rest). */
  function lastLineup(gameId: string): LocalLineup | null {
    const stored = lineupsJson.value[gameId];
    if (!stored || !Array.isArray(stored.bots)) return null;
    const bots = stored.bots.flatMap((json) => {
      try {
        return [fromJsonString(BotKindSchema, json)];
      } catch {
        return [];
      }
    });
    const people = Array.isArray(stored.people)
      ? stored.people.filter((name): name is string => typeof name === "string")
      : [];
    return { watching: stored.watching === true, people, bots };
  }

  function rememberLineup(gameId: string, lineup: LocalLineup): void {
    const bots = lineup.bots.map((bot) => toJsonString(BotKindSchema, bot));
    lineupsJson.value = {
      ...lineupsJson.value,
      [gameId]: { watching: lineup.watching, people: [...lineup.people], bots },
    };
  }

  function resetServerUrl(): void {
    serverUrl.value = defaultServerUrl();
  }

  return {
    serverUrl,
    guestName,
    sessionToken,
    debugMessages,
    amoebaeMass,
    lastSettings,
    rememberSettings,
    lastLineup,
    rememberLineup,
    resetServerUrl,
  };
});
