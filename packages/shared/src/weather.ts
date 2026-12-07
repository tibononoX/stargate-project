// A planet's weather (rebuilt in phase 2 of docs/WEATHER_PLAN.md): highs and lows passing over it as waves of its
// own, a severity rising as a low comes (high cloud first, then a grey deck, then rain) and falling fast behind its
// cold front (showers, then a clearing); the day's own heating building cumulus into afternoon storms where it is
// warm and wet; fog at dawn, dust on windy afternoons, ash where volcanoes (or a giant's tides) feed it. Over time
// each weather keeps the share of the time the biome's climate gives it in that season (`climate`: monsoons, dry
// Mediterranean summers, summer storms...). The air has its say (no rain without water, snow in the cold, sleet
// at freezing, methane rain on a Titan); a moon cools in its giant's shadow. Like the sky clock, all of it is a
// function of the seed, the environment and the server's time: every player on a planet sees the same weather, the
// same flash of lightning, without the server keeping any state. Pure.
import { seasonalTemperature, seasonTurn, tidalHeat } from './calendar.js';
import { giantEclipse } from './giant.js';
import { planetBody } from './system.js';
import { normalizedGases, seededRandom, skyClock, surfaceTemperature, type Biome, type Environment, type Season } from './environment.js';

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
  /** Rain and snow falling together near freezing, 0 to 1 (part of `rain` and `snow`). */
  sleet: number;
  /** Hail from the strongest warm storms, 0 to 1. */
  hail: number;
  /** The temperature at the gate now, °C: the season's, the day's, the shadow of a giant. */
  temperature: number;
  /** How much of the sun the planet's gas giant hides, 0 to 1 (calendar's moons: giant.ts giantEclipse). */
  eclipse: number;
  /** A front passing: 'warm' (a low coming: high cloud thickening to rain), 'cold' (showers, then clearing). */
  front: 'warm' | 'cold' | null;
  /** Each cloud layer's cover, 0 to 1: high (cirrus, veils), mid (altostratus, altocumulus), low (stratus, decks), convective (cumulus to cumulonimbus). */
  layers: { high: number; mid: number; low: number; convective: number };
  /** The anvil of a storm moving off, still spread overhead, 0 to 1 (mammatus hang under it). */
  anvil: number;
  /** How violent this world's weather gets (`stormPower`): 1 an ordinary world's, up to 5. */
  power: number;
};

type Parts = Pick<Weather, 'cover' | 'rain' | 'snow' | 'fog' | 'dust' | 'ash' | 'wind' | 'dark' | 'lightning'>;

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
  // An ocean world's weather (seen from under the sea as light, and a storm's churn); a cave's world's (through a shaft).
  undersea: { clear: 0.42, cloudy: 0.2, rain: 0.16, fog: 0.08, storm: 0.14 },
  cavern: { clear: 0.55, cloudy: 0.25, rain: 0.12, fog: 0.08 },
  icecave: { clear: 0.5, cloudy: 0.3, snow: 0.2 },
};

// ------------------------------------------------------------------------------------------ how violent

/** The mildest world's weather and the most violent one's, against an ordinary one's. */
export const STORM_POWER: [number, number] = [0.4, 5];
const POWERS = new WeakMap<Environment, Map<number, number>>();

/**
 * How violent a world's weather gets, against an ordinary world's (1: Earth's temperate lands; the owner's request,
 * 2026-12-06: some planets with much stronger weather). Its storms feed on the water its air holds overhead (what
 * could rain out of it: more in a thick, warm, damp air, less deep under a strong gravity; a Titan's methane) and on its
 * warmth, which lifts it; the rest is the world's own (by seed, a few far beyond the others); a dusty or frozen world's gales are
 * as much its own. Its downpours (`rainRate`), its gales (`windSpeed`), its lightning go by it.
 */
export function stormPower(env: Environment, seed: number): number {
  const had = POWERS.get(env)?.get(seed);
  if (had !== undefined) return had;
  const air = env.atmosphere;
  const x = normalizedGases(air);
  const celsius = surfaceTemperature(env);
  const methane = celsius < -150;
  // Its vapour at the ground (kg/m³), over the two kilometres or so it thins out in: millimetres of water.
  const vapour = (air.pressure * 1e5 * (methane ? x.ch4 : x.h2o)) / ((methane ? 518 : 461.5) * Math.max(40, celsius + 273.15));
  const column = (vapour * 2200) / Math.max(0.1, planetBody(env, seed).gravity);
  const random = seededRandom(seed, 99);
  const bell = () => Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random());
  const own = Math.exp(0.42 * bell());
  const gales = (CLIMATES[env.biome].dust ?? 0) + (CLIMATES[env.biome].blizzard ?? 0) > 0 ? 0.9 * Math.exp(0.42 * bell()) : 0;
  const warm = methane ? 0.6 : smooth01((celsius + 10) / 40);
  const power = Math.min(STORM_POWER[1], Math.max(STORM_POWER[0], Math.max(Math.sqrt(column / 20) * (0.5 + 0.8 * warm) * own, gales)));
  const bySeed = POWERS.get(env) ?? new Map<number, number>();
  bySeed.set(seed, power);
  POWERS.set(env, bySeed);
  return power;
}

/**
 * What falls now, mm of water an hour: a steady rain's few millimetres by its strength; a thunderstorm's downpour on
 * top, some 70 at an ordinary world's full strength, 270 at the most violent one's.
 */
export function rainRate(w: Pick<Weather, 'rain' | 'snow' | 'lightning' | 'power'>): number {
  const falls = clamp01(w.rain + w.snow);
  return falls <= 0 ? 0 : 14 * falls ** 2 * w.power ** 0.6 + 60 * w.lightning * w.power ** 0.85 * Math.min(1, falls * 1.5);
}

const WET: WeatherKind[] = ['few', 'scattered', 'cloudy', 'rain', 'storm', 'fog', 'mist', 'snow', 'blizzard'];

/** What the air turns a weather into, or forbids: rain freezes to snow, no rain without water... */
function allowed(kind: WeatherKind, env: Environment, temperature: number, heat = 0): WeatherKind {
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
      return env.biome === 'volcanic' || x.so2 > 0.005 || heat > 0.3 ? 'ash' : 'cloudy';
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
  const turn = seed !== undefined && now !== undefined ? seasonTurn(env, seed, now) : null;
  const heat = seed !== undefined ? tidalHeat(env, seed) : 0;
  const shares: [WeatherKind, number][] = [];
  for (const [kind, share] of Object.entries(CLIMATES[env.biome]) as [WeatherKind, number][]) {
    // (One season's odds going over to the next's as it turns: no jump in the weather the day it changes.)
    const s = share * (turn ? (1 - turn.share) * seasonShare(env.biome, turn.from, kind) + turn.share * seasonShare(env.biome, turn.to, kind) : 1);
    if (kind !== 'clear') shares.push([kind, s]);
    else shares.push(['clear', s * (dry ? 0.6 : 0.34)], ['few', s * (dry ? 0.25 : 0.33)], ['scattered', s * (dry ? 0.15 : 0.33)]);
  }
  // A giant's tides feed volcanoes (ash now and then) and hot springs (steam).
  if (heat > 0.3) {
    shares.push(['ash', 0.07 * heat]);
    if (env.biome === 'geothermal' || env.biome === 'volcanic') shares.push(['mist', 0.05 * heat]);
  }
  for (const [kind, share] of shares) {
    const scaled = share * (WET.includes(kind) ? wetness : kind === 'dust' ? dustiness : 1);
    if (scaled <= 0) continue;
    const becomes = allowed(kind, env, temperature, heat);
    out[becomes] = (out[becomes] ?? 0) + scaled;
    total += scaled;
  }
  if (total <= 0) return { clear: 1 };
  for (const kind of Object.keys(out) as WeatherKind[]) out[kind] = out[kind]! / total;
  return out;
}

/**
 * How a season changes a biome's weather (its share of each kind, times this): the savanna's rains in its wet season
 * and dust in its dry one; the Mediterranean's wet winters and dry summers; storms in summer, few in winter; a
 * monsoon on the jungles; a desert's rare winter rains; more fog in the cold half of the year.
 */
function seasonShare(biome: Biome, season: Season | null, kind: WeatherKind): number {
  if (!season) return 1;
  const wet = kind === 'rain' || kind === 'storm' || kind === 'snow' || kind === 'blizzard';
  if (biome === 'savanna') return season === 'wet' ? (wet ? 2.4 : kind === 'dust' ? 0.15 : 0.8) : wet ? 0.2 : kind === 'dust' ? 1.7 : 1.1;
  if (biome === 'mediterranean') return season === 'summer' ? (wet ? 0.25 : kind === 'clear' ? 1.25 : 1) : season === 'winter' || season === 'autumn' ? (wet ? 1.8 : kind === 'clear' ? 0.85 : 1) : 1;
  if (biome === 'desert' || biome === 'saltflat') return season === 'winter' ? (wet ? 1.8 : 1) : season === 'summer' ? (kind === 'dust' ? 1.4 : wet ? 0.6 : 1) : 1;
  if (biome === 'jungle' || biome === 'frond') return season === 'summer' ? (wet ? 1.35 : 0.9) : season === 'winter' ? (wet ? 0.75 : 1.1) : 1;
  const storms = kind === 'storm' ? (season === 'summer' ? 1.8 : season === 'winter' ? 0.25 : 1) : 1;
  const fog = kind === 'fog' ? (season === 'autumn' || season === 'winter' ? 1.35 : season === 'summer' ? 0.7 : 1) : 1;
  return storms * fog;
}

/** How long the weather takes to change noticeably: about a third of the planet's day, 4 to 20 minutes (the wet ground's clock). */
export function spellMs(env: Environment): number {
  return Math.min(20, Math.max(4, env.day.minutes * 0.33)) * 60_000;
}

/** The parts of a weather at full strength `i` (0..1, how strong this spell is). */
export function partsOf(kind: WeatherKind, i: number): Parts {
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

// ------------------------------------------------------------------------------------------ the weather systems

/** The waves highs and lows pass in (periods as shares of the slowest system's, amplitudes): one big, faster smaller ones. */
const WAVES = [
  { period: 1, amp: 1 },
  { period: 0.618, amp: 0.62 },
  { period: 0.37, amp: 0.38 },
  { period: 0.23, amp: 0.22 },
] as const;
const TAU = Math.PI * 2;

/** The slowest system's period, ms: four of the planet's days, between an hour and eight. */
export function systemMs(env: Environment): number {
  return Math.min(8 * 3_600_000, Math.max(3_600_000, 4 * env.day.minutes * 60_000));
}

/**
 * The waves' sum's distribution (the same on every planet: only the phases and periods differ), to make it even: its
 * quantiles at 128 steps from 20,000 draws (few enough for the curve to be smooth, so nothing moves in jerks).
 */
const KNOTS: number[] = (() => {
  const random = seededRandom(1, 63);
  const values: number[] = [];
  for (let i = 0; i < 20_000; i++) values.push(WAVES.reduce((sum, w) => sum + w.amp * Math.sin(random() * TAU), 0));
  values.sort((a, b) => a - b);
  return Array.from({ length: 129 }, (_, i) => values[Math.min(values.length - 1, Math.round((i / 128) * (values.length - 1)))]!);
})();

/** Where `x` falls among the sums, 0 to 1 (even over time). */
function evenly(x: number): number {
  let lo = 0;
  let hi = KNOTS.length - 1;
  if (x <= KNOTS[0]!) return 0;
  if (x >= KNOTS[hi]!) return 1;
  while (hi - lo > 1) {
    const mid = (lo + hi) >> 1;
    if (KNOTS[mid]! <= x) lo = mid;
    else hi = mid;
  }
  return (lo + (x - KNOTS[lo]!) / (KNOTS[hi]! - KNOTS[lo]! || 1)) / (KNOTS.length - 1);
}

type Waves = { periods: number[]; phases: number[] };
/** A planet's own waves (`salt`: which of its signals), periods a little off the standard ones. */
function wavesOf(seed: number, salt: number): Waves {
  const random = seededRandom(seed, salt);
  return { periods: WAVES.map((w) => w.period * (0.85 + random() * 0.3)), phases: WAVES.map(() => random() * TAU) };
}
/** A smooth signal, even between 0 and 1 over time: `t` in slowest periods. */
const signal = (w: Waves, t: number) => evenly(WAVES.reduce((sum, wave, i) => sum + wave.amp * Math.sin((TAU * t) / w.periods[i]! + w.phases[i]!), 0));

/** A bell round an hour of the day (hours, wrapping at midnight). */
function hourBell(hour: number, mid: number, width: number): number {
  const d = ((((hour - mid) % 24) + 36) % 24) - 12;
  return Math.exp(-(d * d) / (2 * width * width));
}
const dayMean = (f: (hour: number) => number) => {
  let sum = 0;
  for (let i = 0; i < 96; i++) sum += f(i / 4);
  return sum / 96;
};

/**
 * The day's rhythm at a planet's pace: the afternoon's heating, the dawn's fog, each as wide in hours as it is on
 * Earth, but never passing in less than about five real minutes on a short day (a fog does not come in seconds).
 * Each `…Hours` averages 1 over a day (so a weather keeps its share of the time), `afternoon` its own mean.
 */
type Rhythm = { afternoon: (h: number) => number; afternoonMean: number; fog: (h: number) => number; mist: (h: number) => number; dust: (h: number) => number; flashes: (h: number) => number };
const RHYTHMS = new Map<number, Rhythm>();
function rhythm(dayMinutes: number): Rhythm {
  const key = Math.round(dayMinutes * 10);
  let r = RHYTHMS.get(key);
  if (r) return r;
  // Hours of the planet's day in five real minutes.
  const least = (5 / dayMinutes) * 24;
  const afternoon = (h: number) => hourBell(h, 15, Math.max(2.5, least));
  const dawn = (h: number) => hourBell(h, 6, Math.max(1.6, least));
  const fog = (h: number) => 1 + 2.2 * dawn(h) - 0.7 * afternoon(h);
  const mist = (h: number) => 1 + 1.5 * dawn(h);
  const dust = (h: number) => 0.5 + 1.5 * afternoon(h);
  // Lightning: most in the late afternoon and evening, when the day's storm cells stand tallest.
  const flashes = (h: number) => 0.35 + 1.3 * hourBell(h, 17, Math.max(3, least));
  const [fm, mm, dm, lm] = [dayMean(fog), dayMean(mist), dayMean(dust), dayMean(flashes)];
  r = { afternoon, afternoonMean: dayMean(afternoon), fog: (h) => fog(h) / fm, mist: (h) => mist(h) / mm, dust: (h) => dust(h) / dm, flashes: (h) => flashes(h) / lm };
  if (RHYTHMS.size > 64) RHYTHMS.clear();
  RHYTHMS.set(key, r);
  return r;
}

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const smooth01 = (v: number) => {
  const x = clamp01(v);
  return x * x * (3 - 2 * x);
};

/** What the weather of a moment is drawn from, the same for a while (its season's climate, its waves). */
type Context = {
  odds: Partial<Record<WeatherKind, number>>;
  /** The season's mean temperature at the gate, °C. */
  mean: number;
  base: number;
  /** The severity's bins' edges: clear | few | scattered | cloudy | rain or snow | storm or blizzard. */
  edges: [number, number, number, number, number];
  /** Each overlay's threshold (its share of the fair time), in its order. */
  overlays: { kind: 'ash' | 'dust' | 'fog' | 'mist'; q: number; waves: Waves }[];
  severity: Waves;
  /** How readily the day's heating builds storms, 0 to 1: warm and wet. */
  instability: number;
  methane: boolean;
};

const OVERLAYS = [
  { kind: 'ash', salt: 67 },
  { kind: 'dust', salt: 66 },
  { kind: 'fog', salt: 65 },
  { kind: 'mist', salt: 68 },
] as const;

function context(env: Environment, seed: number, now: number): Context {
  const odds = climate(env, seed, now);
  const share = (k: WeatherKind) => odds[k] ?? 0;
  const light = share('rain') + share('snow');
  const heavy = share('storm') + share('blizzard');
  const fair = Math.max(1e-6, 1 - light - heavy);
  let before = 1;
  const overlays = OVERLAYS.map(({ kind, salt }) => {
    const q = Math.min(0.95, share(kind) / Math.max(1e-6, fair * before));
    before *= 1 - q;
    return { kind, q, waves: wavesOf(seed, salt) };
  });
  // The fair kinds' widths, so that once the overlays take their part each keeps its own share.
  const spread = 1 / Math.max(1e-6, before);
  const w = [share('clear') * spread, share('few') * spread, share('scattered') * spread, share('cloudy') * spread, light];
  const edges = [0, 0, 0, 0, 0] as Context['edges'];
  w.reduce((sum, v, i) => (edges[i] = Math.min(1, sum + v)), 0);
  const mean = seasonalTemperature(env, seed, now);
  const x = normalizedGases(env.atmosphere);
  return {
    odds,
    mean,
    base: systemMs(env),
    edges,
    overlays,
    severity: wavesOf(seed, 64),
    instability: clamp01((mean - 8) / 18) * clamp01((light + heavy) * 3),
    methane: x.ch4 > 0.01 && mean < -150,
  };
}

/**
 * How much a storm flashes against its mean, by the hour of the planet's own day and the warmth where the gate stands:
 * lightning follows the heat (on Earth most strikes fall on summer afternoons and evenings): most in the late
 * afternoon and evening (17 h), about a third as much in the small hours; full from about 22 °C, a third near
 * freezing (and less still once it snows: skyAt). A world without a day (its sun still) flashes as its hour has it.
 */
export function lightningDrive(env: Environment, hour: number, temperature: number): number {
  return rhythm(env.day.minutes).flashes(hour) * (0.35 + 0.65 * smooth01(temperature / 22));
}

/** A piecewise line through `points` ([x, y], x rising). */
function through(points: [number, number][], x: number): number {
  if (x <= points[0]![0]) return points[0]![1];
  for (let i = 1; i < points.length; i++) {
    const [x1, y1] = points[i]!;
    const [x0, y0] = points[i - 1]!;
    if (x <= x1) return x1 - x0 < 1e-9 ? y1 : y0 + ((y1 - y0) * (x - x0)) / (x1 - x0);
  }
  return points[points.length - 1]![1];
}

/**
 * The weather at `now` from its context: the severity (the passing systems, the afternoon's heating) through the
 * climate's bins; the overlays (ash, dust, fog, mist) in fair weather, each at its hours; what falls by the local
 * temperature; the layers and the front from the severity's course. `full`: with the layers and the front (the wet
 * ground needs neither).
 */
function skyAt(env: Environment, seed: number, now: number, c: Context, full = true): Weather {
  const clock = skyClock(env, seed, now);
  const hour = clock.hour;
  const t = now / c.base;
  // The day's heating: more severe in the afternoon, less at night, as much as ever over a day.
  const day = rhythm(env.day.minutes);
  const conv = 0.12 * c.instability * (day.afternoon(hour) / day.afternoonMean - 1);
  const severity = (at: number) => clamp01(signal(c.severity, at) + conv);
  const E = severity(t);
  const [e1, e2, e3, e4, e5] = c.edges;
  // Its course: rising as a low comes, falling behind its front (in units a slowest period).
  const dE = full ? (severity(t + 0.012) - severity(t - 0.012)) / 0.024 : 0;
  const rising = clamp01(dE / 2.5);
  const falling = clamp01(-dE / 2.5);
  // Where what falls comes on, as the sky closes, even where every rain is a storm's; the overlays are gone by then.
  const onset = Math.min(e4, e5 - 0.05);
  const nonwet = 1 - smooth01((E - onset + 0.07) / 0.07);
  // The sky's own parts, continuous across the bins.
  let cover = Math.max(through([[0, 0], [e1, 0.1], [e2, 0.33], [e3, 0.62], [e4, 0.88], [e5, 1], [1, 1]], E), 0.97 * smooth01((E - onset + 0.06) / 0.07));
  const falls = E < onset ? 0 : E < e5 ? 0.78 * smooth01((E - onset) / (e5 - onset)) : 0.78 + 0.22 * smooth01((E - e5) / Math.max(1e-6, 0.5 * (1 - e5)));
  let lightning = E < e5 ? 0 : smooth01((E - e5) / Math.max(0.01, 0.4 * (1 - e5)));
  let dark = E < e3 ? 0 : E < e4 ? 0.25 * ((E - e3) / Math.max(1e-6, e4 - e3)) : 0.25 + 0.65 * ((E - e4) / Math.max(1e-6, 1 - e4));
  let wind = 0.12 + 0.25 * Math.max(rising, falling) + 0.3 * falls + 0.35 * lightning;
  // A moon in its giant's shadow: the light and the warmth go for a while.
  const eclipse = giantEclipse(env, seed, now);
  const chill = full ? eclipseChill(env, seed, now) : 0;
  // Clouds shade the day and keep the night warm; a shadow cools the day most.
  const open = c.mean + (localTemperature(env, seed, now, c.mean) - c.mean) * (1 - 0.45 * cover * cover) - 7 * chill * (0.3 + 0.7 * smooth01((clock.sun.altitude + 4) / 8));
  // The overlays, by priority, each over the fair time at its own hours.
  const hours = { ash: 1, dust: day.dust(hour), fog: day.fog(hour) * (1 + 4 * chill), mist: day.mist(hour) };
  const amount: Record<'ash' | 'dust' | 'fog' | 'mist', number> = { ash: 0, dust: 0, fog: 0, mist: 0 };
  // Each as much as its own dice say (none in the wet); which one names the weather goes by priority.
  for (const o of c.overlays) {
    if (o.q > 0) amount[o.kind] = smooth01((o.q * hours[o.kind] - signal(o.waves, t * 1.7)) / 0.12) * nonwet;
  }
  const fog = Math.max(0.12 * falls, 0.9 * amount.fog, 0.75 * amount.mist);
  cover = Math.max(cover, 0.55 * amount.ash, 0.35 * amount.fog, 0.2 * amount.mist);
  dark = Math.max(dark, 0.35 * amount.ash);
  wind = Math.max(wind * (1 - 0.6 * (amount.fog + amount.mist)), (0.6 + 0.4 * amount.dust) * amount.dust);
  // Rain cools warm air as it falls through it, a storm's downdraughts most.
  const temperature = open - falls * (0.1 + 0.16 * lightning) * Math.max(0, open - 6);
  // What falls: rain, snow, both near freezing (sleet); methane rain on a Titan; nothing the air can't make.
  const snowShare = c.methane ? 0 : smooth01((1.5 - temperature) / 3);
  const liquid: Liquid = c.methane ? 'methane' : 'water';
  const sky: WeatherKind = E >= e5 ? (snowShare > 0.5 ? 'blizzard' : 'storm') : E >= e4 ? (snowShare > 0.5 ? 'snow' : 'rain') : E >= e3 ? 'cloudy' : E >= e2 ? 'scattered' : E >= e1 ? 'few' : 'clear';
  let kind = allowed(sky, env, temperature, tidalHeat(env, seed));
  const canFall = kind !== 'cloudy' || sky === 'cloudy';
  const precip = canFall ? falls : 0;
  lightning *= (1 - snowShare * 0.9) * lightningDrive(env, hour, temperature);
  if (kind === 'clear' || kind === 'few' || kind === 'scattered' || kind === 'cloudy') {
    const top = (['ash', 'dust', 'fog', 'mist'] as const).find((k) => amount[k] > 0.5);
    if (top) kind = allowed(top, env, temperature, tidalHeat(env, seed)) === top ? top : kind;
  }
  const power = stormPower(env, seed);
  const rain = precip * (1 - snowShare);
  const snow = precip * snowShare;
  const parts = {
    cover: clamp01(cover),
    rain: clamp01(rain),
    snow: clamp01(snow),
    fog: clamp01(fog),
    dust: clamp01(amount.dust * (0.5 + 0.5 * amount.dust)),
    ash: clamp01(amount.ash * (0.4 + 0.6 * amount.ash)),
    wind: clamp01(wind),
    dark: clamp01(dark),
    lightning: clamp01(lightning),
  };
  const layers = full
    ? {
        // Cirrus ahead of a low, thickening to a veil; mid cloud as it nears; the low deck and its rain; the day's cumulus.
        high: clamp01(0.08 * smooth01((E - e1 * 0.5) / 0.05) + 0.85 * rising * Math.exp(-((E - e3) ** 2) / 0.06) + 0.35 * smooth01((E - e2) / Math.max(0.01, e4 - e2)) * (1 - smooth01((E - e4) / 0.1))),
        mid: clamp01(0.85 * smooth01((E - e2) / Math.max(0.01, e4 - e2)) + 0.1 * rising),
        low: clamp01(Math.max(smooth01((E - e3) / Math.max(0.01, e4 - e3)), smooth01((E - onset + 0.06) / 0.07)) + 0.4 * amount.fog),
        convective: clamp01(c.instability * day.afternoon(hour) * (0.3 + 0.7 * smooth01((E - e1 + 0.1) / 0.2)) * (1 - smooth01((E - e4) / 0.05)) + lightning + 0.5 * falling * smooth01((E - e3 + 0.06) / 0.12) * smooth01((temperature + 4) / 12)),
      }
    : { high: 0, mid: 0, low: 0, convective: 0 };
  // Behind a storm, as the rain stops and the low cloud breaks, its anvil is still overhead: as often as storms come
  // in that season, where the day is warm enough to build them.
  const stormy = clamp01(10 * ((c.odds.storm ?? 0) + (c.odds.blizzard ?? 0))) * smooth01(c.instability * 2);
  const anvil = full ? smooth01(1.6 * falling) * smooth01((E - e2) / Math.max(0.01, e3 - e2)) * stormy : 0;
  const front: Weather['front'] = full ? (rising > 0.25 && E > e2 && E < e5 ? 'warm' : falling > 0.3 && E > e3 ? 'cold' : null) : null;
  return {
    kind,
    liquid,
    ...parts,
    sleet: clamp01(precip * (1 - Math.abs(2 * snowShare - 1)) * (snowShare > 0.05 && snowShare < 0.95 ? 1 : 0)),
    // (A violent world's storms hail sooner; in great heat the stones melt on their way down.)
    hail: clamp01((parts.lightning * power ** 0.3 - 0.6) * 2.5) * smooth01((open - 8) / 3) * (1 - smooth01((open - 28) / 12)) * (1 - snowShare),
    temperature,
    eclipse,
    front,
    layers,
    anvil: clamp01(anvil),
    power,
  };
}

/**
 * How far the air has cooled in the giant's shadow, 0 to 1: the eclipse of the last few minutes, the latest most
 * (the air takes a while to cool and to warm again: the fog it brings comes in minutes, not as the disc goes).
 */
function eclipseChill(env: Environment, seed: number, now: number): number {
  let sum = 0;
  let weights = 0;
  // A soft window over the last four minutes or so: rising over its first minute, fading over the rest.
  for (let i = 0; i < 16; i++) {
    const w = (1 - Math.exp(-(i + 0.5) / 2)) * Math.exp(-i / 5);
    sum += w * giantEclipse(env, seed, now - i * 15_000);
    weights += w;
  }
  return sum / weights;
}

/** The layers a previewed weather shows: high wisps in fair weather, a deck under an overcast, towers in a storm. */
function layersOf(p: Parts): Weather['layers'] {
  return { high: clamp01(0.1 + p.cover * 0.3), mid: clamp01((p.cover - 0.3) * 1.2), low: clamp01((p.cover - 0.6) * 2.5), convective: clamp01(p.lightning + (p.cover > 0.2 && p.cover < 0.6 ? 0.4 : 0)) };
}

/**
 * The weather on a planet at a moment (server time, ms): the passing systems, the day's own heating, fog at dawn,
 * the air's say; smooth from one moment to the next. `forced`: the editor's preview of one weather, at a medium
 * strength.
 * Worked out every half minute and drawn between those moments (a cubic B-spline over four of them), so that whatever
 * changes takes a minute or two, never a moment (the owner, 2026-12-06: the transitions coherent, the clouds changing
 * "smoothly and gently"); its names and fronts are the nearest one's.
 */
export function weatherAt(env: Environment, seed: number, now: number, forced?: WeatherKind): Weather {
  if (forced) {
    const temperature = seasonalTemperature(env, seed, now);
    const x = normalizedGases(env.atmosphere);
    const parts = partsOf(forced, 0.6);
    return { kind: forced, liquid: x.ch4 > 0.01 && temperature < -150 ? 'methane' : 'water', ...parts, sleet: 0, hail: 0, temperature, eclipse: 0, front: null, layers: layersOf(parts), anvil: 0, power: stormPower(env, seed) };
  }
  const k = Math.floor(now / EVERY);
  const u = now / EVERY - k;
  const weights = [(1 - u) ** 3 / 6, (3 * u ** 3 - 6 * u ** 2 + 4) / 6, (-3 * u ** 3 + 3 * u ** 2 + 3 * u + 1) / 6, u ** 3 / 6];
  const round = weights.map((_, i) => workedOut(env, seed, k - 1 + i));
  const mixed = (of: (w: Weather) => number) => round.reduce((sum, w, i) => sum + weights[i]! * of(w), 0);
  const nearest = round[u < 0.5 ? 1 : 2]!;
  // Rain and snow come and go in gusts, every minute or so.
  const gust = 0.9 + 0.1 * Math.sin(now / 37_000 + seed) * Math.sin(now / 13_000 + seed * 0.5);
  const rain = mixed((w) => w.rain) * gust;
  const snow = mixed((w) => w.snow) * gust;
  return {
    ...nearest,
    kind: named(nearest.kind, rain, snow),
    cover: mixed((w) => w.cover),
    rain,
    snow,
    fog: mixed((w) => w.fog),
    dust: mixed((w) => w.dust),
    ash: mixed((w) => w.ash),
    wind: mixed((w) => w.wind),
    dark: mixed((w) => w.dark),
    lightning: mixed((w) => w.lightning),
    sleet: mixed((w) => w.sleet),
    hail: mixed((w) => w.hail),
    temperature: mixed((w) => w.temperature),
    eclipse: giantEclipse(env, seed, now),
    layers: { high: mixed((w) => w.layers.high), mid: mixed((w) => w.layers.mid), low: mixed((w) => w.layers.low), convective: mixed((w) => w.layers.convective) },
    anvil: mixed((w) => w.anvil),
  };
}

/** How often the weather is worked out, ms. */
const EVERY = 30_000;
const WORKED_OUT = new WeakMap<Environment, Map<string, Weather>>();

/** The weather worked out at the `k`th half minute (the last few kept). */
function workedOut(env: Environment, seed: number, k: number): Weather {
  const kept = WORKED_OUT.get(env) ?? new Map<string, Weather>();
  WORKED_OUT.set(env, kept);
  const key = `${seed}|${k}`;
  const had = kept.get(key);
  if (had) return had;
  const made = skyAt(env, seed, k * EVERY, context(env, seed, k * EVERY));
  if (kept.size > 24) kept.delete(kept.keys().next().value!);
  kept.set(key, made);
  return made;
}

/** A weather's name by what falls: no rain in name only, none unnamed. */
function named(kind: WeatherKind, rain: number, snow: number): WeatherKind {
  const wet = kind === 'rain' || kind === 'snow' || kind === 'storm' || kind === 'blizzard';
  if (rain + snow < 0.03) return wet ? 'cloudy' : kind;
  return wet ? kind : rain + snow > 0.08 ? (snow > rain ? 'snow' : 'rain') : kind;
}

/**
 * The weather at any moment within a few days of `now`, its season's climate worked out once: for what follows its
 * course (ground.ts). Without its cloud layers and its fronts, its showers' gusts as their mean.
 */
export function weatherRound(env: Environment, seed: number, now: number): (t: number) => Weather {
  const c = context(env, seed, now);
  return (t) => {
    const w = skyAt(env, seed, t, c, false);
    return { ...w, rain: 0.9 * w.rain, snow: 0.9 * w.snow };
  };
}

// ------------------------------------------------------------------------------------------ wind

/**
 * The wind at the gate: its mean speed and its speed now with the gusts (m/s), the gusts' factor, and the way it blows
 * (radians in the view's frame: 0 to the right, π/2 straight away from the viewer; the low clouds' way, web
 * skyDecks.ts). From the weather's wind (`Weather.wind`), so what blows is what the sky and the rain show.
 */
export type Wind = { mean: number; speed: number; gust: number; direction: number };

/** How much stronger a world's gales are than an ordinary one's (`stormPower`): its strongest winds; a fair day's the same. */
export const galeFactor = (wind: number, power: number) => 1 + (Math.min(2.5, Math.max(0.75, power ** 0.55)) - 1) * smooth01((wind - 0.25) / 0.6);

/** The weather's wind (0 to 1) as a mean speed at the gate (m/s): a light air in fair weather, a gale in a storm (a hurricane on the most violent worlds). */
export const windSpeed = (wind: number, power = 1) => 0.6 + 21.4 * Math.max(0, wind) ** 1.3 * galeFactor(wind, power);

/** Gusts: one may start in each slot of this length (ms). */
const GUST_SLOT = 3000;
/** The gusts' sum over time: its mean and spread (measured over many seeds; test/weather.test.ts checks them). */
const GUST_MEAN = 0.835;
const GUST_SPREAD = 0.59;
/** The most an ordinary world's gusts swing the wind (`gustIntensity`); past it a violent storm's squalls, all of them from `SQUALLY` on. */
const GUSTY = 0.4;
const SQUALLY = 0.75;

/**
 * A squall: a violent storm's wind doesn't swell and ease, it strikes (the owner, 2026-12-07: "the gusts need to be more obvious, both
 * in sound and visuals"). Its moment (ms), how big it is (1: the wind about doubled), how fast it rises (under a second), how long it
 * holds, how it dies. The wind falls back a little just before. One in seven is a `great` one: bigger than all the others, held for five seconds or so, the
 * moment one fears. Seeded: the same for every player, in the sound, the rain, the trees.
 */
export type Squall = { id: number; at: number; size: number; rise: number; hold: number; decay: number; great: boolean };
const SQUALL_SLOT = 9000;
/** Squalls over time, on average (measured; test/weather.test.ts), and how far one of size 1 raises the wind. */
const SQUALL_MEAN = 0.46;
const SQUALL_RAISES = 1.35;

function squallOf(seed: number, slot: number): Squall {
  const random = seededRandom(Math.imul(seed, 2246822519) ^ Math.imul(slot, 0x2545f491), 101);
  const q = { id: slot, at: (slot + 0.75 * random()) * SQUALL_SLOT, size: 0.6 + 0.65 * random() ** 1.3, rise: 450 + 450 * random(), hold: 900 + 1700 * random(), decay: 700 + 900 * random(), great: false };
  // (Never two running: each seventh slot, its own for each world.)
  if ((((slot + seed) % 7) + 7) % 7 !== 0) return q;
  return { ...q, size: 1.5 + 0.35 * random(), rise: 800 + 400 * random(), hold: 4200 + 1600 * random(), decay: 900 + 500 * random(), great: true };
}

/** The squalls that strike in [from, to) (server time, ms). */
export function squallsBetween(seed: number, from: number, to: number): Squall[] {
  const out: Squall[] = [];
  for (let slot = Math.floor(from / SQUALL_SLOT) - 1; slot * SQUALL_SLOT < to; slot++) {
    const q = squallOf(seed, slot);
    if (q.at >= from && q.at < to) out.push(q);
  }
  return out;
}

/** The squalls at a moment: 0 between them, a little less just before one, its size while it holds. */
function squallNow(seed: number, now: number): number {
  let most = 0;
  let breath = 0;
  const last = Math.floor(now / SQUALL_SLOT);
  for (let slot = last - 2; slot <= last + 1; slot++) {
    const q = squallOf(seed, slot);
    const t = now - q.at;
    if (t < 0) breath = Math.max(breath, (q.great ? 1.7 : 1) * smooth01(1 + t / (q.great ? 2600 : 1300)));
    else {
      const gone = t - q.rise - q.hold;
      most = Math.max(most, q.size * smooth01(t / q.rise) * (gone > 0 ? 1 / Math.cosh(gone / q.decay) : 1));
      breath = Math.max(breath, (q.great ? 1.7 : 1) * (1 - smooth01(t / q.rise)));
    }
  }
  return most - 0.12 * breath * (1 - Math.min(1, most));
}

/**
 * The gusts' factor on the mean wind at a moment: gusts rising over a second or three, dying over a few more, most
 * modest and a few strong, lulls between; `intensity` how far they swing it (the turbulence: about a fifth of the mean
 * in a breeze, more in a gale), a violent storm's squalls (`Squall`) past what an ordinary world's can. About 1 on average.
 * Seeded: the same for every player.
 */
export function gustFactor(seed: number, now: number, intensity: number): number {
  let sum = 0;
  const last = Math.floor(now / GUST_SLOT);
  for (let slot = last - 12; slot <= last; slot++) {
    const random = seededRandom(Math.imul(seed, 2246822519) ^ Math.imul(slot, 0x165667b1), 97);
    if (random() > 0.55) continue;
    const start = (slot + random()) * GUST_SLOT;
    const size = 0.4 + 1.6 * random() ** 2;
    const rise = 1200 + 2200 * random();
    const decay = 1500 + 4500 * random();
    const t = now - start;
    if (t < 0) continue;
    sum += size * (t < rise ? Math.sin((Math.PI / 2) * (t / rise)) ** 2 : Math.exp(-(t - rise) / decay));
  }
  const swing = (sum - GUST_MEAN) / GUST_SPREAD;
  const squally = smooth01((intensity - GUSTY) / (SQUALLY - GUSTY));
  const gusts = 1 + Math.min(GUSTY, intensity) * swing;
  if (squally <= 0) return Math.max(0.15, gusts);
  const strikes = 1 + 0.1 * Math.min(2, swing) + SQUALL_RAISES * (squallNow(seed, now) - SQUALL_MEAN);
  return Math.max(0.15, gusts + (strikes - gusts) * squally);
}

/**
 * How far the gusts swing the wind (`gustFactor`'s intensity) in a weather's wind (0 to 1): more in a gale; in a violent world's storm, past
 * any ordinary one's mean wind (22 m/s), squalls.
 */
export const gustIntensity = (wind: number, power = 1) => 0.22 + 0.15 * Math.min(1, Math.max(0, wind)) + 0.45 * smooth01((windSpeed(wind, power) - 24) / 14);

/** The strongest gusts of a weather's wind (0 to 1), over a few minutes of it: their factor on the mean (a squall's is over it: long past tearing the water already). */
export const gustPeak = (wind: number) => 1 + 2.2 * gustIntensity(wind);

/** A gust this strong (m/s: a hurricane's, force 12) blows the water standing on the ground away. */
export const TEARING = 32;
/** It can stand again once the mean wind is down to this (m/s: a fresh breeze). */
export const SETTLING = 11;
/** Whether a weather's wind has gusts that blow the standing water away; whether it is calm enough for water to stand. */
export const tearsWater = (w: Pick<Weather, 'wind' | 'power'>) => windSpeed(w.wind, w.power) * gustPeak(w.wind) >= TEARING;
export const letsWaterStand = (w: Pick<Weather, 'wind' | 'power'>) => windSpeed(w.wind, w.power) <= SETTLING;

/** The wind at the gate at `now` (server time, ms), from the weather then (`weatherAt`'s, or one given). */
export function windAt(env: Environment, seed: number, now: number, weather: Pick<Weather, 'wind'> & { power?: number } = weatherAt(env, seed, now)): Wind {
  const random = seededRandom(seed, 90);
  // The prevailing way, as the low clouds drift (web skyDecks.ts winds: the same draw), wandering a little.
  const prevailing = random() * Math.PI * 2;
  const own = seededRandom(seed, 98);
  const direction = prevailing + 0.25 * Math.sin(now / (20_000 + 20_000 * own()) + 6 * own());
  if (env.atmosphere.pressure <= 0) return { mean: 0, speed: 0, gust: 1, direction };
  // Within a weather the wind freshens and eases over minutes.
  const swell = 1 + 0.15 * Math.sin((2 * Math.PI * now) / (90_000 + 110_000 * own()) + 6 * own());
  const power = weather.power ?? stormPower(env, seed);
  const mean = windSpeed(weather.wind, power) * swell;
  const gust = gustFactor(seed, now, gustIntensity(weather.wind, power));
  return { mean, speed: mean * gust, gust, direction };
}

// ------------------------------------------------------------------------------------------ the warmth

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
