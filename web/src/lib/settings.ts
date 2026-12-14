// Player settings kept in the browser, under the old app's keys so existing players keep theirs.
import { FIGURES, type Figure } from '@stargate/shared';
import { keysKept } from './character/useKey.ts';
/**
 * `volume`: the master volume, the gain every sound of the game plays under (0 to 1, as the live app kept it); its
 * sliders show it on an audio taper (lib/volume.ts).
 * `fpsLimit`: the most frames a second the game draws (lib/frameClock.ts), null for no limit (the screen's rate).
 * `fpsCounter`: the frame rate counter in the scene's top left corner, on unless the player turns it off.
 * `sessionLog`: whether the performance log records (lib/sessionLog.ts), off unless the player turns it on;
 * `perfOverlay`: its figures over the game (features/PerfOverlay.tsx), while it records, off unless turned on.
 * `browserAnimations`: the browser runs the page's CSS animations itself, the game clock no longer holding them to
 * the limit (lighter in Firefox, which repaints the whole page for each one moved from code; the owner's choice,
 * 2026-12-04), off unless the player turns it on.
 * `graphicsCard`: the landscape's land, sky parts and particles drawn by the graphics card (WebGL2: lib/glLand.ts and
 * the rest; the owner's request of 2026-12-05), on unless the player turns it off; where the browser can't, the
 * scene draws them with SVG and CSS as before.
 * `ambience`: the planets' soundscapes (lib/ambience/, docs/SOUND_PLAN.md), on unless the player turns them off (the
 * owner's choice, 2026-12-05); `ambienceVolume`: theirs, a gain 0 to 1 under the master volume, 0.7 unless chosen.
 * `headBob`: how much the view moves with the character's head through his eyes, in Play in 3D (src/tuner/camera/bob.ts; the owner's request,
 * 2026-12-12): 0 not at all, 1 as much as his head does, `MAX_HEAD_BOB` at most, its slider's 100 %.
 * `flightInertia`: how much the views from the puddle jumper flown lag after it and are pushed as it speeds up, in Play in 3D (tuner/camera/jumperFly.ts FOLLOWS;
 * the owner's request, 2026-12-14): 0 not at all, 1 as they were made to (its slider's 100 %).
 * `useKey`: the key that uses the DHD; `bookKey`: the one that opens the address book in Play in 3D; `torchKey`: the one that turns his flashlight on and off there (lib/character/useKey.ts).
 * `character`: the experimental character (docs/CHARACTER_PLAN.md; the owner's request, 2026-12-06), off unless the player
 * turns it on; the players on the planet who have theirs on see him. `figure`: who it is, a man unless the player picks the
 * woman (the owner's request, 2026-12-07).
 */
export type Settings = {
  volume: number;
  /** Every sound muted, the volume kept for when it is heard again. */
  muted: boolean;
  chatSound: boolean;
  fpsLimit: number | null;
  fpsCounter: boolean;
  sessionLog: boolean;
  perfOverlay: boolean;
  browserAnimations: boolean;
  graphicsCard: boolean;
  ambience: boolean;
  ambienceVolume: number;
  headBob: number;
  flightInertia: number;
  useKey: string;
  bookKey: string;
  torchKey: string;
  character: boolean;
  figure: Figure;
};

const VOLUME_KEY = 'volume';
const MUTED_KEY = 'muted';
const CHAT_SOUND_KEY = 'chatAudio';
const FPS_KEY = 'fpsLimit';
const FPS_COUNTER_KEY = 'fpsCounter';
const SESSION_LOG_KEY = 'sessionLog';
const PERF_OVERLAY_KEY = 'perfOverlay';
const BROWSER_ANIMATIONS_KEY = 'browserAnimations';
const GRAPHICS_CARD_KEY = 'graphicsCard';
const AMBIENCE_KEY = 'ambience';
const AMBIENCE_VOLUME_KEY = 'ambienceVolume';
const HEAD_BOB_KEY = 'headBob';
const FLIGHT_INERTIA_KEY = 'flightInertia';
const USE_KEY_KEY = 'useKey';
const BOOK_KEY_KEY = 'bookKey';
const TORCH_KEY_KEY = 'torchKey';
const CHARACTER_KEY = 'character';
const FIGURE_KEY = 'characterFigure';
/** The soundscapes' volume until the player picks one, a share of their volume (the owner's choice, 2026-12-05). */
export const DEFAULT_AMBIENCE_VOLUME = 0.7;
/** How much the view goes with his head at most, and until the player says: three quarters of what his head does (the owner's choice, 2026-12-12; at first 1, and up to 2). */
export const MAX_HEAD_BOB = 0.75;
export const DEFAULT_HEAD_BOB = MAX_HEAD_BOB;
const BOOKMARKS_KEY = 'bookmarks';
const ADDRESS_FILTERS_KEY = 'addressFilters';
/** The frame rate limits the settings offer (null: none). 60 unless the player chooses another (the owner's rule). */
export const FPS_LIMITS: (number | null)[] = [30, 45, 60, 90, 120, 144, null];
export const DEFAULT_FPS_LIMIT = 60;
/** The lowest and highest limits kept (a limit that divides the screen's rate may be any in between: `evenLimits`). */
const FPS_RANGE = [20, 480] as const;

/**
 * The limits that divide the screen's rate (frames a second), its own first: each beat then falls the same number of the screen's frames
 * after the last (on a 144 Hz screen 60 can't: 2 or 3 frames, 13.9 or 20.8 ms; 72 is every second frame, 48 every third). From 30 up;
 * none when the rate isn't known (docs/FRAME_RATE_PLAN.md phase 1).
 */
export function evenLimits(rate: number | null): number[] {
  if (!rate) return [];
  const out: number[] = [];
  for (let n = 1; n <= 6; n++) {
    const fps = rate / n;
    if (fps < 30) break;
    if (Number.isInteger(fps)) out.push(fps);
  }
  return out;
}
/** The old app's breakpoint (px). */
export const MOBILE_MAX = 650;

/** The performance overlay shows while the log records and the player has it on. */
export const overlayShown = (s: Pick<Settings, 'sessionLog' | 'perfOverlay'>) => s.sessionLog && s.perfOverlay;
/** The frame rate counter shows unless the player turned it off, or the overlay shows it instead. */
export const counterShown = (s: Pick<Settings, 'fpsCounter' | 'sessionLog' | 'perfOverlay'>) => s.fpsCounter && !overlayShown(s);

/** The master volume as it is heard: none while muted. */
export const heardVolume = (s: Pick<Settings, 'volume' | 'muted'>) => (s.muted ? 0 : s.volume);
/** What the mute button changes: heard, muted; silent, heard again (at half when its slider was left at 0). */
export const muteToggled = (s: Pick<Settings, 'volume' | 'muted'>): Pick<Settings, 'volume' | 'muted'> => (heardVolume(s) > 0 ? { volume: s.volume, muted: true } : { volume: s.volume || 0.5, muted: false });

type KeyValueStore = Pick<Storage, 'getItem' | 'setItem'>;

export function readSettings(storage: KeyValueStore, viewportWidth: number): Settings {
  const rawVolume = Number.parseFloat(storage.getItem(VOLUME_KEY) ?? '');
  const volume = Number.isFinite(rawVolume) ? Math.min(1, Math.max(0, rawVolume)) : viewportWidth >= MOBILE_MAX ? 0.5 : 0.8;
  const rawSound = storage.getItem(CHAT_SOUND_KEY);
  const rawFps = storage.getItem(FPS_KEY);
  const rawAmbience = Number.parseFloat(storage.getItem(AMBIENCE_VOLUME_KEY) ?? '');
  const rawBob = Number.parseFloat(storage.getItem(HEAD_BOB_KEY) ?? '');
  const rawInertia = Number.parseFloat(storage.getItem(FLIGHT_INERTIA_KEY) ?? '');
  const fps = rawFps === 'none' ? null : Number(rawFps);
  return {
    volume,
    muted: storage.getItem(MUTED_KEY) === 'true',
    chatSound: rawSound === null ? true : rawSound === 'true',
    fpsLimit: FPS_LIMITS.includes(fps) || (fps !== null && Number.isInteger(fps) && fps >= FPS_RANGE[0] && fps <= FPS_RANGE[1]) ? fps : DEFAULT_FPS_LIMIT,
    fpsCounter: storage.getItem(FPS_COUNTER_KEY) !== 'false',
    sessionLog: storage.getItem(SESSION_LOG_KEY) === 'true',
    perfOverlay: storage.getItem(PERF_OVERLAY_KEY) === 'true',
    browserAnimations: storage.getItem(BROWSER_ANIMATIONS_KEY) === 'true',
    graphicsCard: storage.getItem(GRAPHICS_CARD_KEY) !== 'false',
    ambience: storage.getItem(AMBIENCE_KEY) !== 'false',
    ambienceVolume: Number.isFinite(rawAmbience) ? Math.min(1, Math.max(0, rawAmbience)) : DEFAULT_AMBIENCE_VOLUME,
    headBob: Number.isFinite(rawBob) ? Math.min(MAX_HEAD_BOB, Math.max(0, rawBob)) : DEFAULT_HEAD_BOB,
    flightInertia: Number.isFinite(rawInertia) ? Math.min(1, Math.max(0, rawInertia)) : 1,
    ...keysKept(storage.getItem(USE_KEY_KEY), storage.getItem(BOOK_KEY_KEY), storage.getItem(TORCH_KEY_KEY)),
    character: storage.getItem(CHARACTER_KEY) === 'true',
    figure: FIGURES.find((f) => f === storage.getItem(FIGURE_KEY)) ?? 'man',
  };
}

export function writeSettings(storage: KeyValueStore, settings: Settings): void {
  storage.setItem(VOLUME_KEY, String(settings.volume));
  storage.setItem(MUTED_KEY, String(settings.muted));
  storage.setItem(CHAT_SOUND_KEY, String(settings.chatSound));
  storage.setItem(FPS_KEY, settings.fpsLimit === null ? 'none' : String(settings.fpsLimit));
  storage.setItem(FPS_COUNTER_KEY, String(settings.fpsCounter));
  storage.setItem(SESSION_LOG_KEY, String(settings.sessionLog));
  storage.setItem(PERF_OVERLAY_KEY, String(settings.perfOverlay));
  storage.setItem(BROWSER_ANIMATIONS_KEY, String(settings.browserAnimations));
  storage.setItem(GRAPHICS_CARD_KEY, String(settings.graphicsCard));
  storage.setItem(AMBIENCE_KEY, String(settings.ambience));
  storage.setItem(AMBIENCE_VOLUME_KEY, String(settings.ambienceVolume));
  storage.setItem(HEAD_BOB_KEY, String(settings.headBob));
  storage.setItem(FLIGHT_INERTIA_KEY, String(settings.flightInertia));
  storage.setItem(USE_KEY_KEY, settings.useKey);
  storage.setItem(BOOK_KEY_KEY, settings.bookKey);
  storage.setItem(TORCH_KEY_KEY, settings.torchKey);
  storage.setItem(CHARACTER_KEY, String(settings.character));
  storage.setItem(FIGURE_KEY, settings.figure);
}

/** Which panels and whether the DHD were open, remembered between visits as the live app does. */
export type Layout = { panels: { chat: boolean; users: boolean; planet: boolean; system: boolean; galaxy: boolean }; dhdOpen: boolean };

/** The live app's keys (and the new panels'). Everything the live app had is open on a first visit, as there. */
const LAYOUT_KEYS = { chat: 'chatOpen', users: 'userListOpen', planet: 'planetDetailsOpen', system: 'starSystemOpen', galaxy: 'galaxyMapOpen', dhdOpen: 'dhdOpen' } as const;
const PANELS = ['chat', 'users', 'planet', 'system', 'galaxy'] as const;
/** The new ones, in one place on the left: one open at a time, the first of them left open. */
const LEFT = ['planet', 'system', 'galaxy'] as const;

export function readLayout(storage: KeyValueStore): Layout {
  const flag = (key: string) => storage.getItem(key) !== 'false';
  const left = LEFT.find((p) => storage.getItem(LAYOUT_KEYS[p]) === 'true');
  return {
    // The planet details, the star system and the galaxy map (new) start closed.
    panels: {
      chat: flag(LAYOUT_KEYS.chat),
      users: flag(LAYOUT_KEYS.users),
      planet: left === 'planet',
      system: left === 'system',
      galaxy: left === 'galaxy',
    },
    dhdOpen: flag(LAYOUT_KEYS.dhdOpen),
  };
}

/**
 * On a phone panels cover each other, so only one opens at a time: of the remembered ones, the chat, else
 * the user list.
 */
export function layoutFor(layout: Layout, mobile: boolean): Layout {
  if (!mobile) return layout;
  const keep = (['chat', 'users', 'planet', 'system', 'galaxy'] as const).find((panel) => layout.panels[panel]);
  return { ...layout, panels: { chat: keep === 'chat', users: keep === 'users', planet: keep === 'planet', system: keep === 'system', galaxy: keep === 'galaxy' } };
}

/** At most this many bookmarks are kept. */
export const MAX_BOOKMARKS = 500;

/**
 * The planets bookmarked in the address book (the owner's request, 2026-12-05), as this browser keeps them: their ids
 * (a planet keeps its id when its address changes), the first bookmarked first. Anything unreadable: none.
 */
export function readBookmarks(storage: KeyValueStore): number[] {
  try {
    const value: unknown = JSON.parse(storage.getItem(BOOKMARKS_KEY) ?? '[]');
    if (!Array.isArray(value)) return [];
    return [...new Set(value.filter((n): n is number => Number.isInteger(n) && n > 0))].slice(0, MAX_BOOKMARKS);
  } catch {
    return [];
  }
}

export function writeBookmarks(storage: KeyValueStore, ids: readonly number[]): void {
  storage.setItem(BOOKMARKS_KEY, JSON.stringify([...new Set(ids)].slice(0, MAX_BOOKMARKS)));
}

/** The bookmarks with `id` added, or taken away if it was there. */
export const toggleBookmark = (ids: readonly number[], id: number): number[] => (ids.includes(id) ? ids.filter((b) => b !== id) : [...ids, id]);

/**
 * What the address book also shows: one-way and unreachable addresses, players' planets, the canon worlds, the hidden
 * worlds one has been to; or only the bookmarked ones.
 */
export type AddressFilters = { oneWay: boolean; unreachable: boolean; players: boolean; canon: boolean; found: boolean; favourites: boolean };
export const DEFAULT_ADDRESS_FILTERS: AddressFilters = { oneWay: true, unreachable: false, players: true, canon: true, found: true, favourites: false };

/** The address book's filters as the player left them (the owner's request, 2026-12-07); what can't be read, as it starts. */
export function readAddressFilters(storage: KeyValueStore): AddressFilters {
  const filters = { ...DEFAULT_ADDRESS_FILTERS };
  try {
    const kept = JSON.parse(storage.getItem(ADDRESS_FILTERS_KEY) ?? '{}') as Partial<Record<string, unknown>> | null;
    for (const key of Object.keys(filters) as (keyof AddressFilters)[]) {
      const value = kept?.[key];
      if (typeof value === 'boolean') filters[key] = value;
    }
  } catch {
    // Unreadable: as it starts.
  }
  return filters;
}

export const writeAddressFilters = (storage: KeyValueStore, filters: AddressFilters): void => storage.setItem(ADDRESS_FILTERS_KEY, JSON.stringify(filters));

export function writeLayout(storage: KeyValueStore, layout: Layout): void {
  for (const panel of PANELS) storage.setItem(LAYOUT_KEYS[panel], String(layout.panels[panel]));
  storage.setItem(LAYOUT_KEYS.dhdOpen, String(layout.dhdOpen));
}
