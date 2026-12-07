import { describe, expect, it } from "vitest";

import { SnakeDirection } from "@/proto/minigames/v2/snake_pb";

import { borderShifts, directionBetween, wrappedCopies } from "./snake-geometry";

const field = { width: 10, height: 8 };

describe("directionBetween", () => {
  it("finds the step between neighbouring cells", () => {
    expect(directionBetween({ x: 3, y: 3 }, { x: 4, y: 3 }, field)).toBe(SnakeDirection.RIGHT);
    expect(directionBetween({ x: 3, y: 3 }, { x: 3, y: 2 }, field)).toBe(SnakeDirection.UP);
  });

  it("treats opposite borders as neighbours", () => {
    expect(directionBetween({ x: 9, y: 0 }, { x: 0, y: 0 }, field)).toBe(SnakeDirection.RIGHT);
    expect(directionBetween({ x: 0, y: 0 }, { x: 9, y: 0 }, field)).toBe(SnakeDirection.LEFT);
    expect(directionBetween({ x: 2, y: 0 }, { x: 2, y: 7 }, field)).toBe(SnakeDirection.UP);
  });

  it("rejects cells that are not neighbours", () => {
    expect(directionBetween({ x: 3, y: 3 }, { x: 5, y: 3 }, field)).toBeNull();
    expect(directionBetween({ x: 3, y: 3 }, { x: 3, y: 3 }, field)).toBeNull();
  });
});

describe("wrappedCopies", () => {
  it("keeps a position inside the field as is", () => {
    expect(wrappedCopies({ x: 2.5, y: 3 }, field)).toEqual([{ x: 2.5, y: 3 }]);
  });

  it("repeats a sprite sticking out of a border on the opposite side", () => {
    expect(wrappedCopies({ x: 9.25, y: 3 }, field)).toEqual([
      { x: 9.25, y: 3 },
      { x: -0.75, y: 3 },
    ]);
    expect(wrappedCopies({ x: 4, y: -0.5 }, field)).toEqual([
      { x: 4, y: -0.5 },
      { x: 4, y: 7.5 },
    ]);
  });
});

describe("borderShifts", () => {
  it("has no copies for a line inside the field", () => {
    expect(
      borderShifts(
        [
          { x: 3.5, y: 3.5 },
          { x: 5.5, y: 3.5 },
        ],
        field,
      ),
    ).toEqual([{ x: 0, y: 0 }]);
  });

  it("brings every part of a line that went round the field several times onto it", () => {
    // Head first, going left out of the field and round it twice and a half.
    const points = Array.from({ length: 26 }, (_, step) => ({ x: 0.5 - step, y: 3.5 }));
    const shifts = borderShifts(points, field);
    for (const point of points) {
      const shown = shifts.some((shift) => point.x + shift.x >= 0 && point.x + shift.x < field.width);
      expect(shown, `x ${point.x}`).toBe(true);
    }
  });
});
