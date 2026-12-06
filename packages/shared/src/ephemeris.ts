// Where the Solar System's planets and the Moon really are, and how Earth turns under them: for Earth's star system map
// (solarBodies.ts) and the sky over its gate (environment.ts `skyClock`, sky.ts `systemSky`). The planets on their own
// oval, leaning orbits (JPL's approximate elements, good to a few hundredths of a degree from 1800 to 2050), the Moon by
// the main terms of its motion (Meeus, Astronomical Algorithms). Places in the ecliptic of 2000. Pure: a function of the
// time; nothing of the rest of the game in it, so anything may use it. All of it takes a real date; the game runs the
// Solar System faster (`solarTime`), and everything that shows it goes through that.
import { add3, cross3, dot3, length3, orbitAt, scale3, sub3, unit3, type Vec3 } from './vec3.js';

const RAD = Math.PI / 180;
const TURN = 2 * Math.PI;
const DAY = 86_400_000;
const AU_KM = 149_597_870.7;

/**
 * How much faster than life the Solar System runs in the game (the owner's request, 2026-12-06: Earth's days as long as the
 * other planets', not 24 hours): an hour there lasts a minute, a day 24 (the others' last 12 to 60), the Moon's month half
 * a day, a year six days. All of it at one pace, so it keeps its proportions.
 */
export const EARTH_PACE = 60;
/** The moment it is as it really is: the first of January 2027. */
const EARTH_EPOCH = Date.UTC(2027, 0, 1);
/** The Solar System's date at `now` (server time, ms). */
export const solarTime = (now: number) => EARTH_EPOCH + (now - EARTH_EPOCH) * EARTH_PACE;

/** Days since 2000 January 1, noon. */
export const daysOf = (date: number) => date / DAY + 2_440_587.5 - 2_451_545;
const centuries = (date: number) => daysOf(date) / 36_525;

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
export function plane(i: number, node: number, argument: number, frame: { n: Vec3; y: Vec3; z: Vec3 }): { p: Vec3; q: Vec3 } {
  const up = add3(scale3(frame.n, Math.cos(node * RAD)), scale3(frame.y, Math.sin(node * RAD)));
  const along = cross3(frame.z, up);
  const over = add3(scale3(along, Math.cos(i * RAD)), scale3(frame.z, Math.sin(i * RAD)));
  const c = Math.cos(argument * RAD);
  const s = Math.sin(argument * RAD);
  return { p: add3(scale3(up, c), scale3(over, s)), q: add3(scale3(up, -s), scale3(over, c)) };
}
export const ECLIPTIC = { n: [1, 0, 0] as Vec3, y: [0, 1, 0] as Vec3, z: [0, 0, 1] as Vec3 };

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
export const frameOf = (ra: number, dec: number) => {
  const z = ofSky(ra, dec);
  const n = ofSky(ra + 90, 0);
  return { n, y: cross3(z, n), z };
};

/** The Moon's place: its longitude and latitude in the ecliptic (degrees) and how far it is (km), by its motion's main terms. */
export function moonAt(date: number): { longitude: number; latitude: number; km: number } {
  const t = centuries(date);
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

/** Earth's turn under the stars of 2000 (its rotation angle, degrees, at Greenwich), and where its gate is (Cheyenne Mountain). */
const greenwich = (date: number) => 360 * (0.779057273264 + 1.00273781191135 * daysOf(date));
export const EARTH_GATE_LONGITUDE = -104.85;
export const gateTime = (date: number) => greenwich(date) + EARTH_GATE_LONGITUDE;

/** A planet's orbit, as bodies.ts has one: its shape, its plane, how far round it is. */
export function planetOrbit(id: string): { distance: number; e: number; days: number; p: Vec3; q: Vec3; at(date: number): number } {
  const o = ORBITS[id]!;
  const [da, de, di, dperi, dnode] = o.drift.map((d) => d * EPOCH) as [number, number, number, number, number];
  const peri = o.peri + dperi;
  const node = o.node + dnode;
  const e = o.e + de;
  return { distance: o.a + da, e, days: 36_525 / (o.rate / 360), ...plane(o.i + di, node, peri - node, ECLIPTIC), at: (date) => trueAnomaly((o.l + o.rate * centuries(date) - peri) * RAD, e) };
}
const PLANES = Object.fromEntries(Object.keys(ORBITS).map((id) => [id, planetOrbit(id)]));

/** Where a planet is (AU from the Sun). */
export const planetAt = (id: string, date: number): Vec3 => orbitAt(PLANES[id]!, PLANES[id]!.at(date));

/** The Moon from Earth, AU. */
export function moonFrom(date: number): Vec3 {
  const { longitude, latitude, km } = moonAt(date);
  return scale3([Math.cos(latitude * RAD) * Math.cos(longitude * RAD), Math.cos(latitude * RAD) * Math.sin(longitude * RAD), Math.sin(latitude * RAD)], km / AU_KM);
}

/** The Moon's next full after `date`: opposite the Sun, as longitudes go. */
export function fullMoonAfter(date: number): number {
  const month = 29.530589 * DAY;
  /** How far round from new it is, 0 to 1. */
  const round = (t: number) => {
    const sun = planetAt('earth', t);
    const x = moonAt(t).longitude / 360 - Math.atan2(-sun[1], -sun[0]) / TURN;
    return x - Math.floor(x);
  };
  let at = date + ((1.5 - round(date)) % 1) * month;
  // (It goes faster near Earth: a few corrections put it right.)
  for (let k = 0; k < 8; k++) at += (0.5 - round(at)) * month;
  return at > date ? at : fullMoonAfter(date + month / 2);
}

export type EarthSky = {
  /** How far west of the gate's meridian it is (radians), its declination (degrees), how far off (AU), and from the Sun. */
  hour: number;
  declination: number;
  distance: number;
  fromSun: number;
  /** How far east of the Sun along Earth's equator (radians, −π to π), the share of its disc that is lit. */
  east: number;
  lit: number;
};

/** Where the Sun, the Moon or a planet is in the sky over Cheyenne Mountain at `date` (a real one: the game's is `solarTime`). */
export function overEarth(id: string, date: number): EarthSky {
  const sun = scale3(planetAt('earth', date), -1);
  const from = id === 'sun' ? sun : id === 'moon' ? moonFrom(date) : add3(planetAt(id, date), sun);
  const { ra, dec } = toSky(from);
  const wrap = (a: number) => a - TURN * Math.round(a / TURN);
  const toSun = sub3(sun, from);
  return {
    hour: wrap((gateTime(date) - ra) * RAD),
    declination: dec,
    distance: length3(from),
    fromSun: length3(toSun),
    east: wrap((ra - toSky(sun).ra) * RAD),
    lit: id === 'sun' ? 1 : (1 + dot3(unit3(toSun), unit3(scale3(from, -1)))) / 2,
  };
}
