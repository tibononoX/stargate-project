// A planet's weather: spells of clear sky, cloud, rain, storms, fog, snow, blizzards, dust storms or ash
// fall, picked by the biome's climate and allowed by the air (no rain without water or air, snow where it
// is cold, methane rain on a Titan, dust storms even in a thin Martian air). Like the sky clock, it is a
// function of the server's time and the planet's seed: every player on a planet sees the same weather,
// the same flash of lightning, without the server keeping any state. Pure.
import { seasonalTemperature, seasonNow } from './calendar.js';
import { normalizedGases, seededRandom, skyClock, surfaceTemperature, type Biome, type Environment } from './environment.js';

export const WEATHERS = ['clear', 'few', 'scattered', 'cloudy', 'rain', 'storm', 'fog', 'mist', 'snow', 'blizzard', 'dust', 'ash'] as const;
export type WeatherKind = (typeof WEATHERS)[number];

export const WEATHER_LABELS: Record<WeatherKind, string> = {
  clear: 'Clear',
  few: 'Few clouds',
  scattered: 'Scattered clouds',
  cloudy: 'Overcast',
  rain: 'Rain',
  storm: 'Thunderstorm',
  fog: 'Fog',
  mist: 'Shimmering mist',
  snow: 'Snow',
  blizzard: 'Blizzard',
  dust: 'Dust storm',
  ash: 'Ash fall',
};

/** What falls as rain: water, or liquid methane on a world as cold as Titan. */
export type Liquid = 'water' | 'methane';

/**
 * The weather at a moment, every part 0 to 1: the extra cloud cover, rain, snow, fog, blown dust, falling
 * ash, wind, how dark the storm clouds are, and the lightning's strength (0 outside storms).
 */
export type Weather = {
  kind: WeatherKind;
  cover: number;
  rain: number;
  snow: number;
  fog: number;
  dust: number;
  ash: number;
  wind: number;
  dark: number;
  lightning: number;
  liquid: Liquid;
};

type Parts = Omit<Weather, 'kind' | 'liquid'>;

/**
 * How often each biome has each weather, by share of the time, before the air has its say: rainforests
 * wet and stormy, swamps foggy, deserts clear with dust storms, savannas clear with violent wet-season
 * thunderstorms, the Mediterranean dry and sunny, tundra and ice cold with snow and blizzards.
 */
export const CLIMATES: Record<Biome, Partial<Record<WeatherKind, number>>> = {
  forest: { clear: 0.42, cloudy: 0.22, rain: 0.2, fog: 0.1, storm: 0.06 },
  jungle: { clear: 0.22, cloudy: 0.15, rain: 0.35, fog: 0.12, storm: 0.16 },
  plains: { clear: 0.5, cloudy: 0.2, rain: 0.14, storm: 0.1, fog: 0.06 },
  swamp: { clear: 0.15, cloudy: 0.2, rain: 0.25, fog: 0.35, storm: 0.05 },
  desert: { clear: 0.75, cloudy: 0.06, dust: 0.16, storm: 0.03 },
  beach: { clear: 0.5, cloudy: 0.16, rain: 0.14, fog: 0.1, storm: 0.1 },
  ice: { clear: 0.4, cloudy: 0.2, snow: 0.25, blizzard: 0.1, fog: 0.05 },
  tundra: { clear: 0.35, cloudy: 0.25, snow: 0.2, fog: 0.1, blizzard: 0.1 },
  taiga: { clear: 0.35, cloudy: 0.25, rain: 0.13, snow: 0.12, fog: 0.15 },
  savanna: { clear: 0.6, cloudy: 0.1, storm: 0.15, rain: 0.05, dust: 0.1 },
  mediterranean: { clear: 0.7, cloudy: 0.1, rain: 0.1, storm: 0.05, fog: 0.05 },
  volcanic: { clear: 0.4, cloudy: 0.2, ash: 0.3, storm: 0.1 },
  rocky: { clear: 0.6, cloudy: 0.15, dust: 0.25 },
  crystal: { clear: 0.5, cloudy: 0.2, mist: 0.3 },
  // Damp, still air under the caps; tropical showers over the fronds; mist and fog on the marsh.
  fungal: { clear: 0.18, cloudy: 0.22, rain: 0.2, fog: 0.25, mist: 0.15 },
  frond: { clear: 0.36, cloudy: 0.18, rain: 0.24, fog: 0.08, mist: 0.04, storm: 0.1 },
  lantern: { clear: 0.16, cloudy: 0.18, rain: 0.2, fog: 0.28, mist: 0.14, storm: 0.04 },
  // Rain and low cloud blowing over the moor; a salt pan's glare, a dust devil now and then; steam and fog over
  // the springs; still, misty air among the floaters; clear skies and dust over the spires.
  heath: { clear: 0.25, cloudy: 0.25, rain: 0.25, fog: 0.17, storm: 0.08 },
  saltflat: { clear: 0.8, cloudy: 0.05, dust: 0.13, storm: 0.02 },
  geothermal: { clear: 0.32, cloudy: 0.2, fog: 0.2, mist: 0.12, rain: 0.1, snow: 0.06 },
  floaters: { clear: 0.38, cloudy: 0.16, mist: 0.2, rain: 0.18, fog: 0.08 },
  spires: { clear: 0.62, cloudy: 0.12, dust: 0.12, rain: 0.08, storm: 0.06 },
};

const WET: WeatherKind[] = ['few', 'scattered', 'cloudy', 'rain', 'storm', 'fog', 'mist', 'snow', 'blizzard'];

/** What the air turns a weather into, or forbids: rain freezes to snow, no rain without water... */
function allowed(kind: WeatherKind, env: Environment, temperature: number): WeatherKind {
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const p = air.pressure;
  if (p < 0.003) return 'clear'; // no air, no weather
  if (kind === 'dust') return air.dust > 0.01 || env.biome === 'desert' || env.biome === 'rocky' || env.biome === 'saltflat' ? 'dust' : 'clear';
  if (p < 0.05) return (kind === 'cloudy' || kind === 'few' || kind === 'scattered') && air.clouds > 0.05 ? 'few' : 'clear'; // too thin for rain or fog: wisps at most
  const methane = x.ch4 > 0.01 && temperature < -150;
  const water = x.h2o > 0.001 && temperature > -1 && temperature < 100;
  const ice = x.h2o > 0.0003 && temperature <= -1 && temperature > -120;
  switch (kind) {
    case 'rain':
      return water || methane ? 'rain' : ice ? 'snow' : 'cloudy';
    case 'storm':
      return water || methane ? 'storm' : ice ? 'blizzard' : 'cloudy';
    case 'snow':
      return ice ? 'snow' : water ? 'rain' : 'cloudy';
    case 'blizzard':
      return ice ? 'blizzard' : water ? 'storm' : 'cloudy';
    case 'fog':
      return water || ice || methane || air.haze > 0.2 ? 'fog' : 'clear';
    case 'ash':
      return env.biome === 'volcanic' || x.so2 > 0.005 ? 'ash' : 'cloudy';
    default:
      return kind;
  }
}

/**
 * The climate this planet's air allows: the biome's shares, the wet ones scaled by how cloudy the air is
 * (a sky set clear has no rain), the dust storms by how dusty, each mapped to what can happen.
 */
export function climate(env: Environment, seed?: number, now?: number): Partial<Record<WeatherKind, number>> {
  // In its season at `now` (calendar.ts: winter snows where summer rains); without it, the year's mean.
  const temperature = seed === undefined ? surfaceTemperature(env) : seasonalTemperature(env, seed, now);
  const wetness = Math.min(1.6, env.atmosphere.clouds / 0.45);
  const dustiness = 1 + env.atmosphere.dust * 4;
  const out: Partial<Record<WeatherKind, number>> = {};
  let total = 0;
  // Fair weather is clear, few clouds or scattered clouds: dry worlds mostly clear, others in thirds.
  const dry = ['desert', 'rocky', 'ice', 'mediterranean'].includes(env.biome);
  const shares: [WeatherKind, number][] = [];
  for (const [kind, share] of Object.entries(CLIMATES[env.biome]) as [WeatherKind, number][]) {
    if (kind !== 'clear') shares.push([kind, share]);
    else shares.push(['clear', share * (dry ? 0.6 : 0.34)], ['few', share * (dry ? 0.25 : 0.33)], ['scattered', share * (dry ? 0.15 : 0.33)]);
  }
  for (const [kind, share] of shares) {
    const scaled = share * (WET.includes(kind) ? wetness : kind === 'dust' ? dustiness : 1);
    if (scaled <= 0) continue;
    const becomes = allowed(kind, env, temperature);
    out[becomes] = (out[becomes] ?? 0) + scaled;
    total += scaled;
  }
  if (total <= 0) return { clear: 1 };
  for (const kind of Object.keys(out) as WeatherKind[]) out[kind] = out[kind]! / total;
  return out;
}

/** How long one spell of weather lasts: about a third of the planet's day, 4 to 20 minutes. */
export function spellMs(env: Environment): number {
  return Math.min(20, Math.max(4, env.day.minutes * 0.33)) * 60_000;
}

/** The parts of a weather at full strength `i` (0..1, how strong this spell is). */
function partsOf(kind: WeatherKind, i: number): Parts {
  const none: Parts = { cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0 };
  switch (kind) {
    case 'clear':
      return none;
    case 'few':
      return { ...none, cover: 0.15 + 0.1 * i, wind: 0.15 };
    case 'scattered':
      return { ...none, cover: 0.35 + 0.15 * i, wind: 0.2 };
    case 'cloudy':
      return { ...none, cover: 0.75 + 0.2 * i, wind: 0.2 };
    case 'rain':
      return { ...none, cover: 0.8 + 0.2 * i, rain: 0.35 + 0.55 * i, fog: 0.12 * i, wind: 0.25 + 0.2 * i, dark: 0.25 * i };
    case 'storm':
      return { ...none, cover: 1, rain: 0.75 + 0.25 * i, fog: 0.1, wind: 0.6 + 0.4 * i, dark: 0.55 + 0.35 * i, lightning: 0.5 + 0.5 * i };
    case 'fog':
      return { ...none, cover: 0.35, fog: 0.5 + 0.45 * i, wind: 0.05 };
    case 'mist':
      return { ...none, cover: 0.2, fog: 0.4 + 0.4 * i, wind: 0.05 };
    case 'snow':
      return { ...none, cover: 0.85, snow: 0.35 + 0.55 * i, fog: 0.1 + 0.15 * i, wind: 0.15 + 0.2 * i, dark: 0.1 };
    case 'blizzard':
      return { ...none, cover: 1, snow: 0.9 + 0.1 * i, fog: 0.45 + 0.35 * i, wind: 0.8 + 0.2 * i, dark: 0.25 };
    case 'dust':
      return { ...none, dust: 0.5 + 0.5 * i, wind: 0.6 + 0.4 * i };
    case 'ash':
      return { ...none, cover: 0.55 + 0.3 * i, ash: 0.4 + 0.6 * i, fog: 0.15 * i, dark: 0.35 * i, wind: 0.1 };
  }
}

/** The weather of one spell: drawn from the climate by the planet's seed and the spell's number. */
function spell(env: Environment, seed: number, n: number, odds: Partial<Record<WeatherKind, number>>): { kind: WeatherKind; parts: Parts } {
  const random = seededRandom((seed * 7919 + n * 104729) | 0, 60);
  let roll = random();
  let kind: WeatherKind = 'clear';
  for (const k of WEATHERS) {
    const share = odds[k] ?? 0;
    if (roll < share) {
      kind = k;
      break;
    }
    roll -= share;
  }
  return { kind, parts: partsOf(kind, random()) };
}

const smooth = (t: number) => t * t * (3 - 2 * t);
const mixParts = (a: Parts, b: Parts, t: number): Parts => {
  const out = { ...a };
  for (const key of Object.keys(a) as (keyof Parts)[]) out[key] = a[key] + (b[key] - a[key]) * t;
  return out;
};

/** How long a change of weather takes, as a share of a spell, centred on the spell's end. */
const CHANGE = 0.3;

/**
 * The weather on a planet at a moment (server time, ms). Spells follow one another; each change takes a
 * tenth of a day or so, rain easing in under thickening cloud, fog lifting. Within a spell rain and snow
 * come and go in gusts. `forced`: the editor's preview of one weather, at a medium strength.
 */
export function weatherAt(env: Environment, seed: number, now: number, forced?: WeatherKind): Weather {
  const temperature = seasonalTemperature(env, seed, now);
  const x = normalizedGases(env.atmosphere);
  const liquid: Liquid = x.ch4 > 0.01 && temperature < -150 ? 'methane' : 'water';
  if (forced) return { kind: forced, liquid, ...partsOf(forced, 0.6) };
  const odds = climate(env, seed, now);
  const length = spellMs(env);
  const at = now / length + seededRandom(seed, 61)();
  const n = Math.floor(at);
  const t = at - n;
  const here = spell(env, seed, n, odds);
  let parts = here.parts;
  let kind = here.kind;
  if (t < CHANGE / 2) {
    const before = spell(env, seed, n - 1, odds);
    parts = mixParts(before.parts, here.parts, smooth(0.5 + t / CHANGE));
  } else if (t > 1 - CHANGE / 2) {
    const after = spell(env, seed, n + 1, odds);
    const k = smooth((t - (1 - CHANGE / 2)) / CHANGE);
    parts = mixParts(here.parts, after.parts, k);
    if (k > 0.5) kind = after.kind;
  }
  // Gusts: rain and snow heavier and lighter by turns, every minute or so.
  const gust = 0.82 + 0.18 * Math.sin(now / 37_000 + seed) * Math.sin(now / 13_000 + seed * 0.5);
  return { ...parts, rain: parts.rain * gust, snow: parts.snow * gust, kind, liquid };
}

/**
 * Lightning: in a storm, a flash now and then, on average every 8 s at full strength, at moments every
 * player computes alike. Returns the flash's brightness at `now` (0 between flashes: a bright stroke, a
 * flicker after it) and where in the sky it strikes (0 left to 1 right).
 */
export function lightningAt(env: Environment, seed: number, now: number, strength: number): { brightness: number; x: number; id: number } {
  if (strength <= 0) return { brightness: 0, x: 0, id: 0 };
  for (const second of [Math.floor(now / 1000), Math.floor(now / 1000) - 1]) {
    const random = seededRandom(Math.imul(seed, 31) ^ Math.imul(second, 0x9e3779b1), 62);
    if (random() > 0.13 * strength) continue;
    const start = second * 1000 + random() * 700;
    const x = 0.1 + random() * 0.8;
    const dt = now - start;
    const brightness = dt >= 0 && dt < 110 ? 1 - dt / 160 : dt >= 170 && dt < 260 ? 0.55 * (1 - (dt - 170) / 90) : 0;
    if (brightness > 0) return { brightness, x, id: second };
  }
  return { brightness: 0, x: 0, id: 0 };
}

/** When the next flash starts after `now` (ms), within the next 30 s; null if none. */
export function nextLightning(env: Environment, seed: number, now: number, strength: number): number | null {
  if (strength <= 0) return null;
  for (let second = Math.floor(now / 1000); second < Math.floor(now / 1000) + 30; second++) {
    const random = seededRandom(Math.imul(seed, 31) ^ Math.imul(second, 0x9e3779b1), 62);
    if (random() > 0.13 * strength) continue;
    const start = second * 1000 + random() * 700;
    if (start > now) return start;
  }
  return null;
}

// ------------------------------------------------------------------------------------------ wet ground

const step = (value: number, target: number, dt: number, tau: number) => target + (value - target) * Math.exp(-dt / tau);
const clamp01 = (v: number) => Math.min(1, Math.max(0, v));

/**
 * The temperature at the gate at a moment (°C): the planet's mean, warmer by day and colder by night, by
 * a few degrees under a moist air, much more under a dry or thin one (a desert, Mars).
 */
export function localTemperature(env: Environment, seed: number, now: number, mean = seasonalTemperature(env, seed, now)): number {
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const swing = Math.min(25, 4 + 10 * Math.max(0, 1 - air.pressure) + (x.h2o < 0.005 ? 4 : 0));
  const altitude = skyClock(env, seed, now).sun.altitude;
  return mean + swing * Math.max(-1, Math.min(1, altitude / 35));
}

/**
 * The ground, from the weather of the last few spells (every player computes the same):
 * - `wet` (0 dry, 1 soaked: darker, glossy) darkens within a minute or so of rain;
 * - `puddles` fill only under steady rain; both dry slowly once it stops, faster in heat, wind and on sand
 *   that drains, slower in the cold and in a swamp;
 * - `flood` (rare, the owner's request): once the puddles are nearly full, rain as heavy as a storm's goes on to
 *   flood the ground, slowly, over spells of it in a row (a short storm does not); it soaks away within a spell or
 *   so once the downpour eases; sand hardly floods, a swamp most easily;
 * - `snow` settles while it snows and melts when the day warms above 0 °C (faster the warmer, wetting the
 *   ground as it goes); below freezing it lasts, slowly wasting away.
 * `forced`: the editor's preview of a weather (soaked under rain, white under snow).
 */
export function groundWetness(env: Environment, seed: number, now: number, forced?: WeatherKind): { wet: number; puddles: number; snow: number; flood: number } {
  const sandy = env.biome === 'desert' || env.biome === 'beach' || env.biome === 'savanna';
  const drain = sandy ? 0.35 : env.biome === 'swamp' ? 1.3 : 1;
  const floods = sandy ? 0.3 : env.biome === 'swamp' ? 1.3 : 1;
  const target = (p: Parts) => ({
    wet: clamp01(p.rain * 1.4 + p.fog * 0.25),
    puddles: clamp01(((p.rain - 0.3) / 0.5) * drain),
    snow: clamp01(p.snow * 1.2),
    flood: clamp01(((p.rain - 0.8) / 0.2) * floods),
  });
  // A preview of a weather shows its puddles, never a flood (that takes spells of downpour).
  if (forced) return { ...target(partsOf(forced, 0.6)), flood: 0 };
  const mean = seasonalTemperature(env, seed, now);
  const odds = climate(env, seed, now);
  const length = spellMs(env);
  // Time constants, in spells: wetting is quick, drying slow.
  const warmth = mean > 25 ? 0.6 : mean < 5 ? 1.6 : 1;
  const dry = 0.9 * warmth * (sandy ? 0.6 : env.biome === 'swamp' ? 1.6 : 1);
  const offset = seededRandom(seed, 61)();
  const at = now / length + offset;
  const n = Math.floor(at);
  let wet = 0;
  let puddles = 0;
  let snow = 0;
  let flood = 0;
  for (let m = n - 6; m <= n; m++) {
    const parts = spell(env, seed, m, odds).parts;
    const span = m === n ? at - n : 1;
    const goal = target(parts);
    const tau = dry * (1 - parts.wind * 0.3);
    // In three steps per spell, so a spell's day and night both count for the snow.
    for (let j = 0; j < 3; j++) {
      const dt = span / 3;
      const time = (m + ((j + 0.5) * span) / 3 - offset) * length;
      const t = localTemperature(env, seed, time, mean);
      let melt = 0;
      if (goal.snow > snow) snow = step(snow, goal.snow, dt, 0.3);
      else if (t > 0) {
        const before = snow;
        snow = step(snow, 0, dt, 0.4 / Math.min(3, Math.max(0.2, t / 5)));
        melt = before - snow;
      } else snow = step(snow, 0, dt, 15);
      const wetGoal = Math.max(goal.wet, melt > 0.001 ? Math.min(0.9, 0.4 + snow) : 0);
      wet = step(wet, wetGoal, dt, wetGoal > wet ? 0.06 : tau);
      puddles = step(puddles, goal.puddles, dt, goal.puddles > puddles ? 0.25 : tau * 1.6);
      // Only over full puddles, and slowly; it drains faster than the puddles do.
      const floodGoal = goal.flood * clamp01((puddles - 0.8) / 0.15);
      flood = step(flood, floodGoal, dt, floodGoal > flood ? 2.5 : tau * 0.8);
    }
  }
  // A cold winter lies white under whatever falls (only where it freezes: a jungle's winter is only cooler); a
  // spring thaw leaves its last patches where the winters are long.
  const season = seasonNow(env, seed, now);
  const lying = season === 'winter' ? 0.65 * clamp01((2 - mean) / 6) : season === 'spring' && (env.biome === 'taiga' || env.biome === 'tundra') && mean < 10 ? 0.22 : 0;
  return { wet: clamp01(wet), puddles: clamp01(puddles * (1 - lying)), snow: clamp01(Math.max(snow, lying)), flood: clamp01(flood * (1 - lying)) };
}
