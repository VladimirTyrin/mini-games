/** Two taps this close in time and place are a double tap. */
export const DOUBLE_TAP_MS = 300;
export const DOUBLE_TAP_PIXELS = 40;

/** What a finger touching the field asks for. */
export type FingerDown = "steer" | "split" | "eject";

/** Taps, telling a double tap: two this close in time and place. */
export class DoubleTap {
  private last: { at: number; x: number; y: number } | null = null;

  /** Whether this tap makes a double tap with the one before (a third starts over). */
  tap(x: number, y: number, now: number): boolean {
    const last = this.last;
    if (last && now - last.at < DOUBLE_TAP_MS && Math.hypot(x - last.x, y - last.y) < DOUBLE_TAP_PIXELS) {
      this.last = null;
      return true;
    }
    this.last = { at: now, x, y };
    return false;
  }
}

/**
 * A player's fingers on the field: the first one steers, a double tap splits towards it, and a
 * second finger ejects (and keeps ejecting while it stays).
 */
export class TouchGestures {
  private readonly fingers = new Set<number>();
  private steering: number | null = null;
  private readonly taps = new DoubleTap();

  down(id: number, x: number, y: number, now: number): FingerDown {
    this.fingers.add(id);
    if (this.fingers.size >= 2) return "eject";
    this.steering = id;
    return this.taps.tap(x, y, now) ? "split" : "steer";
  }

  /** Whether the lifted finger was the steering one. */
  up(id: number): boolean {
    this.fingers.delete(id);
    if (id !== this.steering) return false;
    this.steering = null;
    return true;
  }

  isSteering(id: number): boolean {
    return id === this.steering;
  }

  /** Two fingers or more on the field: ejecting goes on. */
  get ejecting(): boolean {
    return this.fingers.size >= 2;
  }
}
