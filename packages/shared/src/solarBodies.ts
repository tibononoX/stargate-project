// The Solar System as it really is today, for Earth's star system map (bodies.ts): the eight planets and Pluto on their
// own oval, leaning orbits (JPL's approximate elements, good to a few hundredths of a degree from 1800 to 2050), the
// Moon by the main terms of its motion (Meeus, Astronomical Algorithms), the planets' big moons on their planes from
// their places at the start of 2000 (JPL's satellite mean elements: good to a few degrees), each world's real figures
// (NASA's fact sheets, rounded), and where each is in the sky over Cheyenne Mountain. Places in the ecliptic of 2000.
// Pure: a function of the time.
import type { Rgb } from './color.js';
import { ATMOSPHERE_PRESETS, bodyAt, surfaceTemperature, type Atmosphere, type Body } from './environment.js';
import type { Rings } from './giant.js';
import { survival } from './limits.js';
import { AU_KM, bareEnvironment, EARTH_KM, moonWorld, type MoonSurface, type World } from './moons.js';
import { add3, cross3, dot3, length3, orbitAt, scale3, sub3, unit3, type BodyOrbit, type SkyPlace, type SystemBodies, type SystemBody, type Vec3 } from './bodies.js';
import { EARTH_ENVIRONMENT, SOLAR_SYSTEM, SUN } from './solar.js';
import { SUN_RADIUS_AU, type BodyAir } from './sky.js';

const RAD = Math.PI / 180;
const TURN = 2 * Math.PI;
const DAY = 86_400_000;
/** Days since 2000 January 1, noon. */
const daysOf = (now: number) => now / DAY + 2_440_587.5 - 2_451_545;
const centuries = (now: number) => daysOf(now) / 36_525;

/**
 * Each planet's orbit (a in AU, e, inclination, mean longitude, longitude of its nearest point, of its node: degrees),
 * and how fast its longitude grows (degrees a century), then how its shape drifts (the same six, a century).
 */
const ORBITS: Record<string, { a: number; e: number; i: number; l: number; peri: number; node: number; rate: number; drift: [number, number, number, number, number] }> = {
  mercury: { a: 0.38709927, e: 0.20563593, i: 7.00497902, l: 252.2503235, peri: 77.45779628, node: 48.33076593, rate: 149472.67411175, drift: [0.00000037, 0.00001906, -0.00594749, 0.16047689, -0.12534081] },
  venus: { a: 0.72333566, e: 0.00677672, i: 3.39467605, l: 181.9790995, peri: 131.60246718, node: 76.67984255, rate: 58517.81538729, drift: [0.0000039, -0.00004107, -0.0007889, 0.00268329, -0.27769418] },
  earth: { a: 1.00000261, e: 0.01671123, i: -0.00001531, l: 100.46457166, peri: 102.93768193, node: 0, rate: 35999.37244981, drift: [0.00000562, -0.00004392, -0.01294668, 0.32327364, 0] },
  mars: { a: 1.52371034, e: 0.0933941, i: 1.84969142, l: -4.55343205, peri: -23.94362959, node: 49.55953891, rate: 19140.30268499, drift: [0.00001847, 0.00007882, -0.00813131, 0.44441088, -0.29257343] },
  jupiter: { a: 5.202887, e: 0.04838624, i: 1.30439695, l: 34.39644051, peri: 14.72847983, node: 100.47390909, rate: 3034.74612775, drift: [-0.00011607, -0.00013253, -0.00183714, 0.21252668, 0.20469106] },
  saturn: { a: 9.53667594, e: 0.05386179, i: 2.48599187, l: 49.95424423, peri: 92.59887831, node: 113.66242448, rate: 1222.49362201, drift: [-0.0012506, -0.00050991, 0.00193609, -0.41897216, -0.28867794] },
  uranus: { a: 19.18916464, e: 0.04725744, i: 0.77263783, l: 313.23810451, peri: 170.9542763, node: 74.01692503, rate: 428.48202785, drift: [-0.00196176, -0.00004397, -0.00242939, 0.40805281, 0.04240589] },
  neptune: { a: 30.06992276, e: 0.00859048, i: 1.77004347, l: -55.12002969, peri: 44.96476227, node: 131.78422574, rate: 218.45945325, drift: [0.00026291, 0.00005105, 0.00035372, -0.32241464, -0.00508664] },
  pluto: { a: 39.48211675, e: 0.2488273, i: 17.14001206, l: 238.92903833, peri: 224.06891629, node: 110.30393684, rate: 145.20780515, drift: [-0.00031596, 0.0000517, 0.00004818, -0.04062942, -0.01183482] },
};
/** The centuries past 2000 their shapes are taken at (2027): they drift by thousandths of a degree a year. */
const EPOCH = 0.27;

/** How far round an oval orbit (its true anomaly) a body is, from its mean anomaly (radians): Kepler's equation. */
export function trueAnomaly(mean: number, e: number): number {
  const m = mean - TURN * Math.round(mean / TURN);
  let x = e < 0.8 ? m : Math.PI * Math.sign(m || 1);
  for (let k = 0; k < 12; k++) x -= (x - e * Math.sin(x) - m) / (1 - e * Math.cos(x));
  const t = 2 * Math.atan2(Math.sqrt(1 + e) * Math.sin(x / 2), Math.sqrt(1 - e) * Math.cos(x / 2));
  return t < 0 ? t + TURN : t;
}

/** An orbit's two directions (to its nearest point, a quarter turn on) in a frame `n` (its zero), `y`, `z` (its pole), from its inclination, node and nearest point's argument (degrees). */
function plane(i: number, node: number, argument: number, frame: { n: Vec3; y: Vec3; z: Vec3 }): { p: Vec3; q: Vec3 } {
  const up = add3(scale3(frame.n, Math.cos(node * RAD)), scale3(frame.y, Math.sin(node * RAD)));
  const along = cross3(frame.z, up);
  const over = add3(scale3(along, Math.cos(i * RAD)), scale3(frame.z, Math.sin(i * RAD)));
  const c = Math.cos(argument * RAD);
  const s = Math.sin(argument * RAD);
  return { p: add3(scale3(up, c), scale3(over, s)), q: add3(scale3(up, -s), scale3(over, c)) };
}
const ECLIPTIC = { n: [1, 0, 0] as Vec3, y: [0, 1, 0] as Vec3, z: [0, 0, 1] as Vec3 };

/** The ecliptic's lean from Earth's equator, and a direction of the sky (right ascension, declination, degrees) in the ecliptic. */
const OBLIQUITY = 23.4393;
export function ofSky(ra: number, dec: number): Vec3 {
  const v: Vec3 = [Math.cos(dec * RAD) * Math.cos(ra * RAD), Math.cos(dec * RAD) * Math.sin(ra * RAD), Math.sin(dec * RAD)];
  const c = Math.cos(OBLIQUITY * RAD);
  const s = Math.sin(OBLIQUITY * RAD);
  return [v[0], v[1] * c + v[2] * s, -v[1] * s + v[2] * c];
}
/** And back: a place in the ecliptic as right ascension and declination, degrees. */
export function toSky(v: Vec3): { ra: number; dec: number } {
  const c = Math.cos(OBLIQUITY * RAD);
  const s = Math.sin(OBLIQUITY * RAD);
  const y = v[1] * c - v[2] * s;
  const z = v[1] * s + v[2] * c;
  return { ra: (Math.atan2(y, v[0]) / RAD + 360) % 360, dec: Math.asin(Math.max(-1, Math.min(1, z / (length3(v) || 1)))) / RAD };
}

/** The frame of a plane whose pole is at a place of the sky: its zero where it crosses Earth's equator's plane, northwards. */
const frameOf = (ra: number, dec: number) => {
  const z = ofSky(ra, dec);
  const n = ofSky(ra + 90, 0);
  return { n, y: cross3(z, n), z };
};

type RealWorld = {
  km: number;
  /** Earth's = 1; °C (a giant's at one bar); hours (negative: the other way round). */
  mass: number;
  temperature: number;
  day: number;
  tilt: number;
  /** The pole it turns about (as its moons go round it): right ascension, declination, degrees. */
  pole: [number, number];
  air: BodyAir;
  atmosphere: Atmosphere | null;
  /** How much of the sunlight it sends back towards the Sun. */
  albedo: number;
  color: Rgb;
};

const rgb = (hex: string): Rgb => {
  const n = parseInt(hex, 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};

const WORLDS: Record<string, RealWorld> = {
  mercury: { km: 2440, mass: 0.0553, temperature: 167, day: 1408, tilt: 0, pole: [281.01, 61.41], air: 'none', atmosphere: null, albedo: 0.14, color: rgb('9b8f86') },
  venus: { km: 6052, mass: 0.815, temperature: 464, day: -5833, tilt: 177, pole: [92.76, -67.16], air: 'thick', atmosphere: ATMOSPHERE_PRESETS.venus.atmosphere, albedo: 0.69, color: rgb('ead9b0') },
  earth: { km: 6371, mass: 1, temperature: 15, day: 23.934, tilt: 23.4, pole: [0, 90], air: 'earthlike', atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, albedo: 0.43, color: rgb('4f78a8') },
  mars: { km: 3390, mass: 0.1074, temperature: -63, day: 24.623, tilt: 25.2, pole: [317.68, 52.89], air: 'thin', atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere, albedo: 0.17, color: rgb('c1703f') },
  jupiter: { km: 69_911, mass: 317.8, temperature: -108, day: 9.925, tilt: 3.1, pole: [268.06, 64.5], air: 'giant', atmosphere: null, albedo: 0.54, color: rgb('d8b88e') },
  saturn: { km: 58_232, mass: 95.2, temperature: -139, day: 10.656, tilt: 26.7, pole: [40.59, 83.54], air: 'giant', atmosphere: null, albedo: 0.5, color: rgb('e3cf9a') },
  uranus: { km: 25_362, mass: 14.54, temperature: -197, day: -17.24, tilt: 97.8, pole: [77.31, 15.18], air: 'ice giant', atmosphere: null, albedo: 0.49, color: rgb('b4dde2') },
  neptune: { km: 24_622, mass: 17.15, temperature: -201, day: 16.11, tilt: 28.3, pole: [299.36, 42.95], air: 'ice giant', atmosphere: null, albedo: 0.44, color: rgb('5f8fd8') },
  pluto: { km: 1188, mass: 0.00218, temperature: -229, day: -153.3, tilt: 119.6, pole: [132.99, -6.16], air: 'none', atmosphere: null, albedo: 0.52, color: rgb('cdb49a') },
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

/** The Moon's place: its longitude and latitude in the ecliptic (degrees) and how far it is (km), by its motion's main terms. */
export function moonAt(now: number): { longitude: number; latitude: number; km: number } {
  const t = centuries(now);
  const L = 218.3164477 + 481267.88123421 * t;
  const D = (297.8501921 + 445267.1114034 * t) * RAD;
  const M = (357.5291092 + 35999.0502909 * t) * RAD;
  const m = (134.9633964 + 477198.8675055 * t) * RAD;
  const F = (93.272095 + 483202.0175233 * t) * RAD;
  const { sin, cos } = Math;
  const longitude =
    L + 6.288774 * sin(m) + 1.274027 * sin(2 * D - m) + 0.658314 * sin(2 * D) + 0.213618 * sin(2 * m) - 0.185116 * sin(M) - 0.114332 * sin(2 * F) + 0.058793 * sin(2 * D - 2 * m) + 0.057066 * sin(2 * D - M - m) + 0.053322 * sin(2 * D + m) + 0.045758 * sin(2 * D - M);
  const latitude = 5.128122 * sin(F) + 0.280602 * sin(m + F) + 0.277693 * sin(m - F) + 0.173237 * sin(2 * D - F);
  const km = 385000.56 - 20905.355 * cos(m) - 3699.111 * cos(2 * D - m) - 2955.968 * cos(2 * D) - 569.925 * cos(2 * m);
  // (Back to the ecliptic's zero of 2000, as the planets' are: it has crept since.)
  return { longitude: (((longitude - 1.397 * t) % 360) + 360) % 360, latitude, km };
}

/** Earth's turn: the stars' time at Greenwich (degrees), and where its gate is (Cheyenne Mountain). */
const greenwich = (now: number) => 280.46061837 + 360.98564736629 * daysOf(now);
export const EARTH_GATE_LONGITUDE = -104.85;
const gateTime = (now: number) => greenwich(now) + EARTH_GATE_LONGITUDE;

/** A real world's figures. */
function worldOf(id: string, insolation: number, starTemperature: number): World {
  const w = WORLDS[id]!;
  const r = w.km / EARTH_KM;
  const giant = w.air === 'giant' || w.air === 'ice giant';
  const gravity = w.mass / r ** 2;
  const env = bareEnvironment(w.atmosphere, insolation, starTemperature);
  return {
    radiusKm: w.km,
    mass: w.mass,
    gravity: Number(gravity.toPrecision(3)),
    density: Number(((5.51 * w.mass) / r ** 3).toPrecision(3)),
    insolation,
    temperature: w.temperature ?? Math.round(surfaceTemperature(env)),
    air: w.air,
    atmosphere: w.atmosphere,
    day: Math.abs(w.day),
    tilt: w.tilt,
    rings: RINGS[id] ?? null,
    color: w.color,
    people: giant ? null : id === 'earth' ? [] : survival(env, gravity),
  };
}

/** Every body of the Solar System (the Sun, the planets, their big moons), its orbits the real ones. */
export function solarBodies(): SystemBody[] {
  const out: SystemBody[] = [{ id: SUN.id, name: 'The Sun', role: 'star', parent: null, gate: false, order: 1, star: SUN, small: 0, orbit: null, axis: ofSky(286.13, 63.87), facing: () => [1, 0, 0] }];
  SOLAR_SYSTEM.planets.forEach((planet, index) => {
    const o = ORBITS[planet.id]!;
    const [da, de, di, dperi, dnode] = o.drift.map((d) => d * EPOCH) as [number, number, number, number, number];
    const peri = o.peri + dperi;
    const node = o.node + dnode;
    const e = o.e + de;
    const days = 36_525 / (o.rate / 360);
    const orbit: BodyOrbit = {
      distance: o.a + da,
      e,
      days,
      hours: days * 24,
      ...plane(o.i + di, node, peri - node, ECLIPTIC),
      at: (now) => trueAnomaly((o.l + o.rate * centuries(now) - peri) * RAD, e),
    };
    const w = WORLDS[planet.id]!;
    const axis = ofSky(...w.pole);
    const frame = frameOf(...w.pole);
    const turn = (now: number): Vec3 => {
      const a = TURN * (now / (Math.abs(w.day) * 3_600_000) - Math.floor(now / (Math.abs(w.day) * 3_600_000)));
      return add3(scale3(frame.n, Math.cos(a)), scale3(frame.y, Math.sin(a)));
    };
    // (Earth's prime meridian is its gate's: as far round as the stars' time there says.)
    const facing = planet.gate ? (now: number): Vec3 => ofSky(gateTime(now), 0) : turn;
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
  const orbit: BodyOrbit = { distance: 384_400 / AU_KM, e: 0, days: 27.321661, hours: 27.321661 * 24, ...plane(0, 0, 0, ECLIPTIC), at: (now) => moonAt(now).longitude * RAD };
  const world = moonFigures(1737, 4902.8, -23, 'rock', 1, '9c9890');
  return { id: 'moon', name: 'The Moon', role: 'moon', parent: earth.id, gate: false, order: 1, world, surface: world.surface, small: 0, orbit, axis: [0, 0, 1], facing: facingOf(orbit) };
}

function realMoon(planet: SystemBody, m: RealMoon, order: number, insolation: number): SystemBody {
  const frame = m.ecliptic ? ECLIPTIC : frameOf(...(m.pole ?? WORLDS[m.of]!.pole));
  const e = m.e ?? 0;
  const p = plane(m.i ?? 0, m.node ?? 0, e > 0 ? m.peri : 0, frame);
  const turns = (now: number) => (daysOf(now) - (m.epoch ?? 0)) / m.days;
  const orbit: BodyOrbit = {
    distance: m.a / AU_KM,
    e,
    days: m.days,
    hours: m.days * 24,
    ...p,
    // (On a circle, from its node: its nearest point means nothing there.)
    at: (now) => (e > 0 ? trueAnomaly(m.m * RAD + TURN * turns(now), e) : (((m.peri + m.m) * RAD + TURN * (turns(now) - Math.floor(turns(now)))) % TURN)),
  };
  const world = moonFigures(m.km, m.gm, m.temperature, m.surface, insolation, m.color);
  return { id: m.name.toLowerCase(), name: m.name, role: 'moon', parent: planet.id, gate: false, order, world, surface: m.surface, small: 0, orbit, axis: unit3(cross3(p.p, p.q)), facing: facingOf(orbit) };
}

/** Where a body of the Solar System is in the sky over Cheyenne Mountain at `now`. */
export function solarSky(map: SystemBodies, body: SystemBody, now: number): SkyPlace | null {
  const places = map.places(now);
  const earth = places.get('earth')!;
  const latitude = EARTH_ENVIRONMENT.day.latitude;
  const moon = body.id === 'moon' ? moonAt(now) : null;
  const from: Vec3 = moon
    ? scale3([Math.cos(moon.latitude * RAD) * Math.cos(moon.longitude * RAD), Math.cos(moon.latitude * RAD) * Math.sin(moon.longitude * RAD), Math.sin(moon.latitude * RAD)], moon.km / AU_KM)
    : sub3(places.get(body.id)!, earth);
  const there = (v: Vec3): Body => {
    const { ra, dec } = toSky(v);
    return bodyAt((gateTime(now) - ra) * RAD, dec, latitude);
  };
  const at = there(from);
  const sun = scale3(earth, -1);
  const distance = length3(from);
  const radius = body.star ? SUN_RADIUS_AU : body.world!.radiusKm / AU_KM;
  // How it is lit: the angle at it between the Sun and us.
  const toSun = sub3(sun, from);
  const cos = body.star ? 1 : dot3(unit3(toSun), unit3(scale3(from, -1)));
  const lit = (1 + cos) / 2;
  const albedo = moon ? 0.12 : (WORLDS[body.id]?.albedo ?? 0.3);
  const flux = (albedo / length3(toSun) ** 2) * (radius / distance) ** 2 * Math.max(1e-5, lit ** (moon ? 2.6 : 1.4));
  // Facing the equator, south: its part to the right is west.
  return {
    altitude: at.altitude,
    azimuth: (Math.atan2(-at.across, -at.ahead) / RAD + 360) % 360,
    fromSun: body.star ? 0 : Math.acos(Math.max(-1, Math.min(1, dot3(unit3(from), unit3(sun))))) / RAD,
    magnitude: body.star ? null : -26.74 - 2.5 * Math.log10(flux),
    lit: body.star ? null : lit,
    across: (2 * radius) / distance / RAD,
  };
}
