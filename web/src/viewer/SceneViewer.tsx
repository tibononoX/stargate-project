// The scene viewer, at /viewer (linked from nowhere: for those who have the link; its own chunk): a planet's
// landscape and gate under conditions picked by hand: the biome and its look or season, the hour and day, the
// weather (its kind, and any of its and its clouds' numbers by hand: WeatherEditor.tsx), the puddles (the puddle tool: how full, a flood, the rain on them), the air, the star, the moons, the gas
// giant (its kind, size, place, tilt, colour, storm and rings, as the full planet editor offers them), the gate open
// or shut, the screen, and what draws it (the graphics card, as in the game, or the browser); its soundscape, under the
// game's master volume (its slider over the top of the scene, as on the gate page) with a mixer (lib/ambience/, docs/SOUND_PLAN.md: where each phase of the
// sound is heard). Starts from any planet
// (or any seed); the choices are kept in this browser. Not indexed by search engines. Its star system and world
// are the world panel's (features/world/WorldPanel.tsx), the game's planet editor's too: one panel for both.
import {
  GIANT_LABELS,
  RING_MATERIALS,
  WEATHERS,
  WEATHER_LABELS,
  biomeColors,
  environmentSchema,
  groundWetness,
  OLD_DEFAULT,
  planetEnvironment,
  planetGiant,
  SETTLING,
  seasonalTemperature,
  skyClock,
  starSystem,
  tearsWater,
  weatherAt,
  withinLimits,
  type Environment,
  type GiantKind,
  type RingMaterial,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { GateArt } from '../features/gate/GateArt.tsx';
import { Group, Pick, SeedRow, Slider } from '../features/world/controls.tsx';
import { WorldPanel } from '../features/world/WorldPanel.tsx';
import { StarMap } from '../features/StarMap.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { AmbienceMixer } from '../features/AmbienceMixer.tsx';
import { useViewerAmbience } from '../features/useAmbience.ts';
import { CompositorContext, webgl2Available } from '../features/useGlCanvas.ts';
import type { Compositor } from '../lib/glCompositor.ts';
import { useStore } from '../lib/store.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';
import { rangeFill } from '../features/rangeFill.ts';
import { api, type Planet } from '../lib/api.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { FLOOD_COVER, puddleCapacity, puddleStanding } from '../lib/puddles.ts';
import { worldOf } from '../lib/planetDetails.ts';
import { planetClock } from '../lib/state.ts';
import { amongOf, humidityAt } from '../lib/among.ts';
import { decksOf } from '../lib/skyDecks.ts';
import { tweakAmong, tweakDecks, tweakGround, tweakWeather, validTweaks, type WeatherTweaks } from '../lib/weatherTweaks.ts';
import { WeatherEditor } from './WeatherEditor.tsx';
import {
  GIANT_KINDS, GIANT_SIZE, changedControls, withGiant, controlValues, decodeShort, decodeView, earthOrNot, encodeShort, giantFor, hourAndDay, presetName, readPresets, savePreset, timeAt,
  type GiantChoice, type Preset, type RingsChoice, type ShortView, type Water,
} from './conditions.ts';
import './viewer.css';

const STORE = 'stargate-scene-viewer';
/** The presets saved in this browser: named sets of the viewer's choices. */
const PRESETS = 'stargate-scene-viewer-presets';

const FRAMES = {
  'Desktop 1920 × 1080': [1920, 1080],
  'Laptop 1366 × 768': [1366, 768],
  'Tablet 1024 × 768': [1024, 768],
  'Phone 390 × 844': [390, 844],
} as const;
type FrameName = keyof typeof FRAMES;

type Settings = {
  planetId: number | null;
  seed: number;
  env: Environment | null;
  hour: number;
  days: number;
  /** A moment shared by link (server time): shown exactly until the hour or day is moved. */
  at: number | null;
  live: boolean;
  weather: WeatherKind | '';
  giant: GiantChoice;
  open: boolean;
  chevrons: number;
  frame: FrameName;
  /** The puddle tool: set by hand (`on`), else the weather's own. */
  water: Water & { on: boolean };
  /** Drawn by the graphics card (WebGL2, as in the game) or by the browser (SVG); null: as the player's own setting. */
  gl: boolean | null;
  /** The aurora: '' the planet's own (if it has one, by the server's time), or none, a quiet one, a storm (any planet). */
  aurora?: '' | 'none' | 'quiet' | 'storm' | 'breakup';
  /** The preset last saved or loaded (what the highlighted controls differ from); null: none, the planet's own. */
  preset?: string | null;
  /** The world kept to what it can be (shared limits.ts): on unless unticked. */
  possible?: boolean;
  /** What the stage shows: the planet (its landscape and gate) or its star system's map, in 3D. */
  view?: 'planet' | 'system';
  /** Its soundscape playing (off unless ticked). */
  sound?: boolean;
  /** The weather set by hand (the weather editor: lib/weatherTweaks.ts), over the weather picked or the planet's own. */
  tweaks?: WeatherTweaks;
};

/** The choices a preset keeps (all of them but which preset is open). */
const choices = ({ preset: _, ...rest }: Settings): Settings => rest;

/** Whether stored choices are ones the viewer can show (a preset from this browser's storage, which anything can write). */
function validSettings(v: unknown): v is Settings {
  const x = v as Partial<Settings> | null;
  if (!x || typeof x !== 'object') return false;
  if (typeof x.seed !== 'number' || !(x.seed >= 1) || (x.planetId !== null && typeof x.planetId !== 'number')) return false;
  if (typeof x.frame !== 'string' || !(x.frame in FRAMES) || !x.giant || typeof x.giant !== 'object' || !x.water || typeof x.water !== 'object') return false;
  if (!validTweaks(x.tweaks)) return false;
  return x.env === null || environmentSchema.safeParse(x.env).success;
}

function loadPresets(): Preset<Settings>[] {
  try {
    return readPresets(localStorage.getItem(PRESETS), validSettings).map((p) => ({ ...p, settings: { ...DEFAULTS, ...p.settings, water: { ...DEFAULTS.water, ...p.settings.water } } }));
  } catch {
    return [];
  }
}

const DEFAULTS: Settings = {
  planetId: null,
  seed: 1234,
  env: null,
  hour: 21,
  days: 0,
  at: null,
  live: true,
  weather: '',
  giant: { mode: 'seed' },
  open: false,
  chevrons: 0,
  frame: 'Desktop 1920 × 1080',
  water: { on: false, puddles: 0.6, flood: 0, rain: 0.5 },
  gl: null,
  aurora: '',
  possible: true,
  view: 'planet',
};

/**
 * A view shared by link, if the page was opened from one: it wins over what was kept. Short links
 * (`/viewer#1_...`), and the first, longer ones (`/viewer#v=...`).
 */
function fromLink(): Settings | null {
  const hash = location.hash.slice(1);
  const long = /^v=([A-Za-z0-9_-]+)$/.exec(hash);
  const view: ShortView | null = long ? decodeView(long[1]!) : /^[0-9a-z_.-]+$/.test(hash) ? decodeShort(hash, Object.keys(FRAMES)) : null;
  if (!view) return null;
  // Opened, the link's part goes from the address bar (edits are kept as usual from then on).
  history.replaceState(null, '', location.pathname);
  return {
    planetId: view.planetId,
    seed: view.seed,
    env: view.env,
    hour: 12,
    days: 0,
    at: view.at,
    live: false,
    weather: view.weather as WeatherKind | '',
    giant: view.giant,
    open: view.open,
    chevrons: view.chevrons,
    frame: view.frame in FRAMES ? (view.frame as FrameName) : DEFAULTS.frame,
    water: view.water ? { on: true, ...view.water } : DEFAULTS.water,
    gl: null,
    ...(view.tweaks ? { tweaks: view.tweaks } : {}),
  };
}

function load(): Settings {
  const shared = fromLink();
  if (shared) return shared;
  try {
    const kept = JSON.parse(localStorage.getItem(STORE) ?? '{}') as Partial<Settings>;
    return { ...DEFAULTS, ...kept, water: { ...DEFAULTS.water, ...kept.water }, tweaks: validTweaks(kept.tweaks) ? kept.tweaks : undefined };
  } catch {
    return DEFAULTS;
  }
}

export function SceneViewer() {
  const [s, setS] = useState<Settings>(load);
  // What draws the scene: the viewer's choice, else the player's own setting (Settings > Display), as the game does.
  const playerCard = useStore((st) => st.settings.graphicsCard);
  // The experimental character, as the player's own setting (Settings > Experimental).
  const character = useStore((st) => st.settings.character);
  // The game's master volume (Settings > Sound): its sound here plays under it, as it does in the game.
  const volume = useStore((st) => st.settings.volume);
  const setSettings = useStore((st) => st.setSettings);
  const card = s.gl ?? playerCard;
  const cardHere = useMemo(() => webgl2Available(), []);
  const [planets, setPlanets] = useState<Planet[]>([]);
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // What the gate art draws lit (its own report): the halos and the light on the ground follow it.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
  // The scene's canvas, the gate drawn in it too, when the graphics card draws the scene.
  const [compositor, setCompositor] = useState<Compositor | null>(null);
  const [, tick] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const [fit, setFit] = useState({ w: 1000, h: 600 });
  const set = (patch: Partial<Settings>) => setS((old) => ({ ...old, ...patch }));
  const [presets, setPresets] = useState<Preset<Settings>[]>(loadPresets);
  const active = presets.find((p) => p.name === s.preset) ?? null;
  const [presetText, setPresetText] = useState(s.preset ?? '');
  const keepPresets = (list: Preset<Settings>[]) => {
    setPresets(list);
    localStorage.setItem(PRESETS, JSON.stringify(list));
  };

  useEffect(() => localStorage.setItem(STORE, JSON.stringify(s)), [s]);
  // Kept out of search engines, and titled while it is open.
  useEffect(() => {
    const meta = document.createElement('meta');
    meta.name = 'robots';
    meta.content = 'noindex';
    document.head.append(meta);
    const title = document.title;
    document.title = 'Stargate: scene viewer';
    return () => {
      meta.remove();
      document.title = title;
    };
  }, []);
  useEffect(() => {
    api.planets().then(setPlanets, () => setPlanets([]));
  }, []);
  // Live time: the scene follows the clock (a render a second is enough for the controls' readouts).
  useEffect(() => {
    if (!s.live) return;
    const t = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(t);
  }, [s.live]);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const measure = () => setFit({ w: el.clientWidth, h: el.clientHeight });
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const planet = planets.find((p) => p.id === s.planetId) ?? null;
  const seed = planet ? planet.seed : s.seed;
  const base = useMemo(
    // (Earth's is the real one.)
    () => (planet ? worldOf(planet).env : planetEnvironment({ seed: s.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [planet, s.seed],
  );
  const env = s.env ?? base;
  // What the highlighted controls differ from: the preset saved or loaded last, else the planet's own as the viewer opens it.
  const saved: Settings = active ? active.settings : { ...DEFAULTS, planetId: s.planetId, seed: s.seed };
  const savedPlanet = planets.find((p) => p.id === saved.planetId) ?? null;
  const savedEnv = useMemo(
    () =>
      saved.env ??
      (savedPlanet ? worldOf(savedPlanet).env : planetEnvironment({ seed: saved.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [saved.env, saved.seed, savedPlanet],
  );
  // The same object while nothing it comes from changes: the scene is built again whenever its colours change (with
  // Live on, a new object each second rebuilt the whole scene each second).
  const colors = useMemo(() => (planet && !planet.alarm ? planet.colors : { ...biomeColors(env, seed), sky: planet?.colors.sky ?? '#87ceeb' }), [planet, env, seed]);
  // Kept to what such a world can be (shared limits.ts), unless unticked: what is changed brings the rest within
  // (the world panel's, features/world/WorldPanel.tsx).
  const possible = s.possible ?? true;
  // The world with the giant chosen here in it (conditions.ts withGiant): the system the map and the facts show is
  // the sky's, the gate's world a moon of the giant drawn.
  const systemEnv = useMemo(() => withGiant(env, s.giant), [env, s.giant]);
  // A shared moment, exactly; else the hour and day picked (the sliders show the shared one).
  const picked = s.at !== null ? hourAndDay(env, s.at) : { hour: s.hour, days: s.days };
  const time = s.live ? undefined : (s.at ?? timeAt(env, s.hour, s.days));
  // Its soundscape, under the same conditions as the picture (its weather set by hand too).
  useViewerAmbience({ on: s.sound === true, env, seed, ...(s.weather ? { weather: s.weather } : {}), ...(time === undefined ? {} : { time }), ...(s.tweaks ? { tweaks: s.tweaks } : {}) });
  const savedPicked = saved.at !== null ? hourAndDay(savedEnv, saved.at) : { hour: saved.hour, days: saved.days };
  const changes = changedControls(controlValues(s, env, picked), controlValues(saved, savedEnv, savedPicked));
  /** Whether any of these controls differs from the saved preset (a section's title shows it). */
  const ch = (...keys: string[]) => keys.some((k) => changes.has(k));
  const changedClass = (key: string) => (changes.has(key) ? 'vw-row vw-changed' : 'vw-row');
  const name = presetName(presetText);
  const replacing = name !== '' && name !== s.preset && presets.some((p) => p.name === name);
  const savePresetNow = () => {
    if (!name) return;
    keepPresets(savePreset(presets, name, choices(s)));
    set({ preset: name });
    setPresetText(name);
  };
  const loadPreset = (n: string) => {
    const p = presets.find((q) => q.name === n);
    if (!p) return;
    setS({ ...p.settings, preset: p.name });
    setPresetText(p.name);
  };
  const deletePreset = () => {
    if (!active || !window.confirm(`Delete the preset "${active.name}"? It is kept only in this browser: it can't be brought back.`)) return;
    keepPresets(presets.filter((p) => p.name !== active.name));
    set({ preset: null });
    setPresetText('');
  };
  const now = time ?? Date.now();
  const [W, H] = FRAMES[s.frame];
  const scale = Math.min(fit.w / W, fit.h / H);
  const gate = { cx: W / 2, top: Math.round(H * 0.06), size: Math.min(650, W) };
  const giant = useMemo(() => giantFor(s.giant, seed, env), [s.giant, seed, env]);
  // The giant the planet itself shows (its seed's, or its world's set by hand): what "the planet's own" means.
  const ownGiant = useMemo(() => planetGiant(seed, env), [seed, env]);
  const weatherNow = weatherAt(env, seed, now, s.weather || undefined);
  // The weather and its clouds as drawn (the editor's numbers in them), for the weather editor's sliders.
  const system = useMemo(() => starSystem(env, seed), [env, seed]);
  const skyNow = tweakWeather(weatherNow, s.tweaks);
  const decksNow = tweakDecks(decksOf(skyNow, env, seed, system.planet), s.tweaks);
  const tweaked = s.tweaks !== undefined && Object.keys(s.tweaks).length > 0;
  const clock = skyClock(env, seed, now);
  const amongNow = tweakAmong(amongOf(skyNow, env, decksNow, humidityAt(env, skyNow.temperature, seasonalTemperature(env, seed, now)), { hour: clock.hour, altitude: clock.sun.altitude }), s.tweaks);
  const giantKind = s.giant.mode === 'kind' ? s.giant : null;
  const setGiant = (patch: Partial<Extract<GiantChoice, { mode: 'kind' }>>) =>
    set({ giant: { mode: 'kind', kind: ownGiant?.kind ?? 'jovian', size: 300, altitude: 25, across: -0.3, tilt: 12, ...giantKind, ...patch } });
  const rings = giantKind?.rings;
  const setRings = (patch: Partial<Exclude<RingsChoice, 'none'>>) => setGiant({ rings: { ...(rings && rings !== 'none' ? rings : {}), ...patch } });
  // What the giant drawn has now (the rolled parts where none is chosen), for the sliders to start from.
  const drawn = giant ?? ownGiant;
  // The puddle tool: the puddles set by hand, or the weather's own (shown either way).
  const hand: Water = { puddles: s.water.puddles, flood: s.water.flood, rain: s.water.rain };
  const own = groundWetness(env, seed, now, s.weather || undefined);
  const capacity = puddleCapacity(seed, env.biome);
  const standing = puddleStanding(seed, env.biome);
  const setWater = (patch: Partial<Settings['water']>) => set({ water: { ...s.water, ...patch } });
  const pct = (v: number) => `${Math.round(v * 100)} %`;
  // The hour, set from the panel or the time bar under the render: a tidally locked world's never moves (moving it
  // moves the gate across the world, as the panel's Star system › Planet › Day's "Where the gate stands" does).
  const locked = env.day.locked !== undefined;
  const setHour = (hour: number) =>
    locked ? set({ env: { ...env, day: { ...env.day, locked: Math.round(((((hour - 12) * 15 + 540) % 360) - 180) * 10) / 10 } } }) : set({ ...picked, hour, at: null, live: false });
  const setDays = (days: number) => set({ ...picked, days, at: null, live: false });
  // The share link: this exact view (planet, conditions, moment), in the link itself.
  const [shared, setShared] = useState<{ link: string; copied: boolean } | null>(null);
  const share = () => {
    const view = { planetId: s.planetId, seed, env: s.env ? env : null, at: now, weather: s.weather, giant: s.giant, open: s.open, chevrons: s.chevrons, frame: s.frame, ...(s.water.on ? { water: hand } : {}), ...(tweaked ? { tweaks: s.tweaks } : {}) };
    const link = `${location.origin}/viewer#${encodeShort(view, Object.keys(FRAMES))}`;
    navigator.clipboard?.writeText(link).then(
      () => setShared({ link, copied: true }),
      () => setShared({ link, copied: false }),
    ) ?? setShared({ link, copied: false });
  };

  return (
    <div className="vw">
      <div className="vw-stage" ref={box}>
        {/* The star system map mode: the map in place of the planet view (the owner's request, 2026-12-05). */}
        <div className="vw-mode" role="radiogroup" aria-label="What the stage shows">
          <button type="button" className={s.view === 'system' ? undefined : 'vw-mode-on'} onClick={() => set({ view: 'planet' })}>
            Planet
          </button>
          <button type="button" className={s.view === 'system' ? 'vw-mode-on' : undefined} onClick={() => set({ view: 'system' })}>
            Star system
          </button>
        </div>
        {s.view === 'system' ? (
          <StarMap env={systemEnv} seed={seed} giant={giant} at={time} name={planet?.name} place="stage" />
        ) : (
          <div style={{ position: 'absolute', left: (fit.w - W * scale) / 2, top: (fit.h - H * scale) / 2, width: W, height: H, transform: `scale(${scale})`, transformOrigin: '0 0', overflow: 'hidden' }}>
            <PlanetScene
              // Never keyed by the seed or the screen: a new scene in the same component keeps its graphics card's contexts
              // (a remount made them all again, every shader compiled anew: slow, and very slow in Firefox).
              planet={{ seed, colors, alarm: false }}
              environment={env}
              frame={{ width: W, height: H, viewportWidth: W, viewportHeight: H }}
              gate={gate}
              onLight={(l, v) => {
                setLight(l);
                setVeil(v);
              }}
              lights={lights}
              giant={giant}
              gl={card}
              {...(time === undefined ? {} : { time })}
              {...(s.weather ? { weather: s.weather } : {})}
              {...(s.water.on ? { water: hand } : {})}
              {...(s.aurora ? { aurora: s.aurora } : {})}
              {...(tweaked ? { tweaks: s.tweaks } : {})}
              onCompositor={setCompositor}
              // (Only one world here: through its gate, he comes back out of it.)
              character={character ? { filled: s.open, open: s.open, enter: () => Promise.resolve('back') } : null}
            />
            <div className="designer-gate" style={{ position: 'absolute', left: gate.cx - gate.size / 2, top: gate.top, width: gate.size, height: gate.size }}>
              <CompositorContext.Provider value={compositor}>
                <GateArt size={gate.size} still light={light} veil={veil} show={{ chevrons: s.open ? 7 : s.chevrons, lock: s.open || s.chevrons >= 7, open: s.open }} onLights={setLights} />
              </CompositorContext.Provider>
            </div>
          </div>
        )}
        {s.view !== 'system' && (
          // The game's master volume over the top of the render, as on the gate page (the owner's request): the same
          // setting (Settings > Sound), its slider on the audio taper (lib/volume.ts).
          <div className="volumeControl vw-volume" style={{ top: (fit.h - H * scale) / 2 + 8 }}>
            <label className="volumeRange">
              {volumeShown(volume)}%
              <input type="range" className="ui-range" title="Master volume" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(volume)} style={rangeFill(sliderPosition(volume))} onChange={(e) => setSettings({ volume: gainOf(e.target.valueAsNumber) })} />
            </label>
          </div>
        )}
        {s.view !== 'system' && (
          // The time at hand, over the render's foot (the owner's request): the panel's Hour and Day, the same settings.
          <div className="vw-timebar" style={{ left: (fit.w - W * scale) / 2 + 12, width: Math.max(220, W * scale - 24), bottom: (fit.h - H * scale) / 2 + 10 }}>
            <button type="button" className={s.live ? 'vw-timebar-live vw-timebar-on' : 'vw-timebar-live'} onClick={() => set({ live: !s.live })} title={s.live ? 'Live: the scene follows the clock. Stop it here.' : 'Let the scene follow the clock'}>
              {s.live ? 'Live' : 'Play'}
            </button>
            {!locked && (
              <button type="button" className="vw-timebar-day" onClick={() => setDays(Math.max(-30, picked.days - 1))} disabled={picked.days <= -30} title="The day before">
                ‹
              </button>
            )}
            <output className="vw-timebar-when">
              {planetClock(clock.hour)}
              {locked ? ', for good' : picked.days !== 0 || !s.live ? ` · day ${picked.days >= 0 ? '+' : ''}${picked.days}` : ''}
            </output>
            {!locked && (
              <button type="button" className="vw-timebar-day" onClick={() => setDays(Math.min(30, picked.days + 1))} disabled={picked.days >= 30} title="The day after">
                ›
              </button>
            )}
            <span className="vw-slider vw-timebar-hour">
              <input
                type="range"
                aria-label="Hour"
                min={0}
                max={24}
                step={0.05}
                value={clock.hour}
                style={{ '--fill': `${(clock.hour / 24) * 100}%` } as CSSProperties}
                onChange={(e) => setHour(e.target.valueAsNumber)}
              />
            </span>
          </div>
        )}
      </div>

      <aside className="vw-panel world-panel">
        <h1>Scene viewer</h1>
        <Group id="viewer:presets" title="Presets">
          <Pick
            label="Preset"
            value={active ? active.name : ''}
            options={[['', presets.length ? (active ? 'None (the planet\'s own)' : 'Choose a preset...') : 'None saved yet'], ...presets.map((p) => [p.name, p.name] as const)] as const}
            onChange={(n) => (n ? loadPreset(n) : (set({ preset: null }), setPresetText('')))}
          />
          <label className="vw-row vw-preset-save">
            <span>Name</span>
            <input type="text" value={presetText} maxLength={40} placeholder="A name for these settings" onChange={(e) => setPresetText(e.target.value)} onKeyDown={(e) => e.key === 'Enter' && savePresetNow()} />
            <button type="button" className={changes.size > 0 || name !== (s.preset ?? '') ? 'vw-save' : undefined} onClick={savePresetNow} disabled={!name}>
              {replacing ? 'Replace' : 'Save'}
            </button>
          </label>
          <p className={changes.size > 0 ? 'vw-note vw-unsaved' : 'vw-note'}>
            {changes.size > 0
              ? `${changes.size} ${changes.size === 1 ? 'setting differs' : 'settings differ'} from ${active ? `"${active.name}"` : "the planet's own"} (marked in blue) until saved.`
              : active
                ? `As saved in "${active.name}".`
                : "The planet's own settings."}
            {replacing && ' Saving replaces the preset of that name.'}
          </p>
          <div className="vw-buttons">
            <button type="button" className="vw-reset" onClick={() => setS({ ...saved, preset: s.preset ?? null })} disabled={changes.size === 0}>
              {active ? 'Back to the saved' : "Back to the planet's own"}
            </button>
            <button type="button" className="vw-reset" onClick={deletePreset} disabled={!active}>
              Delete
            </button>
            <button type="button" className="vw-reset vw-share-button" onClick={share} title="A link to this exact view, to send to a friend">
              Share
            </button>
          </div>
          {shared && (
            <div className="vw-share">
              <span>{shared.copied ? 'Link copied: send it to a friend.' : 'Copy this link:'}</span>
              <input readOnly value={shared.link} onFocus={(e) => e.target.select()} autoFocus={!shared.copied} />
            </div>
          )}
        </Group>
        <WorldPanel
          ids="viewer"
          env={env}
          seed={seed}
          now={now}
          full
          possible={possible}
          onPossible={(v) => set({ possible: v, ...(v && s.env ? { env: withinLimits(s.env, seed) } : {}) })}
          onEnv={(next) => set({ env: next.world === 'earth' ? earthOrNot(next) : next })}
          ch={ch}
          systemEnv={systemEnv}
          skyGiant={giant}
          onMap={() => set({ view: 'system' })}
          top={
            <>
              <label className={changedClass('planet')}>
                <span>Planet</span>
                <select value={s.planetId ?? ''} onChange={(e) => set({ planetId: e.target.value ? Number(e.target.value) : null, env: null })}>
                  <option value="">Any seed</option>
                  {planets.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </label>
              {!planet && <SeedRow seed={s.seed} changed={ch('seed')} onSeed={(seed) => set({ seed, env: null })} />}
            </>
          }
          giant={
            <>
          <Pick
            label="Giant" changed={ch('giant')}
            value={s.giant.mode === 'kind' ? s.giant.kind : s.giant.mode}
            options={[['seed', `The planet's own (${ownGiant ? GIANT_LABELS[ownGiant.kind] : 'none'})`], ['none', 'None'], ...GIANT_KINDS.map((k) => [k, GIANT_LABELS[k]] as const)] as const}
            onChange={(v) => (v === 'seed' || v === 'none' ? set({ giant: { mode: v } }) : setGiant({ kind: v as GiantKind }))}
          />
          {giantKind && drawn && (
            <>
              <Slider label="Size" changed={ch('giantSize')} value={Math.min(GIANT_SIZE[1], Math.max(GIANT_SIZE[0], giantKind.size))} min={GIANT_SIZE[0]} max={GIANT_SIZE[1]} step={5} shown={`${giantKind.size} px`} onChange={(size) => setGiant({ size })} />
              <Slider label="Altitude" changed={ch('giantAltitude')} value={giantKind.altitude} min={-10} max={80} step={1} shown={`${giantKind.altitude}°`} onChange={(altitude) => setGiant({ altitude })} />
              <Slider label="Across" changed={ch('giantAcross')} value={giantKind.across} min={-1} max={1} step={0.01} onChange={(across) => setGiant({ across })} />
              <Slider label="Tilt" changed={ch('giantTilt')} value={giantKind.tilt} min={-70} max={70} step={1} shown={`${giantKind.tilt}°`} onChange={(tilt) => setGiant({ tilt })} />
              <label className={changedClass('giantColor')}>
                <span>Colour</span>
                <input type="checkbox" checked={giantKind.color !== undefined} onChange={(e) => setGiant({ color: e.target.checked ? (drawn.bands[0]?.color ?? '#c99a6b') : undefined })} title="Its own colours, or one chosen" />
                <input type="color" value={giantKind.color ?? drawn.bands[0]?.color ?? '#c99a6b'} onChange={(e) => setGiant({ color: e.target.value })} />
              </label>
              <Pick
                label="Storm" changed={ch('giantStorm')}
                value={giantKind.storm === undefined ? '' : giantKind.storm ? 'on' : 'off'}
                options={[['', `Rolled (${drawn.spot ? 'one' : 'none'})`], ['on', 'A great storm'], ['off', 'None']] as const}
                onChange={(v) => setGiant({ storm: v === '' ? undefined : v === 'on' })}
              />
              <Pick
                label="Rings" changed={ch('rings')}
                value={rings === undefined ? '' : rings === 'none' ? 'none' : (rings.material ?? drawn.rings?.material ?? 'icy')}
                options={[['', `Rolled (${drawn.rings && !giantKind.rings ? drawn.rings.material : giantKind.rings ? 'its own' : 'none'})`], ['none', 'None'], ...RING_MATERIALS.map((m) => [m, `${m[0]!.toUpperCase()}${m.slice(1)}`] as const)] as const}
                onChange={(v) => setGiant({ rings: v === '' ? undefined : v === 'none' ? 'none' : { ...(rings && rings !== 'none' ? rings : {}), material: v as RingMaterial } })}
              />
              {rings !== undefined && rings !== 'none' && drawn.rings && (
                <>
                  <Slider label="Ring width" changed={ch('ringWidth')} value={rings.width ?? +(drawn.rings.outer - drawn.rings.inner).toFixed(2)} min={0.05} max={2} step={0.01} shown={`${+(rings.width ?? drawn.rings.outer - drawn.rings.inner).toFixed(2)} radii`} onChange={(width) => setRings({ width })} />
                  <Slider label="Rings open" changed={ch('ringOpen')} value={rings.open ?? drawn.rings.open} min={0.02} max={0.6} step={0.01} shown={(rings.open ?? drawn.rings.open).toFixed(2)} onChange={(open) => setRings({ open })} />
                </>
              )}
              <p className="vw-note">As the full planet editor would make it for this planet (its bands from the seed), placed by hand: it stays where it is put.</p>
            </>
          )}
            </>
          }
          reset={{ label: "Back to the planet's own", onClick: () => set({ env: null }), disabled: !s.env }}
        />

        <Group id="viewer:time" title="Time" changed={ch('live', 'hour', 'days')}>
          <label className={changedClass('live')}>
            <span>Live</span>
            <input type="checkbox" checked={s.live} onChange={(e) => set({ live: e.target.checked })} />
            <output>{planetClock(clock.hour)}</output>
          </label>
          {env.day.locked !== undefined ? (
            // A tidally locked world's hour never moves: moving it moves the gate across the world (Star system ›
            // Planet › Day's "Where the gate stands").
            <Slider
              label="Hour"
              changed={ch('locked')}
              value={clock.hour}
              min={0}
              max={24}
              step={0.05}
              shown={`${planetClock(clock.hour)}, for good`}
              onChange={setHour}
            />
          ) : (
            <Slider label="Hour" changed={ch('hour')} value={picked.hour} min={0} max={24} step={0.05} shown={planetClock(picked.hour)} onChange={setHour} />
          )}
          <Slider
            label="Day" changed={ch('days')}
            value={picked.days}
            min={-30}
            max={30}
            step={1}
            shown={`${picked.days >= 0 ? '+' : ''}${picked.days}`}
            onChange={setDays}
          />
        </Group>

        <Group id="viewer:weather" title="Weather" changed={ch('weather', 'aurora', 'waterOn', 'puddles', 'flood', 'rain') || [...changes].some((k) => k.startsWith('tw:'))}>
          <Pick label="Weather" changed={ch('weather')} value={s.weather} options={[['', `The planet's own (${WEATHER_LABELS[weatherNow.kind]})`], ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const)] as const} onChange={(weather) => set({ weather })} />
          <WeatherEditor tweaks={s.tweaks} onTweaks={(tweaks) => set({ tweaks })} weather={skyNow} decks={decksNow} among={amongNow} ground={tweakGround(own, s.tweaks)} ch={ch} />
          <Pick
            label="Aurora"
            changed={ch('aurora')}
            value={s.aurora ?? ''}
            options={[
              ['', "The planet's own (by the time)"],
              ['none', 'None'],
              ['quiet', 'A quiet night'],
              ['storm', 'A storm'],
              ['breakup', 'A storm breaking up (dancing)'],
            ] as const}
            onChange={(aurora) => set({ aurora })}
          />
          <p className="vw-note">An aurora shows only at night, in the dark (set the hour late); a storm on any planet with air.</p>
          <Group id="viewer:puddles" title="Puddles" changed={ch('waterOn', 'puddles', 'flood', 'rain')}>
            <label className={changedClass('waterOn')}>
              <span>Set by hand</span>
              <input type="checkbox" checked={s.water.on} onChange={(e) => setWater({ on: e.target.checked })} />
              <output>{s.water.on ? '' : 'the weather'}</output>
            </label>
            <Slider label="How full" changed={ch('puddles')} value={s.water.on ? s.water.puddles : own.puddles} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.puddles : own.puddles)} onChange={(puddles) => setWater({ on: true, puddles })} />
            <Slider label="Flood" changed={ch('flood')} value={s.water.on ? s.water.flood : own.flood} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.flood : own.flood)} onChange={(flood) => setWater({ on: true, flood })} />
            <Slider label="Rain on them" changed={ch('rain')} value={s.water.on ? s.water.rain : weatherNow.rain} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.rain : weatherNow.rain)} onChange={(rain) => setWater({ on: true, rain })} />
            <p className="vw-note">
              Full, this ground&apos;s puddles cover {pct(capacity)} of it (its seed and soil); a flood, up to {pct(FLOOD_COVER)}
              {standing > 0 ? `; a marsh, ${pct(standing)} even when dry` : ''}. Moving a slider sets them by hand. Under snow (over 30 %) there
              are none.
            </p>
            {tearsWater(skyNow) && <p className="vw-note">This wind blows them away; they fill again once it has calmed down (its mean under {SETTLING} m/s).</p>}
            <button type="button" className="vw-reset" onClick={() => setWater({ on: false })} disabled={!s.water.on}>
              Back to the weather&apos;s own
            </button>
          </Group>
        </Group>

        <Group id="viewer:gate" title="Gate" changed={ch('open', 'chevrons')}>
          <label className={changedClass('open')}>
            <span>Open</span>
            <input type="checkbox" checked={s.open} onChange={(e) => set({ open: e.target.checked })} />
          </label>
          {!s.open && <Slider label="Chevrons lit" changed={ch('chevrons')} value={s.chevrons} min={0} max={7} step={1} onChange={(chevrons) => set({ chevrons })} />}
        </Group>

        <Group id="viewer:sound" title="Sound">
          <label className="vw-row">
            <span>Play its soundscape</span>
            <input type="checkbox" checked={s.sound === true} onChange={(e) => set({ sound: e.target.checked })} />
          </label>
          <p className="vw-note">
            The planet&apos;s ambient sound under the conditions above (its weather, its moment), under the master volume
            over the top of the scene (the game&apos;s own, as in Settings &gt; Sound, where the ambient sound&apos;s share
            of it is set too). Each layer can be muted here, for listening.
          </p>
          {s.sound === true && <AmbienceMixer />}
        </Group>

        <Group id="viewer:drawing" title="Drawing" changed={ch('gl', 'frame')}>
          <Pick
            label="Drawn by" changed={ch('gl')}
            value={s.gl === null ? '' : s.gl ? 'card' : 'browser'}
            options={[['', `As my setting (${playerCard ? 'the graphics card' : 'the browser'})`], ['card', 'The graphics card (WebGL2)'], ['browser', 'The browser (SVG)']] as const}
            onChange={(v) => set({ gl: v === '' ? null : v === 'card' })}
          />
          <p className="vw-note">
            {card && !cardHere
              ? 'This browser has no WebGL2: the browser draws it, as the game would here.'
              : card
                ? 'The graphics card draws the whole scene in one canvas, as in the game: the sky (its stars, sun, moons and lights), the gas giant, the aurora, the clouds, the land, the ground and the weather, and the gate.'
                : 'The browser draws all of it (SVG and CSS), as the game does with the graphics card setting off.'}
          </p>
          <Pick label="Screen" changed={ch('frame')} value={s.frame} options={Object.keys(FRAMES).map((f) => [f as FrameName, f] as const)} onChange={(frame) => set({ frame })} />
        </Group>

        <button type="button" className="vw-reset" onClick={() => setS({ ...DEFAULTS, planetId: s.planetId, preset: s.preset ?? null })}>
          Reset everything
        </button>
      </aside>
    </div>
  );
}
