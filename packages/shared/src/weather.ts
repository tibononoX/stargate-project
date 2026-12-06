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
  const dE = full ? (severity(t + 0.004) - severity(t - 0.004)) / 0.008 : 0;
  const rising = clamp01(dE / 2.5);
  const falling = clamp01(-dE / 2.5);
  const nonwet = 1 - smooth01((E - e4 + 0.03) / 0.06);
  // The sky's own parts, continuous across the bins.
  let cover = through([[0, 0], [e1, 0.1], [e2, 0.33], [e3, 0.62], [e4, 0.88], [e5, 1], [1, 1]], E);
  const falls = E < e4 ? 0 : E < e5 ? 0.78 * smooth01((E - e4) / Math.max(1e-6, e5 - e4)) : 0.78 + 0.22 * smooth01((E - e5) / Math.max(1e-6, 0.5 * (1 - e5)));
  let lightning = E < e5 ? 0 : smooth01((E - e5) / Math.max(0.01, 0.4 * (1 - e5)));
  let dark = E < e3 ? 0 : E < e4 ? 0.25 * ((E - e3) / Math.max(1e-6, e4 - e3)) : 0.25 + 0.65 * ((E - e4) / Math.max(1e-6, 1 - e4));
  let wind = 0.12 + 0.25 * Math.max(rising, falling) + 0.3 * falls + 0.35 * lightning;
  // A moon in its giant's shadow: the light and the warmth go for a while.
  const eclipse = giantEclipse(env, seed, now);
  const chill = full ? eclipseChill(env, seed, now) : 0;
  const temperature = localTemperature(env, seed, now, c.mean) - 7 * chill * (clock.sun.altitude > 0 ? 1 : 0.3);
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
  // Rain and snow come and go in gusts, every minute or so.
  const gust = 0.9 + 0.1 * Math.sin(now / 37_000 + seed) * Math.sin(now / 13_000 + seed * 0.5);
  const rain = precip * (1 - snowShare) * gust;
  const snow = precip * snowShare * gust;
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
        low: clamp01(smooth01((E - e3) / Math.max(0.01, e4 - e3)) + 0.4 * amount.fog),
        convective: clamp01(c.instability * day.afternoon(hour) * (E > e1 ? 1 : 0.3) * (1 - smooth01((E - e4) / 0.05)) + lightning + 0.5 * falling * (E > e3 ? 1 : 0)),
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
    // (A violent world's storms hail sooner.)
    hail: clamp01((parts.lightning * power ** 0.3 - 0.6) * 2.5) * smooth01((temperature - 8) / 3) * (1 - snowShare),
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
 */
export function weatherAt(env: Environment, seed: number, now: number, forced?: WeatherKind): Weather {
  if (forced) {
    const temperature = seasonalTemperature(env, seed, now);
    const x = normalizedGases(env.atmosphere);
    const parts = partsOf(forced, 0.6);
    return { kind: forced, liquid: x.ch4 > 0.01 && temperature < -150 ? 'methane' : 'water', ...parts, sleet: 0, hail: 0, temperature, eclipse: 0, front: null, layers: layersOf(parts), anvil: 0, power: stormPower(env, seed) };
  }
  return skyAt(env, seed, now, context(env, seed, now));
}

/**
 * Lightning: in a storm, a flash now and then, on average every 8 s at full strength (every 3 on the most violent
 * worlds: `power`, stormPower), at moments every player computes alike. Returns the flash's brightness at `now` (0
 * between flashes: a bright stroke, a flicker after it) and where in the sky it strikes (0 left to 1 right).
 */
export function lightningAt(env: Environment, seed: number, now: number, strength: number, power = stormPower(env, seed)): { brightness: number; x: number; id: number; distance: number; ground: boolean } {
  if (strength <= 0) return { brightness: 0, x: 0, id: 0, distance: 0, ground: false };
  for (const second of [Math.floor(now / 1000), Math.floor(now / 1000) - 1]) {
    const random = seededRandom(Math.imul(seed, 31) ^ Math.imul(second, 0x9e3779b1), 62);
    if (random() > flashOdds(strength, power)) continue;
    const start = flashStart(second, random);
    const x = 0.1 + random() * 0.8;
    const dt = now - start;
    const brightness = dt >= 0 && dt < 110 ? 1 - dt / 160 : dt >= 170 && dt < 260 ? 0.55 * (1 - (dt - 170) / 90) : 0;
    if (brightness > 0) return { brightness, x, id: second, distance: flashDistance(seed, second, strength), ground: flashGrounds(seed, second, strength) };
  }
  return { brightness: 0, x: 0, id: 0, distance: 0, ground: false };
}

/**
 * When a second's flash starts (ms): never two within 900 ms (each flickers twice: more than three flickers a second can
 * harm a photosensitive viewer).
 */
const flashStart = (second: number, random: () => number) => second * 1000 + random() * 100;
/** A flash's odds each second, in a storm of that strength on a world that violent. */
const flashOdds = (strength: number, power: number) => 0.13 * strength * Math.min(2.6, Math.max(0.5, power ** 0.7));

/**
 * Whether a flash strikes the ground: most never leave their cloud (worldwide about 10 to 33 % of flashes reach the
 * ground, the violent storms flashing most within themselves): a third of a weak storm's, a tenth of the strongest's.
 * By its seed, so the scene, the sound and every player agree. A ground strike near the gate is the violent one
 * (its crack, web lib/ambience); a flash in the cloud is heard from kilometres up, a rumble.
 */
export function flashGrounds(seed: number, id: number, strength: number): boolean {
  const random = seededRandom(Math.imul(seed, 104729) ^ Math.imul(id, 0x27d4eb2d), 79);
  return random() < 0.33 - 0.23 * Math.min(1, Math.max(0, strength));
}

/**
 * How far from the gate a flash strikes (km), by its seed and the storm's strength: a storm at full strength stands
 * over the gate, a weaker one farther off (at half strength its middle is 9 km away), its flashes spread evenly over
 * a cell 5 km round its middle. So a strong storm strikes close as often as not, a weak one only far. The thunder
 * follows the flash by this distance (web lib/ambience); the scene may dim a far one.
 */
export function flashDistance(seed: number, id: number, strength: number): number {
  const random = seededRandom(Math.imul(seed, 7919) ^ Math.imul(id, 0x85ebca6b), 73);
  const middle = Math.max(0, 1 - strength) * 18;
  const rho = 5 * Math.sqrt(random());
  const theta = 2 * Math.PI * random();
  return Math.max(0.15, Math.hypot(middle + rho * Math.cos(theta), rho * Math.sin(theta)));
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

/**
 * The gusts' factor on the mean wind at a moment: gusts rising over a second or three, dying over a few more, most
 * modest and a few strong, lulls between; `intensity` how far they swing it (the turbulence: about a fifth of the mean
 * in a breeze, more in a gale). About 1 on average. Seeded: the same for every player.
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
  return Math.max(0.15, 1 + (intensity * (sum - GUST_MEAN)) / GUST_SPREAD);
}

/** How far the gusts swing the wind (`gustFactor`'s intensity) in a weather's wind (0 to 1): more in a gale. */
export const gustIntensity = (wind: number) => 0.22 + 0.15 * Math.min(1, Math.max(0, wind));

/** The strongest gusts of a weather's wind (0 to 1), over a few minutes of it: their factor on the mean. */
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
  const mean = windSpeed(weather.wind, weather.power ?? stormPower(env, seed)) * swell;
  const gust = gustFactor(seed, now, gustIntensity(weather.wind));
  return { mean, speed: mean * gust, gust, direction };
}

/** When the next flash starts after `now` (ms), within the next 30 s; null if none. */
export function nextLightning(env: Environment, seed: number, now: number, strength: number, power = stormPower(env, seed)): number | null {
  if (strength <= 0) return null;
  for (let second = Math.floor(now / 1000); second < Math.floor(now / 1000) + 30; second++) {
    const random = seededRandom(Math.imul(seed, 31) ^ Math.imul(second, 0x9e3779b1), 62);
    if (random() > flashOdds(strength, power)) continue;
    const start = flashStart(second, random);
    if (start > now) return start;
  }
  return null;
}

// ------------------------------------------------------------------------------------------ wet ground

const step = (value: number, target: number, dt: number, tau: number) => target + (value - target) * Math.exp(-dt / tau);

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
 * What lies on the ground, each 0 to 1:
 * - `wet` (0 dry, 1 soaked: darker, glossy) darkens within a minute or so of rain;
 * - `puddles` fill under steady rain, and from what melts; they dry slowly once it stops, faster in heat, wind and on
 *   sand that drains, slower in the cold and in a swamp; below freezing they freeze, and stay;
 * - `snow` settles while it snows, `hail` (the owner's request, 2026-12-06) within minutes of hailing; both melt when
 *   the day is above 0 °C (faster the warmer, and in the rain), into puddles; below freezing they last, slowly wasting
 *   away;
 * - `flood` (rare, the owner's request): once the rain has filled the puddles, rain as heavy as a storm's goes on to
 *   flood the ground, slowly, over spells of it in a row (a short storm does not); it soaks away within a spell or so
 *   once the downpour eases; sand hardly floods, a swamp most easily;
 * - `blown`: a hurricane's gusts have blown the puddles away (the owner's rule, 2026-12-06), and none can fill until the
 *   wind has calmed down; then only as it rains again. (A flood is too deep to go, ice is fast.) `filled`: the puddles
 *   there would be without that wind.
 */
export type Ground = { wet: number; puddles: number; snow: number; hail: number; flood: number; filled: number; blown: boolean };

const BARE: Ground = { wet: 0, puddles: 0, snow: 0, hail: 0, flood: 0, filled: 0, blown: false };

type Falls = Pick<Weather, 'rain' | 'snow' | 'fog' | 'wind'>;

/** What a weather that lasts makes of a place's ground (its hail and its wind aside). */
function groundUnder(env: Environment, seed: number, w: Falls) {
  const sandy = env.biome === 'desert' || env.biome === 'beach' || env.biome === 'savanna';
  const drain = sandy ? 0.35 : env.biome === 'swamp' ? 1.3 : 1;
  const floods = (sandy ? 0.3 : env.biome === 'swamp' ? 1.3 : 1) * Math.min(2, Math.max(0.7, stormPower(env, seed) ** 0.5));
  return {
    // How slowly it dries, how much of what melts it keeps in puddles.
    dry: 0.9 * (sandy ? 0.6 : env.biome === 'swamp' ? 1.6 : 1),
    keeps: Math.min(1, drain),
    wet: clamp01(w.rain * 1.4 + w.fog * 0.25),
    puddles: clamp01(((w.rain - 0.3) / 0.5) * drain),
    snow: clamp01(w.snow * 1.2),
    flood: clamp01(((w.rain - 0.8) / 0.2) * floods),
  };
}

/** The ground `dt` later (in spells: `spellMs`) in a weather: wetting is quick, drying slow. */
export function groundAfter(g: Ground, env: Environment, seed: number, w: Falls & Pick<Weather, 'hail' | 'temperature' | 'power'>, dt: number): Ground {
  const goal = groundUnder(env, seed, w);
  const t = w.temperature;
  const warmth = Math.min(1.6, Math.max(0.6, 1.6 - 0.05 * (t - 5)));
  // Frozen, hardly anything dries.
  const frozen = smooth01(-t / 3);
  const tau = goal.dry * warmth * (1 - w.wind * 0.3) * (1 + 12 * frozen);
  const blown = (tearsWater(w) && frozen < 0.5) || (g.blown && !letsWaterStand(w));
  const melts = (lying: number, spells: number) => (t > 0 ? step(lying, 0, dt, spells) : step(lying, 0, dt, 15));
  const snow = goal.snow > g.snow ? step(g.snow, goal.snow, dt, 0.3) : melts(g.snow, 0.4 / Math.min(3, Math.max(0.2, t / 5)));
  const fallen = Math.min(1, g.hail + 6 * w.hail * dt);
  const hail = w.hail > 0.5 ? fallen : melts(fallen, 0.8 / Math.min(2.5, Math.max(0.25, t / 15)) / (1 + w.rain));
  const thawed = t > 0 ? Math.max(0, g.snow - snow) : 0;
  const melted = t > 0 ? Math.max(0, fallen - hail) : 0;
  // (Soaked while much melts; the last of it wets little.)
  const wetGoal = Math.max(goal.wet, Math.min(0.9, 0.4 + snow + hail) * clamp01((thawed + melted) / Math.max(1e-6, dt) / 0.15));
  const water = goal.keeps * (0.35 * thawed + 0.6 * melted);
  const fills = (puddles: number) => Math.min(1, step(puddles, goal.puddles, dt, goal.puddles > puddles ? 0.25 : tau * 2) + water);
  const filled = fills(g.filled);
  // Only once the rain has filled the puddles, and slowly; it drains faster than the puddles do.
  const floodGoal = goal.flood * clamp01((filled - 0.8) / 0.15);
  return {
    wet: step(g.wet, wetGoal, dt, wetGoal > g.wet ? 0.06 : tau),
    puddles: blown ? 0 : fills(g.puddles),
    snow,
    hail,
    flood: step(g.flood, floodGoal, dt, floodGoal > g.flood ? 2.5 : tau * 0.8),
    filled,
    blown,
  };
}

/**
 * The ground now, from the weather of the last few spells (every player computes the same). `forced`: the editor's
 * preview of a weather (soaked under rain, white under snow), as it begins: its wind has blown nothing away yet, no
 * flood (that takes spells of downpour).
 */
export function groundWetness(env: Environment, seed: number, now: number, forced?: WeatherKind): Ground {
  if (forced) {
    const { wet, puddles, snow } = groundUnder(env, seed, partsOf(forced, 0.6));
    return { ...BARE, wet, puddles, snow, filled: puddles };
  }
  const c = context(env, seed, now);
  const length = spellMs(env);
  // The weather of the last six spells replayed, three steps a spell, each step's weather the model's own at its middle.
  const SPANS = 6;
  const STEPS = 3;
  let g = BARE;
  for (let m = 0; m < SPANS * STEPS; m++) g = groundAfter(g, env, seed, skyAt(env, seed, now - (SPANS - (m + 0.5) / STEPS) * length, c, false), 1 / STEPS);
  // A cold winter lies white under whatever falls (only where it freezes: a jungle's winter is only cooler); a
  // spring thaw leaves its last patches where the winters are long.
  const turn = seasonTurn(env, seed, now);
  const lies = (season: Season | null) => (season === 'winter' ? 0.65 * clamp01((2 - c.mean) / 6) : season === 'spring' && (env.biome === 'taiga' || env.biome === 'tundra') && c.mean < 10 ? 0.22 : 0);
  const lying = (1 - turn.share) * lies(turn.from) + turn.share * lies(turn.to);
  const here = skyAt(env, seed, now, c, false);
  const open = (v: number) => clamp01(v * (1 - lying));
  return { wet: clamp01(g.wet), puddles: open(g.puddles), snow: clamp01(Math.max(g.snow, lying)), hail: clamp01(g.hail), flood: open(g.flood), filled: open(g.filled), blown: tearsWater(here) || (g.blown && !letsWaterStand(here)) };
}
