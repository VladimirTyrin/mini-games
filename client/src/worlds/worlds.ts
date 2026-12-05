import { siteOrigin } from "@/platform/share-link";

/** The online worlds, by the id in their address (`#/worlds/<id>`). */
export const WORLD_IDS = ["amoebae"] as const;
export type WorldId = (typeof WORLD_IDS)[number];

export function isWorldId(value: unknown): value is WorldId {
  return typeof value === "string" && (WORLD_IDS as readonly string[]).includes(value);
}

/** A direct link to a world, on the site of the server the app talks to: opens its page. */
export function worldLinkUrl(serverUrl: string, world: WorldId): string {
  return `${siteOrigin(serverUrl)}/#/worlds/${world}`;
}
