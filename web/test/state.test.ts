import { deriveEnvironment } from '@stargate/shared';
import {
  EMPTY_WORLD,
  GLYPHS,
  TIMINGS,
  gateOf,
  glyphByLetter,
  restingGate,
  step,
  type ChatMessage,
  type GateState,
  type GateWorld,
  type Snapshot,
} from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import type { Planet } from '../src/lib/api.ts';
import { lockChevron, wormholeVisible } from '../src/lib/gateGeometry.ts';
import { SeededRandom, frontClipPath, midClipPath } from '../src/lib/landscape.ts';
import { routeOf } from '../src/lib/router.ts';
import { DEFAULT_ADDRESS_FILTERS, DEFAULT_HEAD_BOB, MAX_HEAD_BOB, counterShown, heardVolume, layoutFor, muteToggled, overlayShown, readAddressFilters, readBookmarks, readLayout, readSettings, toggleBookmark, writeAddressFilters, writeBookmarks, writeLayout, writeSettings, type Layout } from '../src/lib/settings.ts';
import {
  isCanon,
  addChat,
  addressBook,
  afterPress,
  applyGateState,
  applySnapshot,
  destinationOf,
  dhdButton,
  dhdGlyphs,
  initialUi,
  initialWorld,
  planetInfo,
  planetClock,
  pressedSoFar,
  redButtonClass,
  searchAddresses,
  addressBookView,
  selectAddress,
  showChannel,
  sgcDisplay,
  withFound,
  togglePanel,
  untilNextPlanetMinute,
  type World,
} from '../src/lib/state.ts';

const planet = (id: number, name: string, address: string, pooLetter: string, dialMode: Planet['dialMode'] = 'dhd'): Planet => ({
  id,
  name,
  seed: id,
  colors: { front: 'red', mid: 'green', sky: 'blue' },
  environment: deriveEnvironment(id, { front: 'red', mid: 'green', sky: 'blue' }),
  environmentChosen: false,
  lore: null,
  hidden: false,
  gone: false,
  about: null,
  goneWhy: null,
  address,
  poo: glyphByLetter(pooLetter)!.id,
  dialMode,
  hasIris: id === 1,
  privateIris: false,
  alarm: id === 1,
});

const EARTH = planet(1, 'Earth', 'bZEjKc', 'A', 'earth');
const ABYDOS = planet(2, 'Abydos', 'aGOfLd', 'n');
const CHULAK = planet(4, 'chulak', 'MNOPQR', 'S'); // lower case: sorting ignores case
const UNREACH = planet(5, 'Bad', 'BCDHIJ', 'U'); // contains nothing of Earth's...
const ONEWAY = planet(7, 'Oneway', 'UVWXYZ', 'E'); // E is in Earth's address
const PLANETS = [EARTH, ABYDOS, CHULAK, UNREACH, ONEWAY];
const INFOS = new Map(PLANETS.map((p) => [p.id, planetInfo(p)]));
const CLOSED: Layout = { panels: { chat: false, users: false, planet: false, system: false, galaxy: false }, dhdOpen: false };

/** Real gate states from the shared engine. */
function run(events: Parameters<typeof step>[1][], at: number[]): { world: GateWorld } {
  let world = EMPTY_WORLD;
  events.forEach((event, i) => {
    world = step(world, event, { now: at[i]!, planets: INFOS }).world;
  });
  return { world };
}
const press = (planetId: number, letter: string) => ({ type: 'pressGlyph' as const, planetId, glyph: glyphByLetter(letter)!.id });

const snapshot = (planetId: number, gate: GateState, chat: ChatMessage[] = []): Snapshot => ({
  protocol: 1,
  serverTime: 10_000,
  you: { id: 'p1', name: 'Guest1234', role: 'guest', planetId, userId: null },
  planetId,
  planet: null,
  gate,
  players: [],
  chat,
});

const msg = (id: number, channel: ChatMessage['channel']): ChatMessage => ({
  id,
  at: '2026-12-03T12:00:00.000Z',
  kind: 'message',
  channel,
  author: { name: 'Hammond', role: 'user' },
  text: `m${id}`,
});

describe('routes and settings', () => {
  it('maps addresses like the old app, but for the home page: the hub, the game at /play', () => {
    expect(routeOf('/')).toBe('hub');
    expect(routeOf('/play')).toBe('gate');
    expect(routeOf('/login')).toBe('login');
    expect(routeOf('/planet/')).toBe('planet');
    expect(routeOf('/viewer')).toBe('viewer');
    expect(routeOf('/galaxyexplorer')).toBe('galaxy');
    expect(routeOf('/legal/')).toBe('legal');
    expect(routeOf('/Login/')).toBe('login');
    expect(routeOf('/logout')).toBe('logout');
    expect(routeOf('/signup')).toBe('signup');
    expect(routeOf('/forgot')).toBe('forgot');
    expect(routeOf('/reset')).toBe('reset');
    expect(routeOf('/anything/else')).toBe('gate');
  });

  it('keeps the bookmarks in the browser: planet ids, each once, the first bookmarked first; anything unreadable is none', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readBookmarks(storage)).toEqual([]);
    writeBookmarks(storage, toggleBookmark(toggleBookmark([], 7), 3));
    expect(readBookmarks(storage)).toEqual([7, 3]);
    expect(toggleBookmark([7, 3], 7)).toEqual([3]);
    store.set('bookmarks', '[4, 4, "x", -2, 1.5, 9]');
    expect(readBookmarks(storage)).toEqual([4, 9]);
    store.set('bookmarks', 'not json');
    expect(readBookmarks(storage)).toEqual([]);
  });

  it("keeps the address book's filters in the browser; what can't be read starts as it did", () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readAddressFilters(storage)).toEqual(DEFAULT_ADDRESS_FILTERS);
    const chosen = { ...DEFAULT_ADDRESS_FILTERS, unreachable: true, canon: false, favourites: true };
    writeAddressFilters(storage, chosen);
    expect(readAddressFilters(storage)).toEqual(chosen);
    expect(initialUi(CLOSED, readAddressFilters(storage)).addressFilters).toEqual(chosen);
    store.set('addressFilters', '{"canon": "no", "players": false, "other": 1}');
    expect(readAddressFilters(storage)).toEqual({ ...DEFAULT_ADDRESS_FILTERS, players: false });
    for (const bad of ['null', 'not json', '3']) {
      store.set('addressFilters', bad);
      expect(readAddressFilters(storage)).toEqual(DEFAULT_ADDRESS_FILTERS);
    }
  });

  it('reads the old keys, with the old defaults', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200)).toEqual({ volume: 0.5, muted: false, chatSound: true, fpsLimit: 60, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect(readSettings(storage, 400)).toEqual({ volume: 0.8, muted: false, chatSound: true, fpsLimit: 60, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    store.set('volume', '0.3');
    store.set('chatAudio', 'false');
    expect(readSettings(storage, 1200)).toEqual({ volume: 0.3, muted: false, chatSound: false, fpsLimit: 60, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    store.set('volume', '7');
    expect(readSettings(storage, 1200).volume).toBe(1);
    writeSettings(storage, { volume: 0.25, muted: false, chatSound: true, fpsLimit: 60, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect([store.get('volume'), store.get('chatAudio')]).toEqual(['0.25', 'true']);
  });

  it('keeps every sound muted or not, the volume kept for when it is heard again', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    writeSettings(storage, { ...readSettings(storage, 1200), ...muteToggled({ volume: 0.3, muted: false }) });
    const back = readSettings(storage, 1200);
    expect([back.volume, back.muted, heardVolume(back)]).toEqual([0.3, true, 0]);
    expect(muteToggled(back)).toEqual({ volume: 0.3, muted: false });
    // Its slider left at 0 is silent too: the button brings the sound back.
    expect(muteToggled({ volume: 0, muted: false })).toEqual({ volume: 0.5, muted: false });
  });

  it('keeps the frame rate limit: 60 unless the player chose one of the others, or none', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200).fpsLimit).toBe(60);
    writeSettings(storage, { volume: 0.5, muted: false, chatSound: true, fpsLimit: 30, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect(readSettings(storage, 1200).fpsLimit).toBe(30);
    writeSettings(storage, { volume: 0.5, muted: false, chatSound: true, fpsLimit: null, fpsCounter: true, sessionLog: false, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect(readSettings(storage, 1200).fpsLimit).toBeNull();
  });

  it('draws the landscape with the graphics card unless the player turned it off', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200).graphicsCard).toBe(true);
    // The experimental character: off until turned on, then kept.
    expect(readSettings(storage, 1200).character).toBe(false);
    writeSettings(storage, { ...readSettings(storage, 1200), character: true });
    expect(store.get('character')).toBe('true');
    expect(readSettings(storage, 1200).character).toBe(true);
    // Who it is: the man until the woman is picked; anything else kept there, the man.
    writeSettings(storage, { ...readSettings(storage, 1200), figure: 'woman' });
    expect(store.get('characterFigure')).toBe('woman');
    expect(readSettings(storage, 1200).figure).toBe('woman');
    store.set('characterFigure', 'unas');
    expect(readSettings(storage, 1200).figure).toBe('man');
    writeSettings(storage, { ...readSettings(storage, 1200), graphicsCard: false });
    expect(store.get('graphicsCard')).toBe('false');
    expect(readSettings(storage, 1200).graphicsCard).toBe(false);
    // Anything else read back as the default.
    store.set('fpsLimit', '1000');
    expect(readSettings(storage, 1200).fpsLimit).toBe(60);
    store.set('fpsLimit', 'abc');
    expect(readSettings(storage, 1200).fpsLimit).toBe(60);
  });

  it("keeps how much the view goes with his head, and the keys that use the DHD and open the address book (the owner's requests, 2026-12-12)", () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200)).toMatchObject({ headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH' });
    writeSettings(storage, { ...readSettings(storage, 1200), headBob: 0.35, useKey: 'KeyT', bookKey: 'KeyB' });
    expect([store.get('headBob'), store.get('useKey'), store.get('bookKey')]).toEqual(['0.35', 'KeyT', 'KeyB']);
    expect(readSettings(storage, 1200)).toMatchObject({ headBob: 0.35, useKey: 'KeyT', bookKey: 'KeyB' });
    // (The views from the jumper as much as the player's comfort allows: 0 to 1, as they were made to till chosen.)
    writeSettings(storage, { ...readSettings(storage, 1200), flightInertia: 0.4 });
    expect(store.get('flightInertia')).toBe('0.4');
    expect(readSettings(storage, 1200).flightInertia).toBe(0.4);
    store.set('flightInertia', '7');
    expect(readSettings(storage, 1200).flightInertia).toBe(1);
    writeSettings(storage, { ...readSettings(storage, 1200), headBob: 0 });
    expect(readSettings(storage, 1200).headBob).toBe(0);
    // Out of its range, the nearest; a key something else has, F.
    store.set('headBob', '9');
    store.set('useKey', 'KeyW');
    expect(readSettings(storage, 1200)).toMatchObject({ headBob: MAX_HEAD_BOB, useKey: 'KeyF' });
    // Its slider's 100 % is what was its 75 % (the owner's): one kept from before feels the same, or is the most if it was more.
    expect(MAX_HEAD_BOB).toBe(0.75);
    for (const [kept, share] of [['0.75', 1], ['1', 1], ['2', 1], ['0.3', 0.4], ['0', 0]] as const) {
      store.set('headBob', kept);
      expect(readSettings(storage, 1200).headBob / MAX_HEAD_BOB, kept).toBeCloseTo(share, 9);
    }
  });

  it("keeps the performance log off unless the player turned it on (the owner's rule)", () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200).sessionLog).toBe(false);
    writeSettings(storage, { volume: 0.5, muted: false, chatSound: true, fpsLimit: 60, fpsCounter: true, sessionLog: true, perfOverlay: false, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect(store.get('sessionLog')).toBe('true');
    expect(readSettings(storage, 1200).sessionLog).toBe(true);
    store.set('sessionLog', 'yes');
    expect(readSettings(storage, 1200).sessionLog).toBe(false);
  });

  it('shows the frame rate counter unless turned off, the performance overlay only if turned on', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200)).toMatchObject({ fpsCounter: true, perfOverlay: false });
    writeSettings(storage, { volume: 0.5, muted: false, chatSound: true, fpsLimit: 60, fpsCounter: false, sessionLog: true, perfOverlay: true, browserAnimations: false, graphicsCard: true, ambience: true, ambienceVolume: 0.7, headBob: DEFAULT_HEAD_BOB, flightInertia: 1, useKey: 'KeyF', bookKey: 'KeyH', torchKey: 'KeyT', character: false, figure: 'man' });
    expect([store.get('fpsCounter'), store.get('perfOverlay')]).toEqual(['false', 'true']);
    expect(readSettings(storage, 1200)).toMatchObject({ fpsCounter: false, perfOverlay: true });
  });

  it("holds the animations to the game clock unless the player lets the browser run them (the owner's choice)", () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    expect(readSettings(storage, 1200).browserAnimations).toBe(false);
    writeSettings(storage, { ...readSettings(storage, 1200), browserAnimations: true });
    expect(store.get('browserAnimations')).toBe('true');
    expect(readSettings(storage, 1200).browserAnimations).toBe(true);
  });

  it('shows the overlay only while the log records, and then instead of the counter', () => {
    const shown = (fpsCounter: boolean, sessionLog: boolean, perfOverlay: boolean) => [counterShown({ fpsCounter, sessionLog, perfOverlay }), overlayShown({ sessionLog, perfOverlay })];
    expect(shown(true, false, false)).toEqual([true, false]);
    expect(shown(true, false, true)).toEqual([true, false]);
    expect(shown(true, true, false)).toEqual([true, false]);
    expect(shown(true, true, true)).toEqual([false, true]);
    expect(shown(false, false, false)).toEqual([false, false]);
    expect(shown(false, true, true)).toEqual([false, true]);
  });
});

describe('server messages', () => {
  it('a snapshot replaces the world and sets the clock offset; travel remembers where we came from', () => {
    const idle = restingGate(planetInfo(EARTH));
    let world = applySnapshot(initialWorld, snapshot(1, idle), 9_000);
    expect(world).toMatchObject({ planetId: 1, connection: 'online', clockOffset: 1_000, arrivals: 1, cameFrom: null });
    world = applySnapshot(world, snapshot(2, restingGate(planetInfo(ABYDOS))), 9_500);
    expect(world).toMatchObject({ planetId: 2, cameFrom: 1, arrivals: 2 });
  });

  it("ignores a gate state that isn't for our planet", () => {
    const world = applySnapshot(initialWorld, snapshot(1, restingGate(planetInfo(EARTH))), 0);
    const other = { planetId: 2, gate: restingGate(planetInfo(ABYDOS)), serverTime: 5 };
    expect(applyGateState(world, other, 0)).toBe(world);
    const mine = { ...other, planetId: 1, gate: { ...world.gate!, chevrons: 3 } };
    expect(applyGateState(world, mine, 0).gate?.chevrons).toBe(3);
  });

  it('counts unread messages per channel, unless that channel is on screen', () => {
    const world: World = applySnapshot(initialWorld, snapshot(1, restingGate(planetInfo(EARTH))), 0);
    let state = { world, ui: { ...initialUi(CLOSED) } }; // chat closed
    state = addChat(state.world, state.ui, msg(1, 'global'));
    state = addChat(state.world, state.ui, msg(2, 1));
    state = addChat(state.world, state.ui, msg(3, 2)); // another planet: dropped
    state = addChat(state.world, state.ui, msg(2, 1)); // the same message twice: once
    expect(state.world.chat.map((m) => m.id)).toEqual([1, 2]);
    expect(state.ui.unread).toEqual({ global: 1, planet: 1 });

    const open = togglePanel(state.ui, 'chat', false); // opening shows Global: read
    expect(open.unread).toEqual({ global: 0, planet: 1 });
    expect(showChannel(open, 'planet').unread).toEqual({ global: 0, planet: 0 });
    const next = addChat(state.world, open, msg(4, 'global'));
    expect(next.ui.unread.global).toBe(0);
  });
});

describe('panels', () => {
  it('opens one panel at a time on a phone, several on a computer', () => {
    const ui = initialUi(CLOSED);
    const desktop = togglePanel(togglePanel(ui, 'chat', false), 'users', false);
    expect(desktop.panels).toEqual({ chat: true, users: true, planet: false, system: false, galaxy: false, settings: false });
    const phone = togglePanel(togglePanel(ui, 'chat', true), 'users', true);
    expect(phone.panels).toEqual({ chat: false, users: true, planet: false, system: false, galaxy: false, settings: false });
    const details = togglePanel(desktop, 'planet', false);
    expect(details.panels).toEqual({ chat: true, users: true, planet: true, system: false, galaxy: false, settings: false });
    // The settings open as a window over the rest (on a phone, alone).
    expect(togglePanel(details, 'settings', false).panels).toMatchObject({ users: true, settings: true, planet: true });
    expect(togglePanel(details, 'settings', true).panels).toEqual({ chat: false, users: false, planet: false, system: false, galaxy: false, settings: true });
    expect(togglePanel(details, 'planet', false).panels).toMatchObject({ planet: false });
    // The star system takes the planet details' place.
    const system = togglePanel(details, 'system', false);
    expect(system.panels).toMatchObject({ planet: false, system: true, users: true });
    // And the galaxy map: up from the star system, the one in place of the other.
    const galaxy = togglePanel(system, 'galaxy', false);
    expect(galaxy.panels).toMatchObject({ system: false, galaxy: true, users: true });
    expect(togglePanel(galaxy, 'system', false).panels).toMatchObject({ system: true, galaxy: false });
  });

  it('remembers which panels and whether the DHD were open, under the live keys (all open at first)', () => {
    const store = new Map<string, string>();
    const storage = { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) };
    // The planet details are new: closed at first.
    expect(readLayout(storage)).toEqual({ panels: { chat: true, users: true, planet: false, system: false, galaxy: false }, dhdOpen: true });
    writeLayout(storage, { panels: { chat: true, users: false, planet: true, system: false, galaxy: false }, dhdOpen: false });
    expect(Object.fromEntries(store)).toEqual({ chatOpen: 'true', userListOpen: 'false', planetDetailsOpen: 'true', starSystemOpen: 'false', galaxyMapOpen: 'false', dhdOpen: 'false' });
    expect(readLayout(storage)).toEqual({ panels: { chat: true, users: false, planet: true, system: false, galaxy: false }, dhdOpen: false });
    expect(initialUi(readLayout(storage)).panels).toEqual({ chat: true, users: false, planet: true, system: false, galaxy: false, settings: false });
  });

  it('opens one remembered panel only on a phone: the chat, else the user list', () => {
    const all: Layout = { panels: { chat: true, users: true, planet: false, system: false, galaxy: false }, dhdOpen: true };
    expect(layoutFor(all, false)).toBe(all);
    expect(layoutFor(all, true)).toEqual({ panels: { chat: true, users: false, planet: false, system: false, galaxy: false }, dhdOpen: true });
    const noChat = { ...all, panels: { chat: false, users: true, planet: false, system: false, galaxy: false } };
    expect(layoutFor(noChat, true).panels).toEqual({ chat: false, users: true, planet: false, system: false, galaxy: false });
    const none = { panels: { chat: false, users: false, planet: false, system: false, galaxy: false }, dhdOpen: false };
    expect(layoutFor(none, true)).toEqual(none);
  });
});

describe("the planet's panel", () => {
  it('shows the planet whose address is picked too, unless it is the one we are on', () => {
    expect(destinationOf(PLANETS, 'MNOPQRA', EARTH.id)).toBe(CHULAK);
    expect(destinationOf(PLANETS, 'MNOPQR', CHULAK.id)).toBeUndefined();
    expect(destinationOf(PLANETS, 'MNOPQ', EARTH.id)).toBeUndefined();
    expect(destinationOf(PLANETS, '', EARTH.id)).toBeUndefined();
  });
});

describe('address book', () => {
  it('sorts by name, ignoring case, and filters one-way and unreachable addresses', () => {
    const tollan = planet(3, 'Tollan', 'FgakKR', 'B');
    const fromTollan = (filters = { oneWay: true, unreachable: false, players: true, canon: true, found: true }) =>
      addressBook([...PLANETS, tollan], tollan, filters).map((e) => `${e.planet.name}:${e.kind}`);
    // From Tollan (point of origin B), "Bad" (BCDHIJ) is unreachable.
    expect(fromTollan()).toEqual(['Abydos:twoWay', 'chulak:twoWay', 'Earth:twoWay', 'Oneway:twoWay', 'Tollan:self']);
    expect(fromTollan({ oneWay: true, unreachable: true, players: true, canon: true, found: true })).toContain('Bad:unreachable');
    const fromEarth = addressBook(PLANETS, EARTH, { oneWay: false, unreachable: false, players: true, canon: true, found: true }).map((e) => e.planet.name);
    expect(fromEarth).not.toContain('Oneway');
    expect(addressBook(PLANETS, EARTH, { oneWay: true, unreachable: false, players: true, canon: true, found: true }).find((e) => e.planet.name === 'Oneway')?.kind).toBe('oneWay');
  });

  it("shows players' planets and the canon worlds, each by its own toggle; Earth is canon, a gone gate still listed", () => {
    const chulak = { ...planet(9, 'Chulak', 'IBWOkT', 'G'), lore: 'Chulak' };
    const vorash = { ...planet(10, 'Vorash', 'cEjFWH', 'd'), lore: 'Vorash', gone: true };
    const all = [...PLANETS, chulak, vorash];
    const names = (players: boolean, canon: boolean) => addressBook(all, EARTH, { oneWay: true, unreachable: true, players, canon, found: true }).map((e) => e.planet.name);
    expect(names(true, true)).toEqual(expect.arrayContaining(['Chulak', 'Vorash', 'Abydos']));
    expect(names(true, false)).not.toContain('Chulak');
    expect(names(true, false)).not.toContain('Vorash');
    expect(names(false, true)).toEqual(expect.arrayContaining(['Chulak', 'Vorash', 'Earth']));
    expect(names(false, true)).not.toContain('Abydos');
    expect(isCanon(EARTH)).toBe(true);
  });

  it('shows the hidden worlds one has been to by a toggle of their own; a guest keeps them while the page is open', () => {
    const found = { ...planet(11, 'P3X-421', 'cEjFWH', 'd'), hidden: true };
    const names = (on: boolean) => addressBook([...PLANETS, found], EARTH, { oneWay: true, unreachable: true, players: false, canon: false, found: on }).map((e) => e.planet.name);
    expect(names(true)).toContain('P3X-421');
    expect(names(false)).not.toContain('P3X-421');
    // The list fetched again doesn't have it for a guest; an account's does.
    expect(withFound(PLANETS, [...PLANETS, found]).map((p) => p.name)).toContain('P3X-421');
    expect(withFound([...PLANETS, found], [...PLANETS, found])).toHaveLength(PLANETS.length + 1);
    expect(withFound(PLANETS, PLANETS)).toBe(PLANETS);
  });

  it('lists the bookmarked addresses first, or alone', () => {
    const filters = { oneWay: true, unreachable: true, players: true, canon: true, found: true };
    const book = (bookmarks: number[], favourites = false) => addressBook(PLANETS, EARTH, { ...filters, favourites }, bookmarks).filter((e) => e.kind !== 'self');
    const all = book([]);
    const last = all.at(-1)!.planet;
    const marked = book([last.id]);
    expect(marked[0]!.planet.id).toBe(last.id);
    expect(marked[0]!.favourite).toBe(true);
    // The current planet can be one too, its place at the top the same.
    expect(addressBook(PLANETS, EARTH, filters, [EARTH.id]).find((e) => e.kind === 'self')!.favourite).toBe(true);
    expect(marked.slice(1).every((e) => !e.favourite)).toBe(true);
    expect(book([last.id], true).map((e) => e.planet.id)).toEqual([last.id]);
    expect(book([], true)).toEqual([]);
  });

  it('searches names without case or accents, and addresses glyph for glyph', () => {
    const eden = planet(8, 'Éden Prime', 'abcdeF', 'B');
    const entries = addressBook([...PLANETS, eden], EARTH, { oneWay: true, unreachable: true, players: true, canon: true, found: true });
    const names = (q: string) => searchAddresses(entries, q).map((e) => e.planet.name);
    expect(names('')).toHaveLength(entries.length);
    expect(names('   ')).toHaveLength(entries.length);
    expect(names('ABY')).toEqual(['Abydos']);
    expect(names('eden')).toEqual(['Éden Prime']);
    expect(names(' chul ')).toEqual(['chulak']);
    // Glyph letters are two glyphs by case: "aGO" is Abydos's, "ago" is no one's.
    expect(names('aGO')).toEqual(['Abydos']);
    expect(names('MNOP')).toEqual(['chulak']);
    expect(names('zzz')).toEqual([]);
  });

  it('shows the current planet apart, the others in order, and how many there are (all of them, or found of all)', () => {
    const entries = addressBook(PLANETS, EARTH, { oneWay: true, unreachable: true, players: true, canon: true, found: true });
    const view = addressBookView(entries, '');
    expect(view.here?.planet.id).toBe(EARTH.id);
    expect(view.others.map((e) => e.kind)).not.toContain('self');
    expect(view.others.length).toBe(entries.length - 1);
    expect(view.count).toBe(`${entries.length} addresses`);
    const found = addressBookView(entries, 'aby');
    expect(found).toMatchObject({ here: null, count: `1 of ${entries.length} addresses` });
    expect(found.others.map((e) => e.planet.name)).toEqual(['Abydos']);
    expect(addressBookView(entries.slice(0, 1), '').count).toBe('1 address');
  });

  it('selects a sequence ending with our point of origin; clicking again or on ourselves clears it', () => {
    const entries = addressBook(PLANETS, EARTH, { oneWay: true, unreachable: true, players: true, canon: true, found: true });
    const abydos = entries.find((e) => e.planet.id === 2)!;
    const self = entries.find((e) => e.kind === 'self')!;
    const ui = selectAddress(initialUi(CLOSED), abydos);
    expect(ui).toMatchObject({ selected: 'aGOfLdA', dhdOpen: true });
    expect(selectAddress(ui, abydos).selected).toBe('');
    expect(selectAddress(ui, self).selected).toBe('');
  });
});

describe('DHD', () => {
  it('shows an exclusive glyph only on its planet', () => {
    expect(dhdGlyphs(GLYPHS, EARTH).map((g) => g.letter)).toContain('A');
    expect(dhdGlyphs(GLYPHS, EARTH).map((g) => g.letter)).not.toContain('n');
    expect(dhdGlyphs(GLYPHS, ABYDOS).map((g) => g.letter)).toContain('n');
    expect(dhdGlyphs(GLYPHS, CHULAK)).toHaveLength(38);
  });

  it('highlights the next glyph of the selection, marks dialled ones, and locks the rest when busy', () => {
    const { world } = run([press(2, 'b')], [0]);
    const gate = gateOf(world, 2, INFOS)!;
    const g = (l: string) => glyphByLetter(l)!;
    expect(dhdButton(g('b'), gate, 'bZEjKcn')).toBe('active');
    expect(dhdButton(g('Z'), gate, 'bZEjKcn')).toBe('next');
    expect(dhdButton(g('M'), gate, 'bZEjKcn')).toBe('idle');

    // Locked (or any timed step): no "next" highlight, every other glyph disabled.
    const locked = { ...gate, phase: 'locked' as const };
    expect(dhdButton(g('Z'), locked, 'bZEjKcn')).toBe('disabled');
    expect(dhdButton(g('b'), locked, 'bZEjKcn')).toBe('active');
    // An incoming wormhole: nothing to press.
    expect(dhdButton(g('M'), { ...gate, direction: 'inbound', phase: 'open', dialed: [] }, '')).toBe('disabled');
  });

  it('keeps the highlight while the player follows it, and closes the galaxy map on a phone', () => {
    const ui = { ...initialUi(CLOSED), selected: 'aGOfLdA', panels: { chat: false, users: false, planet: false, system: false, galaxy: true, settings: false } };
    expect(afterPress(ui, 'a', 0, true)).toMatchObject({ selected: 'aGOfLdA', panels: { galaxy: false } });
    expect(afterPress(ui, 'a', 0, false).panels.galaxy).toBe(true);
    expect(afterPress(ui, 'M', 0, false).selected).toBe('');
  });

  it('classes the red button as the live app: start (next), lit (active), far side (offworld)', () => {
    const gate = restingGate(planetInfo(EARTH));
    const seven = [...'aGOfLdA'].map((l) => glyphByLetter(l)!.id);
    expect(redButtonClass(null, null, '')).toBe('dhdButton');
    expect(redButtonClass(gate, null, '')).toBe('dhdButton');
    expect(redButtonClass({ ...gate, queued: seven }, null, 'aGOfLdA')).toBe('dhdButton next');
    expect(redButtonClass({ ...gate, queued: seven, auto: true, direction: 'outbound', phase: 'dialing' }, null, 'aGOfLdA')).toBe('dhdButton');
    expect(redButtonClass({ ...gate, queued: seven, direction: 'outbound', phase: 'open' }, null, '')).toBe('dhdButton active');
    expect(redButtonClass({ ...gate, direction: 'outbound', phase: 'open' }, null, '')).toBe('dhdButton active');
    expect(redButtonClass({ ...gate, direction: 'inbound', phase: 'open', peer: 2 }, null, '')).toBe('dhdButton active offworld');
    expect(redButtonClass({ ...gate, direction: 'inbound', phase: 'open', peer: 2 }, 2, '')).toBe('dhdButton active');
  });

  it('EARTH mode: the DHD shows the queue, outlines the next glyph of the pick, and locks when full or dialling', () => {
    const g = (l: string) => glyphByLetter(l)!;
    const gate = { ...restingGate(planetInfo(EARTH)), queued: [g('a').id, g('G').id] };
    expect(dhdButton(g('a'), gate, 'aGOfLdA')).toBe('active');
    expect(dhdButton(g('O'), gate, 'aGOfLdA')).toBe('next');
    expect(dhdButton(g('M'), gate, 'aGOfLdA')).toBe('idle');
    const full = { ...gate, queued: [...'aGOfLdA'].map((l) => g(l).id) };
    expect(dhdButton(g('M'), full, '')).toBe('disabled');
    expect(pressedSoFar(gate, true)).toBe(2);
    expect(pressedSoFar({ ...gate, direction: 'outbound', dialed: [g('b').id] }, false)).toBe(1);
  });
});

describe('gate drawing helpers', () => {
  it('moves and lights the lock chevron on the live timings (EARTH mode)', () => {
    // Earth's auto-dial: queue the sequence, red button, the first glyph rolls 13 slots after 1.4 s.
    const events = [...[...'aGOfLdA'].map((l) => press(1, l)), { type: 'pressActivate' as const, planetId: 1 }, { type: 'tick' as const }];
    const { world } = run(events, [0, 0, 0, 0, 0, 0, 0, 0, TIMINGS.autoDialFirst]);
    const gate = gateOf(world, 1, INFOS)!;
    const roll = gate.ring.durationMs;
    const at = (ms: number) => lockChevron(gate, 'earth', gate.since + ms);
    expect(at(roll)).toEqual({ locking: false, lit: false });
    expect(at(roll + 370)).toEqual({ locking: true, lit: false });
    expect(at(roll + 670)).toEqual({ locking: true, lit: true });
    expect(at(roll + 1420)).toEqual({ locking: false, lit: true });
    expect(at(roll + 1720)).toEqual({ locking: false, lit: false });
    // DHD mode: no lock chevron movement while dialling.
    expect(lockChevron({ ...gate, ring: { ...gate.ring, durationMs: 0 } }, 'dhd', gate.since + 500)).toEqual({ locking: false, lit: false });
  });

  it('lights the lock chevron while a link holds; pulls it in after a refused EARTH lock', () => {
    const gate = restingGate(planetInfo(EARTH));
    expect(lockChevron(gate, 'earth', 0)).toEqual({ locking: false, lit: false });
    expect(lockChevron({ ...gate, phase: 'locked', direction: 'inbound' }, 'earth', 0).lit).toBe(true);
    expect(lockChevron({ ...gate, phase: 'open', direction: 'outbound' }, 'dhd', 0).lit).toBe(true);
    expect(lockChevron({ ...gate, phase: 'failed', direction: 'outbound' }, 'earth', 0)).toEqual({ locking: true, lit: false });
    const sealing = { ...gate, phase: 'sealing' as const, direction: 'outbound' as const, since: 1000 };
    expect(lockChevron(sealing, 'earth', 1200)).toEqual({ locking: true, lit: false });
    expect(lockChevron(sealing, 'earth', 1500)).toEqual({ locking: true, lit: true });
    expect(lockChevron(sealing, 'earth', 2100)).toEqual({ locking: false, lit: true });
    expect(wormholeVisible({ ...gate, phase: 'opening' })).toBe(false);
    expect(wormholeVisible({ ...gate, phase: 'open' })).toBe(true);
  });

  it('fills the SGC display with the auto-dial queue, lighting each glyph once its chevron locks', () => {
    const ids = [...'aGOfLdA'].map((l) => glyphByLetter(l)!.id);
    const gate = { ...restingGate(planetInfo(EARTH)), queued: ids };
    expect(sgcDisplay(gate, false).map((b) => b.letter).join('')).toBe('aGOfLdA');
    expect(sgcDisplay(gate, false).every((b) => b.state === '')).toBe(true);
    const running = { ...gate, auto: true, direction: 'outbound' as const, phase: 'encoding' as const, dialed: ids.slice(0, 2), chevrons: 1 };
    expect(sgcDisplay(running, false).map((b) => b.state)).toEqual(['active', '', '', '', '', '', '']);
  });

  it('fills the SGC display: dialled glyphs, lit as they lock; OFFWORLD; NO LOCK', () => {
    const gate = restingGate(planetInfo(EARTH));
    const ids = [...'aGOfLdA'].map((l) => glyphByLetter(l)!.id);
    const dialing = { ...gate, direction: 'outbound' as const, phase: 'dialing' as const, dialed: ids.slice(0, 3), chevrons: 2 };
    expect(sgcDisplay(dialing, false).map((b) => `${b.letter}${b.state ? ':' + b.state : ''}`)).toEqual(['a:active', 'G:active', 'O', '', '', '', '']);
    const locked = { ...dialing, phase: 'locked' as const, dialed: ids, chevrons: 6 };
    expect(sgcDisplay(locked, true).every((b) => b.state === 'active')).toBe(true);
    expect(sgcDisplay({ ...gate, direction: 'inbound', phase: 'locked' }, true).map((b) => b.letter).join('')).toBe('OFFWRLD');
    expect(sgcDisplay({ ...locked, phase: 'failed' }, false).map((b) => b.letter).join('')).toBe('NOLOCK');
    expect(sgcDisplay(gate, false).every((b) => b.letter === '' && b.state === '')).toBe(true);
  });

  it('draws the same hills as the live app for the same seed', () => {
    // The live app's generator, verbatim (PlanetBackground.jsx), to compare against.
    function Random(this: { seed: number }, seed: number) {
      this.seed = seed % 2147483647;
      if (this.seed <= 0) this.seed += 2147483646;
    }
    Random.prototype.next = function (this: { seed: number }) {
      return (this.seed = (this.seed * 16807) % 2147483647);
    };
    Random.prototype.nextInt = function (this: { next(): number }, min: number, max: number) {
      return Math.floor((this.next() / 2147483647) * (max - min + 1) + min);
    };
    const legacy = (seed: number, step: number, lo: number, hi: number, w: number) => {
      const random = new (Random as unknown as new (s: number) => { nextInt(a: number, b: number): number })(seed);
      const points: { x: number; y: number }[] = [];
      for (let x = 0; x <= 100; x += step) {
        points.push({ x, y: random.nextInt(w > 650 ? lo : lo * (w / 638), w > 650 ? hi : hi * (w / 638)) });
      }
      points.push({ x: 100, y: 100 }, { x: 0, y: 100 }, { x: 0, y: 5 });
      return `polygon(${points.map((p) => `${p.x}% ${p.y}%`).join(', ')})`;
    };
    for (const seed of [-9, 0, 1, 4242, 12487, 1110110000]) {
      for (const width of [1440, 400]) {
        expect(frontClipPath(seed, width)).toBe(legacy(seed, 5, 52, 53, width));
        expect(midClipPath(seed, width)).toBe(legacy(seed, 10, 38, 48, width));
      }
    }
    expect(new SeededRandom(0).next()).toBe(new SeededRandom(2147483646).next());
  });
});

describe('the planet clock in the DHD dock', () => {
  it('shows the planet hour as a 24-hour clock', () => {
    expect(planetClock(0)).toBe('00:00');
    expect(planetClock(7.0834)).toBe('07:05');
    expect(planetClock(13.5)).toBe('13:30');
    expect(planetClock(23.999)).toBe('23:59');
    expect(planetClock(24)).toBe('00:00');
  });

  it('ticks when the planet clock moves to its next minute', () => {
    const day = 1440 * 1000; // a day of 24 real minutes: a planet minute is a real second
    expect(untilNextPlanetMinute(0, day)).toBeCloseTo(1000, 6);
    expect(untilNextPlanetMinute(0.25 / 1440, day)).toBeCloseTo(750, 6);
    expect(untilNextPlanetMinute(0.5, day)).toBeCloseTo(1000, 6);
  });
});
