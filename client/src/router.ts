import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";

import { WORLD_IDS } from "./worlds/worlds";

// The browser downloads replays to its own folder; only the app keeps a list of them. The
// `__NATIVE_APP__` literal (see env.d.ts): the bundler does not fold the imported
// constant here, and the web build would keep the screen and the Capacitor Filesystem plugin.
const appOnlyRoutes: RouteRecordRaw[] = __NATIVE_APP__
  ? [{ path: "/replays", name: "replays", component: () => import("./views/SavedReplaysView.vue") }]
  : [];

// Hash history: works unchanged on GitHub Pages, under any base path and inside Capacitor,
// with no server-side SPA fallback.
export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", name: "home", component: () => import("./views/HomeView.vue") },
    {
      path: "/play/:gameId",
      name: "play",
      component: () => import("./views/LocalSetupView.vue"),
      props: true,
    },
    { path: "/online", name: "online", component: () => import("./views/OnlineView.vue") },
    { path: "/friends", name: "friends", component: () => import("./views/FriendsView.vue") },
    { path: "/lobby", name: "lobby", component: () => import("./views/LobbyView.vue") },
    { path: "/match", name: "match", component: () => import("./views/MatchView.vue") },
    // Online worlds have direct links (`#/worlds/amoebae`): the page tells what the game is and
    // asks to sign in to play.
    {
      // Only known worlds match; any other id falls through to the redirect home.
      path: `/worlds/:worldId(${WORLD_IDS.join("|")})`,
      name: "world",
      component: () => import("./views/WorldView.vue"),
      props: true,
    },
    { path: "/world", redirect: "/worlds/amoebae" },
    { path: "/settings", name: "settings", component: () => import("./views/SettingsView.vue") },
    ...appOnlyRoutes,
    { path: "/:pathMatch(.*)*", redirect: "/" },
  ],
});
