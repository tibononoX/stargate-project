// The planet designer: what the player chooses (seed, biome, bedrock, mount, detail) and what the seed makes
// of it, shown, not set by hand: the hills and ground take the biome's colours, and the air, sky, star, day
// and moons are rolled by the seed to suit the biome. A live preview with an hour slider and a weather
// preview. Used by signup and by the planet editor.
// For an account with the full editor (a perk, the server's ACCOUNT_PERKS), the world is set by hand instead:
// the sky (computed or painted), the air (presets, pressure, gases, dust, haze, clouds), the star, the day and
// the moons, the sliders the editor had before the seed rolled them; and a fixed seed (another perk) is shown,
// not changed.
import {
  ATMOSPHERE_PRESETS,
  GIANT_KINDS,
  RING_MATERIALS,
  RING_LABELS,
  giantColor,
  offsetForHour,
  orbitOfSize,
  skyClock,
  BIOMES,
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  GIANT_LABELS,
  GIANT_ORBIT_LABELS,
  REALISM_MESSAGES,
  ROCKS,
  ROCK_LABELS,
  WEATHERS,
  WEATHER_LABELS,
  climate,
  planetGiant,
  weatherAt,
  biomeColors,
  normalizedGases,
  realismNotes,
  resolveEnvironment,
  rockOf,
  VARIANTS,
  VARIANT_LABELS,
  variantOf,
  surfaceTemperature,
  SEASON_LABELS,
  isSeasonal,
  offsetForYearPhase,
  seasonNow,
  yearLength,
  yearOf,
  yearPhase,
  type AtmospherePreset,
  type Environment,
  type Gas,
  type GiantChoice,
  type Rgb,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import type { Veil } from '../lib/gateLight.ts';
import { DEFAULT_COLORS } from '../lib/gradient.ts';
import { serverNow } from '../lib/store.ts';
import { GateArt } from './gate/GateArt.tsx';
import { GradientPicker } from './GradientPicker.tsx';
import { PlanetScene } from './PlanetScene.tsx';

export type PlanetLook = { seed: number; colors: { front: string; mid: string; sky: string }; environment: Environment };

const randomSeed = () => Math.floor(Math.random() * 1_000_000);

const round = (v: number, digits = 3) => Number(v.toPrecision(digits));

// The full editor's log sliders: 0 is "none", then a range of powers of ten.
const logSlider = (lo: number, hi: number) => ({
  toValue: (p: number) => (p <= 0 ? 0 : Math.pow(10, lo + (hi - lo) * p)),
  toPosition: (v: number) => (v <= 0 ? 0 : Math.max(0.001, Math.min(1, (Math.log10(v) - lo) / (hi - lo)))),
});
const PRESSURE = logSlider(-3, 2);
const GAS = logSlider(-6, 0);
const INSOLATION = logSlider(-2, Math.log10(5));
const DAY = logSlider(Math.log10(2), Math.log10(1440));
const YEAR = logSlider(0, Math.log10(2000));

function percent(fraction: number): string {
  if (fraction <= 0) return '0';
  if (fraction >= 0.01) return `${round(fraction * 100, 3)} %`;
  if (fraction >= 0.0001) return `${round(fraction * 100, 2)} %`;
  return `${round(fraction * 1e6, 2)} ppm`;
}

function duration(minutes: number): string {
  if (minutes < 60) return `${Math.round(minutes)} min`;
  const h = Math.floor(minutes / 60);
  const m = Math.round(minutes - h * 60);
  return m ? `${h} h ${m} min` : `${h} h`;
}

function starClass(t: number): string {
  if (t < 3700) return 'M, red dwarf';
  if (t < 5200) return 'K, orange';
  if (t < 6000) return 'G, like the Sun';
  if (t < 7500) return 'F, yellow-white';
  if (t < 10000) return 'A, white';
  return 'B, blue-white';
}

function Slider(props: {
  label: string;
  value: number;
  shown: string;
  min?: number;
  max?: number;
  step?: number;
  onChange: (value: number) => void;
}) {
  return (
    <label className="designer-slider">
      <span>{props.label}</span>
      <input type="range" min={props.min ?? 0} max={props.max ?? 1} step={props.step ?? 0.001} value={props.value} onChange={(e) => props.onChange(e.target.valueAsNumber)} />
      <output>{props.shown}</output>
    </label>
  );
}

/** Where the gate page puts the gate on a 1920 × 1080 screen. */
const PREVIEW_GATE = { cx: 960, top: 54, size: 650 };

/** The preview box: the real scene, scaled down, at the hour the slider picks (or now). */
export function PlanetPreview({ look }: { look: PlanetLook }) {
  const box = useRef<HTMLDivElement>(null);
  const [scale, setScale] = useState(0.25);
  const [hour, setHour] = useState<number | null>(null);
  const [light, setLight] = useState<Rgb | null>(null);
  const [veil, setVeil] = useState<Veil | null>(null);
  const [weather, setWeather] = useState<WeatherKind | ''>('');
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    const fit = () => setScale(el.clientWidth / 1920);
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  const env = look.environment;
  const dayMs = env.day.minutes * 60_000;
  let time: number | undefined;
  if (hour !== null) {
    const days = serverNow() / dayMs + env.day.offset;
    time = (Math.floor(days) + hour / 24 - env.day.offset) * dayMs;
  }
  return (
    <div className="designer-preview">
      <div className="designer-frame" ref={box}>
        <div style={{ transform: `scale(${scale})`, transformOrigin: '0 0', width: 1920, height: 1080, position: 'absolute' }}>
          <PlanetScene
            planet={{ seed: look.seed, colors: { ...biomeColors(env, look.seed), sky: look.colors.sky }, alarm: false }}
            environment={env}
            {...(time === undefined ? {} : { time })}
            frame={{ width: 1920, height: 1080, viewportWidth: 1920, viewportHeight: 1080 }}
            gate={PREVIEW_GATE}
            onLight={(l, v) => {
              setLight(l);
              setVeil(v);
            }}
            {...(weather ? { weather } : {})}
          />
          <div className="designer-gate" style={{ left: PREVIEW_GATE.cx - PREVIEW_GATE.size / 2, top: PREVIEW_GATE.top }}>
            <GateArt size={PREVIEW_GATE.size} still light={light} veil={veil} />
          </div>
        </div>
      </div>
      <div className="designer-time">
        <Slider label="Preview the hour" value={hour ?? 12} min={0} max={24} step={0.05} shown={hour === null ? 'now' : `${Math.floor(hour)}h${String(Math.floor((hour % 1) * 60)).padStart(2, '0')}`} onChange={setHour} />
        <button type="button" className="link" onClick={() => setHour(null)} disabled={hour === null}>
          Now
        </button>
      </div>
      <label className="field designer-weather">
        <span>Weather</span>
        <select value={weather} onChange={(e) => setWeather(e.target.value as WeatherKind | '')}>
          <option value="">As it is now ({WEATHER_LABELS[weatherAt(env, look.seed, time ?? serverNow()).kind]})</option>
          {WEATHERS.map((w) => (
            <option key={w} value={w}>
              Preview: {WEATHER_LABELS[w]}
            </option>
          ))}
        </select>
        <span className="hint">
          Usual here:{' '}
          {Object.entries(climate(env))
            .sort((a, b) => b[1] - a[1])
            .filter(([, share]) => share >= 0.01)
            .map(([w, share]) => `${WEATHER_LABELS[w as WeatherKind].toLowerCase()} ${Math.round(share * 100)} %`)
            .join(', ')}
          . The weather follows the biome and the air, the same for everyone on the planet.
        </span>
      </label>
    </div>
  );
}

export function PlanetDesigner({
  look: given,
  onChange: emit,
  errors = {},
  full = false,
  seedFixed = false,
}: {
  look: PlanetLook;
  onChange: (look: PlanetLook) => void;
  errors?: Record<string, string | undefined>;
  /** The full editor (a perk): the world set by hand. */
  full?: boolean;
  /** The planet's seed, its own for good (unique; the planet editor's, but for the super admin): shown, not changed. */
  seedFixed?: boolean;
}) {
  // The hills and ground always follow the biome (and the star, for plants) and the seed.
  // The air, sky, star, day and moons come from the seed (for the biome), the hills and ground from the biome.
  const withLand = (l: PlanetLook): PlanetLook => {
    const environment = resolveEnvironment(l.environment, l.seed);
    return { ...l, environment, colors: { ...biomeColors(environment, l.seed), sky: l.colors.sky } };
  };
  const look = withLand(given);
  const onChange = (next: PlanetLook) => emit(withLand(next));
  const env = look.environment;
  const air = env.atmosphere;
  const giant = planetGiant(look.seed, look.environment);
  const setEnv = (patch: Partial<Environment>) => onChange({ ...look, environment: { ...env, ...patch } });
  const mix = normalizedGases(air);
  const temperature = surfaceTemperature(env);
  const notes = realismNotes(env);

  return (
    <div className="designer">
      <PlanetPreview look={look} />
      <p className="designer-climate" aria-live="polite">
        Surface ≈ {Math.round(temperature)} °C
        {notes.length > 0 && (
          <span className="designer-notes">
            {notes.map((n) => (
              <span key={n}>{REALISM_MESSAGES[n]}</span>
            ))}
          </span>
        )}
      </p>

      <fieldset>
        <legend>Landscape</legend>
        <label className="field">
          <span>Seed (shapes the hills and everything on them)</span>
          <span className="row">
            <input type="number" value={look.seed} disabled={seedFixed} onChange={(e) => onChange({ ...look, seed: Math.trunc(Number(e.target.value)) || 0 })} />
            {!seedFixed && (
              <button type="button" onClick={() => onChange({ ...look, seed: randomSeed() })}>
                Random
              </button>
            )}
          </span>
          {seedFixed ? (
            <span className="hint">The planet's seed, its own for good: no other planet has it.</span>
          ) : (
            <span className="hint">Each planet has a seed of its own: choose well, it stays.</span>
          )}
          {errors['planet.seed'] && <span className="form-error">{errors['planet.seed']}</span>}
        </label>
        <label className="field">
          <span>Biome</span>
          <select value={env.biome} onChange={(e) => setEnv({ biome: e.target.value as Environment['biome'], variant: undefined })}>
            {BIOMES.map((b) => (
              <option key={b} value={b}>
                {BIOME_LABELS[b]}
              </option>
            ))}
          </select>
        </label>
        {isSeasonal(env.biome) ? (
          // A seasonal biome's look is its season's: the year turns it (shared calendar.ts), no pick.
          <p className="field hint">
            Its look follows the seasons of its year: {(() => { const season = seasonNow(env, look.seed, serverNow()); return season ? `${SEASON_LABELS[season].toLowerCase()} now` : 'no seasons on an upright planet'; })()}.
          </p>
        ) : (
          <label className="field">
            <span>Look (a version of the biome)</span>
            <select value={env.variant && (VARIANTS[env.biome] as readonly string[]).includes(env.variant) ? env.variant : ''} onChange={(e) => setEnv({ variant: e.target.value || undefined })}>
              <option value="">By the seed ({VARIANT_LABELS[variantOf({ ...env, variant: undefined }, look.seed)]})</option>
              {VARIANTS[env.biome].map((v) => (
                <option key={v} value={v}>
                  {VARIANT_LABELS[v]}
                </option>
              ))}
            </select>
          </label>
        )}
        <label className="field">
          <span>Bedrock (the stones, and the shapes of the far land)</span>
          <select value={env.rock ?? ''} onChange={(e) => setEnv({ rock: (e.target.value || undefined) as Environment['rock'] })}>
            <option value="">Usual for the biome ({ROCK_LABELS[rockOf({ ...env, rock: undefined }, look.seed)]})</option>
            {ROCKS.map((r) => (
              <option key={r} value={r}>
                {ROCK_LABELS[r]}
              </option>
            ))}
          </select>
        </label>
        <div className="dial-mode" role="radiogroup" aria-label="The gate stands">
          <label>
            <input type="radio" name="mount" checked={env.mount === 'ramp'} onChange={() => setEnv({ mount: 'ramp' })} /> Gate on a stone platform with steps
          </label>
          <label>
            <input type="radio" name="mount" checked={env.mount === 'buried'} onChange={() => setEnv({ mount: 'buried' })} /> Gate sunk in the ground
          </label>
        </div>
        <Slider label="Detail" value={env.detail} shown={`${Math.round(env.detail * 100)} %`} onChange={(detail) => setEnv({ detail })} />
        <div className="designer-land" aria-label="Colours of the land">
          <span className="designer-swatch" style={{ background: look.colors.mid }} title="Hills" />
          <span className="designer-swatch" style={{ background: look.colors.front }} title="Ground" />
          <span className="hint">Hills and ground take the biome's colours (plants grow the colour of their star's light).</span>
        </div>
      </fieldset>

      {full ? (
        <WorldEditor look={look} onChange={onChange} errors={errors} />
      ) : (
      <fieldset>
        <legend>The world</legend>
        <p className="hint">
          Rolled by the seed to suit the biome, like a real planet's: its air, sky, star, day and moons.
          {!seedFixed && ' Change the seed to roll another world.'}
        </p>
        <dl className="designer-facts">
          <dt>Air</dt>
          <dd>
            {air.pressure <= 0
              ? 'None: an airless world, black sky'
              : `${round(air.pressure, 2)} bar: ${GASES.filter((g) => mix[g] >= 0.001)
                  .sort((a, b) => mix[b] - mix[a])
                  .slice(0, 4)
                  .map((g) => `${GAS_LABELS[g].split(' ').slice(0, -1).join(' ').toLowerCase()} ${percent(mix[g])}`)
                  .join(', ')}`}
          </dd>
          {air.pressure > 0 && (
            <>
              <dt>Sky</dt>
              <dd>
                {air.clouds < 0.15 ? 'Mostly clear' : air.clouds < 0.45 ? 'Some cloud' : air.clouds < 0.7 ? 'Often cloudy' : 'Overcast'}
                {air.dust >= 0.25 ? ', dusty' : ''}
                {air.haze >= 0.3 ? ', hazy' : ''}
              </dd>
            </>
          )}
          <dt>Star</dt>
          <dd>
            {env.star.temperature} K ({starClass(env.star.temperature)}), light × {round(env.star.insolation, 2)}
          </dd>
          <dt>Day</dt>
          <dd>
            {duration(env.day.minutes)}, the gate at {Math.abs(Math.round(env.day.latitude))}° {env.day.latitude < 0 ? 'south' : 'north'}
          </dd>
          <dt>Year</dt>
          <dd>
            {(() => {
              const y = yearOf(env, look.seed);
              const season = seasonNow(env, look.seed, serverNow());
              return `${yearLength(y.hours)}${giant ? ', with its giant' : ''}, its axis tilted ${Math.round(y.tilt)}°${season ? `; ${SEASON_LABELS[season].toLowerCase()} now` : ''}`;
            })()}
          </dd>
          <dt>Moons</dt>
          <dd>{env.moons === 0 ? 'None' : env.moons}</dd>
          {giant && (
            <>
              <dt>Orbits</dt>
              <dd>
                {GIANT_LABELS[giant.kind]}, {GIANT_ORBIT_LABELS[giant.orbit]}
              </dd>
            </>
          )}
        </dl>
      </fieldset>
      )}
    </div>
  );
}

/**
 * The full editor's world (a perk): everything the seed would roll, by hand. Touching any of it marks the world
 * as chosen (`world: 'chosen'`), which the server keeps for accounts with the perk; "Roll it from the seed" goes
 * back to the seed's world.
 */
function WorldEditor({ look, onChange, errors }: { look: PlanetLook; onChange: (look: PlanetLook) => void; errors: Record<string, string | undefined> }) {
  const env = look.environment;
  const air = env.atmosphere;
  const chosen = env.world === 'chosen';
  const setEnv = (patch: Partial<Environment>) => onChange({ ...look, environment: { ...env, ...patch, world: 'chosen' } });
  const setAir = (patch: Partial<Environment['atmosphere']>) => setEnv({ atmosphere: { ...air, ...patch } });
  const setGas = (gas: Gas, value: number) => setAir({ gases: { ...air.gases, [gas]: round(value, 4) } });
  const reroll = () => {
    const { world: _world, ...seeded } = env;
    onChange({ ...look, environment: seeded });
  };
  const mix = normalizedGases(air);
  const now = serverNow();
  const hour = skyClock(env, look.seed, now).hour;

  return (
    <>
      <fieldset>
        <legend>Sky and atmosphere</legend>
        <p className="hint">
          {chosen ? 'Set by hand: the seed no longer rolls this world.' : 'Rolled by the seed for now: change anything to set it by hand.'}{' '}
          {chosen && (
            <button type="button" className="link" onClick={reroll}>
              Roll it from the seed again
            </button>
          )}
        </p>
        <div className="dial-mode" role="radiogroup" aria-label="Sky">
          <label>
            <input type="radio" name="sky" checked={env.sky === 'atmosphere'} onChange={() => setEnv({ sky: 'atmosphere' })} /> Computed from the air
          </label>
          <label>
            <input type="radio" name="sky" checked={env.sky === 'painted'} onChange={() => setEnv({ sky: 'painted' })} /> Painted by day
          </label>
        </div>
        {env.sky === 'painted' && (
          <GradientPicker
            label="Sky colour"
            value={look.colors.sky}
            fallback={DEFAULT_COLORS.sky}
            error={errors['planet.colors.sky']}
            onChange={(css) => onChange({ ...look, colors: { ...look.colors, sky: css }, environment: { ...env, world: 'chosen' } })}
          />
        )}
        <div className="designer-presets">
          {(Object.entries(ATMOSPHERE_PRESETS) as [AtmospherePreset, (typeof ATMOSPHERE_PRESETS)[AtmospherePreset]][]).map(([key, preset]) => (
            <button key={key} type="button" onClick={() => setEnv({ atmosphere: structuredClone(preset.atmosphere) })}>
              {preset.label}
            </button>
          ))}
        </div>
        <Slider label="Pressure" value={PRESSURE.toPosition(air.pressure)} shown={air.pressure <= 0 ? 'none' : `${round(air.pressure, 2)} bar`} onChange={(p) => setAir({ pressure: round(PRESSURE.toValue(p), 3) })} />
        {GASES.map((gas) => (
          <Slider key={gas} label={GAS_LABELS[gas]} value={GAS.toPosition(air.gases[gas])} shown={percent(mix[gas])} onChange={(p) => setGas(gas, GAS.toValue(p))} />
        ))}
        <Slider label="Dust" value={air.dust} shown={`${Math.round(air.dust * 100)} %`} onChange={(dust) => setAir({ dust })} />
        <Slider label="Haze" value={air.haze} shown={`${Math.round(air.haze * 100)} %`} onChange={(haze) => setAir({ haze })} />
        <Slider label="Clouds" value={air.clouds} shown={`${Math.round(air.clouds * 100)} %`} onChange={(clouds) => setAir({ clouds })} />
      </fieldset>

      <fieldset>
        <legend>Star and day</legend>
        <Slider
          label="Star temperature"
          value={env.star.temperature}
          min={2400}
          max={12000}
          step={50}
          shown={`${env.star.temperature} K (${starClass(env.star.temperature)})`}
          onChange={(temperature) => setEnv({ star: { ...env.star, temperature } })}
        />
        <Slider
          label="Starlight (Earth = 1)"
          value={INSOLATION.toPosition(env.star.insolation)}
          min={0.001}
          shown={`× ${round(env.star.insolation, 2)}`}
          onChange={(p) => setEnv({ star: { ...env.star, insolation: round(Math.max(0.01, INSOLATION.toValue(p)), 3) } })}
        />
        <Slider
          label="Length of a day"
          value={DAY.toPosition(env.day.minutes)}
          min={0.001}
          shown={duration(env.day.minutes)}
          onChange={(p) => {
            // The local time stays where it is: only the pace of the day changes.
            const minutes = round(Math.max(2, DAY.toValue(p)), 3);
            setEnv({ day: { ...env.day, minutes, offset: offsetForHour(minutes, hour, now) } });
          }}
        />
        <Slider
          label="Local time now"
          value={hour}
          min={0}
          max={23.99}
          step={0.05}
          shown={`${String(Math.floor(hour)).padStart(2, '0')}:${String(Math.floor((hour % 1) * 60)).padStart(2, '0')}, then the day goes on`}
          onChange={(h) => setEnv({ day: { ...env.day, offset: offsetForHour(env.day.minutes, h, serverNow()) } })}
        />
        <Slider label="Latitude of the gate" value={env.day.latitude} min={-80} max={80} step={1} shown={`${env.day.latitude}°`} onChange={(latitude) => setEnv({ day: { ...env.day, latitude } })} />
        <Slider label="Moons" value={env.moons} min={0} max={3} step={1} shown={String(env.moons)} onChange={(moons) => setEnv({ moons })} />
      </fieldset>
      <YearEditor look={look} setEnv={setEnv} />
      <GiantEditor look={look} onChange={onChange} />
      <p className="hint">The weather, the puddles and the snow follow this world's air, warmth and biome, through their own cycles.</p>
    </>
  );
}

/**
 * The full editor's year (shared calendar.ts): its length, the axis's tilt (how high the summer sun climbs and how
 * low the winter's sinks at the gate's latitude), and the time of year now, the year going on from there.
 */
function YearEditor({ look, setEnv }: { look: PlanetLook; setEnv: (patch: Partial<Environment>) => void }) {
  const env = look.environment;
  const year = yearOf(env, look.seed);
  const now = serverNow();
  const phase = yearPhase(env, look.seed, now);
  const season = seasonNow(env, look.seed, now);
  const setYear = (patch: Partial<typeof year>) => setEnv({ year: { ...year, ...patch } });
  return (
    <fieldset>
      <legend>Year and seasons</legend>
      <Slider
        label="Length of a year"
        value={YEAR.toPosition(year.hours)}
        min={0.001}
        shown={yearLength(year.hours)}
        onChange={(p) => {
          // The time of year stays where it is: only the pace of the year changes.
          const hours = round(Math.min(2000, Math.max(1, YEAR.toValue(p))), 3);
          setYear({ hours, offset: offsetForYearPhase(hours, phase, now) });
        }}
      />
      <Slider label="Tilt of the axis" value={year.tilt} min={0} max={90} step={0.5} shown={`${year.tilt}°${year.tilt < 3 ? ': no seasons' : ''}`} onChange={(tilt) => setYear({ tilt })} />
      <Slider
        label="Time of year now"
        value={phase}
        min={0}
        max={0.999}
        step={0.005}
        shown={`${season ? SEASON_LABELS[season] : 'No seasons'} (day ${Math.floor(phase * ((year.hours * 60) / env.day.minutes)) + 1} of ${Math.max(1, Math.round((year.hours * 60) / env.day.minutes))}), then the year goes on`}
        onChange={(p) => setYear({ offset: offsetForYearPhase(year.hours, p, serverNow()) })}
      />
      <p className="hint">At the gate's latitude, the tilt sets how high the sun climbs in summer and how low it stays in winter (with polar days and nights near the poles). The forest, the taiga, the tundra and the savanna take their season's look.</p>
    </fieldset>
  );
}

const hexOf = ({ r, g, b }: Rgb) => `#${[r, g, b].map((v) => Math.round(v).toString(16).padStart(2, '0')).join('')}`;

/**
 * The full editor's gas giant: the seed's, none, or one chosen part by part (its model, size, and so orbit,
 * colour, tilt, storm, rings); each part not chosen comes from the seed, and it moves in the sky as any giant does.
 */
function GiantEditor({ look, onChange }: { look: PlanetLook; onChange: (look: PlanetLook) => void }) {
  const env = look.environment;
  const chosen = env.giant;
  const seeds = planetGiant(look.seed, { ...env, world: undefined });
  const shown = planetGiant(look.seed, env);
  const setGiant = (next: Environment['giant']) => {
    const { giant: _giant, ...rest } = env;
    onChange({ ...look, environment: { ...rest, ...(next === undefined ? {} : { giant: next }), world: 'chosen' } });
  };
  const choice: GiantChoice = typeof chosen === 'object' ? chosen : {};
  const setPart = (patch: Partial<GiantChoice>) => setGiant({ ...choice, ...patch });
  const without = (key: keyof GiantChoice) => {
    const { [key]: _gone, ...rest } = choice;
    setGiant(rest);
  };
  const mode = chosen === undefined ? 'seed' : chosen === 'none' ? 'none' : 'chosen';
  const rings = choice.rings;

  return (
    <fieldset>
      <legend>Gas giant</legend>
      <label className="field">
        <span>The planet orbits</span>
        <select value={mode} onChange={(e) => setGiant(e.target.value === 'seed' ? undefined : e.target.value === 'none' ? 'none' : {})}>
          <option value="seed">The seed's ({seeds ? GIANT_LABELS[seeds.kind] : 'no giant'})</option>
          <option value="none">No giant</option>
          <option value="chosen">A giant of my choosing</option>
        </select>
      </label>
      {mode === 'chosen' && shown && (
        <>
          <p className="hint">Each part left to the seed is rolled by it; the giant rises, sets or sways in the sky as any does.</p>
          <label className="field">
            <span>Model</span>
            <select value={choice.kind ?? ''} onChange={(e) => (e.target.value ? setPart({ kind: e.target.value as GiantChoice['kind'] }) : without('kind'))}>
              <option value="">The seed's ({GIANT_LABELS[shown.kind]})</option>
              {GIANT_KINDS.map((k) => (
                <option key={k} value={k}>
                  {GIANT_LABELS[k]}
                </option>
              ))}
            </select>
          </label>
          <Slider label="Size in the sky" value={shown.size} min={45} max={620} step={5} shown={`${Math.round(shown.size)} px, ${GIANT_ORBIT_LABELS[orbitOfSize(shown.size)]}`} onChange={(size) => setPart({ size })} />
          <label className="designer-slider">
            <span>Colour</span>
            <span className="row">
              <input type="checkbox" checked={choice.color !== undefined} onChange={(e) => (e.target.checked ? setPart({ color: hexOf(giantColor(shown)) }) : without('color'))} aria-label="A colour of my choosing" />
              <input type="color" value={choice.color ?? hexOf(giantColor(shown))} disabled={choice.color === undefined} onChange={(e) => setPart({ color: e.target.value })} />
            </span>
            <output>{choice.color === undefined ? "the seed's" : choice.color}</output>
          </label>
          <Slider label="Tilt" value={shown.tilt} min={-70} max={70} step={1} shown={`${Math.round(shown.tilt)}°`} onChange={(tilt) => setPart({ tilt })} />
          <label className="field">
            <span>Great storm</span>
            <select value={choice.storm === undefined ? '' : choice.storm ? 'yes' : 'no'} onChange={(e) => (e.target.value ? setPart({ storm: e.target.value === 'yes' }) : without('storm'))}>
              <option value="">The seed's ({shown.spot ? 'one' : 'none'})</option>
              <option value="yes">One</option>
              <option value="no">None</option>
            </select>
          </label>
          <label className="field">
            <span>Rings</span>
            <select
              value={rings === undefined ? '' : rings === 'none' ? 'none' : (rings.material ?? 'seed-material')}
              onChange={(e) => {
                const v = e.target.value;
                if (!v) without('rings');
                else if (v === 'none') setPart({ rings: 'none' });
                else setPart({ rings: { ...(typeof rings === 'object' ? rings : {}), material: v as (typeof RING_MATERIALS)[number] } });
              }}
            >
              <option value="">The seed's ({shown.rings ? RING_LABELS[shown.rings.material] : 'none'})</option>
              <option value="none">None</option>
              {RING_MATERIALS.map((m) => (
                <option key={m} value={m}>
                  {RING_LABELS[m][0]!.toUpperCase() + RING_LABELS[m].slice(1)}
                </option>
              ))}
            </select>
          </label>
          {typeof rings === 'object' && shown.rings && (
            <>
              <Slider label="Ring width" value={shown.rings.outer - shown.rings.inner} min={0.05} max={2} step={0.01} shown={`× ${round(shown.rings.outer - shown.rings.inner, 2)} its radius`} onChange={(width) => setPart({ rings: { ...rings, width } })} />
              <Slider label="Rings open" value={shown.rings.open} min={0.02} max={0.6} step={0.01} shown={`${Math.round(shown.rings.open * 100)} %`} onChange={(open) => setPart({ rings: { ...rings, open } })} />
            </>
          )}
        </>
      )}
    </fieldset>
  );
}
