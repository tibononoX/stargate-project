// The scene viewer, at /viewer (linked from nowhere: for those who have the link; its own chunk): a planet's
// landscape and gate under conditions picked by hand: the hour and day, the weather, the puddles (the puddle
// tool: how full, a flood, the rain on them), the air, the star, the moons, the gas giant, the gate open or shut. Starts from any planet (or any seed); the choices are kept in
// this browser. Not indexed by search engines.
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  GIANT_LABELS,
  MOUNTS,
  ROCKS,
  ROCK_LABELS,
  WEATHERS,
  WEATHER_LABELS,
  biomeColors,
  groundWetness,
  OLD_DEFAULT,
  planetEnvironment,
  skyClock,
  surfaceTemperature,
  weatherAt,
  type Environment,
  type Gas,
  type GiantKind,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { GateArt } from '../features/gate/GateArt.tsx';
import { PlanetScene } from '../features/PlanetScene.tsx';
import { api, type Planet } from '../lib/api.ts';
import { gateLights, type GateLights, type Veil } from '../lib/gateLight.ts';
import { FLOOD_COVER, puddleCapacity, puddleStanding } from '../lib/puddles.ts';
import { planetClock } from '../lib/state.ts';
import { GIANT_KINDS, decodeShort, decodeView, encodeShort, giantFor, hourAndDay, timeAt, type GiantChoice, type ShortView, type Water } from './conditions.ts';
import './viewer.css';

const STORE = 'stargate-scene-viewer';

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
};

const DEFAULTS: Settings = {
  planetId: null,
  seed: 1234,
  env: null,
  hour: 21,
  days: 0,
  at: null,
  live: false,
  weather: '',
  giant: { mode: 'seed' },
  open: true,
  chevrons: 7,
  frame: 'Desktop 1920 × 1080',
  water: { on: false, puddles: 0.6, flood: 0, rain: 0.5 },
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

function Slider(props: { label: string; value: number; min: number; max: number; step: number; shown?: string; onChange: (v: number) => void }) {
  return (
    <label className="vw-row">
      <span>{props.label}</span>
      <input type="range" min={props.min} max={props.max} step={props.step} value={props.value} onChange={(e) => props.onChange(e.target.valueAsNumber)} />
      <output>{props.shown ?? props.value}</output>
    </label>
  );
}

function Pick<T extends string>(props: { label: string; value: T; options: readonly (readonly [T, string])[]; onChange: (v: T) => void }) {
  return (
    <label className="vw-row">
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

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="vw-group" open>
      <summary>{title}</summary>
      {children}
    </details>
  );
}

export function SceneViewer() {
  const [s, setS] = useState<Settings>(load);
  const [planets, setPlanets] = useState<Planet[]>([]);
  const [light, setLight] = useState<{ r: number; g: number; b: number } | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  // What the gate art draws lit (its own report): the halos and the light on the ground follow it.
  const [lights, setLights] = useState<GateLights>(() => gateLights(0, false, false));
  const [, tick] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const [fit, setFit] = useState({ w: 1000, h: 600 });
  const set = (patch: Partial<Settings>) => setS((old) => ({ ...old, ...patch }));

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
  const colors = planet ? planet.colors : { ...biomeColors(env, seed), sky: '#87ceeb' };
  const setEnv = (patch: Partial<Environment>) => set({ env: { ...env, ...patch } });
  const setAir = (patch: Partial<Environment['atmosphere']>) => setEnv({ atmosphere: { ...env.atmosphere, ...patch } });
  // A shared moment, exactly; else the hour and day picked (the sliders show the shared one).
  const picked = s.at !== null ? hourAndDay(env, s.at) : { hour: s.hour, days: s.days };
  const time = s.live ? undefined : (s.at ?? timeAt(env, s.hour, s.days));
  const now = time ?? Date.now();
  const [W, H] = FRAMES[s.frame];
  const scale = Math.min(fit.w / W, fit.h / H);
  const gate = { cx: W / 2, top: Math.round(H * 0.06), size: Math.min(650, W) };
  const giant = giantFor(s.giant);
  const weatherNow = weatherAt(env, seed, now, s.weather || undefined);
  const clock = skyClock(env, seed, now);
  const giantKind = s.giant.mode === 'kind' ? s.giant : null;
  const setGiant = (patch: Partial<Extract<GiantChoice, { mode: 'kind' }>>) =>
    set({ giant: { mode: 'kind', kind: 'jovian', size: 300, altitude: 25, across: -0.3, tilt: 12, ...giantKind, ...patch } });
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
            key={`${seed}:${s.frame}`}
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
        <div className="vw-share">
          <button type="button" onClick={share}>
            Share this view
          </button>
          {shared && <span>{shared.copied ? 'Link copied: send it to a friend.' : 'Copy this link:'}</span>}
          {shared && <input readOnly value={shared.link} onFocus={(e) => e.target.select()} autoFocus={!shared.copied} />}
        </div>
        <Group title="Planet">
          <label className="vw-row">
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
            <label className="vw-row">
              <span>Seed</span>
              <input type="number" value={s.seed} onChange={(e) => set({ seed: Math.max(1, Math.round(e.target.valueAsNumber || 1)), env: null })} />
              <button type="button" onClick={() => set({ seed: 1 + Math.floor(Math.random() * 1_000_000), env: null })}>
                Roll
              </button>
            </label>
          )}
          <Pick label="Biome" value={env.biome} options={BIOMES.map((b) => [b, BIOME_LABELS[b]] as const)} onChange={(biome) => setEnv({ biome })} />
          <Pick label="Bedrock" value={env.rock ?? ''} options={[['', 'Usual for the biome'], ...ROCKS.map((r) => [r, ROCK_LABELS[r]] as const)] as const} onChange={(rock) => setEnv(rock ? { rock } : { rock: undefined })} />
          <Pick label="Gate stands" value={env.mount} options={MOUNTS.map((m) => [m, m === 'ramp' ? 'On a platform' : 'Buried'] as const)} onChange={(mount) => setEnv({ mount })} />
          <Slider label="Detail" value={env.detail} min={0} max={1} step={0.05} onChange={(detail) => setEnv({ detail })} />
          <button type="button" className="vw-reset" onClick={() => set({ env: null })} disabled={!s.env}>
            Back to the planet's own
          </button>
        </Group>

        <Group title="Time">
          <label className="vw-row">
            <span>Live</span>
            <input type="checkbox" checked={s.live} onChange={(e) => set({ live: e.target.checked })} />
            <output>{planetClock(clock.hour)}</output>
          </label>
          <Slider label="Hour" value={picked.hour} min={0} max={24} step={0.05} shown={planetClock(picked.hour)} onChange={(hour) => set({ ...picked, hour, at: null, live: false })} />
          <Slider
            label="Day"
            value={picked.days}
            min={-30}
            max={30}
            step={1}
            shown={`${picked.days >= 0 ? '+' : ''}${picked.days}`}
            onChange={(days) => set({ ...picked, days, at: null, live: false })}
          />
          <Slider label="Day length" value={env.day.minutes} min={2} max={1440} step={1} shown={`${env.day.minutes} min`} onChange={(minutes) => setEnv({ day: { ...env.day, minutes } })} />
          <Slider label="Latitude" value={env.day.latitude} min={-80} max={80} step={1} shown={`${env.day.latitude}°`} onChange={(latitude) => setEnv({ day: { ...env.day, latitude } })} />
          <Slider label="Moons" value={env.moons} min={0} max={3} step={1} onChange={(moons) => setEnv({ moons })} />
        </Group>

        <Group title="Weather">
          <Pick label="Weather" value={s.weather} options={[['', `The planet's own (${WEATHER_LABELS[weatherNow.kind]})`], ...WEATHERS.map((w) => [w, WEATHER_LABELS[w]] as const)] as const} onChange={(weather) => set({ weather })} />
        </Group>

        <Group title="Puddles">
          <label className="vw-row">
            <span>Set by hand</span>
            <input type="checkbox" checked={s.water.on} onChange={(e) => setWater({ on: e.target.checked })} />
            <output>{s.water.on ? '' : 'the weather'}</output>
          </label>
          <Slider label="How full" value={s.water.on ? s.water.puddles : own.puddles} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.puddles : own.puddles)} onChange={(puddles) => setWater({ on: true, puddles })} />
          <Slider label="Flood" value={s.water.on ? s.water.flood : own.flood} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.flood : own.flood)} onChange={(flood) => setWater({ on: true, flood })} />
          <Slider label="Rain on them" value={s.water.on ? s.water.rain : weatherNow.rain} min={0} max={1} step={0.01} shown={pct(s.water.on ? s.water.rain : weatherNow.rain)} onChange={(rain) => setWater({ on: true, rain })} />
          <p className="vw-note">
            Full, this ground&apos;s puddles cover {pct(capacity)} of it (its seed and soil); a flood, up to {pct(FLOOD_COVER)}
            {standing > 0 ? `; a marsh, ${pct(standing)} even when dry` : ''}. Moving a slider sets them by hand. Under snow (over 30 %) there
            are none.
          </p>
          <button type="button" className="vw-reset" onClick={() => setWater({ on: false })} disabled={!s.water.on}>
            Back to the weather&apos;s own
          </button>
        </Group>

        <Group title="Air">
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
          <Pick label="Sky" value={env.sky} options={[['atmosphere', 'Computed from the air'], ['painted', "The planet's painted sky"]] as const} onChange={(sky) => setEnv({ sky })} />
          <Slider
            label="Pressure"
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
              value={env.atmosphere.gases[g]}
              min={0}
              max={1}
              step={0.001}
              shown={`${Math.round((env.atmosphere.gases[g] / totalGas) * 1000) / 10} %`}
              onChange={(v) => setAir({ gases: { ...env.atmosphere.gases, [g]: v } })}
            />
          ))}
          <Slider label="Dust" value={env.atmosphere.dust} min={0} max={1} step={0.01} onChange={(dust) => setAir({ dust })} />
          <Slider label="Haze" value={env.atmosphere.haze} min={0} max={1} step={0.01} onChange={(haze) => setAir({ haze })} />
          <Slider label="Clouds" value={env.atmosphere.clouds} min={0} max={1} step={0.01} onChange={(clouds) => setAir({ clouds })} />
          <p className="vw-note">Mean temperature {Math.round(surfaceTemperature(env))} °C</p>
        </Group>

        <Group title="Star">
          <Slider label="Temperature" value={env.star.temperature} min={2000} max={15000} step={50} shown={`${env.star.temperature} K`} onChange={(temperature) => setEnv({ star: { ...env.star, temperature } })} />
          <Slider label="Light × Earth's" value={env.star.insolation} min={0.01} max={5} step={0.01} shown={`${+env.star.insolation.toFixed(2)}`} onChange={(insolation) => setEnv({ star: { ...env.star, insolation } })} />
        </Group>

        <Group title="Gas giant">
          <Pick
            label="Giant"
            value={s.giant.mode === 'kind' ? s.giant.kind : s.giant.mode}
            options={[['seed', "The seed's"], ['none', 'None'], ...GIANT_KINDS.map((k) => [k, GIANT_LABELS[k]] as const)] as const}
            onChange={(v) => (v === 'seed' || v === 'none' ? set({ giant: { mode: v } }) : setGiant({ kind: v as GiantKind }))}
          />
          {giantKind && (
            <>
              <Slider label="Size" value={giantKind.size} min={30} max={700} step={5} shown={`${giantKind.size} px`} onChange={(size) => setGiant({ size })} />
              <Slider label="Altitude" value={giantKind.altitude} min={-10} max={80} step={1} shown={`${giantKind.altitude}°`} onChange={(altitude) => setGiant({ altitude })} />
              <Slider label="Across" value={giantKind.across} min={-1} max={1} step={0.01} onChange={(across) => setGiant({ across })} />
              <Slider label="Tilt" value={giantKind.tilt} min={-70} max={70} step={1} shown={`${giantKind.tilt}°`} onChange={(tilt) => setGiant({ tilt })} />
            </>
          )}
        </Group>

        <Group title="Gate">
          <label className="vw-row">
            <span>Open</span>
            <input type="checkbox" checked={s.open} onChange={(e) => set({ open: e.target.checked })} />
          </label>
          {!s.open && <Slider label="Chevrons lit" value={s.chevrons} min={0} max={7} step={1} onChange={(chevrons) => set({ chevrons })} />}
          <Pick label="Screen" value={s.frame} options={Object.keys(FRAMES).map((f) => [f as FrameName, f] as const)} onChange={(frame) => set({ frame })} />
        </Group>

        <button type="button" className="vw-reset" onClick={() => setS({ ...DEFAULTS, planetId: s.planetId })}>
          Reset everything
        </button>
      </aside>
    </div>
  );
}
