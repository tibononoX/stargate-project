// The worlds round a gate's world: what each of the system's other planets is (its weight, its air, its warmth, its
// day, its rings, whether people could live there) and the moons of every planet, for the star system map (bodies.ts;
// the owner's request, 2026-12-06: "click on a planet (including moons) to visualise their specific informations").
// Each from a seeded stream of its own, so no world changes: the gate's world, its sky and its neighbours' looks
// (sky.ts `neighbourLook`: their air and colour as the sky shows them) are what they were. Moons as they can be: within
// their planet's hold (its Hill sphere) and outside its tearing tides (the Roche limit), their periods Kepler's, one
// face to their planet, as heavy as such planets make them. The gate's world's own are those its sky shows, as far off
// as their period and their size in the sky make them. Pure.
import type { Rgb } from './color.js';
import { seededRandom, skyTraits, surfaceTemperature, type Atmosphere, type Environment } from './environment.js';
import { ringSystem, type Rings } from './giant.js';
import { survival, type SurvivalProblem } from './limits.js';
import { neighbourLook, SUN_RADIUS_AU, type BodyAir } from './sky.js';
import type { Star } from './stars.js';
import { densityOf, type SystemPlanet } from './system.js';

export const AU_KM = 149_597_871;
export const EARTH_KM = 6371;
/** Earth's mass, Suns; its pull, km³/s². */
export const EARTH_SUNS = 3.003e-6;
const EARTH_GM = 398_600;

/** One round at `km` from a body of `mass` Earths, days (Kepler). */
export const roundDays = (km: number, mass: number) => (2 * Math.PI * Math.sqrt(km ** 3 / (EARTH_GM * mass))) / 86_400;
/** How far out (km) a round of `days` is, round a body of `mass` Earths. */
export const roundKm = (days: number, mass: number) => Math.cbrt(EARTH_GM * mass * ((days * 86_400) / (2 * Math.PI)) ** 2);
/** How far its hold reaches (its Hill sphere), in the units of `distance`: a body of `mass` round one of `host` (the same units). */
export const hillRadius = (distance: number, mass: number, host: number) => distance * Math.cbrt(mass / (3 * host));
/** A moon keeps its orbit within this share of the Hill sphere. */
export const HILL_SHARE = 0.42;
/** The Roche limit (km) of a planet of `km` radius and `density` for a moon of density `moon` (a fluid body's). */
export const rocheKm = (km: number, density: number, moon: number) => 2.44 * km * Math.cbrt(density / moon);

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const logPick = (random: () => number, lo: number, hi: number) => Math.exp(Math.log(lo) + random() * (Math.log(hi) - Math.log(lo)));
const sig = (v: number, digits = 3) => Number(v.toPrecision(digits));

/** What a world is, in figures: a planet or a moon. */
export type World = {
  radiusKm: number;
  /** Earth's = 1 (mass, gravity, the light it gets); g/cm³. */
  mass: number;
  gravity: number;
  insolation: number;
  density: number;
  /** Its mean at the ground, a giant's at its cloud tops, °C. */
  temperature: number;
  air: BodyAir;
  /** Its air in full (null: none, or a giant's, which has no ground under it). */
  atmosphere: Atmosphere | null;
  /** One turn on itself, hours; null: locked, one face always towards what it goes round. */
  day: number | null;
  /** How far its axis leans, degrees. */
  tilt: number;
  rings: Rings | null;
  color: Rgb;
  /** Why people could not live there unprotected (none: they could); null: no ground to stand on. */
  people: SurvivalProblem[] | null;
};

/** What a moon's ground is, as its colour and its card say it. */
export type MoonSurface = 'rock' | 'dark' | 'ice' | 'sulphur' | 'haze';

export type Moon = World & {
  id: string;
  /** A real moon's name (the Solar System's: solar.ts). */
  name?: string;
  surface: MoonSurface;
  /** From its planet, km; one round, days; the other way round (a captured one). */
  distanceKm: number;
  days: number;
  retrograde: boolean;
  /** How far its orbit leans from its planet's equator, degrees. */
  inclination: number;
  /** Where on its orbit it was at the epoch, 0 to 1. */
  start: number;
};

/** A planet's moons: those worth showing, nearest first, and how many more are too small. */
export type Moons = { shown: Moon[]; small: number };

/** An air of each kind (sky.ts BodyAir), for its warmth and whether people could breathe it. */
function airOf(air: BodyAir, random: () => number): Atmosphere | null {
  const gases = (g: Partial<Atmosphere['gases']>): Atmosphere['gases'] => ({ n2: 0, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0, ...g });
  const a = random();
  const b = random();
  switch (air) {
    case 'thin':
      return { pressure: sig(0.003 * Math.pow(20, a)), gases: gases({ co2: 0.95, n2: 0.03, ar: 0.02 }), dust: 0.3 + 0.3 * b, haze: 0, clouds: 0.04 };
    case 'earthlike':
      // Nitrogen and carbon dioxide; now and then life has filled it with oxygen.
      return b < 0.25
        ? { pressure: sig(0.6 * Math.pow(2.5, a)), gases: gases({ n2: 0.78, o2: 0.2, ar: 0.01, co2: 0.0006, h2o: 0.009 }), dust: 0.03, haze: 0, clouds: 0.45 }
        : { pressure: sig(0.4 * Math.pow(6, a)), gases: gases({ n2: 0.88, co2: 0.1, ar: 0.015, h2o: 0.005 }), dust: 0.05, haze: 0.05, clouds: 0.4 };
    case 'thick':
      return { pressure: sig(15 * Math.pow(6, a)), gases: gases({ co2: 0.965, n2: 0.035, so2: 0.00015 }), dust: 0, haze: 0.2, clouds: 1 };
    case 'hazy':
      return { pressure: sig(1 + 1.5 * a), gases: gases({ n2: 0.95, ch4: 0.049, ar: 0.001 }), dust: 0, haze: 0.8, clouds: 0.1 };
    default:
      return null;
  }
}

const AIRLESS: Atmosphere = { pressure: 0, gases: { n2: 1, o2: 0, ar: 0, co2: 0, ch4: 0, h2o: 0, so2: 0 }, dust: 0, haze: 0, clouds: 0 };
/** A bare environment with an air (none: airless) and a light, for the climate's and the survival's own formulas. */
export const bareEnvironment = (atmosphere: Atmosphere | null, insolation: number, star: number): Environment => ({
  biome: 'rocky',
  detail: 0,
  sky: 'atmosphere',
  atmosphere: atmosphere ?? AIRLESS,
  star: { temperature: star, insolation },
  day: { minutes: 1440, offset: 0, latitude: 0 },
  moons: 0,
  mount: 'ramp',
});

/** The mean warmth (°C) of a body of that albedo, its air aside. */
const bareWarmth = (insolation: number, albedo: number) => 278.3 * Math.pow(Math.max(1e-6, insolation) * (1 - albedo), 0.25) - 273.15;

/** A giant planet's mass (Earths) by its radius (Earths): through Saturn and Jupiter, or Uranus and Neptune. */
export const giantMass = (kind: 'gas giant' | 'ice giant', radius: number) =>
  kind === 'gas giant' ? clamp(95.2 * Math.pow(radius / 9.45, 7.07), 20, 4000) : 15.7 * Math.pow(radius / 3.94, 2.2);

/** One of the system's other planets (`index`: its place in it), round stars of `host` Suns, `star` the one that lights it most. */
export function neighbourWorld(p: SystemPlanet, seed: number, index: number, star: Star, host: number): World {
  const random = seededRandom(seed, 800 + index);
  const look = neighbourLook(p, seed, index);
  const r = p.radius;
  const iron = 0.15 + random() * 0.3;
  const ice = random();
  const air = airOf(look.air, random);
  const dayRoll = random();
  const tiltRoll = random();
  const ringRoll = random();
  const cold = p.insolation < 0.1;
  const giant = p.kind === 'gas giant' || p.kind === 'ice giant';
  const mass = giant ? giantMass(p.kind as 'gas giant', r) : ((cold && r < 0.5 ? 1.6 + 0.8 * ice : densityOf(cold ? iron * 0.6 : iron, r)) / 5.51) * r ** 3;
  const gravity = mass / r ** 2;
  const env = bareEnvironment(air, p.insolation, star.temperature);
  const own = p.kind === 'gas giant' ? 100 : 45;
  const temperature = giant ? Math.pow(Math.pow(bareWarmth(p.insolation, 0.35) + 273.15, 4) + own ** 4, 0.25) - 273.15 : air ? surfaceTemperature(env) : bareWarmth(p.insolation, 0.12);
  // Its spin: stopped by its star's tides when near and old enough (system.ts tidalLock's estimate; a giant within a
  // few days' orbit), else by seed (giants fast, rocks slower).
  const a = p.distance * AU_KM * 1000;
  const years = ((6 * a ** 6 * r * 6.371e6 * 3e10) / (host * 1.989e30 * (mass * 5.972e24) ** 2)) * 1e10;
  const orbitDays = 365.25 * Math.sqrt(p.distance ** 3 / Math.max(1e-3, host));
  const locked = giant ? orbitDays < 6 : years < star.age * 1e9;
  const day = locked ? null : giant ? 9 + 9 * dayRoll : p.kind === 'dwarf' ? 5 * Math.pow(30, dayRoll) : 12 * Math.pow(5, dayRoll);
  const tilt = locked ? 0 : p.kind === 'ice giant' ? 10 + 88 * tiltRoll * tiltRoll : 32 * tiltRoll;
  // Rings: a broad bright system now and then, more often faint ones, round giants only.
  const rings =
    p.kind === 'gas giant'
      ? ringRoll < 0.2
        ? ringSystem('saturnian', 0.3, random)
        : ringRoll < 0.45
          ? ringSystem('jovian', null, random)
          : null
      : p.kind === 'ice giant' && ringRoll < 0.35
        ? ringSystem('ice', 0.3, random)
        : null;
  return {
    radiusKm: Math.round(r * EARTH_KM),
    mass: sig(mass),
    gravity: sig(gravity),
    density: sig((5.51 * mass) / r ** 3),
    insolation: p.insolation,
    temperature: Math.round(temperature),
    air: look.air,
    atmosphere: air,
    day: day === null ? null : sig(day),
    tilt: Math.round(tilt),
    rings,
    color: look.color,
    people: giant ? null : survival(env, gravity),
  };
}

const SURFACES: Record<MoonSurface, { density: number; albedo: number; colors: [Rgb, Rgb] }> = {
  rock: { density: 3.2, albedo: 0.12, colors: [{ r: 138, g: 134, b: 130 }, { r: 176, g: 164, b: 148 }] },
  dark: { density: 2.1, albedo: 0.06, colors: [{ r: 92, g: 86, b: 82 }, { r: 120, g: 104, b: 90 }] },
  ice: { density: 1.8, albedo: 0.6, colors: [{ r: 206, g: 210, b: 216 }, { r: 226, g: 218, b: 204 }] },
  sulphur: { density: 3.5, albedo: 0.6, colors: [{ r: 226, g: 204, b: 104 }, { r: 232, g: 186, b: 92 }] },
  haze: { density: 1.9, albedo: 0.22, colors: [{ r: 222, g: 158, b: 80 }, { r: 206, g: 136, b: 74 }] },
};
const mixRgb = (a: Rgb, b: Rgb, t: number): Rgb => ({ r: Math.round(a.r + (b.r - a.r) * t), g: Math.round(a.g + (b.g - a.g) * t), b: Math.round(a.b + (b.b - a.b) * t) });

/** A moon of a size and a ground, in the light its planet gets. */
export function moonWorld(radiusKm: number, surface: MoonSurface, insolation: number, tone: number, star: number): World & { surface: MoonSurface } {
  const s = SURFACES[surface];
  const r = radiusKm / EARTH_KM;
  // (Small ones are loose rubble, big ones squeezed.)
  const density = s.density * (radiusKm < 100 ? 0.7 : 1);
  const mass = (density / 5.51) * r ** 3;
  const gravity = mass / r ** 2;
  const atmosphere: Atmosphere | null = surface === 'haze' ? { pressure: 1.5, gases: { n2: 0.95, o2: 0, ar: 0.001, co2: 0, ch4: 0.049, h2o: 0, so2: 0 }, dust: 0, haze: 0.8, clouds: 0.1 } : null;
  const env = bareEnvironment(atmosphere, insolation, star);
  return {
    surface,
    radiusKm: sig(radiusKm),
    mass: sig(mass),
    gravity: sig(gravity),
    density: sig(density),
    insolation,
    temperature: Math.round(atmosphere ? surfaceTemperature(env) : bareWarmth(insolation, s.albedo)),
    air: surface === 'haze' ? 'hazy' : 'none',
    atmosphere,
    day: null,
    tilt: 0,
    rings: null,
    color: mixRgb(s.colors[0], s.colors[1], tone),
    people: survival(env, gravity),
  };
}

/** What a small body's ground is there: ice far out, rock and dark rubble nearer its star. */
const groundAt = (insolation: number, roll: number): MoonSurface => (insolation < 0.15 ? (roll < 0.65 ? 'ice' : 'dark') : roll < 0.6 ? 'rock' : 'dark');

/** At most this many moons of a planet are shown. */
export const MOONS_SHOWN = 5;

/**
 * The moons of one of the system's other planets: as many as its seed gave it (system.ts), the big ones shown, where its
 * hold leaves room for them (a world close to its star keeps none). A giant's, a ten-thousandth of its weight in all, a
 * step out each, now and then the last a captured one going the other way; a rocky world's a big one, struck from it, or
 * captured rubble.
 */
export function neighbourMoons(p: SystemPlanet, world: World, seed: number, index: number, star: Star, host: number): Moons {
  if (p.moons <= 0) return { shown: [], small: 0 };
  const random = seededRandom(seed, 840 + index);
  const R = world.radiusKm;
  const hold = HILL_SHARE * hillRadius(p.distance * AU_KM, world.mass * EARTH_SUNS, host);
  const nearest = 1.15 * rocheKm(R, world.density, p.insolation < 0.15 ? 1.8 : 3);
  if (hold < nearest * 1.1) return { shown: [], small: 0 };
  const giant = p.kind === 'gas giant' || p.kind === 'ice giant';
  const want = Math.min(p.moons, giant ? 1 + Math.floor(random() * (p.kind === 'gas giant' ? MOONS_SHOWN : 4)) : 2);
  const total = 1e-4 * world.mass * logPick(random, 0.35, 2.2);
  const step = 1.35 + random() * 0.55;
  const shown: Moon[] = [];
  const first = random();
  let at = Math.min(hold * 0.95, Math.max(nearest, R * (giant ? 3.5 + 4 * first : 2.8 + 30 * first * first)));
  const weights = Array.from({ length: want }, () => 0.05 + random() ** 2);
  const sum = weights.reduce((a, b) => a + b, 0);
  for (let k = 0; k < want; k++) {
    // (Every moon's draws are made whether or not there is room for it, so each keeps its own.)
    const roll = random();
    const sizeRoll = random();
    const tone = random();
    const start = random();
    const lean = random();
    const next = random();
    if (at > hold) break;
    const captured = giant && k === want - 1 && want > 1 && roll > 0.82;
    let km: number;
    if (giant) {
      const heavy = (total * weights[k]!) / sum;
      km = captured ? logPick(() => sizeRoll, 60, 900) : clamp(EARTH_KM * Math.cbrt((heavy * 5.51) / (p.insolation < 0.15 ? 1.8 : 3.2)), 120, Math.min(5200, 0.2 * R));
    } else if (p.kind === 'dwarf') km = R * (roll < 0.5 ? 0.3 + 0.25 * sizeRoll : 0.02 + 0.05 * sizeRoll);
    else km = k === 0 && roll < 0.3 ? R * (0.15 + 0.13 * sizeRoll) : logPick(() => sizeRoll, 6, 120);
    // A giant's inner big moon, kneaded: an Io; a big cold one may hold a haze: a Titan.
    const surface: MoonSurface =
      giant && k === 0 && km > 900 && at < 8 * R && roll < 0.35 ? 'sulphur' : km > 2000 && p.insolation < 0.05 && roll < 0.45 ? 'haze' : groundAt(p.insolation, roll);
    shown.push({
      id: `${p.id}-${k + 1}`,
      ...moonWorld(km, surface, p.insolation, tone, star.temperature),
      distanceKm: sig(at),
      days: sig(roundDays(at, world.mass)),
      retrograde: captured,
      inclination: captured ? Math.round(10 + 25 * lean) : Math.round(lean * 30) / 10,
      start: sig(start, 4),
    });
    at *= step * (0.9 + 0.35 * next);
  }
  return { shown, small: Math.max(0, p.moons - shown.length) };
}

/** A moon the gate's sky shows, with how the sky has it: its phases' period (the gate's world's days), where in it at the epoch. */
export type GateMoon = Moon & { sky: { period: number; offset: number; size: number; index: number } };

/**
 * The gate's world's own moons: those its sky shows (environment.ts `skyTraits`), as many, as big and in the same place.
 * How far off each is goes by its period there (a day of the gate's for a day of ours), kept within the world's hold
 * (`hold`, km: its Hill sphere's share, in its star's pull or its giant's) and off its ground; how big it is, by how big
 * it looks from there.
 */
export function gateMoons(env: Environment, seed: number, body: { radiusKm: number; mass: number; density: number }, hold: number, id: string, insolation = env.star.insolation): GateMoon[] {
  const random = seededRandom(seed, 880);
  const R = body.radiusKm;
  const lo = clamp(roundKm(2, body.mass), 1.5 * R, Math.max(1.6 * R, hold * 0.8));
  const hi = Math.max(lo * 1.02, Math.min(roundKm(12, body.mass), hold));
  const traits = skyTraits(seed, env.moons).moons.map((t, index) => ({ t, index, tone: random(), roll: random() }));
  // Nearest first: the shorter its period, the nearer; never two on one orbit.
  traits.sort((a, b) => a.t.period - b.t.period);
  let last = 0;
  return traits.map(({ t, index, roll }) => {
    const share = clamp(Math.log(t.period / 2) / Math.log(6), 0, 1);
    const km = Math.max(last * 1.08, lo * Math.pow(hi / lo, share));
    last = km;
    const radius = km * SUN_RADIUS_AU * t.size;
    const surface = groundAt(insolation, roll);
    return {
      id: `${id}-moon-${index + 1}`,
      ...moonWorld(radius, surface === 'dark' ? 'rock' : surface, insolation, t.tint, env.star.temperature),
      distanceKm: sig(km),
      days: sig(roundDays(km, body.mass)),
      retrograde: false,
      inclination: 0,
      start: t.offset,
      sky: { period: t.period, offset: t.offset, size: t.size, index },
    };
  });
}

/**
 * The other moons of the gas giant the gate's world goes round: small ones (the gate's sky has no other big moon in
 * it), by seed, inside and outside the gate's world's orbit (`gateKm`), a few shown, the rest counted.
 */
export function siblingMoons(p: SystemPlanet, giant: { radiusKm: number; mass: number; density: number }, gateKm: number, hold: number, seed: number, star: Star): Moons {
  const random = seededRandom(seed, 881);
  const others = Math.max(0, p.moons - 1);
  const want = Math.min(others, 1 + Math.floor(random() * 3));
  const shown: Moon[] = [];
  let out = gateKm;
  let inside = gateKm;
  for (let k = 0; k < want; k++) {
    const roll = random();
    const size = random();
    const tone = random();
    const start = random();
    const away = random();
    const ground = random();
    const inner = roll < 0.35 && inside * 0.72 > 1.6 * giant.radiusKm;
    const at = inner ? (inside *= 0.62 + 0.1 * away) : (out *= 1.6 + 0.9 * away);
    if (at > hold || at < 1.15 * giant.radiusKm) continue;
    shown.push({
      id: `${p.id}-${k + 1}`,
      ...moonWorld(logPick(() => size, 8, 70), groundAt(p.insolation, ground), p.insolation, tone, star.temperature),
      distanceKm: sig(at),
      days: sig(roundDays(at, giant.mass)),
      retrograde: false,
      inclination: Math.round(away * 30) / 10,
      start: sig(start, 4),
    });
  }
  shown.sort((a, b) => a.distanceKm - b.distanceKm);
  return { shown, small: others - shown.length };
}
