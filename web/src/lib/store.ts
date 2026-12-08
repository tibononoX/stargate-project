// The zustand store: what the server said (world), what the player has open (ui), who they are (me),
// the planet list and the settings. Components read slices with useStore(selector).
import type { ChatMessage, GateState, PlayerView, Snapshot } from '@stargate/shared';
import { useMemo } from 'react';
import { create } from 'zustand';
import type { Me, Planet } from './api.ts';
import { seenAs } from './rights.ts';
import { layoutFor, readAddressFilters, readBookmarks, readLayout, readSettings, toggleBookmark, writeAddressFilters, writeBookmarks, writeLayout, writeSettings, MOBILE_MAX, type Settings } from './settings.ts';
import {
  addChat,
  applyGateState,
  applySnapshot,
  initialUi,
  initialWorld,
  showChannel,
  togglePanel,
  type ChatChannel,
  type Panel,
  type Ui,
  type World,
  withFound,
} from './state.ts';

export type Store = {
  /** undefined while loading, null for a guest. */
  me: Me | null | undefined;
  /** An admin seeing the game as a player sees it (the menu's toggle; this page only, forgotten on reload). */
  asPlayer: boolean;
  /** The planet's panel is in the DHD's drawer (features/Dhd.tsx): no button for it in the menu. */
  planetDocked: boolean;
  planets: Planet[];
  world: World;
  ui: Ui;
  settings: Settings;
  /** The planets bookmarked in the address book (their ids), kept in this browser. */
  bookmarks: number[];

  setMe(me: Me | null): void;
  setAsPlayer(asPlayer: boolean): void;
  setPlanetDocked(docked: boolean): void;
  setPlanets(planets: Planet[]): void;
  /** Another account, or none: the hidden worlds of the last one are no longer known here. */
  forgetFound(): void;
  setConnection(connection: World['connection']): void;
  snapshot(snapshot: Snapshot): void;
  gateState(message: { planetId: number; gate: GateState; serverTime: number }): void;
  presence(players: PlayerView[]): void;
  chat(message: ChatMessage): void;
  togglePanel(panel: Panel): void;
  closePanel(panel: Panel): void;
  showChannel(channel: ChatChannel): void;
  setUi(update: (ui: Ui) => Ui): void;
  setSettings(update: Partial<Settings>): void;
  toggleBookmark(planetId: number): void;
};

/** The account as the page treats it (lib/rights.ts seenAs): a player's, while an admin sees the game as one. */
export function useMe(): Me | null | undefined {
  const me = useStore((s) => s.me);
  const asPlayer = useStore((s) => s.asPlayer);
  return useMemo(() => seenAs(me, asPlayer), [me, asPlayer]);
}

export const isMobile = () => window.innerWidth < MOBILE_MAX;

export const useStore = create<Store>()((set, get) => ({
  me: undefined,
  asPlayer: false,
  planetDocked: false,
  planets: [],
  world: initialWorld,
  ui: initialUi(layoutFor(readLayout(localStorage), window.innerWidth < MOBILE_MAX), readAddressFilters(localStorage)),
  settings: readSettings(localStorage, window.innerWidth),
  bookmarks: readBookmarks(localStorage),

  // Another account (or none) starts by seeing the game as itself.
  setMe: (me) => set((s) => ({ me, asPlayer: me && s.me && me.id === s.me.id ? s.asPlayer : false })),
  setAsPlayer: (asPlayer) => set({ asPlayer }),
  setPlanetDocked: (planetDocked) => set({ planetDocked }),
  setPlanets: (planets) => set((s) => ({ planets: withFound(planets, s.planets) })),
  forgetFound: () => set((s) => ({ planets: s.planets.filter((p) => !p.hidden) })),
  setConnection: (connection) => set((s) => ({ world: { ...s.world, connection } })),
  snapshot: (snapshot) =>
    set((s) => ({
      // (On a hidden world: the list may not have it.)
      planets: snapshot.planet ? [...s.planets.filter((p) => p.id !== snapshot.planetId), snapshot.planet] : s.planets,
      world: applySnapshot(s.world, snapshot, Date.now()),
      ui: { ...s.ui, selected: '', unread: { ...s.ui.unread, planet: 0 } },
    })),
  gateState: (message) =>
    set((s) => {
      const world = applyGateState(s.world, message, Date.now());
      // A dial that ended (reset to idle) or opened drops the address highlight, as in the live app.
      const OPEN = new Set(['opening', 'open']);
      const before = s.world.gate?.phase;
      const after = world.gate?.phase;
      const ended =
        before !== undefined && after !== undefined && before !== after && (after === 'idle' || (OPEN.has(after) && !OPEN.has(before)));
      return ended ? { world, ui: { ...s.ui, selected: '' } } : { world };
    }),
  presence: (players) => set((s) => ({ world: { ...s.world, players } })),
  chat: (message) => set((s) => addChat(s.world, s.ui, message)),
  togglePanel: (panel) => set((s) => ({ ui: togglePanel(s.ui, panel, isMobile()) })),
  closePanel: (panel) => set((s) => ({ ui: { ...s.ui, panels: { ...s.ui.panels, [panel]: false } } })),
  showChannel: (channel) => set((s) => ({ ui: showChannel(s.ui, channel) })),
  setUi: (update) => set((s) => ({ ui: update(s.ui) })),
  setSettings: (update) => {
    const settings = { ...get().settings, ...update };
    writeSettings(localStorage, settings);
    set({ settings });
  },
  toggleBookmark: (planetId) => {
    const bookmarks = toggleBookmark(get().bookmarks, planetId);
    writeBookmarks(localStorage, bookmarks);
    set({ bookmarks });
  },
}));

// The open panels and the DHD are remembered in the browser, as the live app does; the address book's filters too.
useStore.subscribe((s, prev) => {
  if (s.ui.addressFilters !== prev.ui.addressFilters) writeAddressFilters(localStorage, s.ui.addressFilters);
  if (s.ui.panels !== prev.ui.panels || s.ui.dhdOpen !== prev.ui.dhdOpen) {
    const { settings: _, ...panels } = s.ui.panels;
    writeLayout(localStorage, { panels, dhdOpen: s.ui.dhdOpen });
  }
});

/** The server's clock, as far as we can tell. */
export function serverNow(): number {
  return Date.now() + useStore.getState().world.clockOffset;
}

export function currentPlanet(store: Pick<Store, 'planets' | 'world'>): Planet | undefined {
  return store.planets.find((p) => p.id === store.world.planetId);
}
