<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";

import { locale } from "@/i18n";
import { usePrefsStore } from "@/stores/prefs";
import { useWorldStore } from "@/stores/world";

import { type ScreenCamera, cellAt, paint, scaleFor, screenToWorld } from "./renderer";
import type { DrawnFrame } from "./snapshot-buffer";
import { DoubleTap, TouchGestures } from "./touch-gestures";

const world = useWorldStore();
const prefs = usePrefsStore();
const canvas = ref<HTMLCanvasElement | null>(null);

/** Steering goes out at most this often, and only when the target moved this far. */
const STEER_EVERY_MS = 50;
const STEER_MIN_MOVE = 3;
/** Free-camera moves go to the server at most this often. */
const CAMERA_EVERY_MS = 100;
/** Until the server says its eject interval (`AmoebaeRules.eject_interval_ticks`). */
const DEFAULT_EJECT_EVERY_TICKS = 3;
/** How fast the zoom follows the view (per second, exponential). */
const ZOOM_EASE = 6;
const MIN_FREE_HALF_SIDE = 200;
const DEFAULT_MAP_SIDE = 6000;
/**
 * The canvas starts as sharp as the screen (at most 2×) and gives up resolution when painting
 * takes longer than this on average: a tablet's big, dense screen costs more to fill than it
 * shows.
 */
const PAINT_BUDGET_MS = 8;
const PAINT_SAMPLES = 30;

let width = 0;
let height = 0;
let frameRequest = 0;
let lastFrameAt = 0;
const camera: ScreenCamera = { x: DEFAULT_MAP_SIDE / 2, y: DEFAULT_MAP_SIDE / 2, scale: 0.2 };
let shownHalfSide = 1000;

/** The free camera of a spectator: moved here at once, told to the server now and then. */
const free = { x: DEFAULT_MAP_SIDE / 2, y: DEFAULT_MAP_SIDE / 2, halfSide: 1500 };
let freeSentAt = 0;
let freeDirty = false;

/** Where the player points, in CSS pixels on the canvas; `null` until the first move. */
let pointer: { x: number; y: number } | null = null;
let steerSentAt = 0;
let steerSent = { x: Number.NaN, y: Number.NaN };
let splitPressed = false;
let ejectPressed = false;
let ejectSentAt = Number.NEGATIVE_INFINITY;

/** Pointers down, for dragging and pinching the free camera. */
const touches = new Map<number, { x: number; y: number }>();
const gestures = new TouchGestures();
const spectatorTaps = new DoubleTap();
/** The frame on screen, for picking a cell under the pointer. */
let shownFrame: DrawnFrame | null = null;

let density = Math.min(2, window.devicePixelRatio || 1);
let paintTotalMs = 0;
let paintSamples = 0;

/** Who plays as plain arrays by slot: the store is reactive, and these run for every cell. */
let hues: (number | undefined)[] = [];
let names: string[] = [];
watch(
  [() => world.players, locale],
  () => {
    hues = [];
    names = [];
    for (const player of world.players.values()) {
      hues[player.slot] = player.hue;
      names[player.slot] = world.nameOf(player.slot);
    }
  },
  { immediate: true },
);

const mapSide = () => world.rules?.mapSide || DEFAULT_MAP_SIDE;

function resize(): void {
  const element = canvas.value;
  if (!element) return;
  const box = element.getBoundingClientRect();
  width = box.width;
  height = box.height;
  element.width = Math.round(width * density);
  element.height = Math.round(height * density);
}

function sendSteering(now: number, force: boolean): void {
  if (world.phase !== "player") return;
  if (!pointer) {
    // No finger on the field: a press leaves the pieces going where they were.
    if (force) {
      world.steer(null, splitPressed, ejectPressed);
      splitPressed = ejectPressed = false;
    }
    return;
  }
  const target = screenToWorld(camera, width, height, pointer.x, pointer.y);
  const moved = Math.hypot(target.x - steerSent.x, target.y - steerSent.y);
  const due = now - steerSentAt >= STEER_EVERY_MS && (moved >= STEER_MIN_MOVE || Number.isNaN(moved));
  if (!force && !due) return;
  world.steer(target, splitPressed, ejectPressed);
  splitPressed = ejectPressed = false;
  steerSent = target;
  steerSentAt = now;
}

function sendFreeCamera(now: number): void {
  // A pan still waiting when the spectator picked someone to follow is dropped, not sent late.
  if (world.camera.kind !== "free") freeDirty = false;
  if (!freeDirty || now - freeSentAt < CAMERA_EVERY_MS) return;
  freeDirty = false;
  freeSentAt = now;
  world.moveFreeCamera(free.x, free.y, free.halfSide);
}

function draw(now: number): void {
  frameRequest = requestAnimationFrame(draw);
  const element = canvas.value;
  const context = element?.getContext("2d");
  if (!element || !context) return;
  const seconds = Math.min(0.1, (now - (lastFrameAt || now)) / 1000);
  lastFrameAt = now;
  context.setTransform(element.width / Math.max(1, width), 0, 0, element.height / Math.max(1, height), 0, 0);

  const frame = world.buffer.frameAt(now);
  shownFrame = frame;
  if (!frame) {
    context.fillStyle = "#04070b";
    context.fillRect(0, 0, width, height);
    return;
  }
  const freeCamera = world.phase === "spectator" && world.camera.kind === "free";
  const targetHalfSide = freeCamera ? free.halfSide : frame.viewHalfSide;
  shownHalfSide += (targetHalfSide - shownHalfSide) * (1 - Math.exp(-seconds * ZOOM_EASE));
  camera.x = freeCamera ? free.x : frame.viewX;
  camera.y = freeCamera ? free.y : frame.viewY;
  camera.scale = scaleFor(shownHalfSide, width, height);
  if (!freeCamera) {
    free.x = camera.x;
    free.y = camera.y;
    free.halfSide = Math.max(MIN_FREE_HALF_SIDE, shownHalfSide);
  }

  const ownSlot = world.phase === "player" ? (world.joined?.slot ?? null) : null;
  const ownMassShown = prefs.amoebaeMass === "own";
  const paintStarted = performance.now();
  paint(context, {
    frame,
    camera,
    width,
    height,
    time: now / 1000,
    mapSide: mapSide(),
    foodRadius: world.rules?.foodRadius || 9,
    ejectedRadius: world.rules?.ejectedRadius || 35,
    hueOf: (slot) => hues[slot],
    nameOf: (slot) => names[slot] ?? "",
    showsMass: (slot) => ownMassShown && slot === ownSlot,
  });
  measurePaint(performance.now() - paintStarted);
  // Two fingers held on the field keep ejecting (at the server's pace).
  if (world.phase === "player" && gestures.ejecting) eject();

  sendSteering(now, false);
  sendFreeCamera(now);
}

function measurePaint(ms: number): void {
  if (density <= 1) return;
  paintTotalMs += ms;
  paintSamples += 1;
  if (paintSamples < PAINT_SAMPLES) return;
  if (paintTotalMs / paintSamples > PAINT_BUDGET_MS) {
    density = Math.max(1, density - 0.5);
    resize();
  }
  paintTotalMs = 0;
  paintSamples = 0;
}

function localPoint(event: MouseEvent): { x: number; y: number } {
  const box = canvas.value?.getBoundingClientRect();
  return { x: event.clientX - (box?.left ?? 0), y: event.clientY - (box?.top ?? 0) };
}

function zoomFree(factor: number): void {
  free.halfSide = Math.min(mapSide() * 0.75, Math.max(MIN_FREE_HALF_SIDE, free.halfSide * factor));
  if (world.camera.kind !== "free") world.follow({ kind: "free" });
  freeDirty = true;
}

function onPointerDown(event: PointerEvent): void {
  canvas.value?.setPointerCapture(event.pointerId);
  const point = localPoint(event);
  if (world.phase === "player") {
    if (event.pointerType === "mouse") {
      pointer = point;
      return;
    }
    fingerDown(event.pointerId, point);
    return;
  }
  // A double tap on a cell follows its player.
  if (
    event.pointerType !== "mouse" &&
    touches.size === 0 &&
    spectatorTaps.tap(point.x, point.y, performance.now())
  ) {
    followCellAt(point);
  }
  touches.set(event.pointerId, point);
}

/** A spectator double-clicked (or double-tapped) the screen: follow the player whose cell it is. */
function followCellAt(point: { x: number; y: number }): void {
  if (world.phase !== "spectator" || !shownFrame) return;
  const spot = screenToWorld(camera, width, height, point.x, point.y);
  const cell = cellAt(shownFrame.cells, spot.x, spot.y);
  if (cell) world.follow({ kind: "follow", slot: cell.owner });
}

function onDoubleClick(event: MouseEvent): void {
  followCellAt(localPoint(event));
}

function onPointerMove(event: PointerEvent): void {
  const point = localPoint(event);
  if (world.phase === "player") {
    // A mouse steers by hovering; a finger only while it touches, and only the steering one.
    if (event.pointerType === "mouse") pointer = point;
    else if (gestures.isSteering(event.pointerId)) pointer = point;
    return;
  }
  const previous = touches.get(event.pointerId);
  if (!previous) return;
  if (touches.size >= 2) {
    const others = [...touches.entries()].filter(([id]) => id !== event.pointerId);
    const other = others[0]?.[1];
    if (other) {
      const before = Math.hypot(previous.x - other.x, previous.y - other.y);
      const after = Math.hypot(point.x - other.x, point.y - other.y);
      if (before > 0 && after > 0) zoomFree(before / after);
    }
  } else {
    free.x -= (point.x - previous.x) / camera.scale;
    free.y -= (point.y - previous.y) / camera.scale;
    free.x = Math.min(mapSide(), Math.max(0, free.x));
    free.y = Math.min(mapSide(), Math.max(0, free.y));
    if (world.camera.kind !== "free") world.follow({ kind: "free" });
    freeDirty = true;
  }
  touches.set(event.pointerId, point);
}

function fingerDown(id: number, point: { x: number; y: number }): void {
  const asked = gestures.down(id, point.x, point.y, performance.now());
  if (asked === "eject") {
    eject();
    return;
  }
  pointer = point;
  if (asked === "split") split();
}

function onPointerUp(event: PointerEvent): void {
  touches.delete(event.pointerId);
  if (event.pointerType !== "mouse" && !gestures.up(event.pointerId)) return;
  // The finger is gone: its last point goes out (a quick tap or swipe may not have been sent
  // yet), then the pieces swim on to it instead of chasing the screen point as the camera moves.
  // A mouse keeps steering by hovering.
  if (event.pointerType === "mouse") return;
  // A cancelled touch (the system took it) carries no point; the last move's point stands.
  if (world.phase === "player" && pointer) {
    if (event.type === "pointerup") pointer = localPoint(event);
    sendSteering(performance.now(), true);
  }
  pointer = null;
}

function onWheel(event: WheelEvent): void {
  if (world.phase !== "spectator") return;
  event.preventDefault();
  zoomFree(Math.exp(event.deltaY * 0.0015));
}

function split(): void {
  splitPressed = true;
  sendSteering(performance.now(), true);
}

function eject(): void {
  // The server ejects at most this often; a held key or button need not ask faster.
  const now = performance.now();
  const everyTicks = world.rules?.ejectIntervalTicks || DEFAULT_EJECT_EVERY_TICKS;
  if (now - ejectSentAt < world.tickMs * everyTicks) return;
  ejectSentAt = now;
  ejectPressed = true;
  sendSteering(now, true);
}

function onKey(event: KeyboardEvent): void {
  // Dead, the death screen's own keys apply (W watches rather than ejects).
  if (world.phase !== "player" || world.isDead || document.querySelector("[role=dialog]")) return;
  const focused = event.target instanceof Element ? event.target : null;
  if (focused?.closest("input, textarea, select")) return;
  // Space on a focused button presses the button; W still ejects.
  if (event.code === "Space" && focused?.closest("button, a")) return;
  // By key position, so W works in any keyboard layout.
  if (event.code === "Space") {
    event.preventDefault();
    if (!event.repeat) split();
  } else if (event.code === "KeyW") {
    event.preventDefault();
    eject();
  }
}

// After (re)joining the server waits for a target: send the next one even if the pointer is still.
watch(
  () => world.joined,
  () => (steerSent = { x: Number.NaN, y: Number.NaN }),
);

let observer: ResizeObserver | null = null;
onMounted(() => {
  resize();
  observer = new ResizeObserver(resize);
  if (canvas.value) observer.observe(canvas.value);
  window.addEventListener("keydown", onKey);
  frameRequest = requestAnimationFrame(draw);
});
onBeforeUnmount(() => {
  cancelAnimationFrame(frameRequest);
  observer?.disconnect();
  window.removeEventListener("keydown", onKey);
});

defineExpose({ split, eject, zoomFree });
</script>

<template>
  <canvas
    ref="canvas"
    class="block size-full touch-none select-none"
    data-testid="world-canvas"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @wheel="onWheel"
    @dblclick="onDoubleClick"
    @contextmenu.prevent
  />
</template>
