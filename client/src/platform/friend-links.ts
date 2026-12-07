// Friend links: https://<site>/f/<code>. The Android app opens them itself (App Links); a browser
// lands on the site with ?friend=<code> (nginx redirects), and a code can also be pasted.

import { siteOrigin } from "./share-link";

const CODE = /^[0-9a-f]{20}$/;
const IN_TEXT = /(?:\/f\/|[?&]friend=)([0-9a-f]{20})(?![0-9a-f])/;

/** The link to share for `code`, on the site of the server the app talks to. */
export function friendLinkUrl(serverUrl: string, code: string): string {
  return `${siteOrigin(serverUrl)}/f/${code}`;
}

/** The code in a pasted link (or a bare code); null when there is none. */
export function friendLinkCode(text: string): string | null {
  const trimmed = text.trim().toLowerCase();
  if (CODE.test(trimmed)) return trimmed;
  return IN_TEXT.exec(trimmed)?.[1] ?? null;
}

/** A friend link the site was opened with; removed from the address so a reload does not reuse it. */
export function takeFriendCodeFromAddress(): string | null {
  const url = new URL(location.href);
  const code = url.searchParams.get("friend");
  if (code === null) return null;
  url.searchParams.delete("friend");
  history.replaceState(history.state, "", url.href);
  return friendLinkCode(code);
}

/** Calls `handler` with the code of every friend link the Android app is opened with. */
export async function onFriendLinkOpened(handler: (code: string) => void): Promise<void> {
  if (!__NATIVE_APP__) return;
  const { App } = await import("@capacitor/app");
  await App.addListener("appUrlOpen", ({ url }) => {
    const code = friendLinkCode(url);
    if (code) handler(code);
  });
}
