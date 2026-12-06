// The real Solar System, for Earth's star system map (bodies.ts): the eight planets and Pluto and the Moon on their own
// orbits (ephemeris.ts), the planets' big moons on their planes from their places at the start of 2000 (JPL's satellite
// mean elements: good to a few degrees), each world's real figures (NASA's fact sheets, rounded), and where each is in the
// sky over Cheyenne Mountain. All of it run at the game's pace, as Earth's sky is (`solarTime`). Places in the ecliptic of
// 2000. Pure: a function of the time.
import type { Rgb } from './color.js';
import { ATMOSPHERE_PRESETS, bodyAt, surfaceTemperature, type Atmosphere, type Body } from './environment.js';
import type { Rings } from './giant.js';
import { survival } from './limits.js';
import { AU_KM, bareEnvironment, EARTH_KM, moonWorld, type MoonSurface, type World } from './moons.js';
import type { BodyOrbit, SkyPlace, SystemBody } from './bodies.js';
import { daysOf, EARTH_PACE, ECLIPTIC, frameOf, fullMoonAfter, gateTime, moonAt, ofSky, overEarth, plane, planetOrbit, solarTime, trueAnomaly } from './ephemeris.js';
import { EARTH_ENVIRONMENT, SOLAR_LOOKS, SOLAR_SYSTEM, SUN } from './solar.js';
import { solarFlux, SUN_RADIUS_AU } from './sky.js';
import { add3, cross3, orbitAt, scale3, unit3, type Vec3 } from './vec3.js';

const RAD = Math.PI / 180;
const TURN = 2 * Math.PI;
type RealWorld = {
  km: number;
  /** Earth's = 1; °C (a giant's at one bar); hours (negative: the other way round). */
  mass: number;
  temperature: number;
  day: number;
  tilt: number;
  /** The pole it turns about (as its moons go round it): right ascension, declination, degrees. */
  pole: [number, number];
  atmosphere: Atmosphere | null;
};

const rgb = (hex: string): Rgb => {
  const n = parseInt(hex, 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};

const WORLDS: Record<string, RealWorld> = {
  mercury: { km: 2440, mass: 0.0553, temperature: 167, day: 1408, tilt: 0, pole: [281.01, 61.41], atmosphere: null },
  venus: { km: 6052, mass: 0.815, temperature: 464, day: -5833, tilt: 177, pole: [92.76, -67.16], atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere },
  earth: { km: 6371, mass: 1, temperature: 15, day: 23.934, tilt: 23.4, pole: [0, 90], atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere },
  mars: { km: 3390, mass: 0.1074, temperature: -63, day: 24.623, tilt: 25.2, pole: [317.68, 52.89], atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere },
  jupiter: { km: 69_911, mass: 317.8, temperature: -108, day: 9.925, tilt: 3.1, pole: [268.06, 64.5], atmosphere: null },
  saturn: { km: 58_232, mass: 95.2, temperature: -139, day: 10.656, tilt: 26.7, pole: [40.59, 83.54], atmosphere: null },
  uranus: { km: 25_362, mass: 14.54, temperature: -197, day: -17.24, tilt: 97.8, pole: [77.31, 15.18], atmosphere: null },
  neptune: { km: 24_622, mass: 17.15, temperature: -201, day: 16.11, tilt: 28.3, pole: [299.36, 42.95], atmosphere: null },
  pluto: { km: 1188, mass: 0.00218, temperature: -229, day: -153.3, tilt: 119.6, pole: [132.99, -6.16], atmosphere: null },
};

/** Saturn's rings (its C, B, A rings, Cassini's division between the last two) and Uranus's hairlines. */
const RINGS: Record<string, Rings> = {
  saturn: {
    inner: 1.24,
    outer: 2.27,
    open: 0.35,
    material: 'icy',
    ringlets: [
      { from: 0, to: 0.27, opacity: 0.28, shade: 0.72 },
      { from: 0.28, to: 0.52, opacity: 0.86, shade: 0.98 },
      { from: 0.52, to: 0.7, opacity: 0.95, shade: 1.05 },
      { from: 0.765, to: 0.94, opacity: 0.68, shade: 0.9 },
      { from: 0.955, to: 1, opacity: 0.6, shade: 0.88 },
    ],
  },
  uranus: { inner: 1.64, outer: 2.01, open: 0.3, material: 'rocky', ringlets: [{ from: 0, to: 0.03, opacity: 0.16, shade: 0.9 }, { from: 0.2, to: 0.23, opacity: 0.18, shade: 0.9 }, { from: 0.96, to: 1, opacity: 0.34, shade: 1 }] },
};

type RealMoon = {
  of: string;
  name: string;
  /** From its planet, km; one round among the stars, days; km; its pull (km³/s²); °C. */
  a: number;
  days: number;
  km: number;
  gm: number;
  temperature: number;
  surface: MoonSurface;
  /** Its orbit at `epoch` (days from 2000.0): inclination, node, the argument of its nearest point, its mean anomaly, degrees; oval or a circle. */
  i?: number;
  node?: number;
  peri: number;
  m: number;
  e?: number;
  epoch?: number;
  /** In the ecliptic, not its planet's equator. */
  ecliptic?: boolean;
  /** The pole its plane keeps to, when not its planet's (Iapetus, far out). */
  pole?: [number, number];
  color: string;
};

const MOONS: RealMoon[] = [
  { of: 'mars', name: 'Phobos', a: 9376, days: 0.3189102, km: 11.1, gm: 0.000709, temperature: -40, surface: 'dark', i: 1.1, node: 169.2, peri: 216.3, m: 189.7, color: '8a7a6c' },
  { of: 'mars', name: 'Deimos', a: 23_463, days: 1.2624407, km: 6.2, gm: 0.0000962, temperature: -40, surface: 'dark', i: 1.8, node: 54.3, peri: 0, m: 205, color: '9a8a78' },
  { of: 'jupiter', name: 'Io', a: 421_800, days: 1.7691378, km: 1822, gm: 5959.9, temperature: -143, surface: 'sulphur', peri: 49.1, m: 330.9, color: 'e3cd6a' },
  { of: 'jupiter', name: 'Europa', a: 671_100, days: 3.551181, km: 1561, gm: 3202.7, temperature: -171, surface: 'ice', node: 184, peri: 45, m: 345.4, color: 'd9cdb8' },
  { of: 'jupiter', name: 'Ganymede', a: 1_070_400, days: 7.154553, km: 2631, gm: 9887.8, temperature: -163, surface: 'ice', node: 58.5, peri: 198.3, m: 324.8, color: 'a89c8c' },
  { of: 'jupiter', name: 'Callisto', a: 1_882_700, days: 16.6890184, km: 2410, gm: 7179.3, temperature: -139, surface: 'dark', node: 309.1, peri: 43.8, m: 87.4, color: '7c7064' },
  { of: 'saturn', name: 'Mimas', a: 186_000, days: 0.9424218, km: 198, gm: 2.503, temperature: -209, surface: 'ice', node: 66.2, peri: 160.4, m: 275.3, color: 'cfcfcf' },
  { of: 'saturn', name: 'Enceladus', a: 238_400, days: 1.3702179, km: 252, gm: 7.21, temperature: -198, surface: 'ice', peri: 119.5, m: 57, color: 'f2f4f6' },
  { of: 'saturn', name: 'Tethys', a: 295_000, days: 1.8878022, km: 531, gm: 41.21, temperature: -187, surface: 'ice', node: 273, peri: 335.3, m: 0, color: 'dcdcda' },
  { of: 'saturn', name: 'Dione', a: 377_700, days: 2.7369147, km: 561, gm: 73.12, temperature: -186, surface: 'ice', peri: 116, m: 212, color: 'c9c8c4' },
  { of: 'saturn', name: 'Rhea', a: 527_200, days: 4.5175004, km: 764, gm: 153.9, temperature: -174, surface: 'ice', node: 133.7, peri: 44.3, m: 31.5, color: 'c4c0ba' },
  { of: 'saturn', name: 'Titan', a: 1_221_900, days: 15.9454207, km: 2575, gm: 8978.1, temperature: -179, surface: 'haze', node: 78.6, peri: 78.3, m: 11.7, color: 'd99a4e' },
  { of: 'saturn', name: 'Iapetus', a: 3_561_700, days: 79.3215, km: 734, gm: 120.5, temperature: -150, surface: 'ice', i: 7.6, node: 86.5, peri: 254.5, m: 74.8, pole: [288.7, 78.9], color: '9d9082' },
  { of: 'uranus', name: 'Miranda', a: 129_846, days: 1.413479, km: 236, gm: 4.3, temperature: -213, surface: 'ice', i: 4.4, node: 100.9, peri: 154.8, m: 73, color: 'b9bcbe' },
  { of: 'uranus', name: 'Ariel', a: 190_929, days: 2.520379, km: 579, gm: 83.5, temperature: -213, surface: 'ice', peri: 9.6, m: 193.5, color: 'c4c2be' },
  { of: 'uranus', name: 'Umbriel', a: 265_986, days: 4.144177, km: 585, gm: 85.1, temperature: -203, surface: 'dark', node: 174.8, peri: 183.4, m: 253, color: '757270' },
  { of: 'uranus', name: 'Titania', a: 436_298, days: 8.705872, km: 789, gm: 226.9, temperature: -203, surface: 'ice', node: 29.5, peri: 184, m: 68.1, color: 'aea69c' },
  { of: 'uranus', name: 'Oberon', a: 583_511, days: 13.463239, km: 761, gm: 205.3, temperature: -203, surface: 'ice', node: 76.8, peri: 132.2, m: 143.6, color: '9c8e84' },
  { of: 'neptune', name: 'Proteus', a: 117_647, days: 1.122315, km: 210, gm: 2.6, temperature: -222, surface: 'dark', i: 0.6, node: 355.5, peri: 357.2, m: 297.4, color: '6e6a68' },
  { of: 'neptune', name: 'Triton', a: 354_800, days: 5.876854, km: 1353, gm: 1428.5, temperature: -235, surface: 'ice', i: 157.3, node: 177.7, peri: 0, m: 63, color: 'd8c4bc' },
  { of: 'neptune', name: 'Nereid', a: 5_513_900, days: 360.133, km: 178, gm: 1.5, temperature: -223, surface: 'dark', i: 5.1, node: 319.5, peri: 296.8, m: 318.5, e: 0.751, epoch: 7304.5, ecliptic: true, color: '8a8886' },
  { of: 'pluto', name: 'Charon', a: 19_600, days: 6.38723, km: 606, gm: 105.9, temperature: -220, surface: 'ice', peri: 0, m: 304.1, color: 'a39c98' },
  { of: 'pluto', name: 'Nix', a: 48_690, days: 24.85463, km: 20, gm: 0.003, temperature: -230, surface: 'ice', peri: 31.4, m: 338.2, color: 'c8c4c0' },
  { of: 'pluto', name: 'Hydra', a: 64_740, days: 38.20177, km: 18, gm: 0.003, temperature: -230, surface: 'ice', i: 0.3, node: 114.3, peri: 139.3, m: 335, color: 'd0ccc8' },
];

/** A real world's figures. */
function worldOf(id: string, insolation: number, starTemperature: number): World {
  const w = WORLDS[id]!;
  const look = SOLAR_LOOKS[id]!;
  const r = w.km / EARTH_KM;
  const giant = look.air === 'giant' || look.air === 'ice giant';
  const gravity = w.mass / r ** 2;
  const env = bareEnvironment(w.atmosphere, insolation, starTemperature);
  return {
    radiusKm: w.km,
    mass: w.mass,
    gravity: Number(gravity.toPrecision(3)),
    density: Number(((5.51 * w.mass) / r ** 3).toPrecision(3)),
    insolation,
    temperature: w.temperature ?? Math.round(surfaceTemperature(env)),
    air: look.air,
    atmosphere: w.atmosphere,
    day: Math.abs(w.day),
    tilt: w.tilt,
    rings: RINGS[id] ?? null,
    color: look.color,
    people: giant ? null : id === 'earth' ? [] : survival(env, gravity),
  };
}

/** A round of `days`, in the game's real hours. */
const hoursOf = (days: number) => (days * 24) / EARTH_PACE;

/** Every body of the Solar System (the Sun, the planets, their big moons), its orbits the real ones. */
export function solarBodies(): SystemBody[] {
  const out: SystemBody[] = [{ id: SUN.id, name: 'The Sun', role: 'star', parent: null, gate: false, order: 1, star: SUN, small: 0, orbit: null, axis: ofSky(286.13, 63.87), facing: () => [1, 0, 0] }];
  SOLAR_SYSTEM.planets.forEach((planet, index) => {
    const its = planetOrbit(planet.id);
    const orbit: BodyOrbit = { ...its, hours: hoursOf(its.days), at: (now) => its.at(solarTime(now)) };
    const w = WORLDS[planet.id]!;
    const axis = ofSky(...w.pole);
    const frame = frameOf(...w.pole);
    const turn = (now: number): Vec3 => {
      const days = solarTime(now) / (Math.abs(w.day) * 3_600_000);
      const a = TURN * (days - Math.floor(days));
      return add3(scale3(frame.n, Math.cos(a)), scale3(frame.y, Math.sin(a)));
    };
    // (Earth's prime meridian is its gate's: as far round as the stars' time there says.)
    const facing = planet.gate ? (now: number): Vec3 => ofSky(gateTime(solarTime(now)), 0) : turn;
    const real = MOONS.filter((m) => m.of === planet.id);
    const body: SystemBody = {
      id: planet.id,
      name: planet.name!,
      role: 'planet',
      parent: null,
      gate: planet.gate,
      order: index + 1,
      world: worldOf(planet.id, planet.insolation, SUN.temperature),
      planet,
      small: Math.max(0, planet.moons - real.length - (planet.gate ? 1 : 0)),
      orbit,
      axis,
      facing,
    };
    out.push(body);
    if (planet.gate) out.push(theMoon(body));
    real.forEach((m, k) => out.push(realMoon(body, m, k + 1, planet.insolation)));
  });
  return out;
}

const moonFigures = (km: number, gm: number, temperature: number, surface: MoonSurface, insolation: number, color: string): World & { surface: MoonSurface } => {
  const mass = gm / 398_600.4;
  const r = km / EARTH_KM;
  return { ...moonWorld(km, surface, insolation, 0, SUN.temperature), radiusKm: km, mass: Number(mass.toPrecision(3)), gravity: Number((mass / r ** 2).toPrecision(3)), density: Number(((5.51 * mass) / r ** 3).toPrecision(3)), temperature, color: rgb(color) };
};

/** One face to its planet. */
const facingOf = (orbit: BodyOrbit) => (now: number) => scale3(unit3(orbitAt(orbit, orbit.at(now))), -1);

function theMoon(earth: SystemBody): SystemBody {
  const orbit: BodyOrbit = { distance: 384_400 / AU_KM, e: 0, days: 27.321661, hours: hoursOf(27.321661), ...plane(0, 0, 0, ECLIPTIC), at: (now) => moonAt(solarTime(now)).longitude * RAD };
  const world = moonFigures(1737, 4902.8, -23, 'rock', 1, '9c9890');
  return { id: 'moon', name: 'The Moon', role: 'moon', parent: earth.id, gate: false, order: 1, world, surface: world.surface, small: 0, orbit, axis: [0, 0, 1], facing: facingOf(orbit) };
}

function realMoon(planet: SystemBody, m: RealMoon, order: number, insolation: number): SystemBody {
  const frame = m.ecliptic ? ECLIPTIC : frameOf(...(m.pole ?? WORLDS[m.of]!.pole));
  const e = m.e ?? 0;
  const p = plane(m.i ?? 0, m.node ?? 0, e > 0 ? m.peri : 0, frame);
  const turns = (now: number) => (daysOf(solarTime(now)) - (m.epoch ?? 0)) / m.days;
  const orbit: BodyOrbit = {
    distance: m.a / AU_KM,
    e,
    days: m.days,
    hours: hoursOf(m.days),
    ...p,
    // (On a circle, from its node: its nearest point means nothing there.)
    at: (now) => (e > 0 ? trueAnomaly(m.m * RAD + TURN * turns(now), e) : (((m.peri + m.m) * RAD + TURN * (turns(now) - Math.floor(turns(now)))) % TURN)),
  };
  const world = moonFigures(m.km, m.gm, m.temperature, m.surface, insolation, m.color);
  return { id: m.name.toLowerCase(), name: m.name, role: 'moon', parent: planet.id, gate: false, order, world, surface: m.surface, small: 0, orbit, axis: unit3(cross3(p.p, p.q)), facing: facingOf(orbit) };
}

/** When the Moon is next full. */
export const nextFullMoon = (now: number) => now + (fullMoonAfter(solarTime(now)) - solarTime(now)) / EARTH_PACE;

/** Where a body of the Solar System is in the sky over Cheyenne Mountain at `now`. */
export function solarSky(body: SystemBody, now: number): SkyPlace {
  const its = overEarth(body.id, solarTime(now));
  const at = bodyAt(its.hour, its.declination, EARTH_ENVIRONMENT.day.latitude);
  const sun = overEarth('sun', solarTime(now));
  const radius = body.star ? SUN_RADIUS_AU : body.world!.radiusKm / AU_KM;
  const cos = Math.sin(its.declination * RAD) * Math.sin(sun.declination * RAD) + Math.cos(its.declination * RAD) * Math.cos(sun.declination * RAD) * Math.cos(its.east);
  // Facing the equator, south: its part to the right is west.
  return {
    altitude: at.altitude,
    azimuth: (Math.atan2(-at.across, -at.ahead) / RAD + 360) % 360,
    fromSun: body.star ? 0 : Math.acos(Math.max(-1, Math.min(1, cos))) / RAD,
    magnitude: body.star ? null : -26.74 - 2.5 * Math.log10(solarFlux(body.id, radius, its)),
    lit: body.star ? null : its.lit,
    across: (2 * radius) / its.distance / RAD,
  };
}
