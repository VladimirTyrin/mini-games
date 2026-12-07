import { cssColor, type RgbColor, tintedBySprite } from "./snake-palette";
import { APPLE_CELL, HEAD_FACING_RIGHT_CELL, SPRITE_PIXELS, TUBE } from "./snake-sprites";

/** How far the head's rounded back reaches behind its centre, in head lengths. */
const BACK_ROUNDING = 0.5;
/**
 * The jaws are the head's two halves, split along its middle, hinged this far behind its centre
 * (head lengths), at the back of the skull as a snake's are: they swing apart from there.
 */
const JAW_HINGE = -0.3;
/** How far each jaw swings out with the mouth wide open. */
const JAW_SWING = (28 * Math.PI) / 180;
/** Opened less than this, the mouth is drawn shut. */
const MOUTH_SHUT = 0.04;
/** Where the snout ends in front of the head's centre, in head lengths. */
const SNOUT = 0.45;
const MOUTH_INSIDE = "#5a0e1e";
const MOUTH_TONGUE = "#d8456b";
/** The lips along the jaws' inner edges, in head sizes. */
const LIP_WIDTH = 0.065;

/** The head's drawn size: `girth` times as wide and, keeping its volume, a little shorter. */
function headSize(size: number, girth: number): { length: number; width: number } {
  return { length: size / Math.sqrt(girth), width: size * girth };
}

/** Head-local, facing right: the hinge and how long each jaw's inner edge is from it. */
function jaws(length: number, mouth: number): { hinge: number; reach: number; swing: number } {
  const hinge = JAW_HINGE * length;
  return { hinge, reach: SNOUT * length - hinge, swing: JAW_SWING * mouth };
}

interface SheetCell {
  readonly column: number;
  readonly row: number;
}

interface SpriteCanvas {
  readonly canvas: HTMLCanvasElement;
  readonly context: CanvasRenderingContext2D;
}

/**
 * One cell of `source` on a canvas of its own. Drawn straight from the sheet, a sprite scaled up
 * past its 64 px blends in the edge of its neighbour there (filtering samples beyond the source
 * rectangle): the head showed a light line of the next row's neck along one side.
 */
function cutOut(
  source: CanvasImageSource,
  cell: SheetCell,
  settings?: CanvasRenderingContext2DSettings,
): SpriteCanvas | null {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = SPRITE_PIXELS;
  const context = canvas.getContext("2d", settings);
  if (!context) return null;
  context.drawImage(
    source,
    cell.column * SPRITE_PIXELS,
    cell.row * SPRITE_PIXELS,
    SPRITE_PIXELS,
    SPRITE_PIXELS,
    0,
    0,
    SPRITE_PIXELS,
    SPRITE_PIXELS,
  );
  return { canvas, context };
}

/**
 * The v1 sprites: the apple as drawn, and the head recoloured per seat (one copy per colour,
 * built on first use and kept, so drawing a frame never touches pixel data).
 */
export class SnakeSpriteSheet {
  private readonly tintedHeads = new Map<string, HTMLCanvasElement>();

  private constructor(
    private readonly apple: HTMLCanvasElement,
    private readonly head: HTMLCanvasElement,
  ) {}

  /** `null` when no 2D canvas is available. */
  static cutFrom(image: CanvasImageSource): SnakeSpriteSheet | null {
    const apple = cutOut(image, APPLE_CELL);
    const head = cutOut(image, HEAD_FACING_RIGHT_CELL);
    return apple && head ? new SnakeSpriteSheet(apple.canvas, head.canvas) : null;
  }

  /** The apple in the square at (`x`, `y`). */
  drawApple(context: CanvasRenderingContext2D, x: number, y: number, size: number): void {
    context.drawImage(this.apple, x, y, size, size);
  }

  /**
   * The inside of the open mouth of a head drawn by [`drawHead`] with the same arguments, with
   * its tongue: drawn first, so what goes into the mouth shows between the jaws.
   */
  drawMouthInside(
    context: CanvasRenderingContext2D,
    x: number,
    y: number,
    size: number,
    heading: number,
    girth: number,
    mouth: number,
  ): void {
    if (mouth < MOUTH_SHUT) return;
    const { length } = headSize(size, girth);
    const { hinge, reach, swing } = jaws(length, mouth);
    context.save();
    context.translate(x, y);
    context.rotate(heading);
    context.beginPath();
    context.moveTo(hinge, 0);
    context.arc(hinge, 0, reach, -swing, swing);
    context.closePath();
    context.fillStyle = MOUTH_INSIDE;
    context.fill();
    context.beginPath();
    context.ellipse(
      hinge + 0.62 * reach,
      0,
      0.26 * reach,
      Math.min(0.07 * size, 0.5 * reach * Math.sin(swing)),
      0,
      0,
      Math.PI * 2,
    );
    context.fillStyle = MOUTH_TONGUE;
    context.fill();
    context.restore();
  }

  /**
   * The head centred on (`x`, `y`), turned to `heading` radians (0 = facing right), `girth` times
   * as wide (a swallow) and, keeping its volume, a little shorter, its mouth `mouth` open (0 shut,
   * 1 wide): the jaws swing apart on a hinge at the back, edged with lips along their inner sides,
   * over the inside from [`drawMouthInside`].
   */
  drawHead(
    context: CanvasRenderingContext2D,
    color: RgbColor,
    x: number,
    y: number,
    size: number,
    heading: number,
    girth = 1,
    mouth = 0,
  ): void {
    const { length, width } = headSize(size, girth);
    const image = this.tinted(color);
    context.save();
    context.translate(x, y);
    context.rotate(heading);
    if (mouth < MOUTH_SHUT) {
      clipRoundedBack(context, length, width);
      context.drawImage(image, -length / 2, -width / 2, length, width);
      context.restore();
      return;
    }
    const { hinge, reach, swing } = jaws(length, mouth);
    const lips = cssColor(tintedBySprite(color, TUBE.outline));
    for (const side of [1, -1]) {
      context.save();
      context.translate(hinge, 0);
      context.rotate(side * swing);
      context.translate(-hinge, 0);
      clipRoundedBack(context, length, width);
      context.beginPath();
      context.rect(-length / 2, side > 0 ? 0 : -width / 2, length, width / 2);
      context.clip();
      context.drawImage(image, -length / 2, -width / 2, length, width);
      context.beginPath();
      context.moveTo(hinge + 0.1 * reach, 0);
      context.lineTo(hinge + reach, 0);
      context.lineCap = "round";
      // Thin while the mouth is barely open: a line along a shut mouth showed as a scratch.
      context.lineWidth = LIP_WIDTH * size * Math.min(1, mouth / 0.35) ** 2;
      context.strokeStyle = lips;
      context.stroke();
      context.restore();
    }
    context.restore();
  }

  private tinted(color: RgbColor): HTMLCanvasElement {
    const key = cssColor(color);
    const cached = this.tintedHeads.get(key);
    if (cached) return cached;
    const copy = cutOut(this.head, { column: 0, row: 0 }, { willReadFrequently: true });
    if (!copy) return this.head;
    const pixels = copy.context.getImageData(0, 0, SPRITE_PIXELS, SPRITE_PIXELS);
    const data = pixels.data;
    for (let offset = 0; offset < data.length; offset += 4) {
      const tinted = tintedBySprite(color, {
        red: data[offset] ?? 0,
        green: data[offset + 1] ?? 0,
        blue: data[offset + 2] ?? 0,
      });
      data[offset] = tinted.red;
      data[offset + 1] = tinted.green;
      data[offset + 2] = tinted.blue;
    }
    copy.context.putImageData(pixels, 0, 0);
    this.tintedHeads.set(key, copy.canvas);
    return copy.canvas;
  }
}

/**
 * Clips to the head with its back rounded off: the sprite's is cut square to meet a straight
 * body, and a head turning round a corner showed a corner of it beside the neck.
 */
function clipRoundedBack(context: CanvasRenderingContext2D, length: number, width: number): void {
  context.beginPath();
  context.moveTo(0, -width / 2);
  context.lineTo(length / 2, -width / 2);
  context.lineTo(length / 2, width / 2);
  context.lineTo(0, width / 2);
  context.ellipse(0, 0, length * BACK_ROUNDING, width / 2, 0, Math.PI / 2, (3 * Math.PI) / 2);
  context.clip();
}

let loading: Promise<SnakeSpriteSheet> | null = null;

/** Loads `public/sprites.png` once per page. */
export function loadSnakeSpriteSheet(): Promise<SnakeSpriteSheet> {
  loading ??= new Promise((resolve, reject) => {
    const image = new Image();
    const fail = () => {
      loading = null;
      reject(new Error("snake sprites failed to load"));
    };
    image.onload = () => {
      const sheet = SnakeSpriteSheet.cutFrom(image);
      if (sheet) resolve(sheet);
      else fail();
    };
    image.onerror = fail;
    image.src = `${import.meta.env.BASE_URL}sprites.png`;
  });
  return loading;
}
