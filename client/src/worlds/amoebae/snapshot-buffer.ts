import type { AmoebaeSnapshot } from "@/proto/minigames/v2/amoebae_pb";

/**
 * How far behind the newest tick the picture is drawn, in ticks: room for late snapshots. Frames
 * that come further apart (a whole-map view gets one every few ticks) push it back to one gap and
 * a half, so there is always a next frame to blend towards.
 */
export const RENDER_DELAY_TICKS = 2.5;
/** Kept for interpolation; older ones are dropped. */
const KEPT_FRAMES = 8;
/**
 * Frames further apart than this are a break (the connection was lost, the view changed): the
 * picture starts over from the new frame instead of catching up through the gap.
 */
const BREAK_TICKS = 8n;
/** Arrival times averaged over this many snapshots to map ticks to the local clock. */
const CLOCK_WINDOW = 50;

export interface DrawnCell {
  id: number;
  owner: number;
  x: number;
  y: number;
  radius: number;
  /** As the server says, from the newer snapshot. */
  mass: number;
}

/** A snapshot and the world tick it shows. */
export interface TickedSnapshot {
  tick: bigint;
  snapshot: AmoebaeSnapshot;
}

/** One moment of the world as drawn: cells blended between two snapshots, the rest as is. */
export interface DrawnFrame {
  cells: DrawnCell[];
  viewX: number;
  viewY: number;
  viewHalfSide: number;
  /** The newer of the two snapshots blended: food, blobs and viruses come from it. */
  latest: AmoebaeSnapshot;
}

/**
 * Snapshots as they arrive, and the moment to draw: `RENDER_DELAY_TICKS` behind the newest,
 * on a clock that maps server ticks to local time by the earliest arrivals (the least delayed
 * ones), so network jitter does not shake the picture.
 */
export class SnapshotBuffer {
  private frames: TickedSnapshot[] = [];
  /** `arrival - tick × tickMs` of recent snapshots; the smallest is the clock's offset. */
  private offsets: number[] = [];

  constructor(private readonly tickMs: number) {}

  clear(): void {
    this.frames = [];
    this.offsets = [];
    this.delay = RENDER_DELAY_TICKS;
  }

  get newest(): TickedSnapshot | undefined {
    return this.frames[this.frames.length - 1];
  }

  push(frame: TickedSnapshot, arrivedAt: number): void {
    const newest = this.newest;
    if (newest && frame.tick <= newest.tick) {
      // A restarted server counts from zero again: start over.
      if (frame.tick + 25n < newest.tick) this.clear();
      else return;
    } else if (newest && frame.tick - newest.tick > BREAK_TICKS) {
      this.clear();
    }
    this.frames.push(frame);
    if (this.frames.length > KEPT_FRAMES) this.frames.shift();
    this.offsets.push(arrivedAt - Number(frame.tick) * this.tickMs);
    this.followPace();
    if (this.offsets.length > CLOCK_WINDOW) this.offsets.shift();
  }

  /** The tick (fractional) to draw at local time `now`. */
  renderTick(now: number): number {
    const offset = Math.min(...this.offsets);
    return (now - offset) / this.tickMs - this.delayTicks();
  }

  /** Eased towards the pace of the latest frames, so a change of pace does not jump the picture. */
  private delay = RENDER_DELAY_TICKS;

  private delayTicks(): number {
    return this.delay;
  }

  private followPace(): void {
    const newest = this.frames[this.frames.length - 1];
    const before = this.frames[this.frames.length - 2];
    const gap = newest && before ? Number(newest.tick - before.tick) : 1;
    const wanted = Math.max(RENDER_DELAY_TICKS, gap * 1.5);
    // Back at once when frames come slower (there must be a next frame to blend towards); forward
    // a little per frame when they come faster.
    this.delay = wanted > this.delay ? wanted : this.delay + (wanted - this.delay) * 0.1;
  }

  frameAt(now: number): DrawnFrame | null {
    const newest = this.newest;
    if (!newest) return null;
    const tick = this.renderTick(now);
    let to = this.frames.findIndex((frame) => Number(frame.tick) >= tick);
    if (to === -1) to = this.frames.length - 1;
    const after = this.frames[to] ?? newest;
    const before = this.frames[Math.max(0, to - 1)] ?? after;
    const span = Number(after.tick - before.tick);
    const alpha = span > 0 ? Math.min(1, Math.max(0, (tick - Number(before.tick)) / span)) : 1;
    return blend(before.snapshot, after.snapshot, alpha);
  }
}

function cellIndex(snapshot: AmoebaeSnapshot): Map<number, number> {
  const index = new Map<number, number>();
  snapshot.cellIds.forEach((id, position) => index.set(id, position));
  return index;
}

const lerp = (from: number, to: number, alpha: number) => from + (to - from) * alpha;

/** Cells of `after`, moved back towards where they were in `before`; new ones as they are. */
export function blend(before: AmoebaeSnapshot, after: AmoebaeSnapshot, alpha: number): DrawnFrame {
  const previous = before === after ? null : cellIndex(before);
  const cells: DrawnCell[] = after.cellIds.map((id, position) => {
    const x = after.cellX[position] ?? 0;
    const y = after.cellY[position] ?? 0;
    const radius = after.cellRadii[position] ?? 0;
    const mass = after.cellMasses[position] ?? 0;
    const owner = after.cellOwners[position] ?? 0;
    const was = previous?.get(id);
    if (was === undefined) return { id, owner, x, y, radius, mass };
    return {
      id,
      owner,
      x: lerp(before.cellX[was] ?? x, x, alpha),
      y: lerp(before.cellY[was] ?? y, y, alpha),
      radius: lerp(before.cellRadii[was] ?? radius, radius, alpha),
      mass,
    };
  });
  return {
    cells,
    viewX: lerp(before.viewCenterX, after.viewCenterX, alpha),
    viewY: lerp(before.viewCenterY, after.viewCenterY, alpha),
    viewHalfSide: lerp(before.viewHalfSide, after.viewHalfSide, alpha),
    latest: after,
  };
}
