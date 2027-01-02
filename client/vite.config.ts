import { readFileSync } from "node:fs";
import { fileURLToPath, URL } from "node:url";

import tailwindcss from "@tailwindcss/vite";
import vue from "@vitejs/plugin-vue";
import { type Plugin, defineConfig } from "vite";
import { VitePWA } from "vite-plugin-pwa";

function workspaceVersion(): string {
  const cargo = readFileSync(new URL("../Cargo.toml", import.meta.url), "utf-8");
  return /\[workspace\.package\][^[]*?version\s*=\s*"([^"]+)"/s.exec(cargo)?.[1] ?? "0.0.0";
}

const isAndroidBuild = process.env.VITE_PLATFORM === "android";
const build = Number(process.env.MG_BUILD_NUMBER ?? 0);

/** `version.json` next to index.html: deploy.sh checks that the served bundle is this build. */
function versionFile(): Plugin {
  return {
    name: "version-file",
    apply: "build",
    generateBundle() {
      const source = JSON.stringify({ build, commit: process.env.MG_COMMIT ?? "" });
      this.emitFile({ type: "asset", fileName: "version.json", source: `${source}\n` });
    },
  };
}

export default defineConfig({
  // Relative base: the same build works on the server root, GitHub Pages and inside Capacitor.
  base: process.env.VITE_BASE_PATH ?? "./",
  plugins: [
    vue(),
    tailwindcss(),
    versionFile(),
    // The web build is an installable PWA that works offline (local games need no server). The
    // Android app ships its files inside the APK and updates them itself, so it gets no service
    // worker; `disable` still provides the registration module as a no-op.
    VitePWA({
      disable: isAndroidBuild,
      // "prompt": a new version waits until web-updates.ts applies it, so it never reloads the
      // page mid-match the way "autoUpdate" does.
      registerType: "prompt",
      injectRegister: false,
      // public/manifest.webmanifest is the manifest.
      manifest: false,
      workbox: {
        globPatterns: ["**/*.{js,css,html,wasm,png,svg,webmanifest}"],
        maximumFileSizeToCacheInBytes: 4 * 1024 * 1024,
        navigateFallback: "index.html",
        // /f/<code> (friend links) must reach nginx, which sends it on to /?friend=<code>.
        navigateFallbackDenylist: [
          /^\/ws/,
          /^\/downloads\//,
          /^\/healthz/,
          /^\/version/,
          /^\/privacy(-[a-z]+)?\.html/,
          /^\/f\//,
          /^\/\.well-known\//,
        ],
        cleanupOutdatedCaches: true,
        // Push and notification-click handlers (public/push-sw.js) and their texts.
        importScripts: ["push-texts.js", "push-sw.js"],
        // Word Hunt's word lists load only when the game starts; once fetched they stay
        // available offline and refresh in the background.
        runtimeCaching: [
          {
            urlPattern: ({ url }) => url.pathname.includes("/words/"),
            handler: "StaleWhileRevalidate",
            // Keyed by build (word-lists.ts): two languages, plus the previous build's pair.
            options: { cacheName: "word-lists", expiration: { maxEntries: 4 } },
          },
          // A bot's network loads when the bot first plays. Its name has the hash of its contents:
          // the copy kept here is good until the network changes, whatever else a release brings.
          {
            urlPattern: ({ url }) => /\/assets\/(intuition|neural)-[^/]+\.bin$/.test(url.pathname),
            handler: "CacheFirst",
            options: {
              cacheName: "bot-networks",
              // Both networks, and the ones they replaced: neither pushes the other out.
              expiration: { maxEntries: 4 },
              cacheableResponse: { statuses: [200] },
            },
          },
        ],
      },
    }),
  ],
  resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  define: {
    __APP_VERSION__: JSON.stringify(workspaceVersion()),
    // A literal, so the web build tree-shakes the Capacitor plugins away entirely.
    __NATIVE_APP__: JSON.stringify(isAndroidBuild),
    // The commit count (deploy.sh, build/android.mjs); Android compares it with the published
    // releases to update itself.
    __APP_BUILD__: JSON.stringify(build),
    // The shell this bundle ships in (build/native-fingerprint.mjs); over-the-air bundles must match it.
    __NATIVE_FINGERPRINT__: JSON.stringify(isAndroidBuild ? (process.env.MG_NATIVE_FINGERPRINT ?? "") : ""),
  },
  build: { target: "es2022", assetsInlineLimit: 0 },
  worker: { format: "es" },
  server: {
    proxy: { "/ws": { target: "ws://127.0.0.1:5000", ws: true } },
  },
});
