import { describe, expect, it } from "vitest";

import { formatTime } from "./format-time";

describe("formatTime", () => {
  it("shows minutes and seconds, and hours past an hour", () => {
    expect(formatTime(0)).toBe("0:00");
    expect(formatTime(65)).toBe("1:05");
    expect(formatTime(3599.9)).toBe("59:59");
    expect(formatTime(3723)).toBe("1:02:03");
  });
});
