import type { DrawnCell, DrawnFrame } from "./snapshot-buffer";

/** Where the screen looks: its centre in world units and how many CSS pixels a unit takes. */
export interface ScreenCamera {
  x: number;
  y: number;
  scale: number;
}

export interface PaintInput {
  frame: DrawnFrame;
  camera: ScreenCamera;
  /** CSS pixels. */
  width: number;
  height: number;
  /** Seconds, for the membranes' wobble. */
  time: number;
  mapSide: number;
  foodRadius: number;
  ejectedRadius: number;
  /** Plain lookups, not the store: they run for every cell of every frame. */
  hueOf: (slot: number) => number | undefined;
  nameOf: (slot: number) => string;
  /** Whether a cell of this owner shows its mass under the name. */
  showsMass: (slot: number) => boolean;
}

/** The camera's scale for a square of `halfSide` fitted to the screen's longer side. */
export function scaleFor(halfSide: number, width: number, height: number): number {
  return Math.max(width, height) / 2 / Math.max(1, halfSide);
}

export function screenToWorld(camera: ScreenCamera, width: number, height: number, sx: number, sy: number) {
  return { x: camera.x + (sx - width / 2) / camera.scale, y: camera.y + (sy - height / 2) / camera.scale };
}

/** The cell drawn on top at a world point (bigger cells are drawn over smaller ones). */
export function cellAt(cells: readonly DrawnCell[], x: number, y: number): DrawnCell | undefined {
  let found: DrawnCell | undefined;
  for (const cell of cells) {
    if (Math.hypot(cell.x - x, cell.y - y) > cell.radius) continue;
    if (!found || cell.radius > found.radius) found = cell;
  }
  return found;
}

const OUTSIDE = "#04070b";
const DISH = "#0c1a20";
const NEUTRAL_HUE = 200;
const TAU = Math.PI * 2;

let agarPattern: HTMLCanvasElement | null = null;

/** Faint specks of the dish's agar, drawn once and tiled. */
function agarTile(): HTMLCanvasElement {
  if (agarPattern) return agarPattern;
  const tile = document.createElement("canvas");
  tile.width = 512;
  tile.height = 512;
  const context = tile.getContext("2d");
  if (context) {
    context.fillStyle = DISH;
    context.fillRect(0, 0, 512, 512);
    // A fixed sequence, so the dish looks the same every time.
    let seed = 7;
    const random = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    for (let speck = 0; speck < 260; speck++) {
      const radius = 1 + random() * 5;
      context.fillStyle = `rgba(140, 220, 210, ${0.02 + random() * 0.05})`;
      context.beginPath();
      context.arc(random() * 512, random() * 512, radius, 0, TAU);
      context.fill();
    }
  }
  agarPattern = tile;
  return tile;
}

/** A stable pseudo-random number in [0, 1) for a point, so a pellet keeps its look. */
function hash(x: number, y: number): number {
  const value = Math.sin(x * 12.9898 + y * 78.233) * 43758.5453;
  return value - Math.floor(value);
}

/** The world square the screen shows, clipped to the map. */
function visibleRect(input: PaintInput) {
  const halfWidth = input.width / 2 / input.camera.scale;
  const halfHeight = input.height / 2 / input.camera.scale;
  const left = Math.max(0, input.camera.x - halfWidth);
  const top = Math.max(0, input.camera.y - halfHeight);
  const right = Math.min(input.mapSide, input.camera.x + halfWidth);
  const bottom = Math.min(input.mapSide, input.camera.y + halfHeight);
  return { left, top, width: Math.max(0, right - left), height: Math.max(0, bottom - top) };
}

function drawDish(context: CanvasRenderingContext2D, input: PaintInput): void {
  const mapSide = input.mapSide;
  // Only what is on screen: filling the whole map with a pattern costs the most on big zooms.
  const shown = visibleRect(input);
  context.fillStyle = context.createPattern(agarTile(), "repeat") ?? DISH;
  context.fillRect(shown.left, shown.top, shown.width, shown.height);
  // The dish's glass wall.
  context.lineWidth = 24;
  context.strokeStyle = "rgba(150, 230, 240, 0.18)";
  context.strokeRect(-12, -12, mapSide + 24, mapSide + 24);
  context.lineWidth = 4;
  context.strokeStyle = "rgba(190, 245, 250, 0.35)";
  context.strokeRect(-2, -2, mapSide + 4, mapSide + 4);
}

/** Food comes in a few colours, so each colour is one path and one fill per frame. */
const FOOD_COLORS = Array.from({ length: 12 }, (_, index) => `hsl(${index * 30} 65% 62%)`);
/** Below this many pixels a pellet is drawn as a dot: still there from afar, and much cheaper. */
const FOOD_DOT_PIXELS = 2;
/** Colour and turn of each pellet of the frame, reused from frame to frame. */
let foodColor = new Uint8Array(0);
let foodTurn = new Float32Array(0);

function drawFood(context: CanvasRenderingContext2D, input: PaintInput): void {
  const { latest } = input.frame;
  const count = latest.foodX.length;
  if (foodColor.length < count) {
    foodColor = new Uint8Array(count * 2);
    foodTurn = new Float32Array(count * 2);
  }
  for (let index = 0; index < count; index++) {
    const noise = hash(latest.foodX[index] ?? 0, latest.foodY[index] ?? 0);
    foodColor[index] = Math.floor(noise * FOOD_COLORS.length);
    foodTurn[index] = noise * TAU;
  }
  const length = input.foodRadius;
  const dots = length * input.camera.scale < FOOD_DOT_PIXELS;
  // At least a pixel across, whatever the zoom.
  const side = Math.max(1.2 / input.camera.scale, length);
  for (let color = 0; color < FOOD_COLORS.length; color++) {
    context.fillStyle = FOOD_COLORS[color] ?? DISH;
    context.beginPath();
    for (let index = 0; index < count; index++) {
      if (foodColor[index] !== color) continue;
      const x = latest.foodX[index] ?? 0;
      const y = latest.foodY[index] ?? 0;
      if (dots) {
        context.rect(x - side / 2, y - side / 2, side, side);
      } else {
        // Bacteria: little rods, each turned its own way.
        const turn = foodTurn[index] ?? 0;
        context.moveTo(x + Math.cos(turn) * length, y + Math.sin(turn) * length);
        context.ellipse(x, y, length, length * 0.45, turn, 0, TAU);
      }
    }
    context.fill();
  }
}

function drawEjected(context: CanvasRenderingContext2D, input: PaintInput): void {
  const { latest } = input.frame;
  const radius = input.ejectedRadius;
  context.fillStyle = "rgba(170, 240, 210, 0.85)";
  context.beginPath();
  for (let index = 0; index < latest.ejectedX.length; index++) {
    const x = latest.ejectedX[index] ?? 0;
    const y = latest.ejectedY[index] ?? 0;
    context.moveTo(x + radius, y);
    context.arc(x, y, radius, 0, TAU);
  }
  context.fill();
}

function drawVirus(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  time: number,
): void {
  const spikes = 18;
  const turn = time * 0.2;
  context.beginPath();
  for (let point = 0; point <= spikes * 2; point++) {
    const angle = turn + (point / (spikes * 2)) * TAU;
    const reach = point % 2 === 0 ? radius : radius * 0.84;
    const px = x + Math.cos(angle) * reach;
    const py = y + Math.sin(angle) * reach;
    if (point === 0) context.moveTo(px, py);
    else context.lineTo(px, py);
  }
  context.closePath();
  context.fillStyle = "rgba(150, 70, 190, 0.8)";
  context.fill();
  context.lineWidth = Math.max(2, radius * 0.05);
  context.strokeStyle = "rgba(220, 160, 255, 0.85)";
  context.stroke();
  context.beginPath();
  context.arc(x, y, radius * 0.35, 0, TAU);
  context.fillStyle = "rgba(90, 30, 120, 0.6)";
  context.fill();
}

interface CellColors {
  body: string;
  edge: string;
  nucleus: string;
}

/** Colour strings by hue, built once: making them per cell per frame shows on slow devices. */
const cellColors = new Map<number, CellColors>();

function colorsOf(hue: number): CellColors {
  let colors = cellColors.get(hue);
  if (!colors) {
    colors = {
      body: `hsla(${hue} 68% 58% / 0.88)`,
      edge: `hsla(${hue} 70% 28% / 0.9)`,
      nucleus: `hsla(${hue} 60% 28% / 0.5)`,
    };
    cellColors.set(hue, colors);
  }
  return colors;
}

/** Cosines and sines of a membrane's points, by point count. */
const circles = new Map<number, Float32Array>();

function circle(points: number): Float32Array {
  let table = circles.get(points);
  if (!table) {
    table = new Float32Array(points * 3);
    for (let point = 0; point < points; point++) {
      const angle = (point / points) * TAU;
      table[point * 3] = angle;
      table[point * 3 + 1] = Math.cos(angle);
      table[point * 3 + 2] = Math.sin(angle);
    }
    circles.set(points, table);
  }
  return table;
}

/** Where a membrane is drawn: around a cell, inside the dish. */
export interface Membrane {
  x: number;
  y: number;
  radius: number;
  /** Seconds, for the wobble. */
  time: number;
  /** Per cell, so neighbours do not breathe in step. */
  seed: number;
  points: number;
  mapSide: number;
  /** How far from the dish's wall the outline stays (half its stroke). */
  inset: number;
}

/**
 * Fills `out` with the membrane's points, x and y in turn. Against the dish's wall the membrane
 * flattens instead of bulging through the glass: the server keeps a cell's circle inside the
 * dish, but the wobble and the stroke reach a little beyond it.
 */
export function membranePoints(membrane: Membrane, out: Float32Array): void {
  const { x, y, radius, points, inset } = membrane;
  const table = circle(points);
  const waveA = membrane.time * 1.7 + membrane.seed * 3;
  const waveB = membrane.time * 1.1 - membrane.seed * 5;
  const high = membrane.mapSide - inset;
  for (let point = 0; point < points; point++) {
    const angle = table[point * 3] ?? 0;
    // The membrane breathes: two slow waves running around it.
    const wobble = 1 + 0.035 * Math.sin(3 * angle + waveA) + 0.025 * Math.sin(5 * angle - waveB);
    out[point * 2] = Math.min(high, Math.max(inset, x + (table[point * 3 + 1] ?? 0) * radius * wobble));
    out[point * 2 + 1] = Math.min(high, Math.max(inset, y + (table[point * 3 + 2] ?? 0) * radius * wobble));
  }
}

/** Points of the membrane being drawn: reused, so drawing allocates nothing. */
const MAX_MEMBRANE_POINTS = 40;
const membraneBuffer = new Float32Array(MAX_MEMBRANE_POINTS * 2);

function drawCell(context: CanvasRenderingContext2D, cell: DrawnCell, input: PaintInput): void {
  const { x, y, radius, id } = cell;
  const colors = colorsOf(input.hueOf(cell.owner) ?? NEUTRAL_HUE);
  const onScreen = radius * input.camera.scale;
  // Points in steps of four, so a few tables serve every size.
  const points = Math.max(12, Math.min(MAX_MEMBRANE_POINTS, Math.round(onScreen / 12) * 4));
  const time = input.time;
  const seed = (id % 97) * 0.37;
  const lineWidth = Math.max(1.5 / input.camera.scale, radius * 0.06);
  membranePoints(
    { x, y, radius, time, seed, points, mapSide: input.mapSide, inset: lineWidth / 2 },
    membraneBuffer,
  );
  context.beginPath();
  context.moveTo(membraneBuffer[0] ?? x, membraneBuffer[1] ?? y);
  for (let point = 1; point < points; point++) {
    context.lineTo(membraneBuffer[point * 2] ?? x, membraneBuffer[point * 2 + 1] ?? y);
  }
  context.closePath();
  context.fillStyle = colors.body;
  context.fill();
  context.lineWidth = lineWidth;
  context.strokeStyle = colors.edge;
  context.stroke();

  if (onScreen > 6) {
    // A soft highlight, the nucleus drifting a little inside, and a vacuole.
    context.beginPath();
    context.arc(x - radius * 0.32, y - radius * 0.32, radius * 0.42, 0, TAU);
    context.fillStyle = "rgba(255, 255, 255, 0.1)";
    context.fill();
    context.beginPath();
    context.arc(
      x + Math.sin(time * 0.6 + seed * 7) * radius * 0.12,
      y + Math.cos(time * 0.5 + seed * 11) * radius * 0.12,
      radius * 0.26,
      0,
      TAU,
    );
    context.fillStyle = colors.nucleus;
    context.fill();
  }

  // A newcomer's cell is about 17 px across on a phone: its name (and mass) still show.
  if (onScreen > 12) {
    const fontPx = Math.max(10, Math.min(42, onScreen * 0.3));
    const fontUnits = fontPx / input.camera.scale;
    context.font = `600 ${fontUnits}px system-ui, sans-serif`;
    context.textAlign = "center";
    context.textBaseline = "middle";
    context.lineWidth = fontUnits * 0.18;
    context.strokeStyle = "rgba(0, 0, 0, 0.6)";
    context.fillStyle = "#ffffff";
    const name = input.nameOf(cell.owner);
    context.strokeText(name, x, y);
    context.fillText(name, x, y);
    if (input.showsMass(cell.owner)) {
      const massUnits = Math.max(9 / input.camera.scale, fontUnits * 0.7);
      context.font = `500 ${massUnits}px system-ui, sans-serif`;
      context.lineWidth = massUnits * 0.18;
      const mass = String(cell.mass);
      context.strokeText(mass, x, y + fontUnits);
      context.fillText(mass, x, y + fontUnits);
    }
  }
}

/** Draws one frame of the world. The context is scaled to CSS pixels by the caller. */
export function paint(context: CanvasRenderingContext2D, input: PaintInput): void {
  const { width, height, camera } = input;
  context.fillStyle = OUTSIDE;
  context.fillRect(0, 0, width, height);
  context.save();
  context.translate(width / 2, height / 2);
  context.scale(camera.scale, camera.scale);
  context.translate(-camera.x, -camera.y);

  drawDish(context, input);
  drawFood(context, input);
  drawEjected(context, input);

  // Small things under big ones; a virus hides cells smaller than itself and sits under bigger.
  // The frame's cells are its own, so they are sorted in place; the few viruses are merged in.
  const cells = input.frame.cells;
  cells.sort((a, b) => a.radius - b.radius);
  const { latest } = input.frame;
  const viruses = latest.virusRadii;
  const virusOrder = viruses.map((_, index) => index).sort((a, b) => (viruses[a] ?? 0) - (viruses[b] ?? 0));
  let nextVirus = 0;
  const drawVirusesUpTo = (radius: number) => {
    while (nextVirus < virusOrder.length) {
      const index = virusOrder[nextVirus] ?? 0;
      const virusRadius = viruses[index] ?? 0;
      if (virusRadius > radius) return;
      drawVirus(context, latest.virusX[index] ?? 0, latest.virusY[index] ?? 0, virusRadius, input.time);
      nextVirus++;
    }
  };
  for (const cell of cells) {
    drawVirusesUpTo(cell.radius);
    drawCell(context, cell, input);
  }
  drawVirusesUpTo(Number.POSITIVE_INFINITY);

  context.restore();
}
