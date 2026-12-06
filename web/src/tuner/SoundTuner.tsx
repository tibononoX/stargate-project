// Development page (web/sound.html via soundMain.tsx, not part of the build): the planets' soundscapes (lib/ambience/,
// docs/SOUND_PLAN.md) under any conditions, to listen and tune. A planet (seed, biome and look, its air, Earth's gate
// room), its weather (its own by the clock, one of the weathers, or every figure by hand: the wind, the rain and the
// rest, the lightning, a storm far off), thunder struck on demand at a distance (its flash shown, the thunder after
// its delay), the gate's own sounds over it to judge the mix, the mixer (each layer's level, a mute each, the last
// one-off sounds) and the readouts (the wind in m/s with its gusts, the rain's swing, the speed of sound). The choices
// are kept in this browser.
import {
  ATMOSPHERE_PRESETS, BIOMES, BIOME_LABELS, SEASON_LABELS, VARIANTS, VARIANT_LABELS, WEATHERS, WEATHER_LABELS, deriveEnvironment, lightningAt, nextLightning, seasonAt, seededRandom,
  skyClock, weatherAt, windSpeed, yearOf, yearPhase,
  type AtmospherePreset, type Biome, type Environment, type GatePhase, type GateState, type Season, type Weather, type WeatherKind,
} from '@stargate/shared';
import { useEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { AmbienceMixer } from '../features/AmbienceMixer.tsx';
import { audio } from '../lib/audio.ts';
import { planetPlace, type Place } from '../lib/ambience/engine.ts';
import { conditionsAt, groundMoment, landInWind, landRoll, lifeMoment, stormBase, thunderAir, thunderOf, thunderSpl, thunderThrough, type Conditions } from '../lib/ambience/score.ts';
import { activity } from '../lib/ambience/life.ts';
import { gatePlaceOf, hushOf } from '../lib/ambience/gate.ts';
import { eventsPerMinute, textureLevel } from '../lib/ambience/ground.ts';
import { THUNDER_TUNING, type ThunderTuning } from '../lib/ambience/thunder.ts';
import { soundWorld } from '../lib/ambience/world.ts';
import { onBeat } from '../lib/frameClock.ts';
import { VOLUME_STEP, gainOf, sliderPosition, volumeShown } from '../lib/volume.ts';

const STORE = 'stargate-sound-tuner';

/** A gate by hand (its phase and when it began, its iris), as the server would send it: the tuner's. */
function tunerGate(phase: GatePhase, since: number, iris: boolean): GateState {
  return {
    planetId: 0, phase, direction: phase === 'idle' ? null : 'outbound', since, until: null, timeoutAt: null, dialed: [], chevrons: phase === 'idle' ? 0 : 1,
    litAt: null, peer: null, ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: { closed: iris, movingUntil: null }, queued: [], auto: false, autoAt: null, aborting: false,
  };
}

type Hand = {
  wind: number; rain: number; sleet: number; hail: number; snow: number; snowCover: number; wet: number; puddles: number; dust: number; ash: number; fog: number;
  lightning: number; farStorm: number; temperature: number; showery: number; methane: boolean;
};
type Tune = {
  seed: number; biome: Biome; variant: string; earth: boolean; air: AtmospherePreset; mode: 'own' | 'kind' | 'hand'; kind: WeatherKind; hand: Hand; volume: number; ambienceVolume: number;
  /** The time of day: the planet's own clock, or an hour by hand; the season: its own, or one by hand. */
  clock: 'own' | 'hand'; hour: number; season: Season | 'own';
};

const HAND: Hand = { wind: 0.25, rain: 0, sleet: 0, hail: 0, snow: 0, snowCover: 0, wet: 0, puddles: 0, dust: 0, ash: 0, fog: 0, lightning: 0, farStorm: 0, temperature: 15, showery: 0.3, methane: false };
const DEFAULTS: Tune = { seed: 4242, biome: 'forest', variant: 'mixed', earth: false, air: 'earth', mode: 'kind', kind: 'storm', hand: HAND, volume: 0.6, ambienceVolume: 0.8, clock: 'own', hour: 6, season: 'own' };

/**
 * The moment (server time, ms) from `now` when the planet is in `season` (its middle; as it is if none by hand) and its
 * clock reads `hour` (as it is if null): the tuner's held moment, its weather and sun and life's.
 */
function momentFor(env: Environment, seed: number, now: number, hour: number | null, season: Season | 'own'): number {
  let moment = now;
  if (season !== 'own') {
    const phases = Array.from({ length: 200 }, (_, i) => i / 200).filter((p) => seasonAt(env, seed, p) === season);
    if (phases.length > 0) {
      // The season's middle (a circular mean: a season may run over the year's turn).
      const x = phases.reduce((a, p) => a + Math.cos(2 * Math.PI * p), 0);
      const y = phases.reduce((a, p) => a + Math.sin(2 * Math.PI * p), 0);
      const target = (Math.atan2(y, x) / (2 * Math.PI) + 1) % 1;
      moment += (((target - yearPhase(env, seed, now)) % 1) + 1) % 1 * yearOf(env, seed).hours * 3_600_000;
    }
  }
  if (hour !== null) moment += (((((hour - skyClock(env, seed, moment).hour) / 24) % 1) + 1) % 1) * env.day.minutes * 60_000;
  return Math.round(moment);
}

function load(): Tune {
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) ?? 'null') as Partial<Tune> | null;
    const tune = { ...DEFAULTS, ...saved, hand: { ...HAND, ...saved?.hand } };
    return BIOMES.includes(tune.biome) ? tune : DEFAULTS;
  } catch {
    return DEFAULTS;
  }
}

/** A weather made by hand from the sliders (the rest of it the planet's clear weather). */
function handWeather(env: Environment, seed: number, now: number, h: Hand): Weather {
  const base = weatherAt(env, seed, now, 'clear');
  return {
    ...base,
    kind: h.lightning > 0 ? 'storm' : h.rain > 0 ? 'rain' : h.snow > 0 ? 'snow' : h.dust > 0 ? 'dust' : 'clear',
    rain: h.rain,
    sleet: Math.min(h.sleet, h.rain),
    hail: h.hail,
    snow: h.snow,
    dust: h.dust,
    ash: h.ash,
    fog: h.fog,
    wind: h.wind,
    lightning: h.lightning,
    liquid: h.methane ? 'methane' : 'water',
    temperature: h.temperature,
    front: null,
    // The rain's swing reads the towering clouds: showers.
    layers: { ...base.layers, convective: h.showery / 1.4 },
  };
}

const pct = (v: number) => `${Math.round(v * 100)} %`;
const STRIKES = [0.3, 1, 2, 4, 8, 15] as const;
/** Flashes within the cloud, by hand: their horizontal distance (km; 0 overhead, its channel kilometres up). */
const CLOUD_FLASHES = [0, 2, 6] as const;

/**
 * One strike heard several ways, to compare (the owner, 2026-12-05: "make the sounds even more precise", "let me try
 * the 4 options on the SAME strike"): the same flash (its channel, strength, rip), a few figures changed.
 */
const COMPARE: { label: string; note: string; tuning?: Partial<ThunderTuning>; rate?: number }[] = [
  { label: 'As it is', note: 'the thunder as the game plays it now' },
  { label: 'Crisper hits', note: "each piece of the channel's sound smeared over a third as long (micro 0.3)", tuning: { micro: 0.3 } },
  { label: 'Distinct peals', note: 'pieces across the line of hearing far louder than the rest (beam 3, along 0.05)', tuning: { beam: 3, along: 0.05, micro: 0.5 } },
  { label: 'Sharper placement', note: 'twice the sides apart (the far ear 14 dB weaker straight to one side, was 6)', tuning: { shadow: 14 } },
  { label: 'More detail up top', note: 'rendered at 48 kHz (was 24)', rate: 48000 },
  { label: 'All four', note: 'all four together', tuning: { micro: 0.3, beam: 3, along: 0.05, shadow: 14 }, rate: 48000 },
];
const COMPARE_DISTANCES = [0.3, 1, 3, 8] as const;
/** A flash's brightness over its 260 ms (as shared lightningAt draws it). */
const flashAt = (dt: number) => (dt >= 0 && dt < 110 ? 1 - dt / 160 : dt >= 170 && dt < 260 ? 0.55 * (1 - (dt - 170) / 90) : 0);

export function SoundTuner() {
  const [t, setT] = useState<Tune>(load);
  const set = (patch: Partial<Tune>) => setT((old) => ({ ...old, ...patch }));
  const setHand = (patch: Partial<Hand>) => setT((old) => ({ ...old, hand: { ...old.hand, ...patch } }));
  useEffect(() => localStorage.setItem(STORE, JSON.stringify(t)), [t]);

  const env = useMemo<Environment>(
    () => ({ ...deriveEnvironment(t.seed), biome: t.biome, variant: t.variant, atmosphere: ATMOSPHERE_PRESETS[t.air].atmosphere }),
    [t.seed, t.biome, t.variant, t.air],
  );
  const world = useMemo(() => soundWorld(env, t.seed, t.earth), [env, t.seed, t.earth]);
  // The place: the same key while the planet is the same (moving a slider keeps the voices playing).
  // The moment held by hand (an hour, a season), or none: the planet's own clock.
  const held = useMemo(
    () => (t.clock === 'own' && t.season === 'own' ? undefined : momentFor(env, t.seed, Date.now(), t.clock === 'hand' ? t.hour : null, t.season)),
    [env, t.seed, t.clock, t.hour, t.season],
  );
  const place = useMemo<Place>(() => {
    const key = `tuner:${t.seed}:${t.biome}:${t.variant}:${t.earth}:${t.air}`;
    if (t.mode !== 'hand') return planetPlace({ key, now: Date.now, env, seed: t.seed, earth: t.earth, ...(t.mode === 'kind' ? { weather: t.kind } : {}), ...(held === undefined ? {} : { time: held }) });
    const h = t.hand;
    return {
      key,
      now: Date.now,
      at: (now) => ({ world, env, conditions: conditionsAt(world, env, now, held ?? now, { weather: handWeather(env, t.seed, held ?? now, h), ground: { snow: h.snowCover, wet: h.wet, puddles: h.puddles }, farStorm: h.farStorm }) }),
    };
  }, [t.mode, t.kind, t.hand, env, world, t.seed, t.earth, t.biome, t.variant, t.air, held]);

  const [playing, setPlaying] = useState(false);
  useEffect(() => audio.setAmbience(playing ? place : null), [playing, place]);
  useEffect(() => audio.setVolume(t.volume), [t.volume]);
  useEffect(() => audio.setAmbienceVolume(t.ambienceVolume), [t.ambienceVolume]);
  useEffect(() => () => audio.setAmbience(null), []);

  // The readouts, twice a second.
  const [now, setNow] = useState(Date.now);
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 500);
    return () => clearInterval(timer);
  }, []);
  const c: Conditions = place.at(now).conditions;

  // The flashes: the storm's own (shared lightningAt, as the scene draws them) and the ones struck by hand, on the beat.
  const sky = useRef<HTMLDivElement>(null);
  const bolt = useRef<HTMLDivElement>(null);
  const struck = useRef<{ start: number; x: number; ground: boolean } | null>(null);
  const [log, setLog] = useState<string[]>([]);
  useEffect(
    () =>
      onBeat(() => {
        const time = Date.now();
        const own = c.lightning > 0 ? lightningAt(env, t.seed, time, c.lightning) : null;
        const hand = struck.current ? { brightness: flashAt(time - struck.current.start), x: struck.current.x, ground: struck.current.ground } : null;
        const flash = hand && hand.brightness > 0 ? hand : own && own.brightness > 0 ? own : null;
        if (sky.current) sky.current.style.opacity = flash ? String(0.15 + 0.6 * flash.brightness) : '0';
        if (bolt.current) {
          // A bolt only for a ground strike; a flash within the cloud lights the sky alone.
          bolt.current.style.opacity = flash && flash.ground ? String(flash.brightness) : '0';
          if (flash) bolt.current.style.left = `${flash.x * 100}%`;
        }
      }, 'sound tuner flash'),
    [c.lightning, env, t.seed],
  );
  // The storm's own flashes, logged with their distance and thunder's delay (each once).
  const logged = useRef(new Set<number>());
  const speed = Math.round(c.speed);
  useEffect(() => {
    if (c.lightning <= 0) return;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      const time = Date.now();
      const at = nextLightning(env, t.seed, time, c.lightning);
      if (at === null) return void (timer = setTimeout(next, 10_000));
      timer = setTimeout(() => {
        const f = lightningAt(env, t.seed, at + 1, c.lightning);
        if (!logged.current.has(f.id)) {
          logged.current.add(f.id);
          setLog((l) => [`${f.ground ? 'ground strike' : 'flash in the cloud'} ${f.distance.toFixed(1)} km off`, ...l].slice(0, 6));
        }
        next();
      }, at - time);
    };
    next();
    return () => clearTimeout(timer);
  }, [c.lightning, env, t.seed, speed]);

  const strike = (distance: number, kind: 'ground' | 'cloud' = 'ground') => {
    const time = Date.now();
    const random = seededRandom(time & 0x7fffffff, 3);
    const x = 0.15 + 0.7 * random();
    const thunder = thunderOf(t.seed, time & 0x7fffffff, distance, c.speed, (x - 0.5) * 1.6, kind, thunderAir(env.atmosphere, c.speed), stormBase(world, c));
    struck.current = { start: time, x, ground: kind === 'ground' };
    audio.ambiencePlay({ id: `strike:${time}`, at: time + thunder.delay * 1000, voice: 'thunder', pan: (x - 0.5) * 1.6, thunder });
    const nearest = kind === 'ground' ? thunder.distance : Math.hypot(thunder.distance, thunder.bolt.cloud);
    const spl = thunderSpl(nearest, thunderAir(env.atmosphere, c.speed));
    const energy = thunder.bolt.energy ?? 1;
    const through = thunderThrough(world, thunder);
    const here = !through ? '' : through.level <= 0 ? '; not heard here' : `; here ${(20 * Math.log10(through.level)).toFixed(1)} dB more, its highs to ${Math.round(through.cutoff)} Hz`;
    setLog((l) =>
      [
        `${kind === 'ground' ? `struck ${distance} km` : `flash in the cloud ${distance} km off, ${thunder.bolt.cloud.toFixed(1)} km up`}: energy ×${energy.toFixed(2)}${thunder.bolt.positive ? ' (positive)' : ''}, ${Math.round(spl + 10 * Math.log10(energy))} dB there, ${(20 * Math.log10(thunder.level)).toFixed(1)} dB in the game${here}; thunder in ${thunder.delay.toFixed(1)} s`,
        ...l,
      ].slice(0, 6),
    );
  };
  // The compared strike: its distance and its flash (a ground strike), kept until a new one is asked for.
  const [compare, setCompare] = useState({ distance: 0.3 as number, id: 1, x: 0.5 });
  // How much reverb, to try (the owner: "the sound itself still has too much reverb?"): the land's echo it is sent
  // into, and its own roll from the cloud's runs (the long smooth tail). Over every way below.
  const [echo, setEcho] = useState(THUNDER_TUNING.echo);
  const [roll, setRoll] = useState(THUNDER_TUNING.cloud);
  const newCompare = (distance = compare.distance) => {
    const time = Date.now() & 0x7fffffff;
    setCompare({ distance, id: time, x: 0.15 + 0.7 * seededRandom(time, 3)() });
  };
  /** The compared strike played one way, at once (without its distance's delay, to compare), its flash shown. */
  const playCompared = (way: (typeof COMPARE)[number]) => {
    const time = Date.now();
    const pan = (compare.x - 0.5) * 1.6;
    const thunder = thunderOf(t.seed, compare.id, compare.distance, c.speed, pan, 'ground', thunderAir(env.atmosphere, c.speed), stormBase(world, c));
    struck.current = { start: time, x: compare.x, ground: true };
    const tuning: Partial<ThunderTuning> = { ...way.tuning, echo, cloud: roll };
    audio.ambiencePlay({ id: `compare:${time}`, at: time + 150, voice: 'thunder', pan, thunder: { ...thunder, tuning, ...(way.rate ? { rate: way.rate } : {}) } });
    const own = `its own: hits ${(1 - (thunder.bolt.micro ?? 1)) / 0.7 > 0.5 ? 'crisp' : 'smeared'}, peals ${(thunder.bolt.beam ?? 1) > 2 ? 'distinct' : 'blended'}`;
    setLog((l) => [`${way.label} (${compare.distance} km, energy ×${(thunder.bolt.energy ?? 1).toFixed(2)}, rip ${(thunder.bolt.rip ?? 1).toFixed(2)}, ${own}; echo ${echo.toFixed(2)}, roll ${roll.toFixed(2)}): ${way.note}`, ...l].slice(0, 6));
  };
  const [hum, setHum] = useState(false);
  useEffect(() => audio.setLoops(hum ? ['stargate/wormholeLoop'] : []), [hum]);
  // The gate's sounds through this planet's place (its echo, its air, the sea's muffle), and a gate by hand: its hush,
  // its startle and kawoosh, its iris (ambience/gate.ts).
  useEffect(() => audio.setGatePlace(world), [world]);
  useEffect(() => () => audio.setGatePlace(null), []);
  const [gate, setGate] = useState<{ phase: GatePhase; since: number }>({ phase: 'idle', since: 0 });
  const [iris, setIris] = useState(false);
  useEffect(() => audio.setGate(tunerGate(gate.phase, gate.since, iris)), [gate, iris]);
  useEffect(() => () => audio.setGate(null), []);
  const stir = (phase: GatePhase, sound: string) => {
    audio.play(sound);
    setGate({ phase, since: Date.now() });
  };

  const slider = (label: string, key: keyof Hand, min: number, max: number, step: number, shown: (v: number) => string = pct) => (
    <label style={ROW}>
      <span style={LABEL}>{label}</span>
      <input type="range" min={min} max={max} step={step} value={Number(t.hand[key])} onChange={(e) => setHand({ [key]: e.target.valueAsNumber } as Partial<Hand>)} style={{ flex: 1 }} />
      <output style={OUT}>{shown(Number(t.hand[key]))}</output>
    </label>
  );
  const variants: readonly string[] = VARIANTS[t.biome];
  const wind = c.wind;
  const from = -Math.cos(wind.direction);

  return (
    <div style={PAGE}>
      <h1 style={{ margin: '0 0 8px', fontSize: 20 }}>Soundscape tuner</h1>
      <p style={NOTE}>The planets&apos; ambient sound (docs/SOUND_PLAN.md) under any conditions. Click once on the page to let the browser play sound.</p>
      <div style={{ display: 'flex', gap: 16, alignItems: 'flex-start', flexWrap: 'wrap' }}>
        <section style={PANEL}>
          <h2 style={H2}>Listen</h2>
          <label style={ROW}>
            <span style={LABEL}>Play</span>
            <input type="checkbox" checked={playing} onChange={(e) => setPlaying(e.target.checked)} />
          </label>
          <label style={ROW}>
            <span style={LABEL}>Master</span>
            <input type="range" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(t.volume)} onChange={(e) => set({ volume: gainOf(e.target.valueAsNumber) })} style={{ flex: 1 }} />
            <output style={OUT}>{volumeShown(t.volume)} %</output>
          </label>
          <label style={ROW}>
            <span style={LABEL}>Ambience</span>
            <input type="range" min={0} max={1} step={VOLUME_STEP} value={sliderPosition(t.ambienceVolume)} onChange={(e) => set({ ambienceVolume: gainOf(e.target.valueAsNumber) })} style={{ flex: 1 }} />
            <output style={OUT}>{volumeShown(t.ambienceVolume)} %</output>
          </label>
          <h2 style={H2}>The planet</h2>
          <label style={ROW}>
            <span style={LABEL}>Seed</span>
            <input type="number" min={1} value={t.seed} onChange={(e) => set({ seed: Math.max(1, Math.round(e.target.valueAsNumber) || 1) })} style={{ width: 110 }} />
          </label>
          <label style={ROW}>
            <span style={LABEL}>Biome</span>
            <select value={t.biome} onChange={(e) => set({ biome: e.target.value as Biome, variant: VARIANTS[e.target.value as Biome][0] })}>
              {BIOMES.map((b) => (
                <option key={b} value={b}>
                  {BIOME_LABELS[b]}
                </option>
              ))}
            </select>
          </label>
          <label style={ROW}>
            <span style={LABEL}>Look</span>
            <select value={t.variant} onChange={(e) => set({ variant: e.target.value })}>
              {variants.map((v) => (
                <option key={v} value={v}>
                  {VARIANT_LABELS[v as keyof typeof VARIANT_LABELS]}
                </option>
              ))}
            </select>
          </label>
          <label style={ROW}>
            <span style={LABEL}>Air</span>
            <select value={t.air} onChange={(e) => set({ air: e.target.value as AtmospherePreset })}>
              {(Object.keys(ATMOSPHERE_PRESETS) as AtmospherePreset[]).map((a) => (
                <option key={a} value={a}>
                  {ATMOSPHERE_PRESETS[a].label}
                </option>
              ))}
            </select>
          </label>
          <label style={ROW}>
            <span style={LABEL}>Earth&apos;s gate room</span>
            <input type="checkbox" checked={t.earth} onChange={(e) => set({ earth: e.target.checked })} />
          </label>
          <label style={ROW}>
            <span style={LABEL}>Time of day</span>
            <select value={t.clock} onChange={(e) => set({ clock: e.target.value as Tune['clock'] })}>
              <option value="own">The planet&apos;s own clock</option>
              <option value="hand">By hand</option>
            </select>
          </label>
          {t.clock === 'hand' && (
            <label style={ROW}>
              <span style={LABEL}>Hour</span>
              <input type="range" min={0} max={24} step={0.25} value={t.hour} onChange={(e) => set({ hour: Number(e.target.value) })} />
              <span>{`${Math.floor(t.hour)}:${String(Math.round((t.hour % 1) * 60)).padStart(2, '0')}`}</span>
            </label>
          )}
          <label style={ROW}>
            <span style={LABEL}>Season</span>
            <select value={t.season} onChange={(e) => set({ season: e.target.value as Tune['season'] })}>
              <option value="own">The planet&apos;s own</option>
              {(['spring', 'summer', 'autumn', 'winter', 'wet', 'dry'] as const).map((s) => (
                <option key={s} value={s}>
                  {SEASON_LABELS[s]}
                </option>
              ))}
            </select>
          </label>
          <p style={NOTE}>
            Heard as {world.kind === 'open' ? 'the open air' : world.kind === 'gateRoom' ? "the SGC's gate room (no thunder under the mountain)" : world.kind === 'undersea' ? `under the sea, ${world.shelter.by === 'water' ? world.shelter.depth : 0} m down (carried by the water; thunder through it, its echo ${world.space.decay.toFixed(1)} s)` : `a cave, ${world.shelter.by === 'rock' ? `${world.shelter.closeness > 0 ? `a chamber ${Math.round(100 * world.shelter.closeness)} % closed in` : 'a wide hall'}, ${world.shelter.opening ? 'open to the sky over the gate' : 'no opening over the gate'}` : ''} (thunder through the ${world.shelter.by === 'rock' && world.shelter.opening ? 'opening' : 'rock'}, its echo ${world.space.decay.toFixed(1)} s, first reflections ${Math.round(1000 * (world.space.predelay ?? 0.012))} ms, walls ${Math.round(100 * world.space.brightness)} % bright)`}; the air: {world.air.level === 0 ? 'none, no sound' : `${(20 * Math.log10(world.air.level)).toFixed(1)} dB, highs to ${Math.round(world.air.cutoff)} Hz`}.
            {world.kind === 'open' && (
              <>
                {' '}The land closes round the gate {Math.round(100 * world.land.enclosure)} % (a thunder&apos;s roll {(20 * Math.log10(landRoll(world.land.enclosure).level)).toFixed(1)} dB, {landRoll(world.land.enclosure).length.toFixed(2)}× as long); echoes off{' '}
                {world.land.echoes.length === 0 ? 'nothing' : world.land.echoes.map((e) => `${e.distance.toFixed(1)} km (${((2000 * e.distance) / 343).toFixed(0)} s, ${(20 * Math.log10(e.strength)).toFixed(0)} dB)`).join(', ')}.
              </>
            )}
          </p>
        </section>

        <section style={PANEL}>
          <h2 style={H2}>The weather</h2>
          <label style={ROW}>
            <span style={LABEL}>From</span>
            <select value={t.mode} onChange={(e) => set({ mode: e.target.value as Tune['mode'] })}>
              <option value="own">The planet&apos;s own, by the clock</option>
              <option value="kind">One of the weathers</option>
              <option value="hand">Every figure by hand</option>
            </select>
          </label>
          {t.mode === 'kind' && (
            <label style={ROW}>
              <span style={LABEL}>Weather</span>
              <select value={t.kind} onChange={(e) => set({ kind: e.target.value as WeatherKind })}>
                {WEATHERS.map((w) => (
                  <option key={w} value={w}>
                    {WEATHER_LABELS[w]}
                  </option>
                ))}
              </select>
            </label>
          )}
          {t.mode === 'hand' && (
            <>
              {slider('Wind', 'wind', 0, 1, 0.01, (v) => `${pct(v)} (${windSpeed(v).toFixed(1)} m/s)`)}
              {slider('Rain', 'rain', 0, 1, 0.01)}
              {slider('Showers', 'showery', 0, 1, 0.01)}
              {slider('Sleet', 'sleet', 0, 1, 0.01)}
              {slider('Hail', 'hail', 0, 1, 0.01)}
              {slider('Snow falling', 'snow', 0, 1, 0.01)}
              {slider('Snow lying', 'snowCover', 0, 1, 0.01)}
              {slider('Ground wet', 'wet', 0, 1, 0.01)}
              {slider('Puddles', 'puddles', 0, 1, 0.01)}
              {slider('Fog', 'fog', 0, 1, 0.01)}
              {slider('Dust', 'dust', 0, 1, 0.01)}
              {slider('Ash', 'ash', 0, 1, 0.01)}
              {slider('Lightning', 'lightning', 0, 1, 0.1)}
              {slider('A storm far off', 'farStorm', 0, 1, 0.01)}
              {slider('Temperature', 'temperature', -60, 50, 1, (v) => `${v} °C`)}
              <label style={ROW}>
                <span style={LABEL}>Methane rain</span>
                <input type="checkbox" checked={t.hand.methane} onChange={(e) => setHand({ methane: e.target.checked })} />
              </label>
            </>
          )}
          <p style={NOTE}>
            Now: the wind {wind.speed.toFixed(1)} m/s (its mean {wind.mean.toFixed(1)}, gusts ×{wind.gust.toFixed(2)}), from the {from > 0.3 ? 'right' : from < -0.3 ? 'left' : 'front or back'}; the rain {pct(c.weather.rain)} ×{c.rainSwing.toFixed(2)}; lightning {c.lightning.toFixed(1)}; a storm far off {pct(c.farStorm)}; sound at {Math.round(c.speed)} m/s; the land&apos;s echoes in this wind {(20 * Math.log10(landInWind(wind.speed).level)).toFixed(1)} dB, their highs ×{landInWind(wind.speed).dull.toFixed(2)}, wandering ±{pct(landInWind(wind.speed).flutter)}.
          </p>
        </section>

        <section style={PANEL}>
          <h2 style={H2}>Life</h2>
          <p style={NOTE}>
            The sun {c.sun.toFixed(1)}° {c.rising === null ? '(it stands still: a locked world)' : c.rising ? 'and rising' : 'and setting'}; {c.season ? SEASON_LABELS[c.season].toLowerCase() : 'no seasons'}; {c.weather.temperature.toFixed(1)} °C.{' '}
            {world.life.singers.length + world.life.choruses.length + world.life.drones.length === 0
              ? world.kind === 'open'
                ? 'No life to hear (its life is not complex).'
                : 'No life to hear here.'
              : `Its life ${pct(world.life.richness)} rich.`}
          </p>
          {world.life.singers.length + world.life.choruses.length > 0 && (
            <ul style={{ ...NOTE, margin: 0, paddingLeft: '1.2em' }}>
              {world.life.singers.map((s) => (
                <li key={s.id}>
                  {s.id}: {s.kind} at {s.pitch} Hz ({s.active}), {s.individuals.length === 1 ? `one, ${s.individuals[0]!.distance} m off` : `${s.individuals.length}, ${s.individuals.map((i) => i.distance).join(', ')} m off`}, {s.rate.toFixed(1)} phrases a minute at most; now {pct(activity(s, lifeMoment(c)))}
                </li>
              ))}
              {world.life.choruses.map((ch) => (
                <li key={ch.id}>
                  {ch.id}: a chorus of {ch.individuals} {ch.kind} ({ch.active}); now {pct(activity(ch, lifeMoment(c)))}
                </li>
              ))}
              {world.life.drones.map((d) => (
                <li key={d.id}>{d.id}: {d.kind}</li>
              ))}
            </ul>
          )}
        </section>

        <section style={PANEL}>
          <h2 style={H2}>Water and ground</h2>
          <p style={NOTE}>
            {world.features.length === 0
              ? world.kind === 'open'
                ? 'Nothing of its own (its wind and weather only).'
                : 'Nothing of its own.'
              : world.features
                  .map((f) => {
                    const m = groundMoment(c);
                    if (f.kind === 'texture') return `${f.texture.id} ${pct(textureLevel(f.texture.id, m))}`;
                    if (f.kind === 'surf') return `surf, a wave every ${f.period} s${f.cliffs ? ' against cliffs' : ''}`;
                    if (f.kind === 'geysers') return `${f.geysers.length} geyser${f.geysers.length > 1 ? 's' : ''} (every ${f.geysers.map((g) => g.interval).join(', ')} min, ${f.geysers.map((g) => g.distance).join(', ')} m off)`;
                    if (f.kind === 'eruptions') return `far eruptions about every ${f.interval} min, ${f.distance[0]} to ${f.distance[1]} km off`;
                    if (f.kind === 'ice') return f.sea ? `a frozen sea: booms ${eventsPerMinute('iceBoom', m).toFixed(1)}, creaks ${eventsPerMinute('creak', m).toFixed(1)}, singing ${eventsPerMinute('ping', m).toFixed(1)} a minute` : `a glacier: cracks ${eventsPerMinute('crack', m).toFixed(1)}, groans ${eventsPerMinute('groan', m).toFixed(1)} a minute`;
                    if (f.kind === 'shards') return `shards ringing ${eventsPerMinute('chime', m).toFixed(1)} a minute`;
                    if (f.kind === 'glass') return `the glass ticking ${eventsPerMinute('tick', m).toFixed(1)} a minute`;
                    if (f.kind === 'tones') return `pillars sounding ${f.pitches.join(', ')} Hz in the wind`;
                    if (f.kind === 'sea') return `the water, ${f.depth} m down, its swell every ${f.period} s`;
                    if (f.kind === 'kelp') return 'the kelp creaking with the swell';
                    if (f.kind === 'steam') return 'steam hissing';
                    if (f.kind === 'falls') return 'water falling into the ice';
                    if (f.kind === 'breath') return `the cave's mouth moaning at ${f.pitches.join(', ')} Hz as the wind blows outside`;
                    if (f.kind === 'crystalDrips') return 'drips ringing its crystals';
                    if (f.kind === 'tremors') return `tidal tremors about ${f.perHour} an hour`;
                    if (f.kind === 'aurora') return `the aurora's crackles (${pct(c.aurora)} overhead now: ${eventsPerMinute('crackle', m).toFixed(1)} a minute)`;
                    return `snow sliding off the branches ${eventsPerMinute('snow', m).toFixed(1)} a minute`;
                  })
                  .join('; ') + '.'}
          </p>
        </section>

        <section style={PANEL}>
          <h2 style={H2}>Thunder</h2>
          <div style={SKY}>
            <div ref={sky} style={GLOW} />
            <div ref={bolt} style={BOLT} />
          </div>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', margin: '8px 0' }}>
            {STRIKES.map((d) => (
              <button key={d} type="button" onClick={() => strike(d)} disabled={!playing}>
                Strike at {d} km
              </button>
            ))}
          </div>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', margin: '0 0 8px' }}>
            {CLOUD_FLASHES.map((d) => (
              <button key={d} type="button" onClick={() => strike(d, 'cloud')} disabled={!playing}>
                Flash in the cloud {d === 0 ? 'overhead' : `${d} km off`}
              </button>
            ))}
          </div>
          <p style={NOTE}>
            A flash, then its thunder after its distance over the speed of sound (about 3 s a km on Earth). Most flashes stay
            in their cloud (a tenth to a third strike the ground): a rumble from kilometres up, no crack. Each its own energy.
          </p>
          <h3 style={{ ...H2, fontSize: 14, marginTop: 12 }}>One strike, several ways</h3>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', alignItems: 'center', margin: '4px 0' }}>
            {COMPARE_DISTANCES.map((d) => (
              <label key={d} style={{ fontSize: 13 }}>
                <input type="radio" name="compare-distance" checked={compare.distance === d} onChange={() => newCompare(d)} /> {d} km
              </label>
            ))}
            <button type="button" onClick={() => newCompare()}>
              Another strike
            </button>
          </div>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap', margin: '4px 0 8px' }}>
            {COMPARE.map((way) => (
              <button key={way.label} type="button" onClick={() => playCompared(way)} disabled={!playing} title={way.note}>
                {way.label}
              </button>
            ))}
          </div>
          <label style={{ display: 'block', fontSize: 13, margin: '4px 0' }}>
            The land's echo: {echo.toFixed(2)} (now {THUNDER_TUNING.echo}; 0 none)
            <input type="range" min={0} max={1} step={0.05} value={echo} onChange={(e) => setEcho(Number(e.target.value))} style={{ width: '100%' }} />
          </label>
          <label style={{ display: 'block', fontSize: 13, margin: '4px 0' }}>
            Its roll from the cloud (the long smooth tail): {roll.toFixed(2)} (now {THUNDER_TUNING.cloud}; 0 none)
            <input type="range" min={0} max={1.5} step={0.05} value={roll} onChange={(e) => setRoll(Number(e.target.value))} style={{ width: '100%' }} />
          </label>
          <p style={NOTE}>
            The same flash each time (its channel, strength and rip), played at once without its delay; only the way it is
            rendered changes. Another strike picks a new flash at that distance. Each flash has its own crispness and peals
            now (the log says which); "As it is" plays them, the buttons force them. The two sliders apply to every button.
          </p>
          <ul style={{ margin: 0, paddingLeft: 18, fontSize: 13 }}>
            {log.map((line, i) => (
              <li key={`${i}:${line}`}>{line}</li>
            ))}
          </ul>
          <h2 style={H2}>The gate over it</h2>
          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
            <button type="button" onClick={() => stir('dialing', 'stargate/chev_usual_1')}>The first chevron</button>
            <button type="button" onClick={() => stir('opening', 'stargate/gateOpen')}>The kawoosh</button>
            <button type="button" onClick={() => stir('idle', 'stargate/gateClose')}>Closing, idle again</button>
            <label style={{ display: 'flex', gap: 4, alignItems: 'center' }}>
              <input type="checkbox" checked={hum} onChange={(e) => setHum(e.target.checked)} />
              The wormhole&apos;s hum
            </label>
            <label style={{ display: 'flex', gap: 4, alignItems: 'center' }}>
              <input type="checkbox" checked={iris} onChange={(e) => setIris(e.target.checked)} />
              The iris shut
            </label>
          </div>
          <p style={NOTE}>
            The gate {gate.phase === 'idle' ? 'idle' : gate.phase === 'dialing' ? 'dialling' : 'open'}: the wildlife {pct(1 - hushOf(tunerGate(gate.phase, gate.since, iris), now))} back. Its sounds here: {(() => {
              const p = gatePlaceOf(world);
              return `${(20 * Math.log10(p.level)).toFixed(1)} dB, highs to ${Math.round(p.cutoff)} Hz, ${pct(p.send)} into a ${p.decay.toFixed(1)} s echo`;
            })()}.
          </p>
          <h2 style={H2}>The mixer</h2>
          {playing ? <AmbienceMixer /> : <p style={NOTE}>Tick Play to hear it.</p>}
        </section>
      </div>
    </div>
  );
}

const PAGE: CSSProperties = { fontFamily: 'system-ui, sans-serif', background: '#1c1b1b', color: '#ddd', minHeight: '100vh', padding: 16, boxSizing: 'border-box' };
const PANEL: CSSProperties = { background: '#2a2828', border: '1px solid #4a4545', borderRadius: 6, padding: 12, width: 380 };
const H2: CSSProperties = { fontSize: 15, color: '#ee7f4f', margin: '12px 0 6px' };
const ROW: CSSProperties = { display: 'flex', alignItems: 'center', gap: 8, margin: '4px 0', fontSize: 13 };
const LABEL: CSSProperties = { width: 110, flex: 'none' };
const OUT: CSSProperties = { width: 110, flex: 'none', textAlign: 'right', fontVariantNumeric: 'tabular-nums' };
const NOTE: CSSProperties = { fontSize: 12, color: '#aaa', margin: '6px 0' };
const SKY: CSSProperties = { position: 'relative', height: 90, borderRadius: 4, background: 'linear-gradient(#20242e, #3a3d48)', overflow: 'hidden' };
const GLOW: CSSProperties = { position: 'absolute', inset: 0, background: 'rgb(220, 225, 255)', opacity: 0 };
const BOLT: CSSProperties = { position: 'absolute', top: 0, bottom: 20, width: 3, marginLeft: -1, background: '#f4f6ff', boxShadow: '0 0 12px #c8d0ff', opacity: 0 };
