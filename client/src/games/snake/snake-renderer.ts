import {
  SnakeDeadSnakeBehavior,
  type SnakeDirection,
  type SnakeSeatView,
  type SnakeView,
  SnakeWallCollisionMode,
} from "@/proto/minigames/v2/snake_pb";
import type { CanvasSize } from "@/render/use-canvas";

import {
  type CellPosition,
  type FieldSize,
  type GridCell,
  sameCell,
  stepOf,
  wrappedCopies,
} from "./snake-geometry";
import { type RgbColor, cssColor, deadSnakeColor, snakeColor, tintedBySprite } from "./snake-palette";
import { type CentrelinePoint, sampleCentreline } from "./snake-centreline";
import { type Crash, crashesOf } from "./snake-crash";
import { type SnakeBodyPath, snakeBodyPath } from "./snake-path";
import type { SnakeSpriteSheet } from "./snake-sprite-sheet";
import { TUBE } from "./snake-sprites";

export interface SnakeScene {
  readonly view: SnakeView;
  /** The view one tick earlier; rendering runs from it to `view` as `progress` goes 0..1. */
  readonly previous: SnakeView | null;
  readonly progress: number;
  /** Apple and head sprites; `null` until they load (plain shapes are drawn meanwhile). */
  readonly sprites: SnakeSpriteSheet | null;
}

export interface BoardLayout {
  readonly cellSize: number;
  readonly originX: number;
  readonly originY: number;
}

// Dark grass in the app's palette: bright seat colours and the red apple stand out on it.
const GROUND_LIGHT = "#1d3527";
const GROUND_DARK = "#192e22";
const BORDER_COLOR = "#3f8a5a";
/** The ring that points out the viewer's snake at the start fades out within these first ms. */
const YOU_RING_MS = 5_000;
const FOOD_COLOR = "#ef4444";
const YOU_RING_COLOR = "rgb(255 255 255 / 0.85)";
/** A snake flashes this colour in the tick it crashes, then fades to a dim version of its own. */
const CRASH_FLASH: RgbColor = { red: 248, green: 72, blue: 72 };
const CRASH_FILL = "#ef4444";
const CRASH_OUTLINE = "#450a0a";
const CRASH_CORE = "#fde68a";
const CRASH_BURST = "#fbbf24";

/** Largest whole-pixel cells that fit, centred. */
export function fitField(canvas: CanvasSize, field: FieldSize): BoardLayout {
  const fit = Math.min(canvas.width / field.width, canvas.height / field.height);
  const cellSize = fit >= 1 ? Math.floor(fit) : fit;
  return {
    cellSize,
    originX: Math.floor((canvas.width - cellSize * field.width) / 2),
    originY: Math.floor((canvas.height - cellSize * field.height) / 2),
  };
}

interface Frame {
  readonly context: CanvasRenderingContext2D;
  readonly scene: SnakeScene;
  readonly field: FieldSize;
  readonly cellSize: number;
}

export function drawSnakeScene(
  context: CanvasRenderingContext2D,
  canvas: CanvasSize,
  scene: SnakeScene,
): void {
  context.clearRect(0, 0, canvas.width, canvas.height);
  const field = { width: scene.view.fieldWidth, height: scene.view.fieldHeight };
  if (field.width <= 0 || field.height <= 0) return;
  const layout = fitField(canvas, field);
  const frame: Frame = { context, scene, field, cellSize: layout.cellSize };
  const fieldWidthPx = field.width * layout.cellSize;
  const fieldHeightPx = field.height * layout.cellSize;

  context.save();
  context.translate(layout.originX, layout.originY);
  drawGround(frame);
  const crashes = crashesOf(scene.view, scene.previous);
  // Under the snakes, so a dead one's face shows over its star; not clipped to the field, as a
  // crash into a wall is on its edge.
  for (const crash of crashes) drawCrash(frame, crash, "star");
  context.save();
  context.beginPath();
  context.rect(0, 0, fieldWidthPx, fieldHeightPx);
  context.clip();
  drawFood(frame);
  for (const seat of drawingOrder(scene.view)) drawSnake(frame, seat);
  context.restore();
  drawBorder(frame, fieldWidthPx, fieldHeightPx);
  for (const crash of crashes) drawCrash(frame, crash, "burst");
  context.restore();
}

/** The checkered ground as a pattern of two by two cells, made once per cell size. */
let groundTile: { cellSize: number; pattern: CanvasPattern } | null = null;

function groundPattern(context: CanvasRenderingContext2D, cellSize: number): CanvasPattern | null {
  if (groundTile?.cellSize === cellSize) return groundTile.pattern;
  const tile = document.createElement("canvas");
  tile.width = tile.height = Math.max(1, Math.round(cellSize * 2));
  const tileContext = tile.getContext("2d");
  if (!tileContext) return null;
  tileContext.fillStyle = GROUND_LIGHT;
  tileContext.fillRect(0, 0, tile.width, tile.height);
  tileContext.fillStyle = GROUND_DARK;
  tileContext.fillRect(0, 0, cellSize, cellSize);
  tileContext.fillRect(cellSize, cellSize, cellSize, cellSize);
  const pattern = context.createPattern(tile, "repeat");
  if (!pattern) return null;
  groundTile = { cellSize, pattern };
  return pattern;
}

// One fill with a cached pattern: drawing the cells one by one cost hundreds of rectangles a frame.
function drawGround({ context, field, cellSize }: Frame): void {
  context.fillStyle = groundPattern(context, cellSize) ?? GROUND_LIGHT;
  context.fillRect(0, 0, field.width * cellSize, field.height * cellSize);
}

function drawBorder({ context, scene }: Frame, width: number, height: number): void {
  context.strokeStyle = BORDER_COLOR;
  context.lineWidth = 2;
  // Dashed edges tell that snakes pass through them.
  context.setLineDash(scene.view.wallCollisionMode === SnakeWallCollisionMode.WRAP_AROUND ? [6, 6] : []);
  context.strokeRect(-1, -1, width + 2, height + 2);
  context.setLineDash([]);
}

function drawFood(frame: Frame): void {
  const { view, previous, progress } = frame.scene;
  for (const food of view.food) {
    const spawned = previous !== null && !previous.food.some((earlier) => sameCell(earlier, food));
    drawApple(frame, food, spawned ? easeOutBack(progress) : 1);
  }
  // Eaten food stays until the head that eats it has slid over it.
  for (const food of previous?.food ?? []) {
    if (!view.food.some((remaining) => sameCell(remaining, food))) drawApple(frame, food, 1);
  }
}

/**
 * Eating, in real time where it must read the same at every speed (a fast tick is 120 ms): the
 * mouth starts opening at food straight ahead `MOUTH_OPENING_MS` before the head is on it, is
 * wide open from `MOUTH_OPEN_MS` before and shuts within `MOUTH_SHUT_MS` after. Then the head
 * widens in a gulp for `GULP_MS`, and what it swallowed is a lump behind it that stays where it
 * was eaten as the body slides on, gone within `LUMP_MS`.
 */
const MOUTH_OPENING_MS = 300;
const MOUTH_OPEN_MS = 80;
const MOUTH_SHUT_MS = 70;
const GULP_MS = 300;
/** The head's widening with the mouth wide open, and at the height of a gulp. */
const MOUTH_GIRTH = 0.16;
const GULP_GIRTH = 0.24;
/** The eaten apple shrinks to this as the head slides onto it, going into the mouth. */
const APPLE_IN_MOUTH = 0.7;
/** The apple in the mouth stays this far in front of the head's centre (cells) until swallowed. */
const APPLE_HELD_AHEAD = 0.3;
/** A lump's widening of the body at its height, as a share of its width. */
const LUMP_SWELL = 0.5;
const LUMP_MS = 340;
/** How long a lump is along the body (cells; the bell curve's width). */
const LUMP_LENGTH = 0.42;

function easeOutBack(progress: number): number {
  const overshoot = 1.7;
  const t = progress - 1;
  return 1 + (overshoot + 1) * t * t * t + overshoot * t * t;
}

function drawApple(frame: Frame, cell: GridCell, scale: number): void {
  drawAppleAt(frame, { x: cell.x + 0.5, y: cell.y + 0.5 }, scale);
}

function drawAppleAt({ context, scene, cellSize }: Frame, centre: CellPosition, scale: number): void {
  // The pop-in easing starts a hair below zero; a negative size would make arc() throw.
  const size = cellSize * Math.max(0, scale);
  const x = centre.x * cellSize - size / 2;
  const y = centre.y * cellSize - size / 2;
  if (scene.sprites) {
    scene.sprites.drawApple(context, x, y, size);
    return;
  }
  context.fillStyle = FOOD_COLOR;
  context.beginPath();
  context.arc(x + size / 2, y + size / 2, size * 0.4, 0, Math.PI * 2);
  context.fill();
}

/** Dead snakes underneath, the viewer's own snake on top. */
function drawingOrder(view: SnakeView): SnakeSeatView[] {
  const rank = (seat: SnakeSeatView) => (!seat.alive ? 0 : seat.slot === view.you ? 2 : 1);
  return [...view.snakes].sort((first, second) => rank(first) - rank(second));
}

function snakeOpacity(
  seat: SnakeSeatView,
  previousSeat: SnakeSeatView | undefined,
  scene: SnakeScene,
): number {
  if (seat.alive || scene.view.deadSnakeBehavior === SnakeDeadSnakeBehavior.STAY_ON_FIELD) return 1;
  // A disappearing snake fades out during the tick it died in; the one that ended the match stays.
  if (!previousSeat?.alive) return 0;
  return scene.view.end ? 1 : 1 - scene.progress;
}

function drawSnake(frame: Frame, seat: SnakeSeatView): void {
  const { context, scene, field } = frame;
  const previousSeat = scene.previous?.snakes[seat.slot];
  const opacity = snakeOpacity(seat, previousSeat, scene);
  if (opacity <= 0) return;
  const previousBody = seat.alive && previousSeat ? previousSeat.body : null;
  const moving = snakeBodyPath(seat.body, seat.direction, previousBody, field, scene.progress);
  if (!moving) return;
  const color = seat.alive
    ? snakeColor(seat.slot)
    : previousSeat?.alive
      ? mixed(CRASH_FLASH, deadSnakeColor(seat.slot), scene.progress)
      : deadSnakeColor(seat.slot);
  // Sampled once: the copies across a wrap-around border are the same line, shifted.
  const line = sampleCentreline(moving.points);
  const path = { ...moving, heading: headingAlong(line) ?? moving.heading };
  context.save();
  context.globalAlpha = opacity;
  // The centre line may run past a wrap-around border; shifted copies show the part that
  // re-enters on the other side (the field clip hides the rest).
  for (const shift of borderShifts(path.points, field)) {
    context.save();
    context.translate(shift.x * frame.cellSize, shift.y * frame.cellSize);
    drawBody(frame, line, color, seat.alive ? lumpOf(seat, scene, line) : null);
    if (!seat.alive) drawDeadTongue(frame, path);
    const mouth = seat.alive ? mouthOpening(seat, path, scene, field) : 0;
    const girth = seat.alive ? headGirth(seat, scene, mouth) : 1;
    drawMouthInside(frame, path, girth, mouth);
    if (mouth > 0) drawEatenApple(frame, path, seat);
    drawHead(frame, path, color, girth, mouth);
    if (!seat.alive) drawDeadEyes(frame, path, color);
    context.restore();
  }
  if (seat.alive && seat.slot === scene.view.you) drawYouRing(frame, path.points[0]);
  context.restore();
}

/**
 * Where the head looks: along the body behind it, from the centre line [`HEAD_LOOKBACK`] back to
 * the head. Turning with the curve, the head stays on the body; turned on the spot, as the head
 * cell's centre went round a corner, its back swung out past the body's side.
 */
function headingAlong(line: readonly CentrelinePoint[]): number | null {
  const [head] = line;
  if (!head) return null;
  const back = line.find((point) => point.fromTail <= head.fromTail - HEAD_LOOKBACK) ?? line.at(-1) ?? head;
  if (Math.hypot(head.x - back.x, head.y - back.y) < 1e-3) return null;
  return Math.atan2(head.y - back.y, head.x - back.x);
}

/** Offsets (in cells) of the copies of a line that overlap the field. */
function borderShifts(points: readonly CellPosition[], field: FieldSize): CellPosition[] {
  const xs = points.map((point) => point.x);
  const ys = points.map((point) => point.y);
  const minX = Math.min(...xs) - 1;
  const maxX = Math.max(...xs) + 1;
  const minY = Math.min(...ys) - 1;
  const maxY = Math.max(...ys) + 1;
  const shifts: CellPosition[] = [];
  for (const x of [-field.width, 0, field.width]) {
    for (const y of [-field.height, 0, field.height]) {
      if (maxX + x > 0 && minX + x < field.width && maxY + y > 0 && minY + y < field.height)
        shifts.push({ x, y });
    }
  }
  return shifts;
}

/** How far back along the body (cells) the head takes its heading from. */
const HEAD_LOOKBACK = 0.45;
/** Head drawn as a plain disc until the sprite sheet has loaded. */
const FALLBACK_HEAD_RADIUS = 0.4;
/** The tail narrows over this length (cells) to TAIL_TIP of the tube's width. */
const TAIL_TAPER = 2.4;
const TAIL_TIP = 0.32;
/** The taper outline starts this far inside the full-width stroke, so no seam shows. */
const TAPER_OVERLAP = 0.1;
/** The body's last stretch at the head (cells), drawn with round ends; the head covers it. */
const NECK = 0.5;
/** Spots along the back, this far apart (cells). A whole fraction of a cell, so the pattern
 * lines up again after every tick's one-cell step. */
const SPOT_SPACING = 0.5;
/** No spots this close to the head: the head sprite covers it. */
const SPOT_HEAD_CLEARANCE = 0.55;

/** Width of the tube at `fromTail` cells from the tail end, as a share of the full width. */
function bodyWidthAt(fromTail: number, taper: number): number {
  if (fromTail >= taper) return 1;
  // Quarter sine: the body keeps its girth for most of the taper and narrows near the end.
  return TAIL_TIP + (1 - TAIL_TIP) * Math.sin(((fromTail / taper) * Math.PI) / 2);
}

/**
 * The v1 tube along the centre line (outline, side bands, centre, recoloured for the seat),
 * narrowing towards the tail, with spots that sit on the body itself: they are counted from the
 * tail end, so they slide forward with the snake and show it moving.
 */
function drawBody(frame: Frame, line: readonly CentrelinePoint[], color: RgbColor, lump: Lump | null): void {
  const { context, cellSize } = frame;
  const length = line[0]?.fromTail ?? 0;
  if (line.length < 2 || length <= 0) return;
  const taper = Math.min(TAIL_TAPER, length * 0.4);
  // The full-width part is one stroke; the taper is a filled outline per layer, so the three
  // bands narrow together and the edge stays smooth. The stroke's ends are cut square, for the
  // taper to continue it; at the head end a square corner showed beside a head turning round a
  // corner, so the last bit there is a stroke of its own with round ends over it.
  const neckStart = Math.max(taper, length - NECK);
  const full = strokeVertices(line.filter((point) => point.fromTail >= taper && point.fromTail <= neckStart));
  const neck = strokeVertices(line.filter((point) => point.fromTail >= neckStart));
  const tail = line.filter((point) => point.fromTail <= taper + TAPER_OVERLAP);
  const layers = [
    { width: TUBE.width, sheetColor: TUBE.outline },
    { width: TUBE.width - 2 * TUBE.outlineWidth, sheetColor: TUBE.side },
    { width: TUBE.centreWidth, sheetColor: TUBE.centre },
  ];
  for (const layer of layers) {
    const style = cssColor(tintedBySprite(color, layer.sheetColor));
    context.lineJoin = "round";
    context.lineWidth = layer.width * cellSize;
    context.strokeStyle = style;
    strokeAlong(context, full, "butt", cellSize);
    strokeAlong(context, neck, "round", cellSize);
    fillTaper(context, tail, taper, layer.width * cellSize, cellSize, style);
    if (lump) fillLump(context, line, lump, taper, layer.width * cellSize, cellSize, style);
  }
  drawSpots(frame, line, length, taper, color);
}

function strokeAlong(
  context: CanvasRenderingContext2D,
  points: readonly CentrelinePoint[],
  cap: CanvasLineCap,
  cellSize: number,
): void {
  if (points.length < 2) return;
  context.beginPath();
  for (const [index, point] of points.entries()) {
    if (index === 0) context.moveTo(point.x * cellSize, point.y * cellSize);
    else context.lineTo(point.x * cellSize, point.y * cellSize);
  }
  context.lineCap = cap;
  context.stroke();
}

/**
 * The points a stroke needs: the corners' arcs, and only the ends of each straight run. The line
 * is sampled finely everywhere (spots and the taper read it), but a straight run's inner points
 * add nothing to a stroke and cost the canvas thousands of vertices a frame.
 */
export function strokeVertices(line: readonly CentrelinePoint[]): CentrelinePoint[] {
  const sameDirection = (a: CentrelinePoint | undefined, b: CentrelinePoint | undefined) =>
    a !== undefined && b !== undefined && Math.abs(a.angle - b.angle) < 1e-9;
  return line.filter(
    (point, index) => !sameDirection(line[index - 1], point) || !sameDirection(point, line[index + 1]),
  );
}

/**
 * The narrowing end of one tube layer as a filled outline: both edges offset from the centre
 * line by half the width there, closed by a round tip.
 */
function fillTaper(
  context: CanvasRenderingContext2D,
  tail: readonly CentrelinePoint[],
  taper: number,
  width: number,
  cellSize: number,
  style: string,
): void {
  if (tail.length < 2) return;
  const edge = (point: CentrelinePoint, side: 1 | -1) => {
    const half = (width * bodyWidthAt(point.fromTail, taper)) / 2;
    return {
      x: point.x * cellSize - Math.sin(point.angle) * half * side,
      y: point.y * cellSize + Math.cos(point.angle) * half * side,
    };
  };
  context.beginPath();
  for (const [index, point] of tail.entries()) {
    const left = edge(point, 1);
    if (index === 0) context.moveTo(left.x, left.y);
    else context.lineTo(left.x, left.y);
  }
  const tip = tail.at(-1);
  if (tip) {
    const radius = (width * bodyWidthAt(0, taper)) / 2;
    // Around the far side of the tail end, from the left edge to the right one.
    context.arc(tip.x * cellSize, tip.y * cellSize, radius, tip.angle + Math.PI / 2, tip.angle - Math.PI / 2);
  }
  for (const point of [...tail].reverse()) {
    const right = edge(point, -1);
    context.lineTo(right.x, right.y);
  }
  context.closePath();
  context.fillStyle = style;
  context.fill();
}

function drawSpots(
  frame: Frame,
  line: readonly CentrelinePoint[],
  length: number,
  taper: number,
  color: RgbColor,
): void {
  const { context, cellSize } = frame;
  context.save();
  context.fillStyle = cssColor(tintedBySprite(color, TUBE.outline));
  context.globalAlpha *= 0.7;
  // `line` runs head first, so its distances from the tail fall; walk them with one cursor. All
  // spots go into one path: a fill per spot was dozens of draw calls a frame for a long snake.
  context.beginPath();
  let index = line.length - 1;
  for (let at = SPOT_SPACING; at < length - SPOT_HEAD_CLEARANCE; at += SPOT_SPACING) {
    while (index > 0 && (line[index - 1]?.fromTail ?? Infinity) <= at) index--;
    const point = line[index];
    if (!point) break;
    const size = bodyWidthAt(at, taper) * cellSize;
    context.moveTo(
      point.x * cellSize + size * 0.1 * Math.cos(point.angle),
      point.y * cellSize + size * 0.1 * Math.sin(point.angle),
    );
    context.ellipse(
      point.x * cellSize,
      point.y * cellSize,
      size * 0.1,
      size * 0.065,
      point.angle,
      0,
      Math.PI * 2,
    );
  }
  context.fill();
  context.restore();
}

const smooth = (t: number) => {
  const clamped = Math.min(1, Math.max(0, t));
  return clamped * clamped * (3 - 2 * clamped);
};

/** Swallowed food: where in the body (cells from the tail end), how much it widens it there. */
interface Lump {
  readonly fromTail: number;
  readonly swell: number;
}

/** Milliseconds since the head was on the food it ate last (negative while it slides onto it). */
function sinceLastMeal(seat: SnakeSeatView, scene: SnakeScene): number | null {
  if (seat.lastMealTick === undefined) return null;
  const { view, progress } = scene;
  // The head is on the food's cell at the end of the tick it eats in.
  return (Number(view.tick - seat.lastMealTick) - 1 + progress) * view.tickIntervalMs;
}

/**
 * The lump of the food just swallowed: it stays on the cell it was eaten on, so the body slides
 * on through it, rises behind the head and goes down within [`LUMP_MS`].
 */
function lumpOf(seat: SnakeSeatView, scene: SnakeScene, line: readonly CentrelinePoint[]): Lump | null {
  const since = sinceLastMeal(seat, scene);
  if (since === null || since <= 0 || since >= LUMP_MS) return null;
  const behindHead = since / scene.view.tickIntervalMs;
  const fromTail = (line[0]?.fromTail ?? 0) - behindHead;
  const swell = LUMP_SWELL * smooth(behindHead / 0.5) * (1 - smooth(since / LUMP_MS));
  return fromTail > 0 && swell > 0.01 ? { fromTail, swell } : null;
}

/** One tube layer's lump, as discs along the centre line widened by a bell curve. */
function fillLump(
  context: CanvasRenderingContext2D,
  line: readonly CentrelinePoint[],
  lump: Lump,
  taper: number,
  width: number,
  cellSize: number,
  style: string,
): void {
  const reach = 2.5 * LUMP_LENGTH;
  context.beginPath();
  // `line` runs head first, its distances from the tail falling, and the lump is near the head;
  // every other point is enough for discs this wide.
  for (let index = 0; index < line.length; index += 2) {
    const point = line[index];
    if (!point) break;
    const offset = point.fromTail - lump.fromTail;
    if (offset > reach) continue;
    if (offset < -reach) break;
    const bell = Math.exp(-((offset / LUMP_LENGTH) ** 2));
    const radius = (width * bodyWidthAt(point.fromTail, taper) * (1 + lump.swell * bell)) / 2;
    context.moveTo(point.x * cellSize + radius, point.y * cellSize);
    context.arc(point.x * cellSize, point.y * cellSize, radius, 0, Math.PI * 2);
  }
  context.fillStyle = style;
  context.fill();
}

/**
 * Milliseconds until the head is on food straight ahead, or on the food it eats this tick
 * (negative once it is, while the mouth shuts); `null` when there is none near enough to open
 * the mouth for. With the direction it is on the way in.
 */
function timeToBite(
  seat: SnakeSeatView,
  scene: SnakeScene,
  field: FieldSize,
): { ms: number; direction: SnakeDirection } | null {
  const { view } = scene;
  const tickMs = view.tickIntervalMs;
  const since = sinceLastMeal(seat, scene);
  if (since !== null && since < MOUTH_SHUT_MS) return { ms: -since, direction: seat.direction };
  const [head] = seat.body;
  if (!head) return null;
  const direction = seat.queuedTurns[0] ?? seat.direction;
  const reach = Math.ceil(MOUTH_OPENING_MS / tickMs);
  let cell: GridCell | null = head;
  for (let cells = 1; cells <= reach && cell; cells++) {
    cell = cellAhead(cell, direction, view.wallCollisionMode, field);
    const ahead = cell;
    if (ahead && view.food.some((food) => sameCell(food, ahead))) {
      return { ms: (cells + 1 - scene.progress) * tickMs, direction };
    }
  }
  return null;
}

function cellAhead(
  cell: GridCell,
  direction: SnakeDirection,
  walls: SnakeWallCollisionMode,
  field: FieldSize,
): GridCell | null {
  const step = stepOf(direction);
  const x = cell.x + step.dx;
  const y = cell.y + step.dy;
  if (walls === SnakeWallCollisionMode.WRAP_AROUND) {
    return { x: (x + field.width) % field.width, y: (y + field.height) % field.height };
  }
  return x >= 0 && y >= 0 && x < field.width && y < field.height ? { x, y } : null;
}

/** How wide open the mouth is, 0 shut to 1: open only as far as the head faces the food. */
function mouthOpening(seat: SnakeSeatView, path: SnakeBodyPath, scene: SnakeScene, field: FieldSize): number {
  const bite = timeToBite(seat, scene, field);
  if (!bite || bite.ms >= MOUTH_OPENING_MS) return 0;
  const step = stepOf(bite.direction);
  const facing = Math.max(0, Math.cos(Math.atan2(step.dy, step.dx) - path.heading)) ** 6;
  const opening =
    bite.ms > MOUTH_OPEN_MS
      ? smooth((MOUTH_OPENING_MS - bite.ms) / (MOUTH_OPENING_MS - MOUTH_OPEN_MS))
      : bite.ms > 0
        ? 1
        : 1 - smooth(-bite.ms / MOUTH_SHUT_MS);
  return facing * opening;
}

/** How many times its width the head is: the jaws spread as the mouth opens, then a gulp. */
function headGirth(seat: SnakeSeatView, scene: SnakeScene, mouth: number): number {
  const since = sinceLastMeal(seat, scene);
  const gulp =
    since === null || since < 0 || since > GULP_MS
      ? 0
      : since < MOUTH_SHUT_MS
        ? smooth(since / MOUTH_SHUT_MS)
        : 1 - smooth((since - MOUTH_SHUT_MS) / (GULP_MS - MOUTH_SHUT_MS));
  return 1 + MOUTH_GIRTH * mouth + GULP_GIRTH * gulp;
}

/**
 * The apple being eaten, again over the inside of the mouth (it is drawn under the snake with
 * the rest of the food too), so it goes in between the jaws: shrinking as the head slides onto
 * it, then carried in the mouth as the jaws shut on it.
 */
function drawEatenApple(frame: Frame, path: SnakeBodyPath, seat: SnakeSeatView): void {
  const head = path.points[0];
  const since = sinceLastMeal(seat, frame.scene);
  const tickMs = frame.scene.view.tickIntervalMs;
  if (!head || since === null || since < -tickMs || since >= MOUTH_SHUT_MS) return;
  const toCell = -since / tickMs;
  if (toCell > APPLE_HELD_AHEAD) {
    const step = stepOf(seat.direction);
    const centre = { x: head.x + step.dx * toCell, y: head.y + step.dy * toCell };
    drawAppleAt(frame, centre, 1 - (1 - APPLE_IN_MOUTH) * (1 - toCell));
    return;
  }
  // Held between the jaws, then drawn in as they shut.
  const shut = Math.max(0, since) / MOUTH_SHUT_MS;
  const ahead = APPLE_HELD_AHEAD * (1 - 0.6 * shut);
  const centre = { x: head.x + Math.cos(path.heading) * ahead, y: head.y + Math.sin(path.heading) * ahead };
  drawAppleAt(frame, centre, (1 - (1 - APPLE_IN_MOUTH) * (1 - APPLE_HELD_AHEAD)) * (1 - 0.35 * shut));
}

function drawMouthInside(frame: Frame, path: SnakeBodyPath, girth: number, mouth: number): void {
  const { context, cellSize, scene } = frame;
  const head = path.points[0];
  if (!head || !scene.sprites || mouth <= 0) return;
  scene.sprites.drawMouthInside(
    context,
    head.x * cellSize,
    head.y * cellSize,
    cellSize,
    path.heading,
    girth,
    mouth,
  );
}

function drawHead(frame: Frame, path: SnakeBodyPath, color: RgbColor, girth: number, mouth: number): void {
  const { context, cellSize, scene } = frame;
  const head = path.points[0];
  if (!head) return;
  const x = head.x * cellSize;
  const y = head.y * cellSize;
  if (scene.sprites) {
    scene.sprites.drawHead(context, color, x, y, cellSize, path.heading, girth, mouth);
    return;
  }
  context.beginPath();
  context.arc(x, y, FALLBACK_HEAD_RADIUS * cellSize * girth, 0, Math.PI * 2);
  context.fillStyle = cssColor(color);
  context.fill();
}

function drawYouRing(frame: Frame, head: CellPosition | undefined): void {
  if (!head) return;
  const { context, cellSize, scene } = frame;
  const elapsedMs = (Number(scene.view.tick) - 1 + scene.progress) * scene.view.tickIntervalMs;
  const visibility = 1 - elapsedMs / YOU_RING_MS;
  if (visibility <= 0) return;
  context.globalAlpha *= Math.min(1, visibility);
  context.strokeStyle = YOU_RING_COLOR;
  context.lineWidth = Math.max(1.5, cellSize * 0.08);
  for (const copy of wrappedCopies({ x: head.x - 0.5, y: head.y - 0.5 }, frame.field)) {
    context.beginPath();
    context.arc((copy.x + 0.5) * cellSize, (copy.y + 0.5) * cellSize, cellSize * 0.72, 0, Math.PI * 2);
    context.stroke();
  }
}

function mixed(from: RgbColor, to: RgbColor, amount: number): RgbColor {
  const mix = (a: number, b: number) => Math.round(a + (b - a) * amount);
  return { red: mix(from.red, to.red), green: mix(from.green, to.green), blue: mix(from.blue, to.blue) };
}

/** A crash shows as long as one of its snakes does (all of them at the end of the match). */
function crashOpacity(crash: Crash, scene: SnakeScene): number {
  if (crash.fresh) return 1;
  return Math.max(
    0,
    ...crash.slots.map((slot) => {
      const seat = scene.view.snakes[slot];
      return seat ? snakeOpacity(seat, scene.previous?.snakes[slot], scene) : 0;
    }),
  );
}

/**
 * Where snakes crashed: a star that stays with the dead snakes, larger where two of them met
 * head-on, and over everything a burst in the tick it happens.
 */
function drawCrash(frame: Frame, crash: Crash, layer: "star" | "burst"): void {
  const { context, cellSize, scene, field } = frame;
  const opacity = crashOpacity(crash, scene);
  if (opacity <= 0) return;
  const size = (crash.headOn ? 0.62 : 0.46) * cellSize;
  // The star pops in over the first half of the tick, the burst runs over the whole of it.
  const grow = crash.fresh ? Math.max(0, easeOutBack(Math.min(1, scene.progress * 2))) : 1;
  const positions =
    scene.view.wallCollisionMode === SnakeWallCollisionMode.WRAP_AROUND
      ? wrappedCopies({ x: crash.at.x - 0.5, y: crash.at.y - 0.5 }, field).map((copy) => ({
          x: copy.x + 0.5,
          y: copy.y + 0.5,
        }))
      : [crash.at];
  for (const position of positions) {
    context.save();
    context.globalAlpha = opacity;
    context.translate(position.x * cellSize, position.y * cellSize);
    if (layer === "star") drawStar(context, size * grow, Math.max(1, cellSize * 0.06));
    else if (crash.fresh && scene.progress < 1) drawBurst(context, size, scene.progress);
    context.restore();
  }
}

function drawBurst(context: CanvasRenderingContext2D, size: number, progress: number): void {
  const reach = size * (1 + 1.8 * (1 - (1 - progress) ** 3));
  context.save();
  context.globalAlpha *= 1 - progress;
  context.strokeStyle = CRASH_BURST;
  context.lineWidth = Math.max(1.5, size * 0.14);
  context.lineCap = "round";
  context.beginPath();
  context.arc(0, 0, reach, 0, Math.PI * 2);
  context.stroke();
  for (let ray = 0; ray < 8; ray++) {
    const angle = (ray / 8) * Math.PI * 2 + Math.PI / 8;
    context.moveTo(Math.cos(angle) * reach * 0.55, Math.sin(angle) * reach * 0.55);
    context.lineTo(Math.cos(angle) * reach * 0.9, Math.sin(angle) * reach * 0.9);
  }
  context.stroke();
  context.restore();
}

function drawStar(context: CanvasRenderingContext2D, radius: number, outline: number): void {
  if (radius <= 0) return;
  const points = 8;
  context.beginPath();
  for (let vertex = 0; vertex < points * 2; vertex++) {
    const reach = vertex % 2 === 0 ? radius : radius * 0.48;
    const angle = (vertex / (points * 2)) * Math.PI * 2 - Math.PI / 2;
    const x = Math.cos(angle) * reach;
    const y = Math.sin(angle) * reach;
    if (vertex === 0) context.moveTo(x, y);
    else context.lineTo(x, y);
  }
  context.closePath();
  context.fillStyle = CRASH_FILL;
  context.fill();
  context.lineWidth = outline;
  context.strokeStyle = CRASH_OUTLINE;
  context.stroke();
  context.beginPath();
  context.arc(0, 0, radius * 0.28, 0, Math.PI * 2);
  context.fillStyle = CRASH_CORE;
  context.fill();
}

// A dead snake's face, in head-local units of a cell (facing right, centred on the head): where
// the head sprite has its eyes and its snout.
const DEAD_EYES: readonly CellPosition[] = [
  { x: 0.1, y: -0.18 },
  { x: 0.1, y: 0.17 },
];
const DEAD_EYE_SIZE = 0.09;
const DEAD_EYE_CROSS = "#111827";
const TONGUE = "#c9708f";
const TONGUE_OUTLINE = "#5b1a32";

/** Turns the context to the head: origin on it, x along its heading, one unit per cell. */
function inHeadFrame(
  frame: Frame,
  path: SnakeBodyPath,
  draw: (context: CanvasRenderingContext2D) => void,
): void {
  const head = path.points[0];
  if (!head) return;
  const { context, cellSize } = frame;
  context.save();
  context.translate(head.x * cellSize, head.y * cellSize);
  context.rotate(path.heading);
  context.scale(cellSize, cellSize);
  draw(context);
  context.restore();
}

/**
 * Lolls out of the corner of the mouth, to the side: in front of the head sits the crash's star.
 * Drawn before the head, so its root hides under it.
 */
function drawDeadTongue(frame: Frame, path: SnakeBodyPath): void {
  inHeadFrame(frame, path, (context) => {
    context.translate(0.3, 0.12);
    context.rotate(1.05);
    context.beginPath();
    context.roundRect(0, -0.12, 0.56, 0.24, 0.12);
    context.fillStyle = TONGUE;
    context.fill();
    context.lineWidth = 0.03;
    context.strokeStyle = TONGUE_OUTLINE;
    context.stroke();
    context.beginPath();
    context.moveTo(0.18, 0);
    context.lineTo(0.42, 0);
    context.lineWidth = 0.025;
    context.lineCap = "round";
    context.stroke();
  });
}

/** Crosses over the eyes, which are painted over in the head's colour first. */
function drawDeadEyes(frame: Frame, path: SnakeBodyPath, color: RgbColor): void {
  inHeadFrame(frame, path, (context) => {
    for (const eye of DEAD_EYES) {
      context.beginPath();
      context.arc(eye.x, eye.y, DEAD_EYE_SIZE * 1.15, 0, Math.PI * 2);
      context.fillStyle = cssColor(color);
      context.fill();
      context.beginPath();
      context.moveTo(eye.x - DEAD_EYE_SIZE, eye.y - DEAD_EYE_SIZE);
      context.lineTo(eye.x + DEAD_EYE_SIZE, eye.y + DEAD_EYE_SIZE);
      context.moveTo(eye.x + DEAD_EYE_SIZE, eye.y - DEAD_EYE_SIZE);
      context.lineTo(eye.x - DEAD_EYE_SIZE, eye.y + DEAD_EYE_SIZE);
      context.lineWidth = 0.045;
      context.lineCap = "round";
      context.strokeStyle = DEAD_EYE_CROSS;
      context.stroke();
    }
  });
}
