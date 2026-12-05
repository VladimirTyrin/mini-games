/** Opens the share sheet, or copies the link where there is none. */
export async function shareLink(url: string, text: string): Promise<"shared" | "copied"> {
  if (__NATIVE_APP__) {
    const { Share } = await import("@capacitor/share");
    await Share.share({ text, url });
    return "shared";
  }
  if (typeof navigator.share === "function") {
    await navigator.share({ text, url });
    return "shared";
  }
  await navigator.clipboard.writeText(url);
  return "copied";
}

/** The site (web app and links) of the server the app talks to: `https://host` for `wss://host/ws`. */
export function siteOrigin(serverUrl: string): string {
  const url = new URL(serverUrl);
  return `${url.protocol === "ws:" ? "http:" : "https:"}//${url.host}`;
}
