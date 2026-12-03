// The planet designer: the landscape (seed, biome, bedrock, detail; the hills and ground take the biome's colours),
// the sky (computed or painted), the
// atmosphere (presets, pressure, gases, dust, haze, clouds), the star and the day, with a live preview
// and a time slider and a weather preview. Used by signup and by the planet editor. Hints say where the choices disagree with
// physics (a forest at −60 °C); nothing is refused for that.
import {
  ATMOSPHERE_PRESETS,
  BIOMES,
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  REALISM_MESSAGES,
  ROCKS,
  ROCK_LABELS,
  WEATHERS,
  WEATHER_LABELS,
  climate,
  weatherAt,
  biomeColors,
  normalizedGases,
  realismNotes,
  rockOf,
  surfaceTemperature,
  type AtmospherePreset,
  type Environment,
  type Gas,
  type Rgb,
  type WeatherKind,
} from '@stargate/shared';
import { useEffect, useRef, useState } from 'react';
import { DEFAULT_COLORS } from '../lib/gradient.ts';
import { serverNow } from '../lib/store.ts';
import { GateArt } from './gate/GateArt.tsx';
import { GradientPicker } from './GradientPicker.tsx';
import { PlanetScene } from './PlanetScene.tsx';

export type PlanetLook = { seed: number; colors: { front: string; mid: string; sky: string }; environment: Environment };

const randomSeed = () => Math.floor(Math.random() * 1_000_000);

// Log sliders: 0 is "none", then a range of powers of ten.
const logSlider = (lo: number, hi: number) => ({
  toValue: (p: number) => (p <= 0 ? 0 : Math.pow(10, lo + (hi - lo) * p)),
  toPosition: (v: number) => (v <= 0 ? 0 : Math.max(0.001, Math.min(1, (Math.log10(v) - lo) / (hi - lo)))),
});
const PRESSURE = logSlider(-3, 2);
const GAS = logSlider(-6, 0);
const INSOLATION = logSlider(-2, Math.log10(5));
const DAY = logSlider(Math.log10(2), Math.log10(1440));

const round = (v: number, digits = 3) => Number(v.toPrecision(digits));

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
            onLight={setLight}
            {...(weather ? { weather } : {})}
          />
          <div className="designer-gate" style={{ left: PREVIEW_GATE.cx - PREVIEW_GATE.size / 2, top: PREVIEW_GATE.top }}>
            <GateArt size={PREVIEW_GATE.size} still light={light} />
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

export function PlanetDesigner({ look: given, onChange: emit, errors = {} }: { look: PlanetLook; onChange: (look: PlanetLook) => void; errors?: Record<string, string | undefined> }) {
  // The hills and ground always follow the biome (and the star, for plants) and the seed.
  const withLand = (l: PlanetLook): PlanetLook => ({ ...l, colors: { ...biomeColors(l.environment, l.seed), sky: l.colors.sky } });
  const look = withLand(given);
  const onChange = (next: PlanetLook) => emit(withLand(next));
  const env = look.environment;
  const air = env.atmosphere;
  const setEnv = (patch: Partial<Environment>) => onChange({ ...look, environment: { ...env, ...patch } });
  const setAir = (patch: Partial<Environment['atmosphere']>) => setEnv({ atmosphere: { ...air, ...patch } });
  const setGas = (gas: Gas, value: number) => setAir({ gases: { ...air.gases, [gas]: round(value, 4) } });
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
            <input type="number" value={look.seed} onChange={(e) => onChange({ ...look, seed: Math.trunc(Number(e.target.value)) || 0 })} />
            <button type="button" onClick={() => onChange({ ...look, seed: randomSeed() })}>
              Random
            </button>
          </span>
          {errors['planet.seed'] && <span className="form-error">{errors['planet.seed']}</span>}
        </label>
        <label className="field">
          <span>Biome</span>
          <select value={env.biome} onChange={(e) => setEnv({ biome: e.target.value as Environment['biome'] })}>
            {BIOMES.map((b) => (
              <option key={b} value={b}>
                {BIOME_LABELS[b]}
              </option>
            ))}
          </select>
        </label>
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

      <fieldset>
        <legend>Sky and atmosphere</legend>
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
            onChange={(css) => onChange({ ...look, colors: { ...look.colors, sky: css } })}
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
        <Slider label="Length of a day" value={DAY.toPosition(env.day.minutes)} min={0.001} shown={duration(env.day.minutes)} onChange={(p) => setEnv({ day: { ...env.day, minutes: round(Math.max(2, DAY.toValue(p)), 3) } })} />
        <Slider label="Latitude of the gate" value={env.day.latitude} min={-80} max={80} step={1} shown={`${env.day.latitude}°`} onChange={(latitude) => setEnv({ day: { ...env.day, latitude } })} />
        <Slider label="Moons" value={env.moons} min={0} max={3} step={1} shown={String(env.moons)} onChange={(moons) => setEnv({ moons })} />
      </fieldset>
    </div>
  );
}
