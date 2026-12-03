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

export const CHAT_KEEP = 500;

export type Panel = 'addressBook' | 'chat' | 'users';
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
  addressFilters: { oneWay: boolean; unreachable: boolean };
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

/** The old app opens the chat for guests and nothing else. */
export function initialUi(loggedIn: boolean): Ui {
  return {
    panels: { addressBook: false, chat: !loggedIn, users: false },
    dhdOpen: false,
    selected: '',
    chatChannel: 'global',
    unread: { global: 0, planet: 0 },
    addressFilters: { oneWay: true, unreachable: false },
  };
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

/** On a phone, one panel at a time (as in the old app). Opening the chat marks its channel read. */
export function togglePanel(ui: Ui, panel: Panel, mobile: boolean): Ui {
  const open = !ui.panels[panel];
  const panels = mobile && open ? { addressBook: false, chat: false, users: false, [panel]: true } : { ...ui.panels, [panel]: open };
  const unread = panel === 'chat' && open ? { ...ui.unread, [ui.chatChannel]: 0 } : ui.unread;
  return { ...ui, panels, unread };
}

export function showChannel(ui: Ui, channel: ChatChannel): Ui {
  return { ...ui, chatChannel: channel, unread: { ...ui.unread, [channel]: 0 } };
}

// ----------------------------------------------------------------------------- address book

export type AddressEntry = { planet: Planet; kind: RouteKind; sequence: string };

export function planetInfo(planet: Planet): PlanetInfo {
  return { id: planet.id, address: planet.address, poo: planet.poo, dialMode: planet.dialMode, hasIris: planet.hasIris };
}

/** The address book: alphabetical, one-way and unreachable addresses shown or hidden by the filters. */
export function addressBook(planets: readonly Planet[], current: Planet, filters: Ui['addressFilters']): AddressEntry[] {
  const from = planetInfo(current);
  const poo = glyphById(current.poo)?.letter ?? '';
  return planets
    .map((planet) => ({ planet, kind: routeKind(from, planetInfo(planet)), sequence: planet.address + poo }))
    .filter((e) => (e.kind !== 'unreachable' || filters.unreachable) && (e.kind !== 'oneWay' || filters.oneWay))
    .sort((a, b) => a.planet.name.toLowerCase().localeCompare(b.planet.name.toLowerCase()));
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
export function dhdGlyphs(glyphs: readonly Glyph[], planet: Planet): Glyph[] {
  return glyphs.filter((g) => isOnDhd(g, planet.poo));
}

export function dhdButton(glyph: Glyph, gate: GateState | null, selected: string): DhdButton {
  const dialed = gate?.direction === 'outbound' ? gate.dialed : [];
  const outboundBusy = gate !== null && gate.direction === 'outbound' && BUSY.has(gate.phase);
  if (!outboundBusy && selected.charAt(dialed.length) === glyph.letter) return 'next';
  if (dialed.includes(glyph.id)) return 'active';
  if (gate && (BUSY.has(gate.phase) || (gate.direction === 'inbound' && gate.phase !== 'dialing'))) return 'disabled';
  return 'idle';
}

/** After pressing a glyph: keep the highlight only if it was the next one; close the book on a phone. */
export function afterPress(ui: Ui, letter: string, dialedBefore: number, mobile: boolean): Ui {
  const onTrack = ui.selected !== '' && ui.selected.charAt(dialedBefore) === letter;
  const panels = onTrack && dialedBefore === 0 && mobile ? { ...ui.panels, addressBook: false } : ui.panels;
  return { ...ui, selected: onTrack ? ui.selected : '', panels };
}

/** The red button lights when it would do something: open a lock, close a wormhole we may close. */
export function redButtonLit(gate: GateState | null, cameFrom: number | null): boolean {
  if (!gate) return false;
  if (gate.direction === 'outbound') return gate.phase === 'locked' || gate.phase === 'open';
  return gate.direction === 'inbound' && gate.phase === 'open' && gate.peer !== null && gate.peer === cameFrom;
}

/** The headline above the gate (live app: Stargate.jsx handleTopInfo). */
export function topInfo(gate: GateState | null, planet: Planet | undefined, planets: readonly Planet[]): { text: string; kind: 'planet' | 'offworld' } {
  if (gate?.direction === 'inbound' && gate.phase === 'open') return { text: 'OFFWORLD WORMHOLE', kind: 'offworld' };
  if (gate?.direction === 'inbound' && gate.phase !== 'idle' && gate.phase !== 'closing') return { text: 'OFFWORLD INCOMING', kind: 'offworld' };
  if (gate?.direction === 'outbound' && gate.phase === 'open' && gate.peer !== null) {
    const to = planets.find((p) => p.id === gate.peer)?.name ?? 'another planet';
    return { text: `Wormhole open to ${to}`, kind: 'planet' };
  }
  return { text: `Current planet: ${planet?.name ?? ''}`, kind: 'planet' };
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
  const dialed = gate?.direction === 'outbound' ? gate.dialed : [];
  return Array.from({ length: 7 }, (_, i) => {
    const id = dialed[i];
    const letter = id === undefined ? '' : (glyphById(id)?.letter ?? '');
    const lit = i < 6 ? i < (gate?.chevrons ?? 0) && letter !== '' : lockLit && letter !== '';
    return { letter, state: lit ? 'active' : '' };
  });
}
