// What the gate's world's sky holds of its star system (docs/PLANET_PLAN.md phase 3, the owner's request of
// 2026-12-05: "make the sky reflect the reality of the generated star system, following the seeded values"): its
// sun as big as its real size over its distance (a white dwarf small, a red giant huge, a pulsar a point, a black
// hole's disc); a close pair's second sun swinging round the first, as far from it as their separation over the
// planet's distance; a wide companion fixed among the stars, a brilliant point by day if near enough; the other
// planets where they are from the gate's world (the inner ones never far from the sun), as bright as their size,
// their light and their phase make them. Positions as the sky clock's (environment.ts bodyAt); times in the game's
// (a pair's dance and the planets' rounds scaled as the year is: calendar.ts). Pure.
import { sunDeclination, yearOf } from './calendar.js';
import { bodyAt, seededRandom, skyClock, type Body, type Environment } from './environment.js';
import type { Rgb } from './color.js';
import { overEarth, solarTime, type EarthSky } from './ephemeris.js';
import { SOLAR_LOOKS, SOLAR_SYSTEM } from './solar.js';
import type { Star } from './stars.js';
import { aroundOne, farApart, STABLE_MARGIN, type StarSystem, type SystemPlanet } from './system.js';

export type SkyObject = Body & {
  id: string;
  role: 'sun' | 'companion' | 'planet';
  /** A star's kind (stars.ts) or a planet's (system.ts). */
  kind: string;
  /** A star's surface (K; a black hole's disc its light's colour; quiet: 0); a planet's: 0. */
  temperature: number;
  /** Its apparent radius, the Sun's from Earth = 1 (0: a point). */
  size: number;
  /** Its light here, Earth's sunlight = 1. */
  flux: number;
  /** Its apparent magnitude (the Sun from Earth −26.7, Venus at its brightest −4.6, the faintest star seen 6). */
  magnitude: number;
  disc?: boolean;
  spin?: number;
  /** A close pair's second sun: whether it passes in front of the first now (else behind it). */
  front?: boolean;
  /** A planet's lit share as seen from here (0 new, 1 full), its air and its colour (`neighbourLook`). */
  lit?: number;
  air?: BodyAir;
  color?: Rgb;
};

/**
 * A neighbour planet's air, as its limb shows it from afar: none, a thin dusty one (a Mars), an Earth's, a thick
 * cloudy one (a Venus), a cold world's thick orange haze (a Titan), a gas giant's, an ice giant's.
 */
export type BodyAir = 'none' | 'thin' | 'earthlike' | 'thick' | 'hazy' | 'giant' | 'ice giant';

/**
 * What a neighbour planet looks like from the gate's world: its air and its colour, by its kind, its size, the light
 * it gets and its seed. Small worlds keep no air; a hot big one, often a thick cloudy one; a temperate one, often
 * an Earth's, else a thin dusty one; a cold big one, now and then a thick orange haze. `index`: its place in the system.
 */
export function neighbourLook(p: Pick<SystemPlanet, 'kind' | 'radius' | 'insolation'>, seed: number, index: number): { air: BodyAir; color: Rgb } {
  const random = seededRandom(seed, 170 + index);
  const roll = random();
  const shade = 0.85 + 0.3 * random();
  const tone = (c: Rgb): Rgb => ({ r: Math.min(255, Math.round(c.r * shade)), g: Math.min(255, Math.round(c.g * shade)), b: Math.min(255, Math.round(c.b * shade)) });
  if (p.kind === 'gas giant') return { air: 'giant', color: tone({ r: 214, g: 184, b: 142 }) };
  if (p.kind === 'ice giant') return { air: 'ice giant', color: tone({ r: 160, g: 212, b: 226 }) };
  const bare = p.insolation < 0.1 ? { r: 205, g: 205, b: 212 } : roll < 0.5 ? { r: 150, g: 144, b: 136 } : { r: 176, g: 158, b: 140 };
  if (p.kind === 'dwarf' || p.radius < 0.35) return { air: 'none', color: tone(bare) };
  let air: BodyAir;
  if (p.insolation > 1.8) air = p.radius > 0.7 && roll < 0.6 ? 'thick' : 'none';
  else if (p.insolation > 0.3) air = p.radius > 0.6 ? (roll < 0.55 ? 'earthlike' : roll < 0.8 ? 'thin' : 'none') : roll < 0.5 ? 'thin' : 'none';
  else air = p.radius > 0.8 && roll < 0.4 ? 'hazy' : roll < 0.65 ? 'thin' : 'none';
  const color: Rgb =
    air === 'thick' ? { r: 236, g: 222, b: 178 } : air === 'hazy' ? { r: 214, g: 150, b: 74 } : air === 'earthlike' ? { r: 140, g: 168, b: 205 } : air === 'thin' ? { r: 190, g: 122, b: 82 } : bare;
  return { air, color: tone(color) };
}

export type SystemSky = {
  /** The sun's apparent radius, the Sun's from Earth = 1 (a black hole's disc as drawn; a dead star's point 0). */
  sunSize: number;
  /** The star the planet circles (stars.ts). */
  sun: Star;
  /** The rest: a second sun, a far companion, the bright planets. */
  others: SkyObject[];
};

const RAD = Math.PI / 180;
/** The Sun's radius, AU: a body of r AU at d AU looks r / d / SUN_RADIUS_AU times the Sun's size from Earth. */
export const SUN_RADIUS_AU = 0.00465;
/** Earth's radius, AU. */
export const EARTH_RADIUS_AU = 4.26e-5;
/** The apparent magnitude of a light (Earth's sunlight = 1). */
const magnitudeOf = (flux: number) => (flux > 0 ? -26.74 - 2.5 * Math.log10(flux) : 99);
/** The apparent size of a star, the Sun's from Earth = 1. */
const starSize = (star: Star, distance: number) =>
  star.kind === 'neutron star' || star.kind === 'pulsar' || star.kind === 'magnetar' ? 0 : star.kind === 'black hole' ? (star.disc ? 1.6 : 0) : star.radius / Math.max(1e-6, distance);

/**
 * How the system's bodies go round, by the seed: what the gate's sky is worked out from (`systemSky`) and the star
 * system map too (bodies.ts), so both always agree. `year`: the game's year (calendar.ts), real hours, for the
 * planet's real one: the pair's dance and the planets' rounds go as fast.
 */
export type SystemMotion = {
  year: number;
  /** The day, real ms. */
  dayMs: number;
  /** A close pair's second sun: which star it is, its round as the gate's world sees it (its days), where in it at the epoch. */
  pair: { second: Star; period: number; start: number } | null;
  /** A far companion: how far off (AU), where among the stars (its right ascension from the sun's at the year's start, radians; its declination, degrees). */
  far: { star: Star; distance: number; ra: number; dec: number } | null;
  /** The gate's world (or its giant) on its orbit at the epoch (radians, counter-clockwise seen from the north). */
  gate: number;
  /** Each planet, in the system's order: how far off the sun's path it passes in the gate's sky (degrees), where on its orbit at the epoch, its rounds a year of the gate's world. */
  planets: { tilt: number; start: number; rounds: number }[];
};

export function systemMotion(system: StarSystem, env: Environment, seed: number): SystemMotion {
  const random = seededRandom(seed, 160);
  const year = yearOf(env, seed);
  const yearDays = (year.hours * 60) / env.day.minutes;
  const lit = system.layout === 'close pair' || system.layout === 'triple' ? system.stars.slice(0, 2) : [];
  const second = lit.find((s) => s !== system.star);
  let pair: SystemMotion['pair'] = null;
  if (second) {
    const realDays = 365.25 * Math.sqrt(system.separation ** 3 / Math.max(1e-3, lit.reduce((sum, s) => sum + s.mass, 0)));
    const period = Math.min(60, Math.max(0.5, (realDays / Math.max(1e-3, system.orbit.periodDays)) * yearDays));
    pair = { second, period, start: random() * 2 * Math.PI };
  }
  const star = system.layout === 'wide pair' ? system.stars[1] : system.layout === 'triple' ? system.stars[2] : undefined;
  let far: SystemMotion['far'] = null;
  if (star) {
    // A triple's third star, past where its pull would take the outermost planet.
    const needed = (Math.max(...system.planets.map((p) => p.distance)) * STABLE_MARGIN) / aroundOne(star.mass / system.stars.reduce((sum, s) => sum + s.mass, 0));
    const distance = system.layout === 'wide pair' ? system.separation : farApart(50 * Math.exp(random() * Math.log(10)), needed);
    const ra = random() * 2 * Math.PI;
    far = { star, distance, ra, dec: (random() - 0.5) * 70 };
  }
  const mass = system.stars.slice(0, lit.length || 1).reduce((sum, s) => sum + s.mass, 0);
  const gate = random() * 2 * Math.PI;
  const planets = system.planets.map((p) => {
    const tilt = (random() - 0.5) * 6;
    const start = random() * 2 * Math.PI;
    if (p.gate) return { tilt: 0, start: gate, rounds: 1 };
    const realDays = 365.25 * Math.sqrt(p.distance ** 3 / Math.max(1e-3, mass));
    return { tilt, start, rounds: system.orbit.periodDays / Math.max(1e-3, realDays) };
  });
  return { year: year.hours, dayMs: env.day.minutes * 60_000, pair, far, gate, planets };
}

/** Where they are at `now` (server time, ms), radians. */
export type SystemAngles = {
  /** The gate's years since the epoch. */
  years: number;
  /** A close pair's second sun on its round as the gate's world sees it: west of the first (0), behind it (a quarter), east of it, in front of it. */
  pair: number | null;
  /** The gate's world (or its giant) on its orbit, and each planet, in the system's order (the gate's: the same). */
  gate: number;
  planets: number[];
};

export function systemAngles(motion: SystemMotion, now: number): SystemAngles {
  const years = now / (motion.year * 3_600_000);
  return {
    years,
    pair: motion.pair ? (2 * Math.PI * (now / motion.dayMs)) / motion.pair.period + motion.pair.start : null,
    gate: 2 * Math.PI * years + motion.gate,
    planets: motion.planets.map((p) => 2 * Math.PI * years * p.rounds + p.start),
  };
}

/** How much light a body of the Solar System sends Earth (its sunlight = 1): by its size (its radius, AU), how far and how lit it is. */
export const solarFlux = (id: string, radius: number, its: EarthSky) =>
  ((SOLAR_LOOKS[id]?.albedo ?? 0.3) / its.fromSun ** 2) * (radius / its.distance) ** 2 * Math.max(1e-5, its.lit ** (id === 'moon' ? 2.6 : 1.4));

/** Earth's: the real planets, where they are over Cheyenne Mountain at its date. */
function solarSystemSky(env: Environment, now: number): SystemSky {
  const date = solarTime(now);
  const others = SOLAR_SYSTEM.planets.filter((p) => !p.gate).map((p): SkyObject => {
    const its = overEarth(p.id, date);
    const radius = p.radius * EARTH_RADIUS_AU;
    const flux = solarFlux(p.id, radius, its);
    const { air, color } = SOLAR_LOOKS[p.id]!;
    return { ...bodyAt(its.hour, its.declination, env.day.latitude), id: p.id, role: 'planet', kind: p.kind, temperature: 0, size: radius / its.distance / SUN_RADIUS_AU, flux, magnitude: magnitudeOf(flux), lit: Number(its.lit.toFixed(4)), air, color };
  });
  return { sunSize: 1 / overEarth('sun', date).distance, sun: SOLAR_SYSTEM.star, others };
}

/** The sky of the gate's world at `now` (server time, ms): what of its system shows where, how big, how bright. */
export function systemSky(system: StarSystem, env: Environment, seed: number, now: number): SystemSky {
  if (system.id === SOLAR_SYSTEM.id) return solarSystemSky(env, now);
  const clock = skyClock(env, seed, now);
  const latitude = env.day.latitude;
  const sunHour = (clock.phase - 0.5) * 2 * Math.PI;
  const sunDec = sunDeclination(env, seed, now);
  const d = system.orbit.distance;
  const motion = systemMotion(system, env, seed);
  const at = systemAngles(motion, now);
  const others: SkyObject[] = [];
  const place = (id: string, role: SkyObject['role'], kind: string, hourAngle: number, declination: number, rest: Pick<SkyObject, 'temperature' | 'size' | 'flux'> & Partial<SkyObject>) =>
    others.push({ ...bodyAt(hourAngle, declination, latitude), id, role, kind, magnitude: magnitudeOf(rest.flux), ...rest });

  // A close pair's (or a triple's close pair's) second sun.
  if (motion.pair && at.pair !== null) {
    const second = motion.pair.second;
    const separation = system.separation / Math.max(1e-6, d);
    const angle = at.pair;
    // Seen almost edge on: it swings from one side of the first to the other, a little to the south of it on the near
    // half of its round (in front of it: where their discs meet it hides the first's), to the north on the far half.
    place(second.id, 'sun', second.kind, sunHour + separation * Math.cos(angle), sunDec + (separation * 0.3 * Math.sin(angle)) / RAD, {
      temperature: second.temperature,
      front: Math.sin(angle) < 0,
      size: starSize(second, d),
      flux: second.luminosity / (d * d),
      ...(second.disc !== undefined ? { disc: second.disc } : {}),
      ...(second.spin !== undefined ? { spin: second.spin } : {}),
    });
  }
  // A far companion: fixed among the stars, so the sun passes it once a year.
  if (motion.far) {
    const { star: far, distance, ra, dec } = motion.far;
    place(far.id, 'companion', far.kind, sunHour + 2 * Math.PI * at.years - ra, dec, {
      temperature: far.temperature,
      size: starSize(far, distance),
      flux: far.luminosity / (distance * distance),
      ...(far.disc !== undefined ? { disc: far.disc } : {}),
      ...(far.spin !== undefined ? { spin: far.spin } : {}),
    });
  }
  // The other planets, from the gate's world: each at its place on its orbit (circles, nearly in one plane).
  const G: [number, number] = [d * Math.cos(at.gate), d * Math.sin(at.gate)];
  for (const [i, p] of system.planets.entries()) {
    if (p.gate) continue;
    const { tilt } = motion.planets[i]!;
    const angle = at.planets[i]!;
    const P: [number, number] = [p.distance * Math.cos(angle), p.distance * Math.sin(angle)];
    const toStar: [number, number] = [-G[0], -G[1]];
    const toPlanet: [number, number] = [P[0] - G[0], P[1] - G[1]];
    const distance = Math.hypot(toPlanet[0], toPlanet[1]);
    const elongation = Math.atan2(toStar[0] * toPlanet[1] - toStar[1] * toPlanet[0], toStar[0] * toPlanet[0] + toStar[1] * toPlanet[1]);
    // How much of its lit face we see: full beyond the sun, a crescent between.
    const fromStar = Math.hypot(P[0], P[1]);
    const cosPhase = ((-P[0]) * (G[0] - P[0]) + (-P[1]) * (G[1] - P[1])) / Math.max(1e-9, fromStar * distance);
    const albedo = p.kind === 'gas giant' || p.kind === 'ice giant' ? 0.5 : 0.3;
    const radiusAu = p.radius * EARTH_RADIUS_AU;
    const flux = (albedo * p.insolation * radiusAu * radiusAu * (1 + cosPhase)) / 2 / Math.max(1e-9, distance * distance);
    // East of the sun (counter-clockwise, as the planets go): it rises after it, its hour angle smaller.
    // Its apparent size: a neighbour in a tight system can look bigger than Earth's Moon (TRAPPIST-1's do).
    place(p.id, 'planet', p.kind, sunHour - elongation, sunDec + tilt, {
      temperature: 0,
      size: radiusAu / Math.max(1e-9, distance) / SUN_RADIUS_AU,
      flux,
      lit: Number(((1 + cosPhase) / 2).toFixed(4)),
      ...neighbourLook(p, seed, i),
    });
  }
  return { sunSize: starSize(system.star, d), sun: system.star, others };
}
