// The scene viewer, at /viewer (linked from nowhere: for those who have the link; its own chunk): a planet's
// landscape and gate under conditions picked by hand: the biome and its look or season, the hour and day, the
// weather, the puddles (the puddle tool: how full, a flood, the rain on them), the air, the star, the moons, the gas
// giant (its kind, size, place, tilt, colour, storm and rings, as the full planet editor offers them), the gate open
// or shut, the screen, and what draws it (the graphics card, as in the game, or the browser). Starts from any planet
// (or any seed); the choices are kept in this browser. Not indexed by search engines.
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  GIANT_LABELS,
  MOUNTS,
  RING_MATERIALS,
  ROCKS,
  ROCK_LABELS,
  VARIANTS,
  VARIANT_LABELS,
  WEATHERS,
  WEATHER_LABELS,
  biomeColors,
  environmentSchema,
  groundWetness,
  OLD_DEFAULT,
  planetEnvironment,
  planetGiant,
  SEASON_LABELS,
  isSeasonal,
  offsetForYearPhase,
  seasonNow,
  seasonalTemperature,
  sunDeclination,
  yearLength,
  yearOf,
  yearPhase,
  skyClock,
  surfaceTemperature,
  variantOf,
  weatherAt,
  type Environment,
  type Gas,
  type GiantKind,
  type RingMaterial,
  type Variant,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useMemo, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { GateArt } from '../features/gate/GateArt.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { webgl2Available } from '../features/useGlCanvas.ts';
import { useStore } from '../lib/store.ts';
import { api, type Planet } from '../lib/api.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { FLOOD_COVER, puddleCapacity, puddleStanding } from '../lib/puddles.ts';
import { planetClock } from '../lib/state.ts';
import {
  GIANT_KINDS, GIANT_SIZE, changedControls, controlValues, decodeShort, decodeView, encodeShort, giantFor, hourAndDay, presetName, readPresets, savePreset, timeAt,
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
  /** The preset last saved or loaded (what the highlighted controls differ from); null: none, the planet's own. */
  preset?: string | null;
};

/** The choices a preset keeps (all of them but which preset is open). */
const choices = ({ preset: _, ...rest }: Settings): Settings => rest;

/** Whether stored choices are ones the viewer can show (a preset from this browser's storage, which anything can write). */
function validSettings(v: unknown): v is Settings {
  const x = v as Partial<Settings> | null;
  if (!x || typeof x !== 'object') return false;
  if (typeof x.seed !== 'number' || !(x.seed >= 1) || (x.planetId !== null && typeof x.planetId !== 'number')) return false;
  if (typeof x.frame !== 'string' || !(x.frame in FRAMES) || !x.giant || typeof x.giant !== 'object' || !x.water || typeof x.water !== 'object') return false;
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
  };
}

function load(): Settings {
  const shared = fromLink();
  if (shared) return shared;
  try {
    const kept = JSON.parse(localStorage.getItem(STORE) ?? '{}') as Partial<Settings>;
    return { ...DEFAULTS, ...kept, water: { ...DEFAULTS.water, ...kept.water } };
  } catch {
    return DEFAULTS;
  }
}

/** A slider across the panel's whole width (finer control), its name and value above it, filled in orange to its thumb. */
function Slider(props: { label: string; value: number; min: number; max: number; step: number; shown?: string; changed?: boolean; onChange: (v: number) => void }) {
  const fill = props.max > props.min ? Math.min(100, Math.max(0, ((props.value - props.min) / (props.max - props.min)) * 100)) : 0;
  return (
    <label className={props.changed ? 'vw-slider vw-changed' : 'vw-slider'} title={props.changed ? 'Changed since the preset was saved' : undefined}>
      <span className="vw-slider-head">
        <span>{props.label}</span>
        <output>{props.shown ?? props.value}</output>
      </span>
      <input type="range" min={props.min} max={props.max} step={props.step} value={props.value} style={{ '--fill': `${fill}%` } as CSSProperties} onChange={(e) => props.onChange(e.target.valueAsNumber)} />
    </label>
  );
}

function Pick<T extends string>(props: { label: string; value: T; options: readonly (readonly [T, string])[]; changed?: boolean; onChange: (v: T) => void }) {
  return (
    <label className={props.changed ? 'vw-row vw-changed' : 'vw-row'} title={props.changed ? 'Changed since the preset was saved' : undefined}>
      <span>{props.label}</span>
      <select value={props.value} onChange={(e) => props.onChange(e.target.value as T)}>
        {props.options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
}

function Group({ title, changed, children }: { title: string; changed?: boolean; children: ReactNode }) {
  return (
    <details className={changed ? 'vw-group vw-group-changed' : 'vw-group'} open>
      <summary>{title}</summary>
      {children}
    </details>
  );
}

export function SceneViewer() {
  const [s, setS] = useState<Settings>(load);
  // What draws the scene: the viewer's choice, else the player's own setting (Settings > Display), as the game does.
  const playerCard = useStore((st) => st.settings.graphicsCard);
  const card = s.gl ?? playerCard;
  const cardHere = useMemo(() => webgl2Available(), []);
  const [planets, setPlanets] = useState<Planet[]>([]);
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // What the gate art draws lit (its own report): the halos and the light on the ground follow it.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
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
    () => (planet ? planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: planet.environment ?? null }) : planetEnvironment({ seed: s.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [planet, s.seed],
  );
  const env = s.env ?? base;
  // What the highlighted controls differ from: the preset saved or loaded last, else the planet's own as the viewer opens it.
  const saved: Settings = active ? active.settings : { ...DEFAULTS, planetId: s.planetId, seed: s.seed };
  const savedPlanet = planets.find((p) => p.id === saved.planetId) ?? null;
  const savedEnv = useMemo(
    () =>
      saved.env ??
      (savedPlanet ? planetEnvironment({ seed: savedPlanet.seed, colors: savedPlanet.colors, environment: savedPlanet.environment ?? null }) : planetEnvironment({ seed: saved.seed, colors: { ...OLD_DEFAULT, sky: '#87ceeb' } })),
    [saved.env, saved.seed, savedPlanet],
  );
  // The same object while nothing it comes from changes: the scene is built again whenever its colours change (with
  // Live on, a new object each second rebuilt the whole scene each second).
  const colors = useMemo(() => (planet ? planet.colors : { ...biomeColors(env, seed), sky: '#87ceeb' }), [planet, env, seed]);
  const setEnv = (patch: Partial<Environment>) => set({ env: { ...env, ...patch } });
  const setAir = (patch: Partial<Environment['atmosphere']>) => setEnv({ atmosphere: { ...env.atmosphere, ...patch } });
  // A shared moment, exactly; else the hour and day picked (the sliders show the shared one).
  const picked = s.at !== null ? hourAndDay(env, s.at) : { hour: s.hour, days: s.days };
  const time = s.live ? undefined : (s.at ?? timeAt(env, s.hour, s.days));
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
  const giant = giantFor(s.giant, seed, env);
  // The giant the planet itself shows (its seed's, or its world's set by hand): what "the planet's own" means.
  const ownGiant = useMemo(() => planetGiant(seed, env), [seed, env]);
  const variant = variantOf(env, seed);
  // The year (shared calendar.ts): its length, tilt and the time of year at the moment shown.
  const year = yearOf(env, seed);
  const season = seasonNow(env, seed, now);
  const phase = yearPhase(env, seed, now);
  const setYear = (patch: Partial<typeof year>) => setEnv({ year: { ...year, ...patch } });
  const weatherNow = weatherAt(env, seed, now, s.weather || undefined);
  const clock = skyClock(env, seed, now);
  const giantKind = s.giant.mode === 'kind' ? s.giant : null;
  const setGiant = (patch: Partial<Extract<GiantChoice, { mode: 'kind' }>>) =>
    set({ giant: { mode: 'kind', kind: ownGiant?.kind ?? 'jovian', size: 300, altitude: 25, across: -0.3, tilt: 12, ...giantKind, ...patch } });
  const rings = giantKind?.rings;
  const setRings = (patch: Partial<Exclude<RingsChoice, 'none'>>) => setGiant({ rings: { ...(rings && rings !== 'none' ? rings : {}), ...patch } });
  // What the giant drawn has now (the rolled parts where none is chosen), for the sliders to start from.
  const drawn = giant ?? ownGiant;
  const totalGas = GASES.reduce((t, g) => t + env.atmosphere.gases[g], 0) || 1;
  // The puddle tool: the puddles set by hand, or the weather's own (shown either way).
  const hand: Water = { puddles: s.water.puddles, flood: s.water.flood, rain: s.water.rain };
  const own = groundWetness(env, seed, now, s.weather || undefined);
  const capacity = puddleCapacity(seed, env.biome);
  const standing = puddleStanding(seed, env.biome);
  const setWater = (patch: Partial<Settings['water']>) => set({ water: { ...s.water, ...patch } });
  const pct = (v: number) => `${Math.round(v * 100)} %`;
  // The share link: this exact view (planet, conditions, moment), in the link itself.
  const [shared, setShared] = useState<{ link: string; copied: boolean } | null>(null);
  const share = () => {
    const view = { planetId: s.planetId, seed, env: s.env ? env : null, at: now, weather: s.weather, giant: s.giant, open: s.open, chevrons: s.chevrons, frame: s.frame, ...(s.water.on ? { water: hand } : {}) };
    const link = `${location.origin}/viewer#${encodeShort(view, Object.keys(FRAMES))}`;
    navigator.clipboard?.writeText(link).then(
      () => setShared({ link, copied: true }),
      () => setShared({ link, copied: false }),
    ) ?? setShared({ link, copied: false });
  };

  return (
    <div className="vw">
      <div className="vw-stage" ref={box}>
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
          />
          <div className="designer-gate" style={{ position: 'absolute', left: gate.cx - gate.size / 2, top: gate.top, width: gate.size, height: gate.size }}>
            <GateArt size={gate.size} still light={light} veil={veil} show={{ chevrons: s.open ? 7 : s.chevrons, lock: s.open || s.chevrons >= 7, open: s.open }} onLights={setLights} />
          </div>
        </div>
      </div>

      <aside className="vw-panel">
        <h1>Scene viewer</h1>
        <Group title="Presets">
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
        <Group title="Planet" changed={ch('planet', 'seed', 'biome', 'variant', 'rock', 'mount', 'detail')}>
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
          {!planet && (
            <label className={changedClass('seed')}>
              <span>Seed</span>
              <input type="number" value={s.seed} onChange={(e) => set({ seed: Math.max(1, Math.round(e.target.valueAsNumber || 1)), env: null })} />
              <button type="button" onClick={() => set({ seed: 1 + Math.floor(Math.random() * 1_000_000), env: null })}>
                Roll
              </button>
            </label>
          )}
          <Pick label="Biome" changed={ch('biome')} value={env.biome} options={BIOMES.map((b) => [b, BIOME_LABELS[b]] as const)} onChange={(biome) => setEnv({ biome, variant: undefined })} />
          {!isSeasonal(env.biome) && (
            <Pick
              label="Look"
              changed={ch('variant')}
              value={env.variant && (VARIANTS[env.biome] as readonly string[]).includes(env.variant) ? env.variant : ''}
              options={[['', `By seed (${VARIANT_LABELS[variant]})`], ...(VARIANTS[env.biome] as readonly Variant[]).map((v) => [v, VARIANT_LABELS[v]] as const)] as const}
              onChange={(v) => setEnv(v ? { variant: v } : { variant: undefined })}
            />
          )}
          <Pick label="Bedrock" changed={ch('rock')} value={env.rock ?? ''} options={[['', 'Usual for the biome'], ...ROCKS.map((r) => [r, ROCK_LABELS[r]] as const)] as const} onChange={(rock) => setEnv(rock ? { rock } : { rock: undefined })} />
          <Pick label="Gate stands" changed={ch('mount')} value={env.mount} options={MOUNTS.map((m) => [m, m === 'ramp' ? 'On a platform' : 'Buried'] as const)} onChange={(mount) => setEnv({ mount })} />
          <Slider label="Detail" changed={ch('detail')} value={env.detail} min={0} max={1} step={0.05} onChange={(detail) => setEnv({ detail })} />
          <button type="button" className="vw-reset" onClick={() => set({ env: null })} disabled={!s.env}>
            Back to the planet's own
          </button>
        </Group>

        <Group title="Time" changed={ch('live', 'hour', 'days', 'dayLength', 'latitude', 'moons', 'yearHours', 'yearTilt', 'yearPhase')}>
          <label className={changedClass('live')}>
            <span>Live</span>
            <input type="checkbox" checked={s.live} onChange={(e) => set({ live: e.target.checked })} />
            <output>{planetClock(clock.hour)}</output>
          </label>
          <Slider label="Hour" changed={ch('hour')} value={picked.hour} min={0} max={24} step={0.05} shown={planetClock(picked.hour)} onChange={(hour) => set({ ...picked, hour, at: null, live: false })} />
          <Slider
            label="Day" changed={ch('days')}
            value={picked.days}
            min={-30}
            max={30}
            step={1}
            shown={`${picked.days >= 0 ? '+' : ''}${picked.days}`}
            onChange={(days) => set({ ...picked, days, at: null, live: false })}
          />
          <Slider label="Day length" changed={ch('dayLength')} value={env.day.minutes} min={2} max={1440} step={1} shown={`${env.day.minutes} min`} onChange={(minutes) => setEnv({ day: { ...env.day, minutes } })} />
          <Slider label="Latitude" changed={ch('latitude')} value={env.day.latitude} min={-80} max={80} step={1} shown={`${Math.round(env.day.latitude * 10) / 10}°`} onChange={(latitude) => setEnv({ day: { ...env.day, latitude } })} />
          <Slider label="Moons" changed={ch('moons')} value={env.moons} min={0} max={3} step={1} onChange={(moons) => setEnv({ moons })} />
          <Slider
            label="Length of a year"
            changed={ch('yearHours')}
            value={Math.log10(year.hours)}
            min={0}
            max={Math.log10(2000)}
            step={0.005}
            shown={yearLength(year.hours)}
            onChange={(v) => {
              // The time of year stays where it is: only the pace of the year changes.
              const hours = Math.round(Math.pow(10, v) * 100) / 100;
              setYear({ hours, offset: offsetForYearPhase(hours, phase, now) });
            }}
          />
          <Slider label="Tilt of the axis" changed={ch('yearTilt')} value={year.tilt} min={0} max={90} step={0.5} shown={`${year.tilt}°`} onChange={(tilt) => setYear({ tilt })} />
          <Slider
            label="Time of year"
            changed={ch('yearPhase')}
            value={phase}
            min={0}
            max={0.999}
            step={0.002}
            shown={season ? SEASON_LABELS[season] : 'No seasons'}
            onChange={(p) => setYear({ offset: offsetForYearPhase(year.hours, p, now) })}
          />
          <p className="vw-note">
            The sun at noon: {Math.round(90 - Math.abs(env.day.latitude - sunDeclination(env, seed, now)))}° up. {Math.round(seasonalTemperature(env, seed, now))} °C now through the year (its mean {Math.round(surfaceTemperature(env))} °C)
            {planetGiant(seed, env) ? ": a gas giant's moon, on its giant's year and tilt" : ''}.
          </p>
        </Group>

        <Group title="Weather" changed={ch('weather')}>
          <Pick label="Weather" changed={ch('weather')} value={s.weather} options={[['', `The planet's own (${WEATHER_LABELS[weatherNow.kind]})`], ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const)] as const} onChange={(weather) => set({ weather })} />
        </Group>

        <Group title="Puddles" changed={ch('waterOn', 'puddles', 'flood', 'rain')}>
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
          <button type="button" className="vw-reset" onClick={() => setWater({ on: false })} disabled={!s.water.on}>
            Back to the weather&apos;s own
          </button>
        </Group>

        <Group title="Air" changed={ch('sky', 'pressure', 'dust', 'haze', 'clouds', ...GASES.map((g) => `gas:${g}`))}>
          <label className="vw-row">
            <span>Preset</span>
            <select value="" onChange={(e) => e.target.value && setEnv({ atmosphere: ATMOSPHERE_PRESETS[e.target.value as keyof typeof ATMOSPHERE_PRESETS].atmosphere })}>
              <option value="">Choose...</option>
              {Object.entries(ATMOSPHERE_PRESETS).map(([k, p]) => (
                <option key={k} value={k}>
                  {p.label}
                </option>
              ))}
            </select>
          </label>
          <Pick label="Sky" changed={ch('sky')} value={env.sky} options={[['atmosphere', 'Computed from the air'], ['painted', "The planet's painted sky"]] as const} onChange={(sky) => setEnv({ sky })} />
          <Slider
            label="Pressure" changed={ch('pressure')}
            value={env.atmosphere.pressure <= 0 ? -4 : Math.log10(env.atmosphere.pressure)}
            min={-4}
            max={2}
            step={0.01}
            shown={env.atmosphere.pressure <= 0 ? 'none' : `${+env.atmosphere.pressure.toPrecision(2)} bar`}
            onChange={(v) => setAir({ pressure: v <= -3.99 ? 0 : +Math.pow(10, v).toPrecision(3) })}
          />
          {GASES.map((g: Gas) => (
            <Slider
              key={g}
              label={GAS_LABELS[g]}
              changed={ch(`gas:${g}`)}
              value={env.atmosphere.gases[g]}
              min={0}
              max={1}
              step={0.001}
              shown={`${Math.round((env.atmosphere.gases[g] / totalGas) * 1000) / 10} %`}
              onChange={(v) => setAir({ gases: { ...env.atmosphere.gases, [g]: v } })}
            />
          ))}
          <Slider label="Dust" changed={ch('dust')} value={env.atmosphere.dust} min={0} max={1} step={0.01} onChange={(dust) => setAir({ dust })} />
          <Slider label="Haze" changed={ch('haze')} value={env.atmosphere.haze} min={0} max={1} step={0.01} onChange={(haze) => setAir({ haze })} />
          <Slider label="Clouds" changed={ch('clouds')} value={env.atmosphere.clouds} min={0} max={1} step={0.01} onChange={(clouds) => setAir({ clouds })} />
          <p className="vw-note">Mean temperature {Math.round(surfaceTemperature(env))} °C</p>
        </Group>

        <Group title="Star" changed={ch('starTemperature', 'insolation')}>
          <Slider label="Temperature" changed={ch('starTemperature')} value={env.star.temperature} min={2000} max={15000} step={50} shown={`${env.star.temperature} K`} onChange={(temperature) => setEnv({ star: { ...env.star, temperature } })} />
          <Slider label="Light × Earth's" changed={ch('insolation')} value={env.star.insolation} min={0.01} max={5} step={0.01} shown={`${+env.star.insolation.toFixed(2)}`} onChange={(insolation) => setEnv({ star: { ...env.star, insolation } })} />
        </Group>

        <Group title="Gas giant" changed={ch('giant', 'giantSize', 'giantAltitude', 'giantAcross', 'giantTilt', 'giantColor', 'giantStorm', 'rings', 'ringWidth', 'ringOpen')}>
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
        </Group>

        <Group title="Gate" changed={ch('open', 'chevrons', 'frame')}>
          <label className={changedClass('open')}>
            <span>Open</span>
            <input type="checkbox" checked={s.open} onChange={(e) => set({ open: e.target.checked })} />
          </label>
          {!s.open && <Slider label="Chevrons lit" changed={ch('chevrons')} value={s.chevrons} min={0} max={7} step={1} onChange={(chevrons) => set({ chevrons })} />}
          <Pick label="Screen" changed={ch('frame')} value={s.frame} options={Object.keys(FRAMES).map((f) => [f as FrameName, f] as const)} onChange={(frame) => set({ frame })} />
        </Group>

        <Group title="Drawing" changed={ch('gl')}>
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
                ? 'The graphics card draws the land, its particles, the aurora, the clouds and the gas giant, as in the game; the gate and the rest stay the browser\'s.'
                : 'The browser draws all of it (SVG), as the game does with the graphics card setting off, and as the previews do.'}
          </p>
        </Group>

        <button type="button" className="vw-reset" onClick={() => setS({ ...DEFAULTS, planetId: s.planetId, preset: s.preset ?? null })}>
          Reset everything
        </button>
      </aside>
    </div>
  );
}
