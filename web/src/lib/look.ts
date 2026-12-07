// How a world is looked at, in the scene viewer, the planet editor and at sign-up: the moment, the weather, the aurora, the
// puddles, the gate. Only looked at: nothing of it is the planet's. And what each control holds, to mark in blue what was
// changed since it was saved. Pure, tested (test/viewer.test.ts, test/editor.test.ts).
import { GASES, normalizedGases, type Environment, type WeatherKind } from '@stargate/shared';
import { TWEAKS, tweakPath, type WeatherTweaks } from './weatherTweaks.ts';

/** The puddles set by hand: how full, flooded, rained on (0 to 1 each). */
export type Water = { puddles: number; flood: number; rain: number };

export type Look = {
  /** The planet (its landscape and gate), or its star system's map. */
  view: 'planet' | 'system';
  /** The planet's time now; else the hour and day picked, or (until they are moved) an exact moment, `at` (server time, ms). */
  live: boolean;
  hour: number;
  days: number;
  at: number | null;
  /** '': the planet's own. */
  weather: WeatherKind | '';
  /** The weather set by hand (lib/weatherTweaks.ts), over the weather picked or the planet's own. */
  tweaks?: WeatherTweaks | undefined;
  /** '': the planet's own, if it has one, by the server's time; the others on any planet. */
  aurora: '' | 'none' | 'quiet' | 'storm' | 'breakup';
  /** Set by hand (`on`), else the weather's own. */
  water: Water & { on: boolean };
  open: boolean;
  chevrons: number;
};

/** As it is now. */
export const LIVE_LOOK: Look = { view: 'planet', live: true, hour: 21, days: 0, at: null, weather: '', aurora: '', water: { on: false, puddles: 0.6, flood: 0, rain: 0.5 }, open: false, chevrons: 0 };

/**
 * The server time at a planet hour (0-24) of a day `days` from today's (moons move from day to day): the
 * planet's own day length and offset, so the sky shows exactly that hour.
 */
export function timeAt(env: Environment, hour: number, days: number, now = Date.now()): number {
  const dayMs = env.day.minutes * 60_000;
  const today = Math.floor(now / dayMs + env.day.offset);
  return (today + days + hour / 24 - env.day.offset) * dayMs;
}

/** The hour and day (from today) that show a moment: the inverse of `timeAt`. */
export function hourAndDay(env: Environment, at: number, now = Date.now()): { hour: number; days: number } {
  const dayMs = env.day.minutes * 60_000;
  const days = at / dayMs + env.day.offset;
  const today = Math.floor(now / dayMs + env.day.offset);
  // Rounded past float noise (22:00 must not come back as 21:59).
  return { hour: Math.round((days - Math.floor(days)) * 24 * 1e6) / 1e6, days: Math.floor(days) - today };
}

const round = (v: number, digits: number) => String(Math.round(v * 10 ** digits) / 10 ** digits);

/** What each of the world panel's controls holds for a world (features/world/WorldPanel.tsx), by the control's key. */
export function worldValues(env: Environment): Record<string, string> {
  const a = env.atmosphere;
  const out: Record<string, string> = {
    biome: env.biome,
    variant: env.variant ?? '',
    rock: env.rock ?? '',
    mount: env.mount,
    detail: round(env.detail, 3),
    dayLength: round(env.day.minutes, 1),
    latitude: round(env.day.latitude, 1),
    locked: env.day.locked === undefined ? '' : round(env.day.locked, 1),
    moons: String(env.moons),
    radius: env.body ? round(env.body.radius, 2) : '',
    // The year as set (the planet's own when absent: the seed's, or its giant's).
    yearHours: env.year ? round(env.year.hours, 2) : '',
    yearTilt: env.year ? round(env.year.tilt, 1) : '',
    yearPhase: env.year ? round(env.year.offset, 4) : '',
    sky: env.sky,
    pressure: round(a.pressure, 4),
    dust: round(a.dust, 3),
    haze: round(a.haze, 3),
    clouds: round(a.clouds, 3),
    starTemperature: round(env.star.temperature, 0),
    stars: env.stars ? JSON.stringify(env.stars) : '',
    insolation: round(env.star.insolation, 3),
  };
  for (const gas of GASES) out[`gas:${gas}`] = round(a.gases[gas], 4);
  return out;
}

/** What the controls of how it is looked at hold; `picked`: the hour and day shown. */
export function lookValues(v: Pick<Look, 'live' | 'water' | 'open' | 'chevrons' | 'tweaks'> & { weather: string; aurora?: string }, picked: { hour: number; days: number }): Record<string, string> {
  const out: Record<string, string> = {
    live: String(v.live),
    hour: v.live ? '' : round(picked.hour, 2),
    days: v.live ? '' : String(picked.days),
    weather: v.weather,
    waterOn: String(v.water.on),
    puddles: v.water.on ? round(v.water.puddles, 2) : '',
    flood: v.water.on ? round(v.water.flood, 2) : '',
    rain: v.water.on ? round(v.water.rain, 2) : '',
    open: String(v.open),
    chevrons: v.open ? '' : String(v.chevrons),
    aurora: v.aurora ?? '',
  };
  // Each number of the weather editor: its value set by hand, or none (the weather's own).
  for (const d of TWEAKS) {
    const t = v.tweaks?.[tweakPath(d)];
    out[`tw:${tweakPath(d)}`] = t === undefined ? '' : round(t, 4);
  }
  return out;
}

/** The controls whose values differ between two sets of them. */
export function changedControls(now: Record<string, string>, saved: Record<string, string>): Set<string> {
  return new Set(Object.keys(now).filter((k) => now[k] !== saved[k]));
}

/**
 * The same air, its gases only written so that they add up to 1 (the first change by hand does it, kept to what the world
 * can be): none of them is changed.
 */
export function sameAir(changed: Set<string>, now: Environment, saved: Environment): Set<string> {
  const [a, b] = [normalizedGases(now.atmosphere), normalizedGases(saved.atmosphere)];
  return GASES.every((g) => Math.abs(a[g] - b[g]) < 1e-4) ? new Set([...changed].filter((k) => !k.startsWith('gas:'))) : changed;
}

/** A planet as the editor holds it: what it saves. */
export type Edited = { seed: number; sky: string; environment: Environment; name: string; hasIris: boolean };

/**
 * What the planet editor changed since the planet was saved, by control. A world its seed makes, then and now, is one
 * change, its seed (not all that the new one made); `world`: it is now set by hand, or no longer.
 */
export function editedControls(now: Edited, saved: Edited): Set<string> {
  const byHand = now.environment.world !== undefined || saved.environment.world !== undefined;
  const values = ({ seed, sky, environment: env, name, hasIris }: Edited): Record<string, string> => {
    const own = { seed: String(seed), name: name.trim(), iris: String(hasIris), world: env.world ?? '' };
    if (!byHand) return own;
    const giant = typeof env.giant === 'object' ? env.giant : {};
    const rings = typeof giant.rings === 'object' ? giant.rings : {};
    return {
      ...own,
      ...worldValues(env),
      paintedSky: env.sky === 'painted' ? sky : '',
      giant: env.giant === undefined ? 'seed' : env.giant === 'none' ? 'none' : `chosen ${giant.kind ?? ''}`,
      giantSize: String(giant.size ?? ''),
      giantColor: giant.color ?? '',
      giantTilt: String(giant.tilt ?? ''),
      giantStorm: String(giant.storm ?? ''),
      rings: giant.rings === 'none' ? 'none' : giant.rings ? `chosen ${rings.material ?? ''}` : '',
      ringWidth: String(rings.width ?? ''),
      ringOpen: String(rings.open ?? ''),
    };
  };
  const changed = sameAir(changedControls(values(now), values(saved)), now.environment, saved.environment);
  // Its local time: moved on its own (a day made longer, or a world locked, keeps the hour by moving it too).
  const [a, b] = [now.environment.day, saved.environment.day];
  if (byHand && a.offset !== b.offset && a.minutes === b.minutes && a.locked === undefined && b.locked === undefined) changed.add('localTime');
  return changed;
}
