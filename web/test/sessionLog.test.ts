// The session log's rules (lib/sessionLog.ts): what it keeps and for how long (the last five sessions, two hours
// each), how a second of frames is counted, what counts as a change, and that a log holds no one's name, email or
// chat.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  appState,
  buildLog,
  changes,
  expiredChunks,
  FrameWindow,
  joinChunks,
  layerCount,
  pictureRate,
  LOG_FORMAT,
  logFileName,
  LOGS_KEPT,
  noteSceneRender,
  noteSkyTick,
  PAUSE_MS,
  planetMoment,
  Ring,
  SAMPLES_KEPT,
  sessionsToDrop,
  spread,
  STALL_MS,
  sunPhase,
  takeSceneWork,
  tallyAnimations,
  tallyLayers,
  type Chunk,
  type LogEvent,
  type Sample,
  type Snapshot,
} from '../src/lib/sessionLog.ts';

const sample = (over: Partial<Sample> = {}): Sample => ({
  t: 1,
  fps: 60,
  gap: { median: 16.7, p95: 17, max: 18 },
  main: { mean: 3, p95: 5, max: 6 },
  beats: 60,
  hold: 2,
  beatWork: 1,
  beatBy: { 'fps counter': 0.5 },
  scene: { renders: 4, ms: 8, max: 3, skyWait: 250, skyCost: 1 },
  animations: { running: 0, held: 12 },
  nodes: 500,
  layers: 'stars twinkle',
  pageNodes: 900,
  canvases: 0,
  input: { move: 3, press: 0, key: 0, wheel: 0 },
  planet: 6,
  gate: 'idle',
  players: 2,
  panels: 'chat',
  dhdOpen: true,
  connection: 'online',
  loggedIn: true,
  role: 'admin',
  clockOffset: 12,
  fpsLimit: 60,
  browserAnimations: false,
  graphicsCard: true,
  volume: 0.5,
  chatSound: true,
  ambience: true,
  ambienceVolume: 0.7,
  hour: 22.5,
  sun: -30,
  phase: 'night',
  weather: { kind: 'ash', cover: 0.5, rain: 0, snow: 0, fog: 0, dust: 0.1, ash: 0.6, dark: 0.2, lightning: 0 },
  visible: true,
  focused: true,
  fullscreen: false,
  online: true,
  width: 2560,
  height: 1305,
  screenX: 0,
  screenY: 0,
  dpr: 1,
  transport: 'websocket',
  audio: 'running',
  ...over,
});

describe('the ring', () => {
  it('keeps the last items up to its cap and counts the ones dropped', () => {
    const ring = new Ring<number>(3);
    for (let i = 1; i <= 5; i++) ring.push(i);
    expect(ring.items).toEqual([3, 4, 5]);
    expect(ring.last).toBe(5);
    expect(ring.dropped).toBe(2);
    ring.clear();
    expect(ring.items).toEqual([]);
    expect(ring.dropped).toBe(0);
  });
});

describe('spread', () => {
  it('gives the mean, the 95th percentile and the worst, 0s for nothing', () => {
    expect(spread([])).toEqual({ mean: 0, p95: 0, max: 0 });
    const values = Array.from({ length: 100 }, (_, i) => i + 1);
    expect(spread(values)).toEqual({ mean: 50.5, p95: 96, max: 100 });
  });
});

describe('a second of frames', () => {
  it('counts the frames, their gaps and their cost on the page thread', () => {
    const w = new FrameWindow();
    for (let i = 0; i <= 60; i++) {
      w.frame((i * 1000) / 60);
      w.main(2);
    }
    const f = w.take(1000);
    expect(f.fps).toBeCloseTo(60, 0);
    expect(f.gap.median).toBeCloseTo(16.7, 1);
    expect(f.gap.max).toBeCloseTo(16.7, 1);
    expect(f.main).toEqual({ mean: 2, p95: 2, max: 2 });
    // The next second starts empty.
    expect(w.take(2000).fps).toBe(0);
  });

  it('says when a frame was a stall, and takes a pause (a hidden tab) for no frame at all', () => {
    const w = new FrameWindow();
    w.frame(0);
    expect(w.frame(16)).toBeNull();
    expect(w.frame(16 + STALL_MS)).toBe(STALL_MS);
    expect(w.frame(16 + STALL_MS + PAUSE_MS + 1)).toBeNull();
    // The window started again at the pause's end: no slow second from it.
    const end = 16 + STALL_MS + PAUSE_MS + 1;
    for (let i = 1; i <= 30; i++) w.frame(end + i * 16);
    expect(w.take(end + 30 * 16).fps).toBeCloseTo(62.5, 0);
  });
});

describe("the scene's work", () => {
  it('adds up the redraws of a second and keeps the sky tick', () => {
    noteSceneRender(3, 100);
    noteSceneRender(5, 200);
    noteSkyTick(250, 1.26);
    expect(takeSceneWork()).toEqual({ renders: 2, ms: 8, max: 5, skyWait: 250, skyCost: 1.3 });
    expect(takeSceneWork()).toMatchObject({ renders: 0, ms: 0, max: 0 });
  });
});

describe('what changed', () => {
  it('notes the first sample, then each change of planet, sun, weather, gate, window, limit, connection and layers', () => {
    expect(changes(undefined, sample())[0]).toMatchObject({ kind: 'first', planet: 6, phase: 'night', weather: 'ash', transport: 'websocket' });
    expect(changes(sample(), sample({ t: 2, input: { move: 40, press: 2, key: 1, wheel: 0 }, fps: 30 }))).toEqual([]);
    const kinds = (next: Partial<Sample>) => changes(sample(), sample({ t: 2, ...next })).map((e) => e.kind);
    expect(kinds({ planet: 2 })).toEqual(['planet']);
    expect(kinds({ phase: 'twilight' })).toEqual(['sun']);
    expect(kinds({ weather: { ...sample().weather!, kind: 'clear' } })).toEqual(['weather']);
    expect(kinds({ gate: 'open' })).toEqual(['gate']);
    expect(kinds({ dhdOpen: false })).toEqual(['dhd']);
    expect(kinds({ visible: false })).toEqual(['hidden']);
    expect(kinds({ focused: false })).toEqual(['blur']);
    expect(kinds({ fullscreen: true })).toEqual(['fullscreen']);
    expect(kinds({ dpr: 1.25 })).toEqual(['window']);
    expect(kinds({ screenX: 2560 })).toEqual(['window']);
    expect(kinds({ fpsLimit: null })).toEqual(['fpsLimit']);
    expect(kinds({ browserAnimations: true })).toEqual(['browserAnimations']);
    expect(kinds({ graphicsCard: false })).toEqual(['graphicsCard']);
    expect(kinds({ connection: 'offline', transport: null })).toEqual(['connection', 'transport']);
    expect(kinds({ audio: 'suspended' })).toEqual(['audio']);
    expect(changes(sample(), sample({ layers: 'aurora stars' }))).toEqual([{ t: 1, kind: 'layers', added: ['aurora'], removed: ['twinkle'] }]);
    // More or fewer of a layer is no change of layers.
    expect(changes(sample({ layers: 'cloud:3' }), sample({ layers: 'cloud:4' }))).toEqual([]);
  });

  it('puts the sun by its height: day above the horizon, night 12 degrees below it', () => {
    expect(sunPhase(10)).toBe('day');
    expect(sunPhase(-5)).toBe('twilight');
    expect(sunPhase(-12.5)).toBe('night');
  });
});

describe("the game's state", () => {
  const store = {
    me: { id: 4, username: 'someone', email: 'someone@example.com', role: 'admin', superAdmin: false },
    world: { connection: 'online', planetId: 6, gate: { phase: 'open', address: 'BdgQGa' }, players: [{ name: 'a' }, { name: 'b' }], chat: [{ text: 'hello' }], clockOffset: 12.4, you: { name: 'someone' } },
    ui: { panels: { chat: true, users: false, settings: true }, dhdOpen: false },
    settings: { volume: 0.4, chatSound: false, fpsLimit: 60 },
  };

  it('keeps what bears on how the game runs, and no name, email, chat or account id', () => {
    const state = appState(store);
    expect(state).toEqual({ planet: 6, gate: 'open', players: 2, panels: 'chat settings', dhdOpen: false, connection: 'online', loggedIn: true, role: 'admin', clockOffset: 12, fpsLimit: 60, browserAnimations: false, graphicsCard: true, volume: 0.4, chatSound: false, ambience: true, ambienceVolume: 0.7 });
    const text = JSON.stringify(state);
    for (const personal of ['someone', 'example.com', 'hello', '"id"']) expect(text).not.toContain(personal);
    expect(appState({ ...store, me: { role: 'admin', superAdmin: true } }).role).toBe('super admin');
    expect(appState({ ...store, me: null })).toMatchObject({ loggedIn: false, role: null });
  });

  it("works out a planet's moment, and none for the gate room", () => {
    const planet = { seed: 42, colors: { front: '#555', mid: '#777', sky: '#9bd' } };
    const moment = planetMoment(planet, Date.UTC(2026, 11, 4, 21));
    expect(moment.hour).toBeGreaterThanOrEqual(0);
    expect(moment.hour).toBeLessThan(24);
    expect(moment.phase).toBe(sunPhase(moment.sun!));
    expect(moment.weather?.kind).toEqual(expect.any(String));
    expect(planetMoment({ ...planet, alarm: true }, 0)).toEqual({ hour: null, sun: null, phase: null, weather: null });
    expect(planetMoment(undefined, 0).hour).toBeNull();
  });
});

describe('tallies', () => {
  it('counts the scene layers by their scene-* class', () => {
    expect(tallyLayers(['scene-layer scene-stars', 'scene-layer scene-cast', 'scene-cast', 'other'])).toBe('cast:2 layer:2 stars');
  });

  it("shows what moves the picture: the game beats, or the browser's frames when it runs the animations", () => {
    expect(pictureRate(sample({ fps: 143.6, beats: 60, browserAnimations: false }))).toEqual({ rate: 60, by: 'game' });
    expect(pictureRate(sample({ fps: 143.6, beats: 60, browserAnimations: true }))).toEqual({ rate: 144, by: 'browser' });
  });

  it("reads a layer's count back from a tally", () => {
    expect(layerCount('cast:2 layer:220 stars')).toBe(220);
    expect(layerCount('cast:2 layer:220 stars', 'stars')).toBe(1);
    expect(layerCount('cast:2 stars', 'aurora')).toBe(0);
  });

  it('counts the animations by name and what they move', () => {
    expect(tallyAnimations([{ name: 'twinkle', target: 'twinkle' }, { name: 'drift', target: 'cloud' }, { name: 'drift', target: 'cloud' }])).toEqual({ 'twinkle@twinkle': 1, 'drift@cloud': 2 });
  });
});

describe('what the browser keeps (the owner\'s rule: the last five sessions, never more)', () => {
  it('keeps the newest five sessions and lets go of the others', () => {
    expect(LOGS_KEPT).toBe(5);
    expect(sessionsToDrop([1, 2, 3, 4, 5], LOGS_KEPT)).toEqual([]);
    expect(sessionsToDrop([3, 1, 7, 5, 2, 6, 4], LOGS_KEPT).sort()).toEqual([1, 2]);
  });

  it("lets go of a session's pieces once wholly older than two hours", () => {
    const written = [
      { n: 0, t: 30 },
      { n: 1, t: 60 },
      { n: 2, t: 90 },
    ];
    expect(expiredChunks(written, 1000)).toBe(-1);
    expect(written).toHaveLength(3);
    expect(expiredChunks(written, 65 + SAMPLES_KEPT)).toBe(1);
    expect(written).toEqual([{ n: 2, t: 90 }]);
  });

  it("puts a session's pieces back together in order, saying how many were let go of", () => {
    const piece = (n: number, t: number): Chunk => ({ session: 1, n, samples: [sample({ t })], events: [{ t, kind: 'mark' }], snapshots: [] });
    const joined = joinChunks([piece(4, 2), piece(3, 1)]);
    expect(joined.samples.map((s) => s.t)).toEqual([1, 2]);
    expect(joined.events.map((e) => e.t)).toEqual([1, 2]);
    expect(joined.dropped).toBe(3);
    expect(joinChunks([]).dropped).toBe(0);
  });
});

describe('the saved log', () => {
  it('has its format, its times, what was dropped and everything kept, and no one in it', () => {
    const samples = new Ring<Sample>(2);
    for (let t = 1; t <= 3; t++) samples.push(sample({ t }));
    const events = new Ring<LogEvent>(10);
    events.push({ t: 1, kind: 'mark', text: 'slow' });
    const snapshots = new Ring<Snapshot>(10);
    const log = buildLog({ userAgent: 'test' }, { started: Date.UTC(2026, 11, 4, 20), saved: Date.UTC(2026, 11, 4, 21) }, { samples: samples.items, events: events.items, snapshots: snapshots.items }, { samples: samples.dropped });
    expect(log).toMatchObject({ format: LOG_FORMAT, started: '2026-12-04T20:00:00.000Z', saved: '2026-12-04T21:00:00.000Z', dropped: { samples: 1 } });
    expect(log.samples.map((s) => s.t)).toEqual([2, 3]);
    const keys = new Set<string>();
    const walk = (v: unknown) => {
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v === 'object') for (const [k, x] of Object.entries(v)) (keys.add(k), walk(x));
    };
    walk(log);
    for (const personal of ['name', 'username', 'email', 'chat', 'userId', 'you', 'id']) expect(keys.has(personal)).toBe(false);
  });

  it('is named by when its session started', () => {
    expect(logFileName(new Date(2026, 11, 4, 9, 5))).toBe('stargate-session-2026-12-04-0905.json');
  });

  it('records only while the player has it on, as the app follows the setting', () => {
    const app = readFileSync(new URL('../src/App.tsx', import.meta.url), 'utf8');
    expect(app).toContain('setSessionLogging(settings.sessionLog)');
    expect(app).toContain('setSessionLogging(s.settings.sessionLog)');
    // The recorder reads the store only through appState (and the planet, for its moment).
    const recorder = readFileSync(new URL('../src/lib/sessionRecorder.ts', import.meta.url), 'utf8');
    expect(recorder.match(/\bstore\.(?!ts')\w+/g) ?? []).toEqual([]);
    expect(recorder).toContain('...appState(store)');
  });
});
