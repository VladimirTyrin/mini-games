<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { useRouter } from "vue-router";

import AppHeader from "@/components/AppHeader.vue";
import ConfirmDialog from "@/components/ConfirmDialog.vue";
import SignInPanel from "@/components/SignInPanel.vue";
import { t } from "@/i18n";
import { useBackHandler } from "@/platform/back-navigation";
import { shareLink } from "@/platform/share-link";
import { WorldRole } from "@/proto/minigames/v2/world_pb";
import { useConnectionStore } from "@/stores/connection";
import { type AmoebaeMassDisplay } from "@/stores/prefs";
import { usePrefsStore } from "@/stores/prefs";
import { useToastStore } from "@/stores/toasts";
import { useWorldStore } from "@/stores/world";
import WorldCanvas from "@/worlds/amoebae/WorldCanvas.vue";
import WorldHelp from "@/worlds/amoebae/WorldHelp.vue";
import WorldOnlinePanel from "@/worlds/amoebae/WorldOnlinePanel.vue";
import { type WorldId, worldLinkUrl } from "@/worlds/worlds";

/** From the address (`#/worlds/<id>`); the router lets only known worlds through. */
const props = defineProps<{ worldId: WorldId }>();

const router = useRouter();
const connection = useConnectionStore();
const world = useWorldStore();
const prefs = usePrefsStore();
const toasts = useToastStore();
const canvas = ref<InstanceType<typeof WorldCanvas> | null>(null);
const helpOpen = ref(false);
const settingsOpen = ref(false);
const confirmingLeave = ref(false);
const MASS_CHOICES: readonly AmoebaeMassDisplay[] = ["off", "own"];

const inWorld = computed(() => world.phase === "player" || world.phase === "spectator");
const watchingText = computed(() => {
  const camera = world.camera;
  if (camera.kind === "free") return t.amoebae.spectating.freeCamera;
  const slot = camera.kind === "follow" ? camera.slot : world.standings[0]?.slot;
  return slot === undefined
    ? t.amoebae.spectating.followLeader
    : t.amoebae.spectating.following(world.nameOf(slot));
});
const ownMass = computed(() => world.own?.mass ?? 0);
/** What the hint promises matches what the sign-in panel offers on this server. */
const signInHint = computed(() => {
  const info = connection.serverInfo;
  const texts = t.amoebae.signInToPlay;
  if (!info) return texts.unknown;
  const google = info.googleClientId !== "";
  if (info.guestsAllowed && google) return texts.guestOrGoogle;
  if (info.guestsAllowed) return texts.guest;
  if (google) return texts.google;
  return texts.unknown;
});
const eatenByName = computed(() => world.eatenBy);
/** Icons beside labels: the same in every language. */
const ICONS = {
  help: "?",
  split: "⇉",
  eject: "•",
  zoomIn: "+",
  zoomOut: "−",
  leader: "👑",
  share: "🔗",
  settings: "⚙",
} as const;
/** Keycap labels on the death screen's buttons: the same in every language. */
const KEYS = { respawn: "Enter", watch: "W", leave: "Esc", eject: "W" } as const;

async function share(): Promise<void> {
  try {
    const how = await shareLink(worldLinkUrl(prefs.serverUrl, props.worldId), t.amoebae.shareText);
    if (how === "copied") toasts.show(t.amoebae.linkCopied, "success");
  } catch {
    // The share sheet was closed: nothing to do.
  }
}

/**
 * Split and Eject act on pointerdown, at once; a click without a pointer (`detail` 0) is Enter or
 * Space on the focused button, or assistive technology.
 */
function pressedByKeyboard(event: MouseEvent): boolean {
  return event.detail === 0;
}

async function leaveWorld(): Promise<void> {
  await world.leave();
  void router.push("/");
}

/** Leaving loses a live cell, so it is asked first; a spectator or an eaten player just goes. */
function askToLeave(): void {
  if (world.phase === "player" && !world.isDead) confirmingLeave.value = true;
  else void leaveWorld();
}

useBackHandler(() => {
  if (helpOpen.value) helpOpen.value = false;
  else if (settingsOpen.value) settingsOpen.value = false;
  else askToLeave();
});

/** The death screen's buttons from the keyboard: Enter plays again, W watches, Esc leaves. */
function onDeathKey(event: KeyboardEvent): void {
  if (helpOpen.value || event.repeat) return;
  if (event.key === "Escape" && !world.isDead) {
    // Esc closes what is open, or asks to leave.
    event.preventDefault();
    if (confirmingLeave.value) confirmingLeave.value = false;
    else if (settingsOpen.value) settingsOpen.value = false;
    else if (inWorld.value) askToLeave();
    return;
  }
  if (!world.isDead) return;
  if (event.key === "Enter") {
    event.preventDefault();
    void world.respawn();
  } else if (event.code === "KeyW") {
    // By key position, as in play, so W works in any keyboard layout.
    event.preventDefault();
    void world.join(WorldRole.SPECTATOR);
  } else if (event.key === "Escape") {
    event.preventDefault();
    void leaveWorld();
  }
}

onMounted(() => window.addEventListener("keydown", onDeathKey));
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onDeathKey);
  void world.leave();
});
</script>

<template>
  <div v-if="inWorld" class="fixed inset-0 overflow-hidden bg-[#04070b] text-white" data-testid="world">
    <WorldCanvas ref="canvas" class="absolute inset-0" />

    <div
      class="pointer-events-none absolute inset-0 flex flex-col justify-between gap-3 p-3"
      :inert="helpOpen"
      style="
        padding-top: max(0.75rem, env(safe-area-inset-top));
        padding-bottom: max(0.75rem, env(safe-area-inset-bottom));
        padding-left: max(0.75rem, env(safe-area-inset-left));
        padding-right: max(0.75rem, env(safe-area-inset-right));
      "
    >
      <div class="flex min-h-0 flex-1 items-start justify-between gap-3">
        <div class="pointer-events-auto relative flex flex-col items-start gap-2">
          <div class="flex gap-2">
            <button
              type="button"
              class="size-11 rounded-full bg-gray-950/70 text-lg ring-1 ring-white/10 hover:bg-gray-800"
              :aria-label="t.common.back"
              data-testid="world-leave"
              @click="askToLeave"
            >
              ←
            </button>
            <button
              type="button"
              class="size-11 rounded-full bg-gray-950/70 text-lg font-semibold ring-1 ring-white/10 hover:bg-gray-800"
              :aria-label="t.amoebae.help.title"
              data-testid="how-to-play"
              @click="helpOpen = true"
            >
              {{ ICONS.help }}
            </button>
            <button
              type="button"
              class="size-11 rounded-full bg-gray-950/70 text-lg ring-1 ring-white/10 hover:bg-gray-800"
              :aria-label="t.amoebae.settings.title"
              :aria-expanded="settingsOpen"
              data-testid="world-settings"
              @click="settingsOpen = !settingsOpen"
            >
              {{ ICONS.settings }}
            </button>
          </div>
          <div
            v-if="settingsOpen"
            class="absolute left-0 top-13 z-10 w-60 max-w-[calc(100vw-1.5rem)] space-y-2 rounded-xl bg-gray-950/90 p-3 text-sm ring-1 ring-white/10"
            data-testid="world-settings-panel"
          >
            <p class="font-semibold">{{ t.amoebae.settings.mass }}</p>
            <div class="grid grid-cols-2 gap-1" role="radiogroup" :aria-label="t.amoebae.settings.mass">
              <button
                v-for="choice in MASS_CHOICES"
                :key="choice"
                type="button"
                role="radio"
                :aria-checked="prefs.amoebaeMass === choice"
                class="h-10 rounded-lg px-2"
                :class="
                  prefs.amoebaeMass === choice
                    ? 'bg-emerald-600 font-semibold'
                    : 'bg-gray-800 hover:bg-gray-700'
                "
                @click="prefs.amoebaeMass = choice"
              >
                {{ t.amoebae.settings.massChoice[choice] }}
              </button>
            </div>
          </div>
          <div
            v-if="world.phase === 'player'"
            class="rounded-xl bg-gray-950/60 px-3 py-1.5 text-sm ring-1 ring-white/10"
            data-testid="world-mass"
          >
            <p class="font-semibold tabular-nums">{{ t.amoebae.mass(ownMass) }}</p>
            <p class="tabular-nums text-gray-300">{{ t.amoebae.best(world.best) }}</p>
            <p v-if="world.isProtected" class="text-emerald-300">{{ t.amoebae.protectedHint }}</p>
          </div>
        </div>
        <WorldOnlinePanel class="max-h-[min(70svh,100%)]" />
      </div>

      <div
        v-if="world.phase === 'player' && !world.isDead"
        class="flex justify-end gap-3 *:pointer-events-auto"
      >
        <button
          type="button"
          class="flex size-16 flex-col items-center justify-center rounded-full bg-sky-600/80 text-xs font-semibold ring-1 ring-white/20 active:bg-sky-500 sm:size-[4.5rem]"
          data-testid="world-eject"
          @pointerdown.prevent="canvas?.eject()"
          @click="(event) => pressedByKeyboard(event) && canvas?.eject()"
        >
          <span aria-hidden="true" class="text-xl leading-none">{{ ICONS.eject }}</span>
          {{ t.amoebae.eject }}
          <kbd
            class="mt-0.5 hidden rounded border border-white/30 px-1 font-mono text-[10px] leading-4 font-normal text-white/85 [@media(hover:hover)_and_(pointer:fine)]:inline-block"
            >{{ KEYS.eject }}</kbd
          >
        </button>
        <button
          type="button"
          class="flex size-16 flex-col items-center justify-center rounded-full bg-emerald-600/80 text-xs font-semibold ring-1 ring-white/20 active:bg-emerald-500 sm:size-[4.5rem]"
          data-testid="world-split"
          @pointerdown.prevent="canvas?.split()"
          @click="(event) => pressedByKeyboard(event) && canvas?.split()"
        >
          <span aria-hidden="true" class="text-xl leading-none">{{ ICONS.split }}</span>
          {{ t.amoebae.split }}
          <kbd
            class="mt-0.5 hidden rounded border border-white/30 px-1 font-mono text-[10px] leading-4 font-normal text-white/85 [@media(hover:hover)_and_(pointer:fine)]:inline-block"
            >{{ t.amoebae.spaceKey }}</kbd
          >
        </button>
      </div>

      <div
        v-if="world.phase === 'spectator'"
        class="pointer-events-auto mx-auto flex max-w-full flex-wrap items-center justify-center gap-2 rounded-2xl bg-gray-950/70 p-2 ring-1 ring-white/10"
        data-testid="world-spectating"
      >
        <span class="min-w-0 max-w-full px-2 text-center text-sm [overflow-wrap:anywhere]">{{
          watchingText
        }}</span>
        <button
          type="button"
          class="h-11 rounded-xl bg-gray-800 px-3 text-sm hover:bg-gray-700"
          data-testid="world-follow-leader"
          @click="world.follow({ kind: 'leader' })"
        >
          <span aria-hidden="true">{{ ICONS.leader }}</span> {{ t.amoebae.spectating.followLeader }}
        </button>
        <button
          type="button"
          class="size-11 rounded-xl bg-gray-800 text-lg hover:bg-gray-700"
          :aria-label="t.amoebae.spectating.zoomOut"
          @click="canvas?.zoomFree(1.4)"
        >
          {{ ICONS.zoomOut }}
        </button>
        <button
          type="button"
          class="size-11 rounded-xl bg-gray-800 text-lg hover:bg-gray-700"
          :aria-label="t.amoebae.spectating.zoomIn"
          @click="canvas?.zoomFree(1 / 1.4)"
        >
          {{ ICONS.zoomIn }}
        </button>
        <button
          type="button"
          class="h-11 rounded-xl bg-emerald-600 px-4 text-sm font-semibold hover:bg-emerald-500"
          data-testid="world-play"
          @click="world.join(WorldRole.PLAYER)"
        >
          {{ t.amoebae.spectating.play }}
        </button>
      </div>
    </div>

    <div
      v-if="world.isDead"
      class="absolute inset-0 flex items-center justify-center bg-gray-950/40 p-4"
      data-testid="world-died"
    >
      <div
        class="w-full max-w-xs space-y-3 rounded-2xl bg-panel p-5 text-center shadow-xl ring-1 ring-white/10"
      >
        <h2 class="text-xl font-semibold">{{ t.amoebae.died.title }}</h2>
        <p v-if="eatenByName" class="break-words text-gray-300">{{ t.amoebae.died.eatenBy(eatenByName) }}</p>
        <p class="tabular-nums text-gray-300">{{ t.amoebae.best(world.best) }}</p>
        <button
          type="button"
          class="h-12 w-full rounded-xl bg-emerald-600 font-semibold hover:bg-emerald-500 disabled:opacity-60"
          :disabled="world.respawning"
          data-testid="world-respawn"
          @click="world.respawn()"
        >
          {{ t.amoebae.died.respawn }}
          <kbd
            class="ml-2 hidden rounded border border-white/25 px-1.5 py-0.5 font-mono text-xs font-normal text-white/80 [@media(hover:hover)_and_(pointer:fine)]:inline-block"
            >{{ KEYS.respawn }}</kbd
          >
        </button>
        <button
          type="button"
          class="h-11 w-full rounded-xl bg-gray-800 hover:bg-gray-700"
          data-testid="world-died-watch"
          @click="world.join(WorldRole.SPECTATOR)"
        >
          {{ t.amoebae.died.watch }}
          <kbd
            class="ml-2 hidden rounded border border-white/25 px-1.5 py-0.5 font-mono text-xs font-normal text-white/80 [@media(hover:hover)_and_(pointer:fine)]:inline-block"
            >{{ KEYS.watch }}</kbd
          >
        </button>
        <button
          type="button"
          class="h-11 w-full rounded-xl hover:bg-white/5"
          data-testid="world-died-leave"
          @click="leaveWorld"
        >
          {{ t.amoebae.died.leave }}
          <kbd
            class="ml-2 hidden rounded border border-white/25 px-1.5 py-0.5 font-mono text-xs font-normal text-white/80 [@media(hover:hover)_and_(pointer:fine)]:inline-block"
            >{{ KEYS.leave }}</kbd
          >
        </button>
      </div>
    </div>

    <div
      v-if="!connection.isSignedIn"
      class="pointer-events-none absolute inset-x-0 top-1/3 flex justify-center px-4"
      role="status"
      data-testid="world-reconnecting"
    >
      <p class="rounded-xl bg-gray-950/85 px-4 py-2 text-center ring-1 ring-white/10">
        {{ t.amoebae.reconnecting }}
      </p>
    </div>
    <WorldHelp v-if="helpOpen" @close="helpOpen = false" />
    <ConfirmDialog
      v-if="confirmingLeave"
      :title="t.amoebae.leave.title"
      :message="t.amoebae.leave.message"
      :confirm-label="t.common.leave"
      :cancel-label="t.match.stay"
      @confirm="leaveWorld"
      @cancel="confirmingLeave = false"
    />
  </div>

  <template v-else>
    <AppHeader :title="t.amoebae.title" back="/" />
    <main class="mx-auto w-full max-w-xl flex-1 space-y-4 p-4">
      <section class="space-y-4 rounded-2xl bg-panel p-5" data-testid="world-intro">
        <div class="flex items-center gap-4">
          <span aria-hidden="true" class="text-5xl">{{ "🦠" }}</span>
          <div class="min-w-0">
            <h2 class="text-xl font-semibold">{{ t.amoebae.title }}</h2>
            <p class="text-gray-300">{{ t.amoebae.tagline }}</p>
          </div>
        </div>
        <p class="text-gray-300">{{ t.amoebae.intro }}</p>
        <p v-if="world.population && connection.isSignedIn" class="text-sm text-emerald-300">
          {{ t.amoebae.playing(world.population.people) }}
        </p>
        <div v-if="connection.isSignedIn" class="grid grid-cols-2 gap-3">
          <button
            type="button"
            class="h-12 rounded-xl bg-emerald-600 font-semibold hover:bg-emerald-500 disabled:opacity-60"
            :disabled="world.phase === 'joining'"
            data-testid="world-join-player"
            @click="world.join(WorldRole.PLAYER)"
          >
            {{ t.amoebae.play }}
          </button>
          <button
            type="button"
            class="h-12 rounded-xl bg-gray-700 font-semibold hover:bg-gray-600 disabled:opacity-60"
            :disabled="world.phase === 'joining'"
            data-testid="world-join-spectator"
            @click="world.join(WorldRole.SPECTATOR)"
          >
            {{ t.amoebae.watch }}
          </button>
        </div>
        <p v-else class="font-semibold text-amber-200" data-testid="world-sign-in-to-play">
          {{ signInHint }}
        </p>
        <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
          <button
            type="button"
            class="rounded-xl bg-white/5 px-3 py-2 text-sm ring-1 ring-white/10 hover:bg-white/10"
            data-testid="how-to-play"
            @click="helpOpen = true"
          >
            {{ t.amoebae.help.title }}
          </button>
          <button
            type="button"
            class="rounded-xl bg-white/5 px-3 py-2 text-sm ring-1 ring-white/10 hover:bg-white/10"
            data-testid="world-share"
            @click="share"
          >
            {{ ICONS.share }} {{ t.amoebae.shareLink }}
          </button>
        </div>
      </section>
      <SignInPanel v-if="!connection.isSignedIn" />
      <WorldHelp v-if="helpOpen" @close="helpOpen = false" />
    </main>
  </template>
</template>
