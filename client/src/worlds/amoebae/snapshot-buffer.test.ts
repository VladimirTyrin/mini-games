import { create } from "@bufbuild/protobuf";
import { describe, expect, it } from "vitest";

import { AmoebaeSnapshotSchema } from "@/proto/minigames/v2/amoebae_pb";

import { RENDER_DELAY_TICKS, SnapshotBuffer, blend } from "./snapshot-buffer";

const ticked = (tick: number, cells: { id: number; x: number }[]) => ({
  tick: BigInt(tick),
  snapshot: snapshot(tick, cells),
});

function snapshot(tick: number, cells: { id: number; x: number }[]) {
  return create(AmoebaeSnapshotSchema, {
    viewCenterX: 100 * tick,
    viewCenterY: 0,
    viewHalfSide: 1000,
    cellIds: cells.map((cell) => cell.id),
    cellOwners: cells.map(() => 1),
    cellX: cells.map((cell) => cell.x),
    cellY: cells.map(() => 50),
    cellRadii: cells.map(() => 30),
  });
}

describe("blend", () => {
  it("moves a cell part of the way and shows a new one where it is", () => {
    const before = snapshot(1, [{ id: 7, x: 100 }]);
    const after = snapshot(2, [
      { id: 7, x: 200 },
      { id: 8, x: 500 },
    ]);
    const frame = blend(before, after, 0.25);
    expect(frame.cells).toEqual([
      { id: 7, owner: 1, x: 125, y: 50, radius: 30, mass: 0 },
      { id: 8, owner: 1, x: 500, y: 50, radius: 30, mass: 0 },
    ]);
    expect(frame.viewX).toBe(125);
  });

  it("drops a cell that is gone from the newer snapshot", () => {
    const frame = blend(snapshot(1, [{ id: 1, x: 0 }]), snapshot(2, []), 0.5);
    expect(frame.cells).toEqual([]);
  });
});

describe("SnapshotBuffer", () => {
  const TICK_MS = 40;

  it("draws a little behind the newest tick on a clock set by the earliest arrivals", () => {
    const buffer = new SnapshotBuffer(TICK_MS);
    // Tick n arrives at 40n ms, except tick 3, which came 30 ms late.
    for (const tick of [1, 2, 3, 4, 5]) {
      buffer.push(ticked(tick, [{ id: 1, x: tick * 10 }]), tick * TICK_MS + (tick === 3 ? 30 : 0));
    }
    expect(buffer.renderTick(5 * TICK_MS)).toBeCloseTo(5 - RENDER_DELAY_TICKS);
    const frame = buffer.frameAt(5 * TICK_MS);
    // Tick 2.5: halfway between ticks 2 and 3.
    expect(frame?.cells[0]?.x).toBeCloseTo(25);
  });

  it("draws further behind when frames come further apart", () => {
    const buffer = new SnapshotBuffer(TICK_MS);
    // A whole-map view: a frame every third tick.
    for (const tick of [3, 6, 9, 12]) {
      buffer.push(ticked(tick, [{ id: 1, x: tick * 10 }]), tick * TICK_MS);
    }
    expect(buffer.renderTick(12 * TICK_MS)).toBeCloseTo(12 - 4.5);
    // Between frames 6 and 9 rather than stuck on the newest.
    expect(buffer.frameAt(12 * TICK_MS)?.cells[0]?.x).toBeCloseTo(75);
  });

  it("starts over after a break instead of catching up through it", () => {
    const buffer = new SnapshotBuffer(TICK_MS);
    for (const tick of [1, 2, 3]) buffer.push(ticked(tick, [{ id: 1, x: tick }]), tick * TICK_MS);
    // Five seconds away, then frames again.
    buffer.push(ticked(128, [{ id: 1, x: 500 }]), 128 * TICK_MS);
    expect(buffer.renderTick(128 * TICK_MS)).toBeCloseTo(128 - RENDER_DELAY_TICKS);
    expect(buffer.frameAt(128 * TICK_MS)?.cells[0]?.x).toBe(500);
  });

  it("ignores an old snapshot and starts over after a server restart", () => {
    const buffer = new SnapshotBuffer(TICK_MS);
    buffer.push(ticked(100, []), 0);
    buffer.push(ticked(99, []), 10);
    expect(buffer.newest?.tick).toBe(100n);
    buffer.push(ticked(1, []), 20);
    expect(buffer.newest?.tick).toBe(1n);
  });
});
