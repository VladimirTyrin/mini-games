import { describe, expect, it } from "vitest";

import { type Membrane, cellAt, membranePoints } from "./renderer";

const POINTS = 40;

function outline(membrane: Membrane): number[] {
  const out = new Float32Array(POINTS * 2);
  membranePoints(membrane, out);
  return Array.from(out);
}

describe("membrane", () => {
  it("flattens against the dish's wall instead of crossing it", () => {
    const mapSide = 6000;
    const inset = 3;
    // A cell touching the left and top walls, at every moment of its breathing.
    for (let time = 0; time < 10; time += 0.25) {
      const values = outline({ x: 100, y: 100, radius: 100, time, seed: 1, points: POINTS, mapSide, inset });
      expect(Math.min(...values)).toBeGreaterThanOrEqual(inset);
      expect(Math.max(...values)).toBeLessThanOrEqual(mapSide - inset);
    }
    const nearRight = outline({
      x: 5900,
      y: 3000,
      radius: 100,
      time: 2,
      seed: 4,
      points: POINTS,
      mapSide,
      inset,
    });
    expect(Math.max(...nearRight)).toBeLessThanOrEqual(mapSide - inset);
  });

  it("still breathes away from the walls", () => {
    const values = outline({
      x: 3000,
      y: 3000,
      radius: 100,
      time: 1,
      seed: 2,
      points: POINTS,
      mapSide: 6000,
      inset: 3,
    });
    const xs = values.filter((_, index) => index % 2 === 0);
    expect(Math.max(...xs) - 3000).not.toBeCloseTo(100, 1);
  });
});

describe("cell at a point", () => {
  const cell = (id: number, x: number, radius: number) => ({ id, owner: id, x, y: 0, radius, mass: 0 });

  it("picks the cell drawn on top, and none off every cell", () => {
    const small = cell(1, -50, 20);
    const big = cell(2, 0, 60);
    expect(cellAt([small, big], -40, 0)).toBe(big);
    expect(cellAt([small, big], -65, 0)).toBe(small);
    expect(cellAt([small, big], 200, 0)).toBeUndefined();
  });
});
