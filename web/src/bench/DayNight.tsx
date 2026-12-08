// The day/night bench (the owner's request, 2026-12-04; web/daynight.html in development, /tools/daynight for admins): a
// planet of each biome at the most the scene can draw (detail 1, three moons, a ringed gas giant, the gate open
// with its event horizon and its light on the ground), its whole day and night in a minute, as the game page
// draws it (animations held to the frame rate limit, 60 by default). Every second it notes the frames drawn, the
// slowest of them, the planet's hour and the sun's height, with the time, to match against the graphics card's
// load that Windows reads meanwhile (scripts/bench/daynight.ps1). The results go to a local collector
// (scripts/bench/collect.mjs) and stay on the page (window.benchResult).
//
// ?biomes=all | forest,taiga   which biomes (all: every one, then the planets given with env=)
// ?seconds=60                  one planet day in this many seconds
// ?weather=clear               the weather throughout (clear by default: day and night alone; '' for the planet's own)
// ?fps=60                      the frame rate limit (0: none)
// ?env=<base64url JSON>&seed=  a planet as it is (its environment and seed), run after the biomes, as `label`
// ?label=froid-3
// ?seeds=141,328099            the worlds of these seeds, as they are, after the biomes
// ?year                        instead of the day: each planet's whole year in ?seconds=, seen every ?step= seconds (2 by
//                              default) at a further moment of it and at another hour of its day, the clock at its real
//                              pace in between: its seasons and its own weather (?weather= to hold one)
// ?ablate=0                    instead of the day: hold each planet at this hour (the clock at its real pace) and
//                              switch each kind of layer off in turn (?hold= seconds each, 12 by default)
// ?planets=/planets.json       a planet list (GET /api/planets's answer), for ?planet= and the game page's address book
// ?planet=6                    that planet of the list, as it is
// ?ui=1                        each planet twice: the bare scene, then the game page (GatePage: the DHD, address book,
//                              chat and player list open, an idle gate), on a store filled here (no server)
// ?gate=closed                 the bare scene's gate idle (open by default: event horizon, light on the land)
// ?matrix=1                    fast: each weather (?weathers=climate, the planet's own; all; or a list) at each moment
//                              (?times=dusk,night,dawn,day), each with ?variants=all,no-glow,no-weather, ?hold= s each
//                              (6 by default), the clock at its real pace
// ?collect=http://127.0.0.1:8765/
import {
  BIOMES,
  biomeColors,
  environmentSchema,
  offsetForHour,
  seededWorld,
  skyClock,
  type Biome,
  type Environment,
  type WeatherKind,
  WEATHERS,
  climate,
  restingGate,
  seasonTurn,
  seededPlanet,
  weatherAt,
  windSpeed,
  yearOf,
  type ChatMessage,
  type PlayerView,
} from '@stargate/shared';
import { useEffect, useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import '../app.css';
import { GatePage } from '../features/GatePage.tsx';
import { EventHorizon } from '../features/gate/EventHorizon.tsx';
import { Gate } from '../features/gate/Gate.tsx';
import { RAISED } from '../lib/gate3d/layout.ts';
import type { GateSky } from '../lib/gate3d/look.ts';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { CompositorContext } from '../features/useGlCanvas.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import { lockAnimations, onBeat, setFrameLimit, takeClockWork } from '../lib/frameClock.ts';
import { LandRenderer } from '../lib/glLand.ts';
import { setSkyPassOff } from '../lib/glSky.ts';
import { setGroundPartOff } from '../lib/glLand.ts';
import { setBloomOff, setLayerOff } from '../lib/glCompositor.ts';
import type { Planet } from '../lib/api.ts';
import { gateLights, type Veil } from '../lib/gateLight.ts';
import { useStore } from '../lib/store.ts';

const q = new URLSearchParams(location.search);
const SECONDS = Number(q.get('seconds') ?? 60);
const YEAR = q.has('year');
const STEP = Math.max(1.6, Number(q.get('step') ?? 2));
const WEATHER = q.get('weather') ?? (YEAR ? '' : 'clear');
const FPS = Number(q.get('fps') ?? 60);
const COLLECT = q.get('collect') ?? 'http://127.0.0.1:8765/';
const SEED = 4242;
const ABLATE = q.get('ablate');
const HOLD = Number(q.get('hold') ?? 12);
const UI = q.has('ui');
const MATRIX = q.has('matrix');
// ?gl: the land and its particles drawn by the graphics card (lib/glLand.ts, the WebGL2 spike).
const GL = q.has('gl');
/** The matrix's variants: the scene as it is, or one suspect switched off. */
const VARIANTS: Record<string, string> = {
  all: '',
  'no-glow': '.scene-glow{display:none!important}',
  'no-weather': '.scene-weather,.scene-particles{display:none!important}',
  'no-stars': '.scene-stars,.scene-twinkle{display:none!important}',
  'no-giant': '.scene-giant{display:none!important}',
};
const GATE_OPEN = q.get('gate') !== 'closed';

/** What the ablation switches off, one at a time (by the scene's class names), between whole runs. */
// A part may also run code while it is off (true) and on again (false): the frame clock letting go of the animations.
type Part = [string, string, ((off: boolean) => void)?];
// The clock's hold on the CSS animations (the bench holds them, as the game does), let go of by a part.
let unlockAnimations: (() => void) | null = null;
const browserRuns = (off: boolean) => {
  if (off) {
    unlockAnimations?.();
    unlockAnimations = null;
  } else unlockAnimations ??= lockAnimations();
};
const PARTS: Part[] = [
  ['all', ''],
  ['animations on the browser (no limit)', '', (off) => setFrameLimit(off ? null : FPS > 0 ? FPS : null)],
  ['browser runs the CSS animations (beat kept)', '', browserRuns],
  ['no gate light on the land', '.scene-cast,.scene-cast-box{display:none!important}', (off) => setGroundPartOff('cast', off)],
  // What of the gate's light costs: its flicker (the event horizon's, set every frame), the pool's mask, the ground's
  // clip, the mount drawn again in its light, the glow in the air over the gate.
  ['gate light: flicker held', '.scene-cast-box{opacity:0.6!important}'],
  ['gate light: no pool mask', '.scene-cast-box>.scene-layer{mask-image:none!important;-webkit-mask-image:none!important}'],
  ['gate light: no ground clip', '.scene-cast-box .scene-layer{clip-path:none!important}'],
  ['gate light: no mount in it', '.scene-cast-box svg{display:none!important}'],
  ['gate light: none in the air', '.scene-air-glow{display:none!important}', (off) => setLayerOff('scene-glows', off)],
  ['no event horizon', '.designer-gate canvas{display:none!important}', (off) => setLayerOff('gate-horizon', off)],
  ['no gate (drawn by the card)', '', (off) => setLayerOff('scene-gate-gl', off)],
  ['no bloom', '', setBloomOff],
  ['no glows (lava, pulses)', '.scene-glow{display:none!important}'],
  // The sky's parts: their SVG and CSS layers, or their passes on the graphics card (lib/glSky.ts).
  ['no stars', '.scene-stars,.scene-twinkle{display:none!important}', (off) => setSkyPassOff('stars', off)],
  ['stars: no twinkle', '.scene-twinkle{display:none!important}'],
  ['stars: still (no turning)', '.scene-stars{animation:none!important}'],
  ['stars: no dim ones', '.scene-stars>:first-child{display:none!important}'],
  ['no sun', '.scene-sun{display:none!important}', (off) => setSkyPassOff('sun', off)],
  ['giant: no blend', '.scene-giant{mix-blend-mode:normal!important}'],
  ['no gas giant', '.scene-giant{display:none!important}', (off) => setSkyPassOff('giant', off)],
  ['no moons', '.scene-moons{display:none!important}', (off) => setSkyPassOff('moons', off)],
  ['no other lights (planets, companions)', '.scene-lights{display:none!important}', (off) => setSkyPassOff('lights', off)],
  ['no sky (its gradient and aureoles)', '', (off) => setSkyPassOff('sky', off)],
  ['no aurora', '', (off) => setLayerOff('scene-aurora-gl', off)],
  ['no clouds', '', (off) => setLayerOff('scene-decks-gl', off)],
  ['no clouds among the mountains', '', (off) => setGroundPartOff('among', off)],
  [
    'no weather',
    '.scene-weather{display:none!important}',
    (off) => {
      setGroundPartOff('weather', off);
      setGroundPartOff('drops', off);
    },
  ],
  ['nothing falling (rain, snow, hail)', '', (off) => setGroundPartOff('drops', off)],
  ['no water on the ground', '', (off) => setGroundPartOff('water', off)],
  ['no snow or hail lying', '', (off) => setGroundPartOff('lying', off)],
  ['plants still in the wind', '', (off) => setGroundPartOff('sway', off)],
  ['no particles', '.scene-particles{display:none!important}', (off) => setGroundPartOff('particles', off)],
  ['no smoke and steam', '', (off) => setGroundPartOff('plumes', off)],
  ['no blend modes', '.planet-scene *{mix-blend-mode:normal!important}'],
  ['all again', ''],
  ['nothing moves', '*{animation:none!important}.designer-gate canvas{display:none!important}', (off) => setLayerOff('gate-horizon', off)],
];

/** The game page's parts, one at a time. */
const UI_PARTS: Part[] = [
  ['all', ''],
  ['no DHD', '.dhd{display:none!important}', (off) => setLayerOff('dhdDrawing', off)],
  ['no address book', '.addressBook{display:none!important}'],
  ['no chat', '.chat{display:none!important}'],
  ['no player list', '.userInfos{display:none!important}'],
  ['no menu', '.menuContainer{display:none!important}'],
  ['no panels at all', '.dhd,.addressBook,.chat,.userInfos,.menuContainer,.volumeControl{display:none!important}', (off) => setLayerOff('dhdDrawing', off)],
  ['no landscape (UI only)', '.planet-scene{display:none!important}'],
  ['no native controls (own look, own scrollbars)', '*{appearance:none!important;scrollbar-color:#666 #222!important}'],
  ['no menu icons', '.menuContainer img,.menuContainer svg{display:none!important}'],
  ['no particles (scene)', '.scene-particles{display:none!important}'],
  ['still pulses', '.scene-pulse{animation:none!important}'],
  ['still particles', '.scene-p{animation:none!important}'],
  ['still pulses and particles', '.scene-pulse,.scene-p{animation:none!important}'],
  ['browser runs the CSS animations (beat kept)', '', browserRuns],
  ['starless: all', '.scene-stars,.scene-twinkle{display:none!important}'],
  ['starless: browser runs the CSS animations', '.scene-stars,.scene-twinkle{display:none!important}', browserRuns],
  ['starless: still particles', '.scene-stars,.scene-twinkle{display:none!important}.scene-p{animation:none!important}'],
  ['starless: still pulses', '.scene-stars,.scene-twinkle{display:none!important}.scene-pulse{animation:none!important}'],
  ['starless: still pulses and particles', '.scene-stars,.scene-twinkle{display:none!important}.scene-pulse,.scene-p{animation:none!important}'],
  ['no CSS animation (canvases on)', '*{animation:none!important}'],
  ['no canvas (animations on)', 'canvas{display:none!important}'],
  ['nothing moves', '*{animation:none!important}.designer-gate canvas{display:none!important}'],
  ['all again', ''],
];

// The planet's clock runs fast: the scene reads Date.now() (lib/store.ts serverNow), and nothing else here
// depends on it running at its real pace (animations follow the page's own timeline).
const realNow = Date.now.bind(Date);
let clock = { real: realNow(), virtual: realNow(), speed: 1 };
Date.now = () => clock.virtual + (realNow() - clock.real) * clock.speed;
const setClock = (virtual: number, speed: number) => {
  clock = { real: realNow(), virtual, speed };
};

type Run = { label: string; seed: number; env: Environment; page: 'scene' | 'game'; planet?: Planet };

/** A planet of this biome at its fullest: its own air, star and day, detail 1, three moons, a ringed giant. */
function fullest(biome: Biome): Run {
  const env: Environment = {
    biome,
    detail: 1,
    mount: 'ramp',
    ...seededWorld(SEED, biome),
    moons: 3,
    world: 'chosen',
    giant: { kind: 'saturnian', size: 300 },
  };
  return { label: biome, seed: SEED, env, page: 'scene' };
}

/** The game page's world, as a player standing on the planet sees it: a few players, a chat going, panels open. */
function fillStore(run: Run, list: Planet[]) {
  const planet: Planet = {
    ...(run.planet ?? { id: 999, name: run.label, address: 'BCDEFG', poo: 19, dialMode: 'dhd', hasIris: false, alarm: false, environmentChosen: true, privateIris: false, lore: null, gone: false, hidden: false, about: null, goneWhy: null }),
    seed: run.seed,
    colors: run.planet?.colors ?? { ...biomeColors(run.env, run.seed), sky: '#87ceeb' },
    environment: run.env,
  };
  const planets = [...list.filter((p) => p.id !== planet.id), planet];
  const names = ['Hammond', 'Carter', 'Teal', 'Daniel', 'Vala', 'Mitchell', 'Landry', 'Guest4821'];
  const players: PlayerView[] = names.map((name, i) => ({ id: `p${i}`, name, role: i === 0 ? 'admin' : i === 7 ? 'guest' : 'user', planetId: i < 3 ? planet.id : 1 }));
  const chat: ChatMessage[] = Array.from({ length: 40 }, (_, i) => ({
    id: i,
    at: new Date(realNow() - (40 - i) * 60_000).toISOString(),
    kind: i % 7 === 0 ? 'info' : 'message',
    channel: i % 3 === 0 ? planet.id : 'global',
    author: i % 7 === 0 ? null : { name: names[i % names.length]!, role: 'user' },
    text: i % 7 === 0 ? `${names[i % names.length]} joined ${planet.name}` : 'Chevron seven locked. Anyone dialing tonight? The sky here is something else.',
  }));
  useStore.setState((s) => ({
    planets,
    me: null,
    world: {
      ...s.world,
      connection: 'online',
      you: { id: 'bench', name: 'Guest1234', role: 'guest', planetId: planet.id, userId: null },
      planetId: planet.id,
      gate: restingGate({ id: planet.id, address: planet.address, poo: planet.poo, dialMode: planet.dialMode, hasIris: planet.hasIris }),
      players,
      chat,
      clockOffset: 0,
      arrivals: 2,
    },
    ui: { ...s.ui, panels: { chat: true, users: true, planet: false, system: false, galaxy: false, settings: false }, dhdOpen: true },
  }));
}

/** The planets the runs come from: each biome at its fullest, then a planet given whole, then one of the list. */
function runs(list: Planet[]): Run[] {
  const asked = q.get('biomes') ?? 'all';
  const out: Run[] = asked === 'none' ? [] : (asked === 'all' ? [...BIOMES] : (asked.split(',') as Biome[])).map(fullest);
  const given = q.get('env');
  if (given) {
    const env = environmentSchema.parse(JSON.parse(atob(given.replace(/-/g, '+').replace(/_/g, '/'))));
    out.push({ label: q.get('label') ?? 'planet', seed: Number(q.get('seed') ?? SEED), env, page: 'scene' });
  }
  for (const seed of (q.get('seeds') ?? '').split(',').filter(Boolean).map(Number)) {
    const env = seededPlanet(seed);
    out.push({ label: `${env.biome} ${seed}`, seed, env, page: 'scene' });
  }
  const id = q.get('planet');
  const listed = id === null ? undefined : list.find((p) => p.id === Number(id));
  if (listed) out.push({ label: listed.name, seed: listed.seed, env: listed.environment, page: 'scene', planet: listed });
  // With ?ui: each once more, as the game page draws it (its panels open).
  return UI ? out.flatMap((r) => [{ ...r, label: `${r.label} (scene)` }, { ...r, label: `${r.label} (game page)`, page: 'game' as const }]) : out;
}

/** The planet's hour at a moment of its day: noon, midnight, or the sun 2° below the horizon at dusk or dawn. */
function hourOf(run: Run, time: string, now: number): number {
  if (time === 'day') return 12;
  if (time === 'night') return 0;
  const at = (h: number) => skyClock({ ...run.env, day: { ...run.env.day, offset: offsetForHour(run.env.day.minutes, h, now) } }, run.seed, now).sun.altitude;
  const evening = time === 'dusk';
  for (let h = evening ? 12 : 0; evening ? h < 24 : h < 12; h += 0.05) if (evening ? at(h) <= -2 : at(h) >= -2) return h;
  return evening ? 18 : 6;
}

/**
 * A moment of a planet's year, for the year's bench: the `n`th of `steps` from `first`, moved on within its day to
 * another hour each time (their fractions of a day spread evenly), where its year is long enough for that.
 */
function yearMoment(run: Run, first: number, n: number, steps: number): number {
  const step = (yearOf(run.env, run.seed).hours * 3_600_000) / steps;
  const day = run.env.day.minutes * 60_000;
  const at = first + n * step;
  if (day > step) return at;
  const ahead = (n * 0.618034 - skyClock(run.env, run.seed, at).hour / 24) % 1;
  return at + (ahead < 0 ? ahead + 1 : ahead) * day;
}

/** The slowest frame (ms) of the next `ms`: what a jump of the clock costs (the land made again as a season turns). */
function slowest(ms: number): Promise<number> {
  return new Promise((done) => {
    const start = performance.now();
    let last = start;
    let worst = 0;
    const step = () => {
      const t = performance.now();
      worst = Math.max(worst, t - last);
      last = t;
      // Not an animation: the slowest frame's timer.
      if (t - start < ms) requestAnimationFrame(step);
      else done(Math.round(worst));
    };
    // Not an animation: the slowest frame's timer.
    requestAnimationFrame(step);
  });
}

type Sample = { t: number; hour: number; sun: number; fps: number; beats: number; p95: number; worst: number; main: number; counter: string; clock?: Record<string, number> };

/** Frames drawn (and the game clock's beats) every second for `ms`, with the planet's hour and the sun's height. */
function sample(run: Run, ms: number): Promise<Sample[]> {
  return new Promise((done) => {
    const out: Sample[] = [];
    let gaps: number[] = [];
    let beats = 0;
    const offBeat = onBeat(() => {
      beats++;
    }, 'bench');
    const start = performance.now();
    let last = start;
    let windowStart = start;
    // What each frame costs on the page's thread (as the session log measures it): from the frame's start until a
    // message posted in it runs, after its style, layout and painting.
    let mains: number[] = [];
    let frameStart = 0;
    const channel = new MessageChannel();
    channel.port1.onmessage = () => mains.push(performance.now() - frameStart);
    // Not an animation: measures how often the browser draws (the bench's frame counter).
    let id = requestAnimationFrame(function step(t) {
      gaps.push(t - last);
      last = t;
      frameStart = t;
      channel.port2.postMessage(0);
      if (t - windowStart >= 1000) {
        const sorted = [...gaps].sort((a, b) => a - b);
        const sky = skyClock(run.env, run.seed, Date.now());
        out.push({
          t: realNow(),
          hour: Math.round(sky.hour * 10) / 10,
          sun: Math.round(sky.sun.altitude),
          fps: Math.round((gaps.length * 1000) / (t - windowStart)),
          beats: Math.round((beats * 1000) / (t - windowStart)),
          p95: Math.round(sorted[Math.floor(sorted.length * 0.95)] ?? 0),
          worst: Math.round(sorted[sorted.length - 1] ?? 0),
          main: Math.round((mains.reduce((a, b) => a + b, 0) / Math.max(1, mains.length)) * 10) / 10,
          // What the scene's frame rate counter shows.
          counter: document.querySelector('.scene-fps')?.textContent ?? '',
          // The game clock's work this second, ms: moving the animations, and each beat's own by name.
          clock: (() => {
            const w = takeClockWork();
            const b = { builds: LandRenderer.builds.count, buildMs: Math.round(LandRenderer.builds.ms) };
            LandRenderer.builds = { count: 0, ms: 0 };
            return { hold: w.hold, ...w.by, ...(GL ? b : {}) };
          })(),
        });
        gaps = [];
        mains = [];
        beats = 0;
        windowStart = t;
      }
      // Not an animation: the frame counter's next frame.
      if (t - start < ms) id = requestAnimationFrame(step);
      else {
        offBeat();
        done(out);
      }
    });
    void id;
  });
}

function Bench() {
  const [run, setRun] = useState<Run | null>(null);
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  const [sky, setSky] = useState<GateSky | null>(null);
  // The scene's canvas, the gate (and the open gate's event horizon) drawn in it too, as on the game page.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  const [status, setStatus] = useState('starting');
  const [weather, setWeather] = useState<WeatherKind | undefined>(WEATHER ? (WEATHER as WeatherKind) : undefined);

  useEffect(() => {
    setFrameLimit(FPS > 0 ? FPS : null);
    unlockAnimations = lockAnimations();
    const unlock = () => {
      unlockAnimations?.();
      unlockAnimations = null;
    };
    void (async () => {
      const url = q.get('planets');
      const list: Planet[] = url ? ((await fetch(url).then((r) => r.json())) as { planets: Planet[] }).planets : [];
      const all = runs(list);
      const result: Record<string, unknown> = {
        ua: navigator.userAgent,
        size: `${innerWidth}x${innerHeight}@${devicePixelRatio}`,
        seconds: SECONDS,
        weather: WEATHER || 'own',
        fps: FPS,
        gate: GATE_OPEN ? 'open' : 'closed',
        land: GL ? 'webgl2' : 'svg',
        runs: [] as unknown[],
      };
      // (Sheets made by code: the site's CSP refuses <style> elements.)
      const style = new CSSStyleSheet();
      // ?hide=far,hills,details,particles,textures,mist (or land: all of it): parts of the land left out for the whole
      // run (to find what costs).
      const hidden = new CSSStyleSheet();
      const HIDE: Record<string, string> = { far: '.scene-far{display:none!important}', hills: '.scene-hills{display:none!important}', textures: 'path[style*="-tex-"]{display:none!important}', mist: 'path[style*="-fade-"]{display:none!important}', details: '.scene-details{display:none!important}', particles: '.scene-particles{display:none!important}' };
      HIDE.land = `${HIDE.far}${HIDE.hills}${HIDE.details}${HIDE.particles}`;
      hidden.replaceSync((q.get('hide') ?? '').split(',').map((h) => HIDE[h] ?? '').join(''));
      // With the graphics card, the same parts left out of its canvas (lib/glLand.ts).
      const GL_HIDE: Record<string, ('far' | 'hills' | 'near' | 'particles')[]> = { far: ['far'], hills: ['hills'], details: ['near'], particles: ['particles'], land: ['far', 'hills', 'near', 'particles'] };
      for (const h of (q.get('hide') ?? '').split(',')) for (const part of GL_HIDE[h] ?? []) setGroundPartOff(part, true);
      document.adoptedStyleSheets.push(style, hidden);
      for (let i = 0; i < all.length; i++) {
        const base = all[i]!;
        const dayMs = base.env.day.minutes * 60_000;
        // Held at the ablation's hour, or noon first: the day, the dusk, the night, the dawn, and back to noon.
        const start = Date.now();
        const run = { ...base, env: { ...base.env, day: { ...base.env.day, offset: offsetForHour(base.env.day.minutes, ABLATE === null ? 12 : Number(ABLATE), start) } } };
        if (run.page === 'game') fillStore(run, list);
        setRun(run);
        if (MATRIX) {
          const asked = q.get('weathers') ?? 'climate';
          const weathers = (asked === 'climate' ? Object.keys(climate(run.env)) : asked === 'all' ? [...WEATHERS] : asked.split(',')) as WeatherKind[];
          const times = (q.get('times') ?? 'dusk,night,dawn,day').split(',');
          const variants = (q.get('variants') ?? 'all,no-glow,no-weather').split(',');
          const hold = Number(q.get('hold') ?? 6);
          const cells: unknown[] = [];
          setClock(Date.now(), 1);
          for (const w of weathers) {
            for (const time of times) {
              const now = Date.now();
              const hour = hourOf(run, time, now);
              const at = { ...run, env: { ...run.env, day: { ...run.env.day, offset: offsetForHour(run.env.day.minutes, hour, now) } } };
              setRun(at);
              setWeather(w);
              for (const v of variants) {
                style.replaceSync(VARIANTS[v] ?? '');
                setStatus(`${run.label}: ${w}, ${time}, ${v}`);
                await new Promise((r) => setTimeout(r, 1500));
                cells.push({ weather: w, time, variant: v, hour: Math.round(hour * 10) / 10, samples: await sample(at, hold * 1000) });
              }
            }
          }
          style.replaceSync('');
          (result.runs as unknown[]).push({ label: run.label, biome: run.env.biome, cells });
          document.title = `${i + 1}/${all.length} ${run.label}`;
          continue;
        }
        if (YEAR) {
          const steps = Math.max(4, Math.round(SECONDS / STEP));
          const samples: unknown[] = [];
          setClock(start, 1);
          setStatus(`${run.label}: warming up`);
          await new Promise((r) => setTimeout(r, 4000));
          for (let n = 0; n < steps; n++) {
            const at = yearMoment(run, start, n, steps);
            setClock(at, 1);
            const turn = seasonTurn(run.env, run.seed, at);
            const w = weatherAt(run.env, run.seed, at, WEATHER ? (WEATHER as WeatherKind) : undefined);
            const now = { part: Math.round((1000 * n) / steps) / 1000, season: turn.share > 0 ? `${turn.from} to ${turn.to}` : (turn.from ?? 'none'), weather: w.kind, wind: Math.round(windSpeed(w.wind, w.power)) };
            setStatus(`${run.label}: ${now.season}, ${now.weather}, ${now.wind} m/s`);
            const jump = await slowest(500);
            samples.push(...(await sample(run, (STEP - 0.5) * 1000)).map((s) => ({ ...s, ...now, jump })));
          }
          (result.runs as unknown[]).push({ label: run.label, biome: run.env.biome, yearHours: yearOf(run.env, run.seed).hours, power: weatherAt(run.env, run.seed, start).power, year: samples });
          document.title = `${i + 1}/${all.length} ${run.label}`;
          continue;
        }
        if (ABLATE !== null) {
          setClock(start, 1);
          const parts: unknown[] = [];
          // ?only=stars,giant: the parts whose name holds one of these, with 'all' first.
          const only = q.get('only')?.split(',');
          const chosen = (run.page === 'game' ? UI_PARTS : PARTS).filter(([name], i) => !only || i === 0 || only.some((o) => name.includes(o)));
          for (const [name, css, code] of chosen) {
            style.replaceSync(css);
            code?.(true);
            setStatus(`${run.label}: ${name}`);
            await new Promise((r) => setTimeout(r, 2500));
            parts.push({ name, samples: await sample(run, HOLD * 1000) });
            code?.(false);
          }
          style.replaceSync('');
          (result.runs as unknown[]).push({ label: run.label, biome: run.env.biome, hour: Number(ABLATE), parts });
        } else {
          setClock(start, 0);
          setStatus(`${run.label}: warming up`);
          await new Promise((r) => setTimeout(r, 3000));
          setClock(start, dayMs / (SECONDS * 1000));
          setStatus(`${run.label}: a day in ${SECONDS} s`);
          const samples = await sample(run, SECONDS * 1000);
          (result.runs as unknown[]).push({ label: run.label, biome: run.env.biome, dayMinutes: run.env.day.minutes, latitude: run.env.day.latitude, samples });
        }
        document.title = `${i + 1}/${all.length} ${run.label}`;
      }
      (window as unknown as { benchResult: unknown }).benchResult = result;
      setStatus('done');
      document.title = 'DONE';
      void fetch(COLLECT, { method: 'POST', mode: 'no-cors', body: JSON.stringify(result) }).catch(() => undefined);
    })();
    return unlock;
  }, []);

  // The planet as the game holds it: the same object from one render to the next (a new one each time the light
  // changed rebuilt the whole scene: the page re-renders on each change of light, onLight below).
  const planet = useMemo(() => (run ? { seed: run.seed, colors: run.planet?.colors ?? { ...biomeColors(run.env, run.seed), sky: '#87ceeb' }, alarm: false, environment: run.env } : null), [run]);
  const tag = <p style={{ position: 'fixed', right: 8, bottom: 4, margin: 0, color: '#fff', font: '12px monospace', textShadow: '0 0 3px #000', zIndex: 99 }}>{status}</p>;
  if (!run) return tag;
  if (run.page === 'game') {
    return (
      <>
        <GatePage key={run.label} />
        {tag}
      </>
    );
  }
  // As the gate page: the gate 650 px wide, centred, near the top.
  const size = innerWidth < 800 ? innerWidth : 650;
  const gate = { cx: innerWidth / 2, top: Math.round(innerHeight * 0.06), size };
  return (
    <>
      <PlanetScene
        key={run.label}
        planet={planet!}
        environment={run.env}
        gate={GL ? { ...gate, raised: RAISED } : gate}
        onGateSky={setSky}
        gl={GL}
        onLight={(l, v) => {
          setLight(l);
          setVeil(v);
        }}
        lights={GATE_OPEN ? gateLights(7, true, true) : gateLights(0, false, false)}
        {...(weather ? { weather } : {})}
        onCompositor={setCompositor}
      />
      <div className="designer-gate" data-gl-z="2" style={{ position: 'absolute', left: gate.cx - size / 2, top: gate.top, width: size, height: size }}>
        <CompositorContext.Provider value={compositor}>
        {GATE_OPEN && (
          <EventHorizon
            veil={veil ? { color: veil.color, amount: veil.amount * 0.55 } : null}
            size={size}
            // ?nometer, ?hzres=1, ?hzpower=default: the event horizon without its light meter, at another resolution,
            // with another power preference (to find what it costs).
            measure={!q.has('nometer')}
            {...(q.get('hzres') ? { resolution: Number(q.get('hzres')) } : {})}
            {...(q.get('hzpower') ? { power: q.get('hzpower') as WebGLPowerPreference } : {})}
          />
        )}
        <div style={{ position: 'absolute', left: 0, top: 0 }}>
          <Gate ours={GL} size={size} light={q.has('nogatelight') ? null : light} veil={q.has('nogatelight') ? null : veil} sky={sky} footing={run.env.mount} />
        </div>
        </CompositorContext.Provider>
      </div>
      {tag}
    </>
  );
}

createRoot(document.getElementById('root')!).render(<Bench />);
