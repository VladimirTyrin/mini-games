import { describe, expect, it } from "vitest";

import { sampleCentreline } from "./snake-centreline";

describe("sampleCentreline", () => {
  it("runs head first and measures the distance to the tail", () => {
    const line = sampleCentreline([
      { x: 3.5, y: 0.5 },
      { x: 0.5, y: 0.5 },
    ]);
    expect(line[0]).toMatchObject({ x: 3.5, y: 0.5 });
    expect(line[0]?.fromTail).toBeCloseTo(3);
    expect(line.at(-1)).toMatchObject({ x: 0.5, y: 0.5, fromTail: 0 });
    // Heading towards the head: east.
    expect(line[0]?.angle).toBeCloseTo(0);
  });

  it("rounds a turn with a quarter circle, so the line is shorter than its corner", () => {
    const line = sampleCentreline([
      { x: 2.5, y: 2.5 },
      { x: 2.5, y: 0.5 },
      { x: 0.5, y: 0.5 },
    ]);
    // Two straight cells of 1.5 into a radius-0.5 arc instead of the 2 + 2 corner path.
    const expected = 1.5 + 1.5 + (Math.PI / 2) * 0.5;
    expect(line[0]?.fromTail).toBeCloseTo(expected, 2);
    const corner = line.find((point) => Math.abs(point.x - 2.5) < 1e-6 && Math.abs(point.y - 0.5) < 1e-6);
    expect(corner).toBeUndefined();
  });

  // Two turns a cell apart meet where one arc ends and the next begins, and a tail sliding into a
  // turn mid-step starts its arc right at the tail end. Each once sampled the same point twice,
  // which had no direction: the point faced east whatever the line did, and on an upright stretch
  // the tail's outline, offset across that direction, pinched in to the middle (a dark notch).
  it.each([
    {
      name: "two turns a cell apart",
      points: [
        { x: 3.5, y: 0.5 },
        { x: 2.5, y: 0.5 },
        { x: 2.5, y: 1.5 },
        { x: 1.5, y: 1.5 },
      ],
    },
    {
      name: "a tail a fraction of a cell before a turn",
      points: [
        { x: 2.5, y: 0.5 },
        { x: 2.5, y: 2.5 },
        { x: 2.2, y: 2.5 },
      ],
    },
  ])("faces along the line at every point: $name", ({ points }) => {
    const line = sampleCentreline(points);
    for (let index = 1; index < line.length; index++) {
      const ahead = line[index - 1];
      const point = line[index];
      if (!ahead || !point) continue;
      const travelled = Math.atan2(ahead.y - point.y, ahead.x - point.x);
      expect(Math.hypot(ahead.x - point.x, ahead.y - point.y)).toBeGreaterThan(1e-6);
      expect(Math.cos(point.angle - travelled)).toBeGreaterThan(0.9);
    }
  });

  it("is empty for no points", () => {
    expect(sampleCentreline([])).toEqual([]);
  });
});
