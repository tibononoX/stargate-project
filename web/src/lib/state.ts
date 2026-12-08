// The page's state as pure functions: the zustand store (store.ts) only calls these, so the rules are
// unit-tested without a browser. Gate rules stay on the server; this only keeps what it sent.
import {
  glyphById,
  isOnDhd,
  routeKind,
  type ChatMessage,
  type GateState,
  type Glyph,
  type PlanetInfo,
  type PlayerView,
  type RouteKind,
  type Snapshot,
} from '@stargate/shared';
import type { Planet } from './api.ts';
import { DEFAULT_ADDRESS_FILTERS, type AddressFilters, type Layout } from './settings.ts';

export const CHAT_KEEP = 500;

export type Panel = 'chat' | 'users' | 'planet' | 'system' | 'galaxy' | 'settings';
export type ChatChannel = 'global' | 'planet';

export type World = {
  connection: 'connecting' | 'online' | 'offline';
  you: Snapshot['you'] | null;
  planetId: number | null;
  /** Where we were before the last trip: we may close the wormhole we came through. */
  cameFrom: number | null;
  gate: GateState | null;
  players: PlayerView[];
  chat: ChatMessage[];
  /** serverTime - Date.now(), to place the server's timestamps on our clock. */
  clockOffset: number;
  /** Snapshots this session: the tutorial shows on the first planet only. */
  arrivals: number;
};

export type Ui = {
  panels: Record<Panel, boolean>;
  dhdOpen: boolean;
  /** Glyph letters to highlight on the DHD (an address plus our point of origin), or ''. */
  selected: string;
  chatChannel: ChatChannel;
  unread: Record<ChatChannel, number>;
  /** What the address book shows (settings.ts: kept in this browser). */
  addressFilters: AddressFilters;
};

export const initialWorld: World = {
  connection: 'connecting',
  you: null,
  planetId: null,
  cameFrom: null,
  gate: null,
  players: [],
  chat: [],
  clockOffset: 0,
  arrivals: 0,
};

/** The panels, the DHD and the address book's filters start as the player left them (settings.ts, readLayout, readAddressFilters). */
export function initialUi(layout: Layout, addressFilters: AddressFilters = DEFAULT_ADDRESS_FILTERS): Ui {
  return {
    // The settings start closed (not remembered).
    panels: { ...layout.panels, settings: false },
    dhdOpen: layout.dhdOpen,
    selected: '',
    chatChannel: 'global',
    unread: { global: 0, planet: 0 },
    addressFilters,
  };
}

/** A canon world of the franchise (shared loreWorlds.ts), Earth among them (the game's built-in home). */
export const isCanon = (planet: Pick<Planet, 'id' | 'lore'>) => planet.lore !== null || planet.id === 1;

/**
 * The planet list as the server sends it again, with the hidden worlds this page has been to and the list doesn't have: a
 * guest's finds are kept nowhere else, and go with the page.
 */
export function withFound(planets: Planet[], had: readonly Planet[]): Planet[] {
  const ids = new Set(planets.map((p) => p.id));
  const found = had.filter((p) => p.hidden && !ids.has(p.id));
  return found.length > 0 ? [...planets, ...found] : planets;
}

// ----------------------------------------------------------------------------- server messages

export function applySnapshot(world: World, snapshot: Snapshot, receivedAt: number): World {
  const moved = world.planetId !== null && world.planetId !== snapshot.planetId;
  return {
    ...world,
    connection: 'online',
    you: snapshot.you,
    planetId: snapshot.planetId,
    cameFrom: moved ? world.planetId : null,
    gate: snapshot.gate,
    players: snapshot.players,
    chat: snapshot.chat.slice(-CHAT_KEEP),
    clockOffset: snapshot.serverTime - receivedAt,
    arrivals: world.arrivals + 1,
  };
}

/** The server only sends our room's gate, but a late message from the planet we just left is dropped. */
export function applyGateState(world: World, message: { planetId: number; gate: GateState; serverTime: number }, receivedAt: number): World {
  if (message.planetId !== world.planetId) return world;
  return { ...world, gate: message.gate, clockOffset: message.serverTime - receivedAt };
}

export function chatChannelOf(message: ChatMessage, planetId: number | null): ChatChannel | null {
  if (message.channel === 'global') return 'global';
  return message.channel === planetId ? 'planet' : null;
}

/** Adds a message; counts it as unread unless its channel is on screen. */
export function addChat(world: World, ui: Ui, message: ChatMessage): { world: World; ui: Ui } {
  const channel = chatChannelOf(message, world.planetId);
  if (channel === null || world.chat.some((m) => m.id === message.id)) return { world, ui };
  const chat = [...world.chat, message].slice(-CHAT_KEEP);
  const visible = ui.panels.chat && ui.chatChannel === channel;
  return {
    world: { ...world, chat },
    ui: visible ? ui : { ...ui, unread: { ...ui.unread, [channel]: ui.unread[channel] + 1 } },
  };
}

// ----------------------------------------------------------------------------- panels

/**
 * Panels that share a place on the screen: opening one closes the others (on the left, the planet
 * details, the star system and the galaxy map; the address book is the open DHD's: features/Dhd.tsx).
 */
const PLACES: readonly (readonly Panel[])[] = [['planet', 'system', 'galaxy']];

/**
 * On a phone, one panel at a time (as in the old app); elsewhere, one per place. Opening the chat marks its
 * channel read.
 */
export function togglePanel(ui: Ui, panel: Panel, mobile: boolean): Ui {
  const open = !ui.panels[panel];
  const others = open ? (PLACES.find((place) => place.includes(panel)) ?? []).filter((p) => p !== panel) : [];
  const panels =
    mobile && open
      ? { chat: false, users: false, planet: false, system: false, galaxy: false, settings: false, [panel]: true }
      : { ...ui.panels, ...Object.fromEntries(others.map((p) => [p, false])), [panel]: open };
  const unread = panel === 'chat' && open ? { ...ui.unread, [ui.chatChannel]: 0 } : ui.unread;
  return { ...ui, panels, unread };
}

export function showChannel(ui: Ui, channel: ChatChannel): Ui {
  return { ...ui, chatChannel: channel, unread: { ...ui.unread, [channel]: 0 } };
}

// ----------------------------------------------------------------------------- address book

/** An address in the book: the planet, the route to it, the sequence to dial, whether it is bookmarked. */
export type AddressEntry = { planet: Planet; kind: RouteKind; sequence: string; favourite: boolean };

/** The planet whose address is lit on the DHD (`selected`, its letters), if it isn't the one we are on (`here`). */
export const destinationOf = (planets: readonly Planet[], selected: string, here: number | null): Planet | undefined =>
  selected.length < 6 ? undefined : planets.find((p) => p.id !== here && p.address === selected.slice(0, 6));

export function planetInfo(planet: Planet): PlanetInfo {
  return { id: planet.id, address: planet.address, poo: planet.poo, dialMode: planet.dialMode, hasIris: planet.hasIris };
}

/**
 * The address book: the bookmarked addresses first, then the others, each alphabetical; one-way and unreachable
 * addresses, players' planets, the canon worlds and the worlds found shown or not by the filters, or only the bookmarked ones.
 */
export function addressBook(planets: readonly Planet[], current: Planet, filters: Omit<AddressFilters, 'favourites'> & { favourites?: boolean }, bookmarks: readonly number[] = []): AddressEntry[] {
  const from = planetInfo(current);
  const poo = glyphById(current.poo)?.letter ?? '';
  const marked = new Set(bookmarks);
  return planets
    .map((planet) => ({ planet, kind: routeKind(from, planetInfo(planet)), sequence: planet.address + poo, favourite: marked.has(planet.id) }))
    .filter((e) => (e.kind !== 'unreachable' || filters.unreachable) && (e.kind !== 'oneWay' || filters.oneWay))
    .filter((e) => e.kind === 'self' || (isCanon(e.planet) ? filters.canon : e.planet.hidden ? filters.found : filters.players))
    .filter((e) => e.kind === 'self' || !filters.favourites || e.favourite)
    // The bookmarked ones first, then the others; each by name.
    .sort((a, b) => Number(b.favourite) - Number(a.favourite) || a.planet.name.toLowerCase().localeCompare(b.planet.name.toLowerCase()));
}

/** Text compared without case or accents ("Abydos" finds "abydos", "Éden" finds "eden"). */
const fold = (text: string) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().trim();

/**
 * The address book's search: the entries whose planet's name holds the query (any case, accents or not), or
 * whose address holds it as typed (glyph letters are case-sensitive: "a" and "A" are two glyphs). An empty
 * query keeps them all.
 */
export function searchAddresses(entries: AddressEntry[], query: string): AddressEntry[] {
  const q = fold(query);
  if (!q) return entries;
  const typed = query.trim();
  return entries.filter((e) => fold(e.planet.name).includes(q) || e.planet.address.includes(typed));
}

/**
 * What the address book shows for a search: the current planet apart (pinned at the top, when it matches), the
 * other entries in order, and the count ("6 addresses", or "2 of 6" while searching; the current planet counted,
 * as it always was).
 */
export function addressBookView(all: AddressEntry[], query: string): { here: AddressEntry | null; others: AddressEntry[]; count: string } {
  const shown = searchAddresses(all, query);
  const here = shown.find((e) => e.kind === 'self') ?? null;
  const total = `${all.length} address${all.length === 1 ? '' : 'es'}`;
  return { here, others: shown.filter((e) => e.kind !== 'self'), count: query.trim() ? `${shown.length} of ${total}` : total };
}

/** Clicking an address highlights its sequence; clicking it again (or the current planet) clears it. */
export function selectAddress(ui: Ui, entry: AddressEntry): Ui {
  if (entry.kind === 'self' || ui.selected === entry.sequence) return { ...ui, selected: '' };
  return { ...ui, selected: entry.sequence, dhdOpen: true };
}

// ----------------------------------------------------------------------------- DHD

export type DhdButton = 'next' | 'active' | 'disabled' | 'idle';

const BUSY = new Set(['locking', 'sealing', 'locked', 'opening', 'open', 'closing', 'failing', 'resetting']);

/** The glyphs this planet's DHD shows (an exclusive glyph only on its own planet). */
export function dhdGlyphs(glyphs: readonly Glyph[], planet: Pick<Planet, 'poo'>): Glyph[] {
  return glyphs.filter((g) => isOnDhd(g, planet.poo));
}

export function dhdButton(glyph: Glyph, gate: GateState | null, selected: string): DhdButton {
  // EARTH mode (live app: Dhd.jsx): presses build the queue; the queue is what the DHD shows.
  if (gate && (gate.queued.length > 0 || gate.auto)) {
    if (gate.queued.includes(glyph.id)) return 'active';
    if (gate.queued.length === 7 || gate.auto) return 'disabled';
    if (selected.charAt(gate.queued.length) === glyph.letter) return 'next';
  }
  const dialed = gate?.direction === 'outbound' ? gate.dialed : [];
  const outboundBusy = gate !== null && gate.direction === 'outbound' && BUSY.has(gate.phase);
  if (!outboundBusy && selected.charAt(dialed.length) === glyph.letter) return 'next';
  if (dialed.includes(glyph.id)) return 'active';
  if (gate && (BUSY.has(gate.phase) || (gate.direction === 'inbound' && gate.phase !== 'dialing'))) return 'disabled';
  return 'idle';
}

/** After pressing a glyph: keep the highlight only if it was the next one; close the galaxy map on a phone. */
export function afterPress(ui: Ui, letter: string, dialedBefore: number, mobile: boolean): Ui {
  const onTrack = ui.selected !== '' && ui.selected.charAt(dialedBefore) === letter;
  const panels = onTrack && dialedBefore === 0 && mobile ? { ...ui.panels, galaxy: false } : ui.panels;
  return { ...ui, selected: onTrack ? ui.selected : '', panels };
}

/** How many glyphs the next press adds to: the queue on EARTH-mode planets, the dial otherwise. */
export function pressedSoFar(gate: GateState | null, earth: boolean): number {
  if (!gate) return 0;
  if (earth) return gate.queued.length;
  return gate.direction === 'outbound' ? gate.dialed.length : 0;
}

const LINKED_PHASES = new Set(['sealing', 'locked', 'opening', 'open', 'closing']);

/**
 * The red button's classes, as in the live app: "next" (outlined) when pressing it starts a picked
 * address's auto-dial, "active" (lit) while a link holds, "offworld" on the far side of a wormhole we
 * can't close.
 */
export function redButtonClass(gate: GateState | null, cameFrom: number | null, selected: string): string {
  if (!gate) return 'dhdButton';
  const free = gate.phase === 'idle' || (gate.direction === 'inbound' && gate.phase === 'dialing');
  if (free && gate.queued.length === 7 && !gate.auto && selected !== '') return 'dhdButton next';
  if (!LINKED_PHASES.has(gate.phase)) return 'dhdButton';
  if (selected !== '') return 'dhdButton active next';
  const farSide = gate.direction === 'inbound' && !(gate.phase === 'open' && gate.peer !== null && gate.peer === cameFrom);
  return farSide ? 'dhdButton active offworld' : 'dhdButton active';
}

/** The headline above the gate, while something happens there (live app: Stargate.jsx handleTopInfo; the planet's name it had otherwise is in the corner, the owner's request, 2026-12-08: features/Dhd.tsx). */
export function topInfo(
  gate: GateState | null,
  planets: readonly Planet[],
): { text: string; kind: 'open' | 'offworld' | 'abort' } | null {
  if (gate?.aborting) return { text: 'ABORTING SEQUENCE', kind: 'abort' };
  if (gate?.direction === 'inbound' && gate.phase === 'open') return { text: 'OFFWORLD WORMHOLE', kind: 'offworld' };
  if (gate?.direction === 'inbound' && gate.phase !== 'idle' && gate.phase !== 'closing') return { text: 'OFFWORLD INCOMING', kind: 'offworld' };
  if (gate?.direction === 'outbound' && gate.phase === 'open' && gate.peer !== null) {
    const to = planets.find((p) => p.id === gate.peer)?.name ?? 'an unknown planet';
    return { text: `Wormhole open to ${to}`, kind: 'open' };
  }
  return null;
}

export type SgcBox = { letter: string; state: '' | 'active' | 'fail' | 'offworld' };

const OFFWORLD = ['O', 'F', 'F', 'W', 'R', 'L', 'D'];
const NO_LOCK = ['N', 'O', '', 'L', 'O', 'C', 'K'];

/**
 * The SGC's seven-symbol display on EARTH-mode planets (live app: handleSGCDisplay): the glyphs dialled,
 * lit as their chevron locks; OFFWORLD while a gate dials in; NO LOCK when the lock is refused.
 */
export function sgcDisplay(gate: GateState | null, lockLit: boolean): SgcBox[] {
  if (gate?.direction === 'inbound' && gate.phase !== 'idle') return OFFWORLD.map((letter) => ({ letter, state: 'offworld' }));
  if (gate?.direction === 'outbound' && gate.phase === 'failed') return NO_LOCK.map((letter) => ({ letter, state: 'fail' }));
  // The queued sequence (auto-dial), each glyph lit once its chevron locks; or the glyphs dialled so far.
  const dialed = gate?.direction === 'outbound' ? gate.dialed : [];
  const shown = gate && gate.queued.length > 0 ? gate.queued : dialed;
  return Array.from({ length: 7 }, (_, i) => {
    const id = shown[i];
    const letter = id === undefined ? '' : (glyphById(id)?.letter ?? '');
    const done = id !== undefined && dialed[i] === id;
    const lit = done && (i < 6 ? i < (gate?.chevrons ?? 0) : lockLit);
    return { letter, state: lit ? 'active' : '' };
  });
}

/** A planet's local time (its hour, 0 to 24) as a 24-hour clock: "07:05". */
export function planetClock(hour: number): string {
  const minutes = Math.floor((((hour % 24) + 24) % 24) * 60 + 1e-6);
  return `${String(Math.floor(minutes / 60)).padStart(2, '0')}:${String(minutes % 60).padStart(2, '0')}`;
}

/** Real milliseconds until a planet's clock shows its next minute: `phase` of its day (0 to 1), its day in real ms. */
export function untilNextPlanetMinute(phase: number, dayMs: number): number {
  const minute = dayMs / 1440;
  const into = phase * 1440;
  return (1 - (into - Math.floor(into))) * minute;
}
