/** Two taps this close in time and place are a double tap. */
export const DOUBLE_TAP_MS = 300;
export const DOUBLE_TAP_PIXELS = 40;

/** What a finger touching the field asks for. */
export type FingerDown = "steer" | "split" | "eject";

/**
 * A player's fingers on the field: the first one steers, a double tap splits towards it, and a
 * second finger ejects (and keeps ejecting while it stays).
 */
export class TouchGestures {
  private readonly fingers = new Set<number>();
  private steering: number | null = null;
  private lastTap: { at: number; x: number; y: number } | null = null;

  down(id: number, x: number, y: number, now: number): FingerDown {
    this.fingers.add(id);
    if (this.fingers.size >= 2) return "eject";
    this.steering = id;
    const tap = this.lastTap;
    if (tap && now - tap.at < DOUBLE_TAP_MS && Math.hypot(x - tap.x, y - tap.y) < DOUBLE_TAP_PIXELS) {
      this.lastTap = null;
      return "split";
    }
    this.lastTap = { at: now, x, y };
    return "steer";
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
