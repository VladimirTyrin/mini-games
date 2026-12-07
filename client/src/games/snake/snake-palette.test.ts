import { describe, expect, it } from "vitest";

import { cssColor, deadSnakeColor, snakeColor } from "./snake-palette";

describe("snakeColor", () => {
  it("gives each of the ten seats its own colour", () => {
    const colors = Array.from({ length: 10 }, (_, slot) => cssColor(snakeColor(slot)));
    expect(new Set(colors).size).toBe(10);
  });

  it("keeps a dead snake's colour its own, but darker than any living one", () => {
    const living = Array.from({ length: 10 }, (_, slot) => cssColor(snakeColor(slot)));
    const dead = Array.from({ length: 10 }, (_, slot) => cssColor(deadSnakeColor(slot)));
    expect(new Set(dead).size).toBe(10);
    for (const color of dead) expect(living).not.toContain(color);
    const brightness = (
      slot: number,
      color: (slot: number) => { red: number; green: number; blue: number },
    ) => color(slot).red + color(slot).green + color(slot).blue;
    for (let slot = 0; slot < 10; slot++) {
      expect(brightness(slot, deadSnakeColor)).toBeLessThan(brightness(slot, snakeColor));
    }
  });

  it("is stable per seat", () => {
    expect(snakeColor(3)).toEqual(snakeColor(3));
  });
});
