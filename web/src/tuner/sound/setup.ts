// What the sound tester listens to (web/sound.html): a planet (made by hand, or a world of the game by its seed), its
// hour and season, its weather (its own, one of the weathers, every figure by hand), and the place the mixer plays.
import {
  ATMOSPHERE_PRESETS, LORE_SEEDS, LORE_WORLDS, deriveEnvironment, isSeasonal, seasonAt, seasonNow, seasonVariant, seededPlanet, skyClock, weatherAt, yearOf, yearPhase,
  type AtmospherePreset, type Biome, type Environment, type GatePhase, type GateState, type Season, type Weather, type WeatherKind,
} from '@stargate/shared';
import { planetPlace, type Place } from '../../lib/ambience/engine.ts';
import { conditionsAt } from '../../lib/ambience/score.ts';
import { soundWorld } from '../../lib/ambience/world.ts';

export type Hand = {
  wind: number; rain: number; sleet: number; hail: number; snow: number; snowCover: number; wet: number; puddles: number; dust: number; ash: number; fog: number;
  lightning: number; farStorm: number; temperature: number; showery: number; methane: boolean;
  /** How strong its weather is (shared stormPower: 0.4 to 5); none: the planet's own. */
  power?: number;
};
export type Setup = {
  /** A planet made by hand (its biome, look and air), or the game's own world of this seed. */
  source: 'hand' | 'seed';
  seed: number;
  biome: Biome;
  variant: string;
  air: AtmospherePreset;
  earth: boolean;
  clock: 'own' | 'hand';
  hour: number;
  season: Season | 'own';
  mode: 'own' | 'kind' | 'hand';
  kind: WeatherKind;
  hand: Hand;
};

export const CALM: Hand = { wind: 0.2, rain: 0, sleet: 0, hail: 0, snow: 0, snowCover: 0, wet: 0, puddles: 0, dust: 0, ash: 0, fog: 0, lightning: 0, farStorm: 0, temperature: 18, showery: 0.3, methane: false };
export const DEFAULTS: Setup = { source: 'hand', seed: 46, biome: 'forest', variant: 'mixed', air: 'earth', earth: false, clock: 'hand', hour: 12, season: 'own', mode: 'hand', kind: 'clear', hand: CALM };

/** The canon worlds the game has, by name, each with the seed it uses. */
export const CANON: readonly { name: string; seed: number }[] = LORE_WORLDS.flatMap((w) => {
  const seed = LORE_SEEDS[w.name]?.[0];
  return seed === undefined ? [] : [{ name: w.name, seed }];
}).sort((a, b) => a.name.localeCompare(b.name));

/** The setup's planet, through the year. */
export function envOf(s: Setup): Environment {
  if (s.source === 'seed') return seededPlanet(s.seed);
  return { ...deriveEnvironment(s.seed), biome: s.biome, variant: s.variant, atmosphere: ATMOSPHERE_PRESETS[s.air].atmosphere } as Environment;
}

/**
 * The moment (server time, ms) from `now` when the planet is in `season` (its middle; as it is if none by hand) and its
 * clock reads `hour` (as it is if null).
 */
export function momentFor(env: Environment, seed: number, now: number, hour: number | null, season: Season | 'own'): number {
  let moment = now;
  if (season !== 'own') {
    const phases = Array.from({ length: 200 }, (_, i) => i / 200).filter((p) => seasonAt(env, seed, p) === season);
    if (phases.length > 0) {
      // The season's middle (a circular mean: a season may run over the year's turn).
      const x = phases.reduce((a, p) => a + Math.cos(2 * Math.PI * p), 0);
      const y = phases.reduce((a, p) => a + Math.sin(2 * Math.PI * p), 0);
      const target = (Math.atan2(y, x) / (2 * Math.PI) + 1) % 1;
      moment += ((((target - yearPhase(env, seed, now)) % 1) + 1) % 1) * yearOf(env, seed).hours * 3_600_000;
    }
  }
  if (hour !== null) moment += ((((hour - skyClock(env, seed, moment).hour) / 24) % 1) + 1) % 1 * env.day.minutes * 60_000;
  return Math.round(moment);
}

/** A weather made by hand (the rest of it the planet's clear weather). */
function handWeather(env: Environment, seed: number, now: number, h: Hand): Weather {
  const base = weatherAt(env, seed, now, 'clear');
  return {
    ...base,
    kind: h.lightning > 0 ? 'storm' : h.rain > 0 ? 'rain' : h.snow > 0 ? 'snow' : h.dust > 0 ? 'dust' : 'clear',
    rain: h.rain, sleet: Math.min(h.sleet, h.rain), hail: h.hail, snow: h.snow, dust: h.dust, ash: h.ash, fog: h.fog, wind: h.wind, lightning: h.lightning,
    liquid: h.methane ? 'methane' : 'water',
    temperature: h.temperature,
    power: h.power ?? base.power,
    front: null,
    eclipse: 0,
    // The rain's swing reads the towering clouds: showers.
    layers: { ...base.layers, convective: h.showery / 1.4 },
  };
}

/** The setup as the mixer plays it: the same key while the planet and the weather picked are the same (a slider moved keeps its voices; another weather starts afresh, no thunder left rolling from the last). */
export function placeOf(s: Setup, now: () => number = Date.now): Place {
  const env = envOf(s);
  const key = `tester:${s.source}:${s.seed}:${s.source === 'hand' ? `${s.biome}:${s.variant}:${s.air}:${s.season}` : ''}:${s.earth}:${s.mode === 'kind' ? s.kind : s.mode}`;
  const held = s.clock === 'own' && s.season === 'own' ? undefined : momentFor(env, s.seed, now(), s.clock === 'hand' ? s.hour : null, s.season);
  if (s.mode !== 'hand') return planetPlace({ key, now, env, seed: s.seed, earth: s.earth, ...(s.mode === 'kind' ? { weather: s.kind } : {}), ...(held === undefined ? {} : { time: held }) });
  // A seasonal biome in its season's look, as the game shows it.
  const look = isSeasonal(env.biome) ? ({ ...env, variant: seasonVariant(env.biome, seasonNow(env, s.seed, held ?? now())) } as Environment) : env;
  const world = soundWorld(look, s.seed, s.earth);
  const h = s.hand;
  return {
    key,
    now,
    at: (t) => ({
      world,
      env: look,
      conditions: conditionsAt(world, look, t, held ?? t, { weather: handWeather(look, s.seed, held ?? t, h), ground: { snow: h.snowCover, wet: h.wet, puddles: h.puddles }, farStorm: h.farStorm }),
    }),
  };
}

/** A gate by hand (its phase and when it began, its iris, its chevrons), as the server would send it. */
export function gateOf(phase: GatePhase, since: number, iris = false, chevrons = phase === 'idle' ? 0 : 1): GateState {
  return {
    planetId: 0, phase, direction: phase === 'idle' ? null : 'outbound', since, until: null, timeoutAt: null, dialed: Array.from({ length: chevrons }, (_, i) => i + 2) as GateState['dialed'], chevrons,
    litAt: null, peer: null, ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: { closed: iris, movingUntil: null }, queued: [], auto: false, autoAt: null, aborting: false,
  };
}
