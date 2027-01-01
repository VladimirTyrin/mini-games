<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { onBeforeRouteLeave, useRouter } from "vue-router";

import AppHeader from "@/components/AppHeader.vue";
import ChatPanel from "@/components/ChatPanel.vue";
import ConfirmDialog from "@/components/ConfirmDialog.vue";
import HowToPlay from "@/components/HowToPlay.vue";
import LanguageButton from "@/components/LanguageButton.vue";
import HowToPlayButton from "@/components/HowToPlayButton.vue";
import MatchOverlay from "@/components/MatchOverlay.vue";
import ReplayBar from "@/components/ReplayBar.vue";
import { pluginBySettings } from "@/games";
import { controlsHintFor } from "@/games/game-plugin";
import { matchSeatNames } from "@/games/seat-names";
import { t } from "@/i18n";
import { prefersTouch } from "@/input/prefers-touch";
import { useGameKeys } from "@/input/use-game-keys";
import { useTwoFingerTap } from "@/input/use-two-finger-tap";
import { providePauseControl } from "@/match/pause-control";
import { provideResultPlace } from "@/match/result-place";
import { LocalMatchSource } from "@/local/local-match-source";
import { awaySlots } from "@/match/away-seats";
import { hasSeenHelp } from "@/platform/help-seen";
import { setKeepScreenOn } from "@/platform/keep-awake";
import { ChatScope } from "@/proto/minigames/v2/lobby_pb";
import { useAppUpdateStore } from "@/stores/app-update";
import { useLobbyStore } from "@/stores/lobby";
import { useMatchStore } from "@/stores/match";
import { useToastStore } from "@/stores/toasts";

const router = useRouter();
const match = useMatchStore();
const lobby = useLobbyStore();
const appUpdate = useAppUpdateStore();
const toasts = useToastStore();

const controller = computed(() => match.controller);
const plugin = computed(() => pluginBySettings(controller.value?.source.header.settings?.game.case));
const isOnline = computed(() => controller.value?.source.kind === "online");

/** "Guest is away": play goes on until their turn, when the pause shows them instead. */
const awayNotice = computed(() => {
  const current = controller.value;
  if (!current || current.source.kind !== "online") return null;
  const slots = awaySlots(
    current.source.header,
    lobby.current?.seats ?? [],
    new Set(current.pauses.value.map((pause) => pause.slot)),
    current.droppedSlots.value,
  );
  if (slots.length === 0) return null;
  const names = matchSeatNames(current.source.header);
  const who = slots.map((slot) => names[slot] ?? t.match.aPlayer).join(", ");
  return slots.length === 1 ? t.match.awayOne(who) : t.match.awayMany(who);
});
const endReason = computed(() => {
  const view = controller.value?.current.value?.view;
  return view ? (plugin.value?.describeEnd?.(view) ?? null) : null;
});
const scoreNote = (slot: number) => {
  const view = controller.value?.current.value?.view;
  return view ? (plugin.value?.scoreNote?.(view, slot) ?? null) : null;
};

onMounted(() => {
  if (!controller.value) void router.replace("/");
});

const incompatibleMessage = computed(() =>
  match.replay ? t.match.incompatibleReplay : t.match.incompatibleMatch,
);

// A replay this build cannot follow would play on behind the message.
watch(
  () => controller.value?.incompatible.value === true,
  (incompatible) => {
    if (incompatible) match.replay?.pause();
  },
);

/** The web build reloads into the new version; the app fetches and switches to its bundle. */
async function update(): Promise<void> {
  if (!__NATIVE_APP__) {
    window.location.reload();
    return;
  }
  // A reload would start the same old bundle again: only a newer one helps.
  const report = await appUpdate.check();
  if (report.kind === "web-bundle-ready") return;
  if (report.kind === "apk-available") await appUpdate.install();
  else toasts.show(t.match.noUpdateYet);
}

/** Set when this screen ends the match itself and navigates on its own. */
let isLeavingOnPurpose = false;
// The match can also end under this screen: the seat was lost after a long disconnect.
watch(controller, (current, previous) => {
  if (current || isLeavingOnPurpose) return;
  // A local match closed by itself could not start: back to its setup screen.
  const setup =
    previous?.source.kind === "local"
      ? pluginBySettings(previous.source.header.settings?.game.case)?.id
      : undefined;
  void router.replace(lobby.current ? "/lobby" : setup ? `/play/${setup}` : "/online");
});

// A backgrounded tab or app must not let bots play on alone.
function onVisibility(): void {
  const source = controller.value?.source;
  if (source instanceof LocalMatchSource) source.setPaused("hidden", document.hidden);
}
document.addEventListener("visibilitychange", onVisibility);
onBeforeUnmount(() => document.removeEventListener("visibilitychange", onVisibility));

/** A local real-time game can be paused; a turn-based one waits anyway, an online one is shared. */
const canPause = computed(
  () =>
    controller.value?.source instanceof LocalMatchSource &&
    (controller.value?.gameTickMs ?? 0) > 0 &&
    !controller.value.ended.value,
);
const pausedByPlayer = ref(false);
function setPausedByPlayer(paused: boolean): void {
  const source = controller.value?.source;
  if (!(source instanceof LocalMatchSource)) return;
  pausedByPlayer.value = paused;
  // At once, no countdown: alone (or with bots) there is nobody to warn, unlike online.
  source.setPaused("player", paused);
}
function togglePause(): void {
  if (canPause.value) setPausedByPlayer(!pausedByPlayer.value);
}
// The board's own controls draw the pause where the thumb is (a touch screen).
// The result goes where the board has room for it beside the field, if it says so.
provideResultPlace();
providePauseControl({ canPause, paused: pausedByPlayer, toggle: togglePause });
// A tap with two fingers anywhere on the field pauses or resumes, without looking for a button.
const boardArea = ref<HTMLElement | null>(null);
useTwoFingerTap(boardArea, togglePause);
// A new match (Play again) starts unpaused.
watch(controller, () => {
  pausedByPlayer.value = false;
});

// A local real-time game holds while the player reads how to play.
const helpOpen = ref(false);
watch(helpOpen, (open) => {
  const source = controller.value?.source;
  if (source instanceof LocalMatchSource && canPause.value) {
    source.setPaused("help", open);
  }
});
// A game that needs it explains itself before the first match on this device.
watch(
  controller,
  (current) => {
    helpOpen.value =
      !!current &&
      current.source.kind !== "replay" &&
      plugin.value?.opensHelpFirstTime === true &&
      !hasSeenHelp(plugin.value.id);
  },
  { immediate: true },
);
// F9 or Escape does what the pause button does, then what Resume does (not Space: Stack Attack
// jumps with it). A dialog on top keeps them (the help closes with Escape).
useGameKeys((key) => {
  if (key !== "F9" && key !== "Escape") return false;
  if (!canPause.value || confirmingLeave.value || helpOpen.value) return false;
  setPausedByPlayer(!pausedByPlayer.value);
  return true;
});
const showsKeyHint = !prefersTouch();

/** A running match is easy to quit by accident (back gesture, header arrow): ask first. */
const confirmingLeave = ref(false);
const leaveMessage = computed(() => (isOnline.value ? t.match.leaveOnline : t.match.leaveLocal));

/** A match still being played, which leaving would give up. */
function isRunning(): boolean {
  const current = controller.value;
  return (
    current !== null &&
    current.source.kind !== "replay" &&
    !current.ended.value &&
    !current.incompatible.value
  );
}

function requestLeave(): void {
  if (isRunning()) confirmingLeave.value = true;
  else void leave();
}

// Leaving by the browser's back, an iOS swipe or a toast's link must not leave the match running
// unseen (bots playing on, the seat held, updates blocked): a running match asks first, a
// finished one or a replay is closed on the way out.
onBeforeRouteLeave(() => {
  if (isLeavingOnPurpose || !controller.value) return true;
  if (isRunning()) {
    confirmingLeave.value = true;
    return false;
  }
  isLeavingOnPurpose = true;
  match.close();
  return true;
});

// A reload or a closed tab loses a match being played; the browser asks first.
function onBeforeUnload(event: BeforeUnloadEvent): void {
  if (isRunning()) event.preventDefault();
}
window.addEventListener("beforeunload", onBeforeUnload);
onBeforeUnmount(() => window.removeEventListener("beforeunload", onBeforeUnload));

async function leave(): Promise<void> {
  confirmingLeave.value = false;
  const kind = controller.value?.source.kind;
  isLeavingOnPurpose = true;
  match.close();
  if (kind === "online") await lobby.leave();
  // In the app a replay is usually opened from the saved-replays list, so leave back to it.
  const home = __NATIVE_APP__ && kind === "replay" ? "/replays" : "/";
  void router.push(kind === "online" ? "/online" : home);
}

// A board times its animations by `controller.tickMs` once, when it is created; a new replay
// speed changes that, so the board is rebuilt (it draws from the controller's state).
const boardKey = ref(0);
// Boards and the overlay read the header (seats, names, who is who) once, when created: a new
// match (another round in the same lobby, maybe with other players) gets new ones.
const controllerKey = ref(0);
watch(controller, () => {
  controllerKey.value += 1;
});
// The replay's own state is not reactive: its progress events copy what the view needs.
const replayPlaying = ref(false);
watch(
  () => match.replay,
  (replay, _, onCleanup) => {
    replayPlaying.value = replay?.isPlaying ?? false;
    if (!replay) return;
    let speed = replay.speed;
    onCleanup(
      replay.onProgress(() => {
        replayPlaying.value = replay.isPlaying;
        if (replay.speed === speed) return;
        speed = replay.speed;
        boardKey.value += 1;
      }),
    );
  },
  { immediate: true },
);

// Thinking over a move (or waiting for the opponent's) must not let the screen go dark, nor
// watching a replay play; a paused or finished one may.
const keepsScreenOn = computed(() => (isRunning() && !pausedByPlayer.value) || replayPlaying.value);
watch(keepsScreenOn, (keepScreenOn) => void setKeepScreenOn(keepScreenOn), { immediate: true });
onBeforeUnmount(() => void setKeepScreenOn(false));

function again(): void {
  const current = controller.value;
  if (!current) return;
  if (current.source.kind === "replay") {
    match.replay?.restart();
    return;
  }
  if (current.source.kind === "online") {
    isLeavingOnPurpose = true;
    match.close();
    void lobby.votePlayAgain().catch(() => undefined);
    void router.push("/lobby");
    return;
  }
  const header = current.source.header;
  if (!header.settings) return;
  match.startLocal(
    header.settings,
    header.seats.map((seat) =>
      seat.botKind ? { bot: seat.botKind } : { bot: null, name: seat.player?.displayName ?? "" },
    ),
    "continued",
  );
}
</script>

<template>
  <AppHeader :title="plugin?.title ?? t.match.title" :back="requestLeave">
    <!-- Not in a real-time game: there is no moment to press it, and no text to read. -->
    <LanguageButton v-if="controller?.gameTickMs === 0" />
    <HowToPlayButton v-if="plugin" @open="helpOpen = true" />
    <!-- Where a seated player has a board's touch controls, the pause is among them instead. -->
    <button
      v-if="canPause && !pausedByPlayer"
      type="button"
      class="rounded px-2 py-1 text-sm whitespace-nowrap hover:bg-panel-raised"
      :class="controller?.mySlot !== null ? 'max-md:hidden pointer-coarse:hidden' : ''"
      @click="setPausedByPlayer(true)"
    >
      {{ `⏸ ${showsKeyHint ? t.match.pauseWithKey : t.match.pause}` }}
    </button>
  </AppHeader>
  <HowToPlay v-if="helpOpen && plugin" :plugin="plugin" @close="helpOpen = false" />
  <ConfirmDialog
    v-if="confirmingLeave"
    :title="t.match.leaveTitle"
    :message="leaveMessage"
    :confirm-label="t.common.leave"
    :cancel-label="t.match.stay"
    @confirm="leave"
    @cancel="confirmingLeave = false"
  />
  <main
    v-if="controller"
    class="relative mx-auto flex w-full max-w-5xl flex-1 flex-col gap-3 p-3 xl:max-w-6xl 2xl:max-w-7xl"
  >
    <p v-if="awayNotice" class="text-center text-xs text-gray-400">
      <span class="mr-1 inline-block size-2 rounded-full bg-gray-500 align-middle" />{{ awayNotice }}
    </p>
    <div ref="boardArea" class="relative flex min-h-0 flex-1 flex-col">
      <component
        :is="plugin.Board"
        v-if="plugin"
        :key="`${controllerKey}:${boardKey}`"
        :controller="controller"
        class="min-h-0 flex-1"
      />
      <div
        v-if="controller.incompatible.value"
        class="absolute inset-0 z-20 flex flex-col items-center justify-center gap-3 rounded-xl bg-gray-950/90 p-4 text-center"
      >
        <p class="max-w-xs text-sm text-gray-200">{{ incompatibleMessage }}</p>
        <div class="flex flex-wrap justify-center gap-2">
          <button
            v-if="!match.replay"
            type="button"
            class="rounded-lg bg-emerald-600 px-4 py-2 text-sm font-medium whitespace-nowrap text-white hover:bg-emerald-500"
            @click="update"
          >
            {{ t.match.update }}
          </button>
          <button
            type="button"
            class="rounded-lg border border-white/15 px-4 py-2 text-sm whitespace-nowrap text-gray-200 hover:bg-white/5"
            @click="leave"
          >
            {{ t.common.leave }}
          </button>
        </div>
      </div>
      <!-- A light veil: the player may want to study the field while the game stands still. -->
      <div
        v-if="pausedByPlayer && canPause"
        class="absolute inset-0 z-20 flex items-center justify-center rounded-xl bg-gray-950/25 p-4"
      >
        <div
          class="flex flex-col items-center gap-3 rounded-2xl bg-panel/95 px-6 py-4 text-center shadow-xl ring-1 ring-white/10"
        >
          <h2 class="text-xl font-semibold">{{ t.match.paused }}</h2>
          <button
            type="button"
            class="rounded-lg bg-emerald-600 px-6 py-2 font-medium whitespace-nowrap text-white hover:bg-emerald-500"
            @click="setPausedByPlayer(false)"
          >
            {{ t.match.resume }}
            <kbd v-if="showsKeyHint" class="ml-1.5 rounded bg-white/20 px-1.5 py-0.5 text-xs font-normal">{{
              t.match.pauseKey
            }}</kbd>
          </button>
        </div>
      </div>
      <MatchOverlay
        :key="controllerKey"
        :controller="controller"
        :end-reason="endReason"
        :score-note="scoreNote"
        :series="match.series"
        @leave="leave"
        @replay="match.saveReplay(plugin?.title ?? t.match.title)"
        @again="again"
      />
    </div>
    <ReplayBar v-if="match.replay" :replay="match.replay" />
    <p v-if="plugin && controller.seatsHere.length > 0" class="text-center text-xs text-gray-500">
      {{ controlsHintFor(plugin) }}
    </p>
    <ChatPanel
      v-if="isOnline && lobby.current"
      :messages="lobby.lobbyChat"
      :players="lobby.members"
      @send="lobby.sendChat(ChatScope.LOBBY, $event)"
    />
  </main>
</template>
