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
  hueOf: (slot: number) => number | undefined;
  nameOf: (slot: number) => string;
}

/** The camera's scale for a square of `halfSide` fitted to the screen's longer side. */
export function scaleFor(halfSide: number, width: number, height: number): number {
  return Math.max(width, height) / 2 / Math.max(1, halfSide);
}

export function screenToWorld(camera: ScreenCamera, width: number, height: number, sx: number, sy: number) {
  return { x: camera.x + (sx - width / 2) / camera.scale, y: camera.y + (sy - height / 2) / camera.scale };
}

const OUTSIDE = "#04070b";
const DISH = "#0c1a20";
const NEUTRAL_HUE = 200;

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
      context.arc(random() * 512, random() * 512, radius, 0, Math.PI * 2);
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

function drawDish(context: CanvasRenderingContext2D, mapSide: number): void {
  const pattern = context.createPattern(agarTile(), "repeat");
  context.fillStyle = pattern ?? DISH;
  context.fillRect(0, 0, mapSide, mapSide);
  // The dish's glass wall.
  context.lineWidth = 24;
  context.strokeStyle = "rgba(150, 230, 240, 0.18)";
  context.strokeRect(-12, -12, mapSide + 24, mapSide + 24);
  context.lineWidth = 4;
  context.strokeStyle = "rgba(190, 245, 250, 0.35)";
  context.strokeRect(-2, -2, mapSide + 4, mapSide + 4);
}

/** Below this many pixels a pellet is drawn as a dot: still there from afar, and much cheaper. */
const FOOD_DOT_PIXELS = 2;

function drawFood(context: CanvasRenderingContext2D, input: PaintInput): void {
  const { latest } = input.frame;
  const length = input.foodRadius;
  if (length * input.camera.scale < FOOD_DOT_PIXELS) {
    // At least a pixel across, whatever the zoom.
    const side = Math.max(1.2 / input.camera.scale, length);
    for (let index = 0; index < latest.foodX.length; index++) {
      const x = latest.foodX[index] ?? 0;
      const y = latest.foodY[index] ?? 0;
      context.fillStyle = `hsl(${Math.floor(hash(x, y) * 360)} 65% 62%)`;
      context.fillRect(x - side / 2, y - side / 2, side, side);
    }
    return;
  }
  for (let index = 0; index < latest.foodX.length; index++) {
    const x = latest.foodX[index] ?? 0;
    const y = latest.foodY[index] ?? 0;
    const noise = hash(x, y);
    // Bacteria: little rods of a few colours, each turned its own way.
    context.fillStyle = `hsl(${Math.floor(noise * 360)} 65% 62%)`;
    context.beginPath();
    context.ellipse(x, y, length, length * 0.45, noise * Math.PI * 2, 0, Math.PI * 2);
    context.fill();
  }
}

function drawEjected(context: CanvasRenderingContext2D, input: PaintInput): void {
  const { latest } = input.frame;
  context.fillStyle = "rgba(170, 240, 210, 0.85)";
  for (let index = 0; index < latest.ejectedX.length; index++) {
    context.beginPath();
    context.arc(
      latest.ejectedX[index] ?? 0,
      latest.ejectedY[index] ?? 0,
      input.ejectedRadius,
      0,
      Math.PI * 2,
    );
    context.fill();
  }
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
    const angle = turn + (point / (spikes * 2)) * Math.PI * 2;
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
  context.arc(x, y, radius * 0.35, 0, Math.PI * 2);
  context.fillStyle = "rgba(90, 30, 120, 0.6)";
  context.fill();
}

function drawCell(context: CanvasRenderingContext2D, cell: DrawnCell, input: PaintInput): void {
  const { x, y, radius, id } = cell;
  const hue = input.hueOf(cell.owner) ?? NEUTRAL_HUE;
  const onScreen = radius * input.camera.scale;
  const points = Math.max(14, Math.min(56, Math.round(onScreen / 2.5)));
  const time = input.time;
  const seed = (id % 97) * 0.37;
  context.beginPath();
  for (let point = 0; point <= points; point++) {
    const angle = (point / points) * Math.PI * 2;
    // The membrane breathes: a few slow waves running around it.
    const wobble =
      1 +
      0.035 * Math.sin(3 * angle + time * 1.7 + seed * 3) +
      0.025 * Math.sin(5 * angle - time * 1.1 + seed * 5) +
      0.012 * Math.sin(9 * angle + time * 2.3 + seed);
    const px = x + Math.cos(angle) * radius * wobble;
    const py = y + Math.sin(angle) * radius * wobble;
    if (point === 0) context.moveTo(px, py);
    else context.lineTo(px, py);
  }
  context.closePath();
  const body = context.createRadialGradient(x - radius * 0.3, y - radius * 0.3, radius * 0.1, x, y, radius);
  body.addColorStop(0, `hsla(${hue} 75% 70% / 0.9)`);
  body.addColorStop(1, `hsla(${hue} 65% 45% / 0.85)`);
  context.fillStyle = body;
  context.fill();
  context.lineWidth = Math.max(1.5 / input.camera.scale, radius * 0.06);
  context.strokeStyle = `hsla(${hue} 70% 28% / 0.9)`;
  context.stroke();

  if (onScreen > 6) {
    // The nucleus drifts a little inside, with a vacuole beside it.
    const nucleusX = x + Math.sin(time * 0.6 + seed * 7) * radius * 0.12;
    const nucleusY = y + Math.cos(time * 0.5 + seed * 11) * radius * 0.12;
    context.beginPath();
    context.arc(nucleusX, nucleusY, radius * 0.26, 0, Math.PI * 2);
    context.fillStyle = `hsla(${hue} 60% 28% / 0.5)`;
    context.fill();
    context.beginPath();
    context.arc(x - radius * 0.38, y + radius * 0.3, radius * 0.1, 0, Math.PI * 2);
    context.fillStyle = "rgba(255, 255, 255, 0.18)";
    context.fill();
  }

  if (onScreen > 18) {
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

  drawDish(context, input.mapSide);
  drawFood(context, input);
  drawEjected(context, input);

  // Small things under big ones; a virus hides cells smaller than itself and sits under bigger.
  type Body = { radius: number; draw: () => void };
  const bodies: Body[] = input.frame.cells.map((cell) => ({
    radius: cell.radius,
    draw: () => drawCell(context, cell, input),
  }));
  const { latest } = input.frame;
  for (let index = 0; index < latest.virusX.length; index++) {
    const radius = latest.virusRadii[index] ?? 0;
    const x = latest.virusX[index] ?? 0;
    const y = latest.virusY[index] ?? 0;
    bodies.push({ radius, draw: () => drawVirus(context, x, y, radius, input.time) });
  }
  bodies.sort((a, b) => a.radius - b.radius);
  for (const body of bodies) body.draw();

  context.restore();
}
