// The session log's browser side (lib/sessionLog.ts says what it is for and what it keeps), on while the player has
// it on (Settings > Display, off by default): it watches every frame the browser draws, samples once a second,
// notes changes, stalls, slow inputs, errors and the device's state, snapshots the scene's layers, writes the
// session to the browser a piece at a time (lib/sessionStore.ts: the last five sessions), and saves one as a file
// when the player asks. Everything it learns of the browser and the device is what the browser itself reports.
import { PROTOCOL_VERSION } from '@stargate/shared';
import { version as reactVersion } from 'react';
import { audio } from './audio.ts';
import { clockState, takeClockWork } from './frameClock.ts';
import {
  appState,
  buildLog,
  changes,
  CHUNK_SECONDS,
  EVENTS_KEPT,
  expiredChunks,
  FrameWindow,
  joinChunks,
  logFileName,
  planetMoment,
  Ring,
  SAMPLES_KEPT,
  sceneWork,
  SNAPSHOTS_KEPT,
  takeSceneWork,
  tallyAnimations,
  tallyLayers,
  type Chunk,
  type Header,
  type LayerInfo,
  type LogEvent,
  type PageState,
  type Sample,
  type Snapshot,
} from './sessionLog.ts';
import { appendStoredChunk, beginStoredSession, deleteStoredSession, readStoredSession, storedSessions, type StoredSession } from './sessionStore.ts';
import { socketInfo } from './socket.ts';
import { currentPlanet, serverNow, useStore } from './store.ts';

/** A snapshot of the layers this often (ms), and at every change of planet, sun, weather, window, gate or layers. */
const SNAPSHOT_EVERY = 60_000;
/** The most elements a snapshot describes. */
const SNAPSHOT_MAX = 150;
/** An input the page took this long to answer (ms) is logged (where the browser reports it). */
const SLOW_INPUT_MS = 104;

// In memory: the last two hours, and what is not written to the browser yet.
const samples = new Ring<Sample>(SAMPLES_KEPT);
const events = new Ring<LogEvent>(EVENTS_KEPT);
const snapshots = new Ring<Snapshot>(SNAPSHOTS_KEPT);
type Parts = { samples: Sample[]; events: LogEvent[]; snapshots: Snapshot[] };
const empty = (): Parts => ({ samples: [], events: [], snapshots: [] });
let pending = empty();
let started: { wall: number; perf: number } | null = null;
let header: Header = {};
let lastSnapshot = -Infinity;
let marks = 0;
let stopRecording: (() => void) | null = null;
const listeners = new Set<() => void>();

// In the browser: this session's record, its next piece, the pieces written (to let go of the oldest), whether it
// is kept yet (from its first write: a page closed sooner leaves nothing, and takes none of the five places), and
// the writes in order.
let stored: StoredSession | null = null;
let piece = 0;
let written: { n: number; t: number }[] = [];
let kept = false;
let writes: Promise<void> = Promise.resolve();

const seconds = (perf: number) => Math.round((perf - (started?.perf ?? perf)) / 100) / 10;
const addSample = (s: Sample) => {
  samples.push(s);
  pending.samples.push(s);
};
const addEvent = (e: LogEvent) => {
  events.push(e);
  pending.events.push(e);
};
const addSnapshot = (s: Snapshot) => {
  snapshots.push(s);
  pending.snapshots.push(s);
};
const note = (kind: string, detail: Record<string, unknown> = {}) => {
  if (started) addEvent({ t: seconds(performance.now()), kind, ...detail });
};
const tell = () => {
  for (const l of listeners) l();
};

/** Records while `on` (the player's setting; the app follows it). */
export function setSessionLogging(on: boolean): void {
  if (typeof window === 'undefined') return;
  if (on && !stopRecording) stopRecording = record();
  else if (!on && stopRecording) {
    stopRecording();
    stopRecording = null;
  }
  tell();
}

/** Starts a session: the watch on the frames, the samples, the observers; returns the stop. */
function record(): () => void {
  started = { wall: Date.now(), perf: performance.now() };
  header = describeBrowser();
  marks = 0;
  lastSnapshot = -Infinity;
  samples.clear();
  events.clear();
  snapshots.clear();
  pending = empty();
  beginSession();
  void describeLater();
  // The clock's and the scene's counts start now (not with the page): the first second is a second.
  takeClockWork();
  takeSceneWork();
  const frames = new FrameWindow();
  const off = new AbortController();
  const signal = off.signal;
  const cleanups: (() => void)[] = [];
  let alive = true;

  // Each frame: its gap since the last, then, once the page's thread is done with it (a message queued during the
  // frame runs after its style, layout and painting), what it cost there.
  const channel = new MessageChannel();
  let frameStart = 0;
  channel.port1.onmessage = () => frames.main(performance.now() - frameStart);
  cleanups.push(() => channel.port1.close());
  let hiddenSinceFrame = false;
  document.addEventListener(
    'visibilitychange',
    () => {
      if (!document.hidden) return;
      hiddenSinceFrame = true;
      write();
    },
    { signal },
  );
  window.addEventListener('pagehide', write, { signal });
  // Not an animation: watches the browser's frames for the session log (it moves nothing).
  requestAnimationFrame(function watch(t) {
    if (!alive) return;
    const stall = frames.frame(t);
    if (stall !== null && !hiddenSinceFrame && !document.hidden) {
      const ago = performance.now() - sceneWork.lastAt;
      note('stall', { ms: Math.round(stall), sceneRenderAgo: Math.round(ago), sceneRenderMs: Math.round(sceneWork.lastMs * 10) / 10 });
    }
    hiddenSinceFrame = false;
    frameStart = t;
    channel.port2.postMessage(0);
    // Not an animation: the watch's next frame.
    requestAnimationFrame(watch);
  });

  // The player's inputs, counted (never what they are: no keys, no positions).
  const input = { move: 0, press: 0, key: 0, wheel: 0 };
  const count = (kind: keyof typeof input) => () => {
    input[kind]++;
  };
  const passive = { signal, passive: true, capture: true };
  window.addEventListener('pointermove', count('move'), passive);
  window.addEventListener('pointerdown', count('press'), passive);
  window.addEventListener('keydown', count('key'), passive);
  window.addEventListener('wheel', count('wheel'), passive);

  // The page's own errors, and what it writes as errors and warnings.
  window.addEventListener('error', (e) => note('error', { message: String(e.message).slice(0, 300), file: (e.filename ?? '').split('/').pop(), line: e.lineno, column: e.colno }), { signal });
  window.addEventListener('unhandledrejection', (e) => note('rejection', { message: String((e.reason as Error | undefined)?.message ?? e.reason).slice(0, 300) }), { signal });
  for (const level of ['error', 'warn'] as const) {
    const original = console[level];
    console[level] = (...args: unknown[]) => {
      note(`console.${level}`, { message: args.map(text).join(' ').slice(0, 300) });
      original.apply(console, args);
    };
    cleanups.push(() => {
      console[level] = original;
    });
  }

  // The device and the page's life: online or not, frozen and back (a tab the browser put to sleep).
  window.addEventListener('online', () => note('online'), { signal });
  window.addEventListener('offline', () => note('offline'), { signal });
  document.addEventListener('freeze', () => note('freeze'), { signal });
  document.addEventListener('resume', () => note('resume'), { signal });
  window.matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change', (e) => note('reducedMotion', { on: e.matches }), { signal });
  const nav = navigator as Navigator & {
    getBattery?: () => Promise<EventTarget & { level: number; charging: boolean }>;
    connection?: EventTarget & { effectiveType?: string; rtt?: number; downlink?: number };
  };
  void nav
    .getBattery?.()
    .then((b) => {
      const tellBattery = () => note('battery', { level: b.level, charging: b.charging });
      b.addEventListener('levelchange', tellBattery, { signal });
      b.addEventListener('chargingchange', tellBattery, { signal });
    })
    .catch(() => {});
  nav.connection?.addEventListener('change', () => note('network', { type: nav.connection?.effectiveType, rtt: nav.connection?.rtt, downlink: nav.connection?.downlink }), { signal });

  // How hard the processor works, where the browser says (Chromium's Compute Pressure): nominal, fair, serious, critical.
  type Pressure = { observe(source: string, options?: object): Promise<void>; disconnect(): void };
  const PressureObserver = (window as Window & { PressureObserver?: new (cb: (records: { source: string; state: string }[]) => void) => Pressure }).PressureObserver;
  if (PressureObserver) {
    try {
      let last = '';
      const pressure = new PressureObserver((records) => {
        for (const r of records) {
          if (r.state === last) continue;
          last = r.state;
          note('pressure', { source: r.source, state: r.state });
        }
      });
      void pressure.observe('cpu', { sampleInterval: 1000 }).catch(() => {});
      cleanups.push(() => pressure.disconnect());
    } catch {
      // Not allowed here.
    }
  }

  // Slow frames and inputs as the browser itself reports them, where it does: long animation frames or long tasks
  // (Chromium), slow inputs (Firefox and Chromium).
  const types = typeof PerformanceObserver === 'undefined' ? [] : (PerformanceObserver.supportedEntryTypes ?? []);
  const observe = (type: string, options: Record<string, unknown>, each: (e: PerformanceEntry) => void) => {
    try {
      const o = new PerformanceObserver((list) => list.getEntries().forEach(each));
      o.observe({ type, ...options });
      cleanups.push(() => o.disconnect());
    } catch {
      // Not this browser.
    }
  };
  const slow = types.includes('long-animation-frame') ? 'long-animation-frame' : types.includes('longtask') ? 'longtask' : null;
  if (slow) {
    observe(slow, {}, (e) => {
      if (e.duration < 100) return;
      const scripts = (e as PerformanceEntry & { scripts?: { sourceURL?: string; invoker?: string; duration: number }[] }).scripts;
      note(slow, { ms: Math.round(e.duration), scripts: scripts?.slice(0, 5).map((s) => ({ source: s.sourceURL?.split('/').pop() ?? '', invoker: s.invoker ?? '', ms: Math.round(s.duration) })) });
    });
  }
  if (types.includes('event')) {
    observe('event', { durationThreshold: SLOW_INPUT_MS }, (e) => {
      const timing = e as PerformanceEntry & { processingStart: number; processingEnd: number };
      note('slowInput', { type: e.name, ms: Math.round(e.duration), waited: Math.round(timing.processingStart - e.startTime), handled: Math.round(timing.processingEnd - timing.processingStart) });
    });
  }

  const sampling = window.setInterval(() => {
    sample(frames, { ...input });
    input.move = input.press = input.key = input.wheel = 0;
  }, 1000);
  const writing = window.setInterval(write, CHUNK_SECONDS * 1000);
  note('started');

  return () => {
    note('stopped');
    takeSnapshot('stop');
    write();
    alive = false;
    off.abort();
    window.clearInterval(sampling);
    window.clearInterval(writing);
    for (const c of cleanups) c();
    // The session stays in the browser (one of the last five); memory lets go of it.
    stored = null;
    started = null;
    samples.clear();
    events.clear();
    snapshots.clear();
    pending = empty();
  };
}

/** What a console message said, as text. */
function text(a: unknown): string {
  if (a instanceof Error) return a.message;
  if (typeof a === 'string') return a;
  try {
    return JSON.stringify(a) ?? String(a);
  } catch {
    return String(a);
  }
}

/** This session's record, kept in the browser at its first write. */
function beginSession() {
  if (!started) return;
  stored = { id: started.wall + Math.random(), started: started.wall, updated: Date.now(), header, seconds: 0, marks: 0 };
  piece = 0;
  written = [];
  kept = false;
}

/**
 * Writes what is new to the browser, a piece of the session (the first time, the session itself, letting go of the
 * oldest beyond the last five), and lets go of what is older than two hours.
 */
function write() {
  if (!stored || (pending.samples.length === 0 && pending.events.length === 0 && pending.snapshots.length === 0)) return;
  const chunk: Chunk = { session: stored.id, n: piece++, ...pending };
  pending = empty();
  const now = samples.last?.t ?? 0;
  written.push({ n: chunk.n, t: chunk.samples[chunk.samples.length - 1]?.t ?? now });
  const record: StoredSession = (stored = { ...stored, updated: Date.now(), header: { ...header, page: pageNow() }, seconds: samples.items.length, marks });
  const first = !kept;
  kept = true;
  const drop = expiredChunks(written, now);
  writes = writes
    .then(async () => {
      if (first) await beginStoredSession(record);
      await appendStoredChunk(record, chunk, drop);
    })
    .catch(() => {
      // The browser refused (a full disk, storage turned off): the log stays in memory.
    });
}

/** Every listener hears of each new sample and each change (the settings' readout). */
export function subscribeSessionLog(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Whether it records, the last sample, the samples kept, since when, the player's marks, this session's id. */
export function sessionLogState(): { on: boolean; last: Sample | undefined; kept: number; since: number | null; marks: number; id: number | null } {
  return { on: stopRecording !== null, last: samples.last, kept: samples.items.length, since: started?.wall ?? null, marks, id: stored?.id ?? null };
}

/** The last `n` samples (the overlay's graph). */
export function recentSamples(n: number): readonly Sample[] {
  return samples.items.slice(-n);
}

/** The player's mark ("it's slow now"), with what they wrote. */
export function markSessionLog(words = ''): void {
  if (!started) return;
  marks++;
  note('mark', { text: words.slice(0, 200) });
  takeSnapshot('mark');
  write();
  tell();
}

/** Empties this session's log, here and in the browser (it goes on recording, as a new session). */
export function clearSessionLog(): void {
  if (!started) return;
  samples.clear();
  events.clear();
  snapshots.clear();
  pending = empty();
  marks = 0;
  if (stored && kept) {
    const id = stored.id;
    writes = writes.then(() => deleteStoredSession(id)).catch(() => {});
  }
  started = { wall: Date.now(), perf: performance.now() };
  beginSession();
  note('cleared');
  tell();
}

/** The sessions kept in the browser, the newest first (this one among them). */
export function keptSessions(): Promise<StoredSession[]> {
  return storedSessions().catch(() => []);
}

/** Deletes a session kept in the browser (this one: empties it). */
export async function deleteKeptSession(id: number): Promise<void> {
  if (stored && id === stored.id) return clearSessionLog();
  await deleteStoredSession(id).catch(() => {});
}

/** Saves a session as a file (a download the browser asks about or puts in its folder): this one, or one kept. */
export async function saveSessionLog(id: number | null = null): Promise<void> {
  if (started && (id === null || (stored && id === stored.id))) {
    takeSnapshot('save');
    const at = { started: started.wall, saved: Date.now() };
    const parts = { samples: samples.items, events: events.items, snapshots: snapshots.items };
    download(buildLog({ ...header, page: pageNow() }, at, parts, { samples: samples.dropped, events: events.dropped, snapshots: snapshots.dropped }), at.started);
    return;
  }
  if (id === null) return;
  const found = await readStoredSession(id).catch(() => null);
  if (!found) return;
  const { dropped, ...parts } = joinChunks(found.chunks);
  download(buildLog(found.session.header, { started: found.session.started, saved: Date.now() }, parts, { pieces: dropped }), found.session.started);
}

function download(log: unknown, at: number) {
  const url = URL.createObjectURL(new Blob([JSON.stringify(log)], { type: 'application/json' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = logFileName(new Date(at));
  link.click();
  window.setTimeout(() => URL.revokeObjectURL(url), 30_000);
}

// ----------------------------------------------------------------------------- sampling

const scenes = () => [...document.querySelectorAll<HTMLElement>('.planet-scene')];
const classOf = (el: Element) => el.getAttribute('class') ?? '';

function pageState(): PageState {
  const socket = socketInfo();
  return {
    visible: !document.hidden,
    focused: document.hasFocus(),
    fullscreen: document.fullscreenElement !== null,
    online: navigator.onLine,
    width: window.innerWidth,
    height: window.innerHeight,
    screenX: window.screenX,
    screenY: window.screenY,
    dpr: Math.round(window.devicePixelRatio * 100) / 100,
    transport: socket?.connected ? socket.transport : null,
    audio: audio.describe().state,
  };
}

function sample(frames: FrameWindow, input: Sample['input']) {
  const now = performance.now();
  const clock = takeClockWork();
  let running = 0;
  let held = 0;
  if (typeof document.getAnimations === 'function') {
    for (const a of document.getAnimations()) {
      if (a.playState === 'running') running++;
      else if (a.playState === 'paused') held++;
    }
  }
  let nodes = 0;
  const classes: string[] = [];
  for (const scene of scenes()) {
    nodes += scene.getElementsByTagName('*').length;
    for (const el of scene.querySelectorAll('[class*="scene-"]')) classes.push(classOf(el));
  }
  const memory = (performance as Performance & { memory?: { usedJSHeapSize: number } }).memory;
  const store = useStore.getState();
  const next: Sample = {
    t: seconds(now),
    ...frames.take(now),
    beats: clock.beats,
    hold: clock.hold,
    beatWork: clock.beat,
    beatBy: clock.by,
    scene: takeSceneWork(),
    animations: { running, held },
    nodes,
    layers: tallyLayers(classes),
    pageNodes: document.getElementsByTagName('*').length,
    canvases: document.getElementsByTagName('canvas').length,
    input,
    ...(memory ? { heap: Math.round(memory.usedJSHeapSize / 1e5) / 10 } : {}),
    ...appState(store),
    ...planetMoment(currentPlanet(store), serverNow()),
    ...pageState(),
  };
  const happened = changes(samples.last, next);
  addSample(next);
  for (const e of happened) addEvent(e);
  const why = happened.find((e) => ['first', 'planet', 'sun', 'weather', 'layers', 'window', 'gate'].includes(e.kind))?.kind;
  if (why || now - lastSnapshot >= SNAPSHOT_EVERY) takeSnapshot(why ?? 'timer');
  tell();
}

/** The scene's layers as they are (size, shapes, effects, animation), the canvases, the animations, the clock, the sound. */
function takeSnapshot(why: string) {
  if (!started) return;
  lastSnapshot = performance.now();
  const layers: LayerInfo[] = [];
  for (const scene of scenes()) {
    for (const el of [scene, ...scene.querySelectorAll<Element>('[class*="scene-"]')]) {
      if (layers.length >= SNAPSHOT_MAX) break;
      const box = el.getBoundingClientRect();
      const style = getComputedStyle(el);
      const paths = el.getElementsByTagName('path');
      let pathChars = 0;
      for (const p of paths) pathChars += p.getAttribute('d')?.length ?? 0;
      const mask = style.maskImage && style.maskImage !== 'none';
      layers.push({
        layer: classOf(el)
          .split(/\s+/)
          .filter((c) => c.startsWith('scene-') || c.startsWith('planet-scene'))
          .join(' '),
        tag: el.tagName.toLowerCase(),
        width: Math.round(box.width),
        height: Math.round(box.height),
        nodes: el.getElementsByTagName('*').length,
        paths: paths.length,
        pathChars,
        opacity: style.opacity,
        ...(style.filter && style.filter !== 'none' ? { filter: style.filter } : {}),
        ...(style.mixBlendMode && style.mixBlendMode !== 'normal' ? { blend: style.mixBlendMode } : {}),
        ...(mask ? { mask: true } : {}),
        ...(style.animationName && style.animationName !== 'none' ? { animation: style.animationName } : {}),
        ...(style.willChange && style.willChange !== 'auto' ? { willChange: style.willChange } : {}),
        ...(style.transform && style.transform !== 'none' ? { transform: true } : {}),
      });
    }
  }
  const list = typeof document.getAnimations === 'function' ? document.getAnimations() : [];
  const animations = tallyAnimations(
    list.map((a) => {
      const name = (a as CSSAnimation).animationName ?? ((a as CSSTransition).transitionProperty ? `transition:${(a as CSSTransition).transitionProperty}` : 'script');
      const target = (a.effect as KeyframeEffect | null)?.target ?? null;
      const cls = target ? classOf(target).split(/\s+/).find((c) => c.startsWith('scene-')) : undefined;
      return { name, target: cls ? cls.slice(6) : target ? `${target.tagName.toLowerCase()}${classOf(target) ? '.' + classOf(target).split(/\s+/)[0] : ''}` : 'none' };
    }),
  );
  const canvases = [...document.getElementsByTagName('canvas')].map((c) => {
    const box = c.getBoundingClientRect();
    return { className: classOf(c), width: c.width, height: c.height, shownWidth: Math.round(box.width), shownHeight: Math.round(box.height) };
  });
  const audioNow = audio.describe();
  addSnapshot({ t: seconds(lastSnapshot), why, layers, animations, canvases, clock: clockState(), audio: audioNow });
}

// ----------------------------------------------------------------------------- the browser

/** The graphics as WebGL reports them (a software renderer shows here), from contexts made for this and let go. */
function graphics(): Record<string, unknown> | null {
  const probe = (type: 'webgl' | 'webgl2', attributes?: WebGLContextAttributes) => document.createElement('canvas').getContext(type, attributes) as WebGLRenderingContext | null;
  const lose = (gl: WebGLRenderingContext | null) => gl?.getExtension('WEBGL_lose_context')?.loseContext();
  try {
    const gl = probe('webgl');
    if (!gl) return { webgl: false };
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    const attributes = gl.getContextAttributes();
    const out: Record<string, unknown> = {
      vendor: String(gl.getParameter(info ? info.UNMASKED_VENDOR_WEBGL : gl.VENDOR)),
      renderer: String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)),
      version: String(gl.getParameter(gl.VERSION)),
      shading: String(gl.getParameter(gl.SHADING_LANGUAGE_VERSION)),
      maxTexture: gl.getParameter(gl.MAX_TEXTURE_SIZE),
      maxViewport: [...(gl.getParameter(gl.MAX_VIEWPORT_DIMS) as Int32Array)],
      maxRenderbuffer: gl.getParameter(gl.MAX_RENDERBUFFER_SIZE),
      antialias: attributes?.antialias ?? null,
      extensions: gl.getSupportedExtensions()?.length ?? 0,
    };
    lose(gl);
    // A context refused when the browser would draw it slowly (in software): the graphics card isn't used.
    const fast = probe('webgl', { failIfMajorPerformanceCaveat: true });
    out.hardware = fast !== null;
    lose(fast);
    const gl2 = probe('webgl2');
    out.webgl2 = gl2 !== null;
    lose(gl2);
    return out;
  } catch {
    return null;
  }
}

/** How fine the page's clock is (browsers coarsen it; a privacy setting can make it 100 ms), ms. */
function timerStep(): number {
  let step = Infinity;
  let last = performance.now();
  for (let i = 0; i < 20000 && step > 0.001; i++) {
    const now = performance.now();
    if (now > last) {
      step = Math.min(step, now - last);
      last = now;
    }
  }
  return Number.isFinite(step) ? Math.round(step * 1000) / 1000 : -1;
}

const media = (query: string) => window.matchMedia(query).matches;

function describeBrowser(): Header {
  const nav = navigator as Navigator & {
    deviceMemory?: number;
    oscpu?: string;
    userAgentData?: { brands: { brand: string; version: string }[]; mobile: boolean; platform: string };
    connection?: { effectiveType?: string; rtt?: number; downlink?: number; saveData?: boolean; type?: string };
  };
  const scr = screen as Screen & { isExtended?: boolean };
  const css = (rule: string) => (typeof CSS !== 'undefined' && typeof CSS.supports === 'function' ? CSS.supports(rule) : null);
  return {
    app: {
      host: location.host,
      path: location.pathname,
      mode: import.meta.env.MODE,
      build: [...document.querySelectorAll('script[src], link[rel="stylesheet"]')].map((s) => s.getAttribute('src') ?? s.getAttribute('href')).filter((src) => src?.includes('/assets/')),
      protocol: PROTOCOL_VERSION,
      react: reactVersion,
    },
    browser: {
      userAgent: nav.userAgent,
      userAgentData: nav.userAgentData ? { brands: nav.userAgentData.brands, mobile: nav.userAgentData.mobile, platform: nav.userAgentData.platform } : null,
      platform: nav.platform,
      oscpu: nav.oscpu ?? null,
      vendor: nav.vendor,
      webdriver: nav.webdriver,
      secure: window.isSecureContext,
      crossOriginIsolated: window.crossOriginIsolated,
      timerStepMs: timerStep(),
      entryTypes: typeof PerformanceObserver === 'undefined' ? [] : [...(PerformanceObserver.supportedEntryTypes ?? [])],
      features: {
        getAnimations: typeof document.getAnimations === 'function',
        offscreenCanvas: typeof OffscreenCanvas !== 'undefined',
        webgpu: 'gpu' in navigator,
        backdropFilter: css('backdrop-filter: blur(1px)'),
        maskImage: css('mask-image: none'),
        containment: css('contain: paint'),
        pressure: 'PressureObserver' in window,
        battery: 'getBattery' in navigator,
      },
    },
    device: {
      cores: nav.hardwareConcurrency ?? null,
      memoryGB: nav.deviceMemory ?? null,
      touchPoints: nav.maxTouchPoints,
      network: nav.connection ? { type: nav.connection.type, effectiveType: nav.connection.effectiveType, rtt: nav.connection.rtt, downlink: nav.connection.downlink, saveData: nav.connection.saveData } : null,
    },
    screen: {
      width: scr.width,
      height: scr.height,
      availWidth: scr.availWidth,
      availHeight: scr.availHeight,
      colorDepth: scr.colorDepth,
      pixelDepth: scr.pixelDepth,
      orientation: scr.orientation?.type ?? null,
      extended: scr.isExtended ?? null,
      dpr: window.devicePixelRatio,
      window: { inner: [window.innerWidth, window.innerHeight], outer: [window.outerWidth, window.outerHeight], at: [window.screenX, window.screenY] },
    },
    media: {
      reducedMotion: media('(prefers-reduced-motion: reduce)'),
      reducedTransparency: media('(prefers-reduced-transparency: reduce)'),
      dark: media('(prefers-color-scheme: dark)'),
      forcedColors: media('(forced-colors: active)'),
      contrastMore: media('(prefers-contrast: more)'),
      hdr: media('(dynamic-range: high)'),
      gamut: media('(color-gamut: rec2020)') ? 'rec2020' : media('(color-gamut: p3)') ? 'p3' : 'srgb',
      pointer: media('(pointer: coarse)') ? 'coarse' : media('(pointer: fine)') ? 'fine' : 'none',
      hover: media('(hover: hover)'),
      updateFast: media('(update: fast)'),
    },
    graphics: graphics(),
  };
}

/** What the browser tells only when asked and waited for: the graphics card through WebGPU, storage, battery, the load. */
async function describeLater() {
  type Adapter = { info?: Record<string, unknown>; isFallbackAdapter?: boolean };
  const gpu = (navigator as unknown as { gpu?: { requestAdapter(): Promise<Adapter | null> } }).gpu;
  const nav = navigator as Navigator & {
    getBattery?: () => Promise<{ level: number; charging: boolean }>;
    userAgentData?: { getHighEntropyValues(hints: string[]): Promise<Record<string, unknown>> };
  };
  const extra: Record<string, unknown> = {};
  await Promise.all([
    gpu
      ?.requestAdapter()
      .then((a) => {
        extra.webgpu = a ? { vendor: a.info?.vendor, architecture: a.info?.architecture, device: a.info?.device, description: a.info?.description, fallback: a.isFallbackAdapter ?? a.info?.isFallbackAdapter ?? null } : 'no adapter';
      })
      .catch(() => {}),
    navigator.storage
      ?.estimate()
      .then((e) => {
        extra.storage = { usageMB: Math.round((e.usage ?? 0) / 1e5) / 10, quotaMB: Math.round((e.quota ?? 0) / 1e5) / 10 };
      })
      .catch(() => {}),
    nav
      .getBattery?.()
      .then((b) => {
        extra.battery = { level: b.level, charging: b.charging };
      })
      .catch(() => {}),
    nav.userAgentData
      ?.getHighEntropyValues(['architecture', 'bitness', 'model', 'platformVersion', 'fullVersionList'])
      .then((v) => {
        extra.userAgentHigh = v;
      })
      .catch(() => {}),
  ]);
  // How the page loaded: its timings and what it fetched.
  const load = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming | undefined;
  const resources = performance.getEntriesByType('resource') as PerformanceResourceTiming[];
  extra.load = {
    type: load?.type ?? null,
    domContentLoaded: load ? Math.round(load.domContentLoadedEventEnd) : null,
    loaded: load ? Math.round(load.loadEventEnd) : null,
    protocol: load?.nextHopProtocol ?? null,
    paint: Object.fromEntries(performance.getEntriesByType('paint').map((p) => [p.name, Math.round(p.startTime)])),
    resources: resources.length,
    resourceKB: Math.round(resources.reduce((sum, r) => sum + (r.transferSize ?? 0), 0) / 1024),
    fonts: { count: document.fonts.size, status: document.fonts.status },
  };
  header = { ...header, ...extra };
  if (stored) stored = { ...stored, header };
}

/** The page as the log is written: what else is in it (browser extensions add scripts, styles and elements). */
function pageNow(): Record<string, unknown> {
  const tags = (parent: Element | null) =>
    parent
      ? [...parent.children].map((el) => `${el.tagName.toLowerCase()}${el.id ? '#' + el.id : ''}${classOf(el) ? '.' + classOf(el).split(/\s+/).slice(0, 2).join('.') : ''}`).slice(0, 40)
      : [];
  const hook = (window as Window & { __REACT_DEVTOOLS_GLOBAL_HOOK__?: { renderers?: Map<unknown, unknown> } }).__REACT_DEVTOOLS_GLOBAL_HOOK__;
  const sheets = [...document.styleSheets];
  return {
    scripts: document.scripts.length,
    styleSheets: sheets.length,
    foreignSheets: sheets.filter((s) => s.href && !s.href.startsWith(location.origin)).map((s) => s.href!.slice(0, 120)),
    html: tags(document.documentElement),
    head: tags(document.head),
    body: tags(document.body),
    reactDevTools: hook ? { renderers: hook.renderers?.size ?? null } : false,
    nodes: document.getElementsByTagName('*').length,
    animations: typeof document.getAnimations === 'function' ? document.getAnimations().length : null,
  };
}
