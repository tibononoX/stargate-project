// The session log (the owner's request, 2026-12-04): how the game's frames go while it is played, to find what
// slows a planet down on the player's own machine and browser, where a bench in a clean browser shows nothing.
// Every second: how often the browser drew, what each frame cost on the page's thread, the game clock's work, the
// scene's redraws, its animations and layers, and what was going on (planet, hour, sun, weather, gate, window).
// Changes of those become events; now and then, and at each change, a snapshot of the scene's layers. Kept in the
// page's memory (the last two hours) and in the browser (lib/sessionStore.ts: the last LOGS_KEPT sessions, two
// hours each at most, the owner's rule), never sent; saved as a file only when the player asks (Settings >
// Display; /legal's privacy says so). No name, email or chat in it. Its pure parts are here (tested); the
// browser's side is lib/sessionRecorder.ts; scripts/bench/sessionlog.mjs reads a saved log.

import { planetEnvironment, skyClock, weatherAt, type Environment } from '@stargate/shared';

export const LOG_FORMAT = 'stargate-session-log/1';
/** One sample a second, two hours of them. */
export const SAMPLES_KEPT = 7200;
export const EVENTS_KEPT = 3000;
export const SNAPSHOTS_KEPT = 150;
/** Sessions kept in the browser (the owner's rule: the last five, so they never fill it). */
export const LOGS_KEPT = 5;
/**
 * A session is written to the browser a piece about this long at a time (seconds; a closing tab can't finish a
 * last write, so at most this much is lost), its last two hours kept.
 */
export const CHUNK_SECONDS = 10;
/** A frame this late is a stall, logged with what was going on. */
export const STALL_MS = 150;
/** A gap this long is a pause (the tab hidden, the machine asleep), not a stall. */
export const PAUSE_MS = 2000;

/** A list that keeps its last `cap` items. */
export class Ring<T> {
  private list: T[] = [];
  /** How many were dropped to keep to the cap. */
  dropped = 0;
  constructor(readonly cap: number) {}
  push(item: T): void {
    this.list.push(item);
    if (this.list.length > this.cap) {
      this.list.shift();
      this.dropped++;
    }
  }
  get items(): readonly T[] {
    return this.list;
  }
  get last(): T | undefined {
    return this.list[this.list.length - 1];
  }
  clear(): void {
    this.list = [];
    this.dropped = 0;
  }
}

const tenth = (v: number) => Math.round(v * 10) / 10;

/** The mean, 95th percentile and worst of `values` (0s when empty), to a tenth. */
export function spread(values: readonly number[]): { mean: number; p95: number; max: number } {
  if (values.length === 0) return { mean: 0, p95: 0, max: 0 };
  const sorted = [...values].sort((a, b) => a - b);
  const sum = sorted.reduce((a, b) => a + b, 0);
  return {
    mean: tenth(sum / sorted.length),
    p95: tenth(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))]!),
    max: tenth(sorted[sorted.length - 1]!),
  };
}

export type FrameFigures = {
  /** Frames the browser drew (its requestAnimationFrame ticks) a second. */
  fps: number;
  /** ms between frames: the usual one (the screen's refresh, when the browser keeps up), the 95th percentile, the worst. */
  gap: { median: number; p95: number; max: number };
  /** ms from a frame's start until the page's thread was done with it (scripts, style, layout, painting). */
  main: { mean: number; p95: number; max: number };
};

/** The browser's frames over a second: how many, the gaps between them, what each cost on the page's thread. */
export class FrameWindow {
  private gaps: number[] = [];
  private mains: number[] = [];
  private last: number | null = null;
  private since: number | null = null;

  /** A frame at `t` (ms); returns its gap when it was a stall, else null. A pause starts the window again. */
  frame(t: number): number | null {
    const gap = this.last === null ? null : t - this.last;
    this.last = t;
    if (gap === null || gap > PAUSE_MS) {
      this.since = t;
      this.gaps = [];
      this.mains = [];
      return null;
    }
    this.since ??= t;
    this.gaps.push(gap);
    return gap >= STALL_MS ? gap : null;
  }

  /** What the last frame cost on the page's thread, ms. */
  main(ms: number): void {
    this.mains.push(ms);
  }

  /** The figures since the last take, at `now` (ms, the frames' clock). */
  take(now: number): FrameFigures {
    const elapsed = this.since === null ? 0 : now - this.since;
    const gaps = spread(this.gaps);
    const sorted = [...this.gaps].sort((a, b) => a - b);
    const out: FrameFigures = {
      fps: elapsed > 0 ? tenth((this.gaps.length * 1000) / elapsed) : 0,
      gap: { median: tenth(sorted[Math.floor(sorted.length / 2)] ?? 0), p95: gaps.p95, max: gaps.max },
      main: spread(this.mains),
    };
    this.gaps = [];
    this.mains = [];
    this.since = this.last === null ? null : now;
    return out;
  }
}

/** Work noted by the scene as it happens (features/PlanetScene.tsx), taken once a second. */
export type SceneWork = {
  /** Redraws of the game's scene (React renders, committed), their total and longest ms. */
  renders: number;
  ms: number;
  max: number;
  /** When the last one was (performance.now()) and what it took. */
  lastAt: number;
  lastMs: number;
  /** The sky's update interval chosen, and what an update was measured to cost (ms). */
  skyWait: number;
  skyCost: number;
};

export const sceneWork: SceneWork = { renders: 0, ms: 0, max: 0, lastAt: 0, lastMs: 0, skyWait: 0, skyCost: 0 };

/** A redraw of the game's scene at `at`, `ms` long. */
export function noteSceneRender(ms: number, at: number): void {
  sceneWork.renders++;
  sceneWork.ms += ms;
  sceneWork.max = Math.max(sceneWork.max, ms);
  sceneWork.lastAt = at;
  sceneWork.lastMs = ms;
}

/** The sky's next update, `wait` ms away, an update measured at `cost` ms. */
export function noteSkyTick(wait: number, cost: number): void {
  sceneWork.skyWait = wait;
  sceneWork.skyCost = cost;
}

/** The second's scene work, then counted again from zero. */
export function takeSceneWork(): { renders: number; ms: number; max: number; skyWait: number; skyCost: number } {
  const out = { renders: sceneWork.renders, ms: tenth(sceneWork.ms), max: tenth(sceneWork.max), skyWait: Math.round(sceneWork.skyWait), skyCost: tenth(sceneWork.skyCost) };
  sceneWork.renders = 0;
  sceneWork.ms = 0;
  sceneWork.max = 0;
  return out;
}

export type SunPhase = 'day' | 'twilight' | 'night';

/** Day with the sun up, night with it 12 degrees or more below the horizon, twilight between. */
export function sunPhase(altitude: number): SunPhase {
  return altitude > -0.833 ? 'day' : altitude > -12 ? 'twilight' : 'night';
}

/** The weather of the moment, its parts to a hundredth. */
export type WeatherNow = { kind: string; cover: number; rain: number; snow: number; fog: number; dust: number; ash: number; dark: number; lightning: number };

/** The planet's moment: its local hour, the sun's height (degrees) and phase, the weather. */
export type Moment = { hour: number | null; sun: number | null; phase: SunPhase | null; weather: WeatherNow | null };

const NO_MOMENT: Moment = { hour: null, sun: null, phase: null, weather: null };
const environments = new WeakMap<object, Environment>();

/** The moment on a planet at server time `now` (nothing for the SGC's gate room, or a planet the sky can't be worked out for). */
export function planetMoment(planet: { seed: number; colors: { front: string; mid: string; sky: string }; environment?: Environment | null; alarm?: boolean } | undefined, now: number): Moment {
  if (!planet || planet.alarm) return NO_MOMENT;
  try {
    let env = environments.get(planet);
    if (!env) environments.set(planet, (env = planetEnvironment(planet)));
    const clock = skyClock(env, planet.seed, now);
    const w = weatherAt(env, planet.seed, now);
    const r = (v: number) => Math.round(v * 100) / 100;
    const sun = Math.round(clock.sun.altitude * 10) / 10;
    return {
      hour: r(clock.hour),
      sun,
      phase: sunPhase(sun),
      weather: { kind: w.kind, cover: r(w.cover), rain: r(w.rain), snow: r(w.snow), fog: r(w.fog), dust: r(w.dust), ash: r(w.ash), dark: r(w.dark), lightning: r(w.lightning) },
    };
  } catch {
    return NO_MOMENT;
  }
}

/** What the log reads of the game's store (lib/store.ts): a shape, so the pure part needs no browser. */
export type StoreView = {
  me: { role: string; superAdmin?: boolean } | null | undefined;
  world: { connection: string; planetId: number | null; gate: { phase: string } | null; players: readonly unknown[]; clockOffset: number };
  ui: { panels: Record<string, boolean>; dhdOpen: boolean };
  settings: { volume: number; muted?: boolean; chatSound: boolean; fpsLimit: number | null; browserAnimations?: boolean; graphicsCard?: boolean; ambience?: boolean; ambienceVolume?: number };
};

/** The game's state, as the log keeps it: no name, email, chat or account id, only what bears on how it runs. */
export type AppState = {
  /** The planet's id (no names in the log), null before one is joined. */
  planet: number | null;
  /** The gate's phase, players on the planet, open panels, the DHD. */
  gate: string | null;
  players: number;
  panels: string;
  dhdOpen: boolean;
  /** The server connection, whether logged in and as what, the clock's offset from the server's (ms). */
  connection: string;
  loggedIn: boolean;
  role: string | null;
  clockOffset: number;
  fpsLimit: number | null;
  /** The browser runs the CSS animations itself (the player's setting), not the game clock. */
  browserAnimations: boolean;
  /** The landscape drawn by the graphics card (the player's setting; the scene falls back to SVG where it can't). */
  graphicsCard: boolean;
  volume: number;
  chatSound: boolean;
  /** The planets' soundscapes on, and their volume (the player's settings; lib/ambience/). */
  ambience: boolean;
  ambienceVolume: number;
};

export function appState(s: StoreView): AppState {
  const admin = s.me?.superAdmin ? 'super admin' : (s.me?.role ?? null);
  return {
    planet: s.world.planetId,
    gate: s.world.gate?.phase ?? null,
    players: s.world.players.length,
    panels: Object.entries(s.ui.panels)
      .filter(([, open]) => open)
      .map(([panel]) => panel)
      .join(' '),
    dhdOpen: s.ui.dhdOpen,
    connection: s.world.connection,
    loggedIn: Boolean(s.me),
    role: admin,
    clockOffset: Math.round(s.world.clockOffset),
    fpsLimit: s.settings.fpsLimit,
    browserAnimations: s.settings.browserAnimations === true,
    graphicsCard: s.settings.graphicsCard !== false,
    volume: s.settings.muted ? 0 : s.settings.volume,
    chatSound: s.settings.chatSound,
    ambience: s.settings.ambience !== false,
    ambienceVolume: s.settings.ambienceVolume ?? 0.7,
  };
}

/** The page and its window as the browser has them. */
export type PageState = {
  visible: boolean;
  focused: boolean;
  fullscreen: boolean;
  online: boolean;
  /** The window's inside size, its position on the desktop (which screen it is on) and pixel ratio (zoom included). */
  width: number;
  height: number;
  screenX: number;
  screenY: number;
  dpr: number;
  /** How the connection runs (websocket, or HTTP polling), and the sound's state. */
  transport: string | null;
  audio: string;
};

export type Context = AppState & Moment & PageState;

export type Sample = FrameFigures &
  Context & {
    /** Seconds since the log began. */
    t: number;
    /** Game clock beats a second, and the clock's work: ms a second moving the page's animations, ms in the beats' own work, by name. */
    beats: number;
    hold: number;
    beatWork: number;
    beatBy: Record<string, number>;
    scene: ReturnType<typeof takeSceneWork>;
    /** The page's animations: running on their own, and held to the game clock. */
    animations: { running: number; held: number };
    /** Elements in the scene and its layers ("aurora cast:3 ..."), elements in the whole page, canvases. */
    nodes: number;
    layers: string;
    pageNodes: number;
    canvases: number;
    /** The player's inputs this second (counts only): pointer moves, presses, keys, wheel. */
    input: { move: number; press: number; key: number; wheel: number };
    /** The page's memory, MB (Chromium only). */
    heap?: number;
  };

export type LogEvent = { t: number; kind: string } & Record<string, unknown>;

/** What changed between two samples' contexts and layers, as events. */
export function changes(prev: Sample | undefined, next: Sample): LogEvent[] {
  const t = next.t;
  if (!prev) {
    const { planet, phase, width, height, screenX, screenY, dpr, fpsLimit, browserAnimations, graphicsCard, connection, transport, audio, loggedIn, role } = next;
    return [{ t, kind: 'first', planet, phase, weather: next.weather?.kind ?? null, width, height, screenX, screenY, dpr, fpsLimit, browserAnimations, graphicsCard, connection, transport, audio, loggedIn, role }];
  }
  const out: LogEvent[] = [];
  const from = <K extends keyof Sample>(key: K, kind: string = key) => {
    if (prev[key] !== next[key]) out.push({ t, kind, from: prev[key], to: next[key] });
  };
  from('planet');
  if (prev.phase !== next.phase) out.push({ t, kind: 'sun', from: prev.phase, to: next.phase, hour: next.hour });
  if ((prev.weather?.kind ?? null) !== (next.weather?.kind ?? null)) out.push({ t, kind: 'weather', from: prev.weather?.kind ?? null, to: next.weather?.kind ?? null });
  from('gate');
  from('panels');
  from('dhdOpen', 'dhd');
  if (prev.visible !== next.visible) out.push({ t, kind: next.visible ? 'shown' : 'hidden' });
  if (prev.focused !== next.focused) out.push({ t, kind: next.focused ? 'focus' : 'blur' });
  from('fullscreen');
  from('online');
  if (prev.width !== next.width || prev.height !== next.height || prev.dpr !== next.dpr || prev.screenX !== next.screenX || prev.screenY !== next.screenY) {
    out.push({ t, kind: 'window', width: next.width, height: next.height, screenX: next.screenX, screenY: next.screenY, dpr: next.dpr });
  }
  from('fpsLimit');
  from('browserAnimations');
  from('graphicsCard');
  from('connection');
  from('transport');
  from('audio');
  from('loggedIn');
  if (prev.layers !== next.layers) {
    const names = (s: string) => new Set(s.split(' ').filter(Boolean).map((l) => l.split(':')[0]!));
    const before = names(prev.layers);
    const after = names(next.layers);
    const added = [...after].filter((l) => !before.has(l));
    const removed = [...before].filter((l) => !after.has(l));
    if (added.length || removed.length) out.push({ t, kind: 'layers', added, removed });
  }
  return out;
}

/** The scene's layers by their `scene-*` class names ("aurora cast:3 stars"), from each element's class list. */
export function tallyLayers(classLists: Iterable<string>): string {
  const counts = new Map<string, number>();
  for (const list of classLists) {
    for (const name of list.split(/\s+/)) {
      if (!name.startsWith('scene-')) continue;
      const layer = name.slice(6);
      counts.set(layer, (counts.get(layer) ?? 0) + 1);
    }
  }
  return [...counts.entries()]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([layer, n]) => (n === 1 ? layer : `${layer}:${n}`))
    .join(' ');
}

/**
 * The frame rate that moves the picture, as the counter and the overlay show it: the game clock's beats, or, when
 * the browser runs the animations (the player's setting), the frames the browser draws (the beats stay at the limit).
 */
export function pictureRate(s: Pick<Sample, 'fps' | 'beats' | 'browserAnimations'>): { rate: number; by: 'game' | 'browser' } {
  return s.browserAnimations ? { rate: Math.round(s.fps), by: 'browser' } : { rate: s.beats, by: 'game' };
}

/** How many of a layer a tally ("cast:3 layer:220 stars") counts (0: none). */
export function layerCount(layers: string, layer = 'layer'): number {
  for (const part of layers.split(' ')) {
    const [name, n] = part.split(':');
    if (name === layer) return n === undefined ? 1 : Number(n);
  }
  return 0;
}

/** The page's animations by name and what they move ("twinkle@twinkle": 1), from each one's name and target. */
export function tallyAnimations(list: Iterable<{ name: string; target: string }>): Record<string, number> {
  const out: Record<string, number> = {};
  for (const a of list) {
    const key = `${a.name}@${a.target}`;
    out[key] = (out[key] ?? 0) + 1;
  }
  return out;
}

/** One element of the scene as a snapshot keeps it. */
export type LayerInfo = {
  layer: string;
  tag: string;
  width: number;
  height: number;
  nodes: number;
  paths: number;
  /** Characters of path data in it (how detailed its shapes are). */
  pathChars: number;
  opacity: string;
  filter?: string;
  blend?: string;
  mask?: boolean;
  animation?: string;
  willChange?: string;
  transform?: boolean;
};

export type Snapshot = {
  t: number;
  why: string;
  layers: LayerInfo[];
  animations: Record<string, number>;
  /** The page's canvases (the event horizon): their pixels and their size shown. */
  canvases?: { className: string; width: number; height: number; shownWidth: number; shownHeight: number }[];
  /** The game clock (its limit, what runs on its beat) and the sound (lib/audio.ts). */
  clock?: { limit: number | null; locking: boolean; subscribers: string[] };
  audio?: Record<string, unknown>;
};

/** What the log says of the browser and the machine (as the browser reports them) and of the page. */
export type Header = Record<string, unknown>;

/** What a log holds. */
export type LogParts = { samples: readonly Sample[]; events: readonly LogEvent[]; snapshots: readonly Snapshot[] };

/** A piece of a session as the browser keeps it (lib/sessionStore.ts): the `n`th, in order. */
export type Chunk = { session: number; n: number } & LogParts;

/** The saved log: its format, when, the header, what was let go of to keep to the caps, then everything kept. */
export function buildLog(header: Header, at: { started: number; saved: number }, parts: LogParts, dropped: Record<string, number>) {
  return {
    format: LOG_FORMAT,
    started: new Date(at.started).toISOString(),
    saved: new Date(at.saved).toISOString(),
    header,
    dropped,
    samples: parts.samples,
    events: parts.events,
    snapshots: parts.snapshots,
  };
}

/** A session's pieces put back together, in order; `dropped`: how many pieces before the first were let go of. */
export function joinChunks(chunks: readonly Chunk[]): LogParts & { dropped: number } {
  const sorted = [...chunks].sort((a, b) => a.n - b.n);
  return {
    samples: sorted.flatMap((c) => c.samples),
    events: sorted.flatMap((c) => c.events),
    snapshots: sorted.flatMap((c) => c.snapshots),
    dropped: sorted[0]?.n ?? 0,
  };
}

/**
 * The pieces of a session written (`written`, in order: each one's number and its last second) to let go of at
 * second `now`, those wholly older than `keep` seconds: they leave `written`; returns the last one's number, or -1.
 */
export function expiredChunks(written: { n: number; t: number }[], now: number, keep = SAMPLES_KEPT): number {
  let upTo = -1;
  while (written.length > 0 && written[0]!.t < now - keep) upTo = written.shift()!.n;
  return upTo;
}

/** Which sessions to let go of to keep the newest `keep` (ids grow with time). */
export function sessionsToDrop(ids: readonly number[], keep: number): number[] {
  return [...ids].sort((a, b) => b - a).slice(keep);
}

/** The log's file name, by when its session started: stargate-session-2026-12-04-2130.json. */
export function logFileName(at: Date): string {
  const two = (n: number) => String(n).padStart(2, '0');
  return `stargate-session-${at.getFullYear()}-${two(at.getMonth() + 1)}-${two(at.getDate())}-${two(at.getHours())}${two(at.getMinutes())}.json`;
}
