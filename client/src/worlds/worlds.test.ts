import { describe, expect, it } from "vitest";

import { isWorldId, worldLinkUrl } from "./worlds";

describe("world links", () => {
  it("point at the site of the server, whatever address the app uses for it", () => {
    expect(worldLinkUrl("wss://braintvsminigames.xyz/ws", "amoebae")).toBe(
      "https://braintvsminigames.xyz/#/worlds/amoebae",
    );
    expect(worldLinkUrl("ws://localhost:5174/ws", "amoebae")).toBe("http://localhost:5174/#/worlds/amoebae");
  });

  it("know their worlds", () => {
    expect(isWorldId("amoebae")).toBe(true);
    expect(isWorldId("snake")).toBe(false);
    expect(isWorldId(undefined)).toBe(false);
  });
});
