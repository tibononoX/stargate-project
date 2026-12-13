// Play in 3D's map (MapScreen.tsx; the owner's request, 2026-12-13): four levels, the ground round the player seen from a few hundred metres or a few
// kilometres up, the planet from its orbit, its star system, the galaxy. M opens the one that fits where the player is: on the ground, or flying low,
// the ground; high over the planet, its orbit; out in space (or, later, in a ship), its star system. From there any other, by its tab, or down from
// one to the next (a system's planet, the galaxy's system). And where the player looks, for the compass at the top of the view (Compass.tsx), and
// where the places worth going to are (POIs): only the gate for now. Pure, tested (test/cameraMapLevels.test.ts).
import { RADIUS, frameAt, type V3 } from './globe.ts';

/** The map's levels, from the nearest out. */
export const LEVELS = ['ground', 'orbit', 'system', 'galaxy'] as const;
export type Level = (typeof LEVELS)[number];
export const LEVEL_NAMES: Record<Level, string> = { ground: 'Ground', orbit: 'Orbit', system: 'Star system', galaxy: 'Galaxy' };

/** Where the player is: on foot, flying under orbit, over the planet, out in space, or in a ship (none yet: kept for when there are). */
export type Situation = 'walking' | 'low' | 'orbit' | 'space' | 'ship';
/** From so high over the ground the player is in orbit, m (the air's edge on Earth, as it is reckoned). */
export const ORBIT_FROM = 100_000;
/** And from so many of the planet's radii over it, out in space: past where its moons mostly go round it. */
export const SPACE_FROM = 30;

/** Where the player is, by how high over the ground they are (m) if flying. */
export function situationOf(at: { flying: boolean; high: number; inShip?: boolean }, radius = RADIUS): Situation {
  if (at.inShip) return 'ship';
  if (!at.flying) return 'walking';
  return at.high < ORBIT_FROM ? 'low' : at.high < SPACE_FROM * radius ? 'orbit' : 'space';
}
/** The level M opens there. */
export const levelFor = (s: Situation): Level => (s === 'walking' || s === 'low' ? 'ground' : s === 'orbit' ? 'orbit' : 'system');
/** The level out from this one, and in from it. */
export const outFrom = (l: Level): Level | null => LEVELS[LEVELS.indexOf(l) + 1] ?? null;
export const inFrom = (l: Level): Level | null => LEVELS[LEVELS.indexOf(l) - 1] ?? null;

/** The ground's view, how high over the player (m): as far as the camera's own setting goes (CameraTrial's "The map"), from so near. */
export const GROUND_HIGH = [150, 6000] as const;
/** A notch of the wheel takes it so much nearer or farther. */
export const NOTCH = 1.25;
export const zoomed = (high: number, notches: number, range: readonly [number, number]) => Math.min(range[1], Math.max(range[0], high * NOTCH ** notches));
/** The ground's view eases to the height asked for, by so much of the way a second. */
export const easedHigh = (now: number, to: number, dt: number) => to + (now - to) * Math.exp(-dt * 6);

// The planet from its orbit: the camera over a point of it, looking straight down at its middle, so far from it (in its radii); dragged, the planet
// turns under it as if held, the wheel nearer or farther.
export type Orbit = { up: V3; far: number };
/** How far from the planet's middle, in its radii. */
export const ORBIT_FAR = [1.25, 12] as const;
export const ORBIT_FIRST = 3;
/** Looking down, radians (never quite straight down, where its yaw would be its roll). */
const DOWN = Math.PI / 2 - 1e-3;

const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** The screen's right and up in space, the camera over `up` looking down (yaw 0: its up the land's forward there, its right the land's right). */
export function orbitAxes(up: V3): { right: V3; top: V3 } {
  const f = frameAt(up);
  const back = f[2]!;
  return { right: f[0]!, top: [-back[0], -back[1], -back[2]] };
}
/** Dragged so many pixels across a view `height` px high and `fov` degrees wide (its height): the point held under the mouse goes with it. */
export function orbitDragged(o: Orbit, dx: number, dy: number, height: number, fov: number): Orbit {
  const k = ((o.far - 1) * 2 * Math.tan((fov * Math.PI) / 360)) / Math.max(1, height);
  const { right, top } = orbitAxes(o.up);
  return { ...o, up: unit([0, 1, 2].map((i) => o.up[i]! - right[i]! * dx * k + top[i]! * dy * k) as unknown as V3) };
}
/** The wheel: nearer or farther, the height over the ground by so many notches. */
export const orbitZoomed = (o: Orbit, notches: number): Orbit => ({ ...o, far: 1 + zoomed(o.far - 1, notches, [ORBIT_FAR[0] - 1, ORBIT_FAR[1] - 1]) });
/** As the free camera takes it (globe.ts Flyer): over that point, so high (m), looking down. */
export const orbitFlyer = (o: Orbit, radius = RADIUS) => ({ up: o.up, y: (o.far - 1) * radius, yaw: 0, pitch: DOWN });
/** A place on the planet's surface (the way to it from the middle) on the orbit's screen, px; null behind the planet or the camera. */
export function orbitOnScreen(o: Orbit, way: V3, focal: number, width: number, height: number): { x: number; y: number } | null {
  // (Over the horizon seen from there: the planet hides it.)
  if (dot(way, o.up) < 1 / o.far) return null;
  const d: V3 = [way[0] - o.up[0] * o.far, way[1] - o.up[1] * o.far, way[2] - o.up[2] * o.far];
  const z = -dot(d, o.up);
  if (z <= 0) return null;
  const { right, top } = orbitAxes(o.up);
  return { x: width / 2 + (focal * dot(d, right)) / z, y: height / 2 - (focal * dot(d, top)) / z };
}

/** A point of the chart (m: x, height, z) on the screen of an eye there (its yaw and pitch as CameraTrial's: round, and down), px; null behind it. */
export function onScreen(eye: { x: number; y: number; z: number; yaw: number; pitch: number }, p: { x: number; y: number; z: number }, focal: number, width: number, height: number): { x: number; y: number } | null {
  const [sy, cy, sp, cp] = [Math.sin(eye.yaw), Math.cos(eye.yaw), Math.sin(eye.pitch), Math.cos(eye.pitch)];
  const d: V3 = [p.x - eye.x, p.y - eye.y, p.z - eye.z];
  const z = dot(d, [-sy * cp, -sp, -cy * cp]);
  if (z <= 0.1) return null;
  return { x: width / 2 + (focal * dot(d, [cy, 0, -sy])) / z, y: height / 2 - (focal * dot(d, [-sy * sp, cp, -cy * sp])) / z };
}
/** Kept on the screen, so far in from its edges: a place off it shown at its edge, the way it lies. */
export function keptOn(at: { x: number; y: number } | null, width: number, height: number, margin: number): { x: number; y: number; off: boolean } | null {
  if (!at) return null;
  const x = Math.min(width - margin, Math.max(margin, at.x));
  const y = Math.min(height - margin, Math.max(margin, at.y));
  return { x, y, off: x !== at.x || y !== at.y };
}

// The compass: where the player looks, from the north, as the land lies where they are; the way to a place.
/** The north on the land at `way` (the way to it from the planet's middle), the planet turning about `axis`: along the ground. */
export function northAt(way: V3, axis: V3): V3 {
  const n: V3 = [axis[0] - way[0] * dot(way, axis), axis[1] - way[1] * dot(way, axis), axis[2] - way[2] * dot(way, axis)];
  // (At a pole every way is south, or north: one picked.)
  return Math.hypot(...n) < 1e-9 ? unit(cross(way, [1, 0, 0])) : unit(n);
}
/** How far round from the north a direction goes along the ground at `way`, degrees, 0 to 360 (90 the east: where the longitude grows). */
export function bearingOf(way: V3, dir: V3, axis: V3): number {
  const n = northAt(way, axis);
  const e = cross(way, n);
  const deg = (Math.atan2(dot(dir, e), dot(dir, n)) * 180) / Math.PI;
  return (deg + 360) % 360;
}
/** The way from `way` to `to` (both from the planet's middle), degrees from the north, and how far along the ground (m). */
export function wayTowards(way: V3, to: V3, axis: V3, radius = RADIUS): { bearing: number; distance: number } {
  const along: V3 = [to[0] - way[0] * dot(way, to), to[1] - way[1] * dot(way, to), to[2] - way[2] * dot(way, to)];
  return { bearing: bearingOf(way, along, axis), distance: radius * Math.atan2(Math.hypot(...cross(way, to)), dot(way, to)) };
}
/** Where an eye looks, in space, its yaw and pitch as the land lies at `way` (CameraTrial's: round, and down). */
export function lookAt(way: V3, yaw: number, pitch: number): V3 {
  const f = frameAt(way);
  const l: V3 = [-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)];
  return [0, 1, 2].map((i) => f[0]![i]! * l[0] + f[1]![i]! * l[1] + f[2]![i]! * l[2]) as unknown as V3;
}
/** A bearing from where one looks, -180 to 180 degrees (right positive). */
export const offHeading = (bearing: number, heading: number) => ((((bearing - heading) % 360) + 540) % 360) - 180;
/** The compass's band shows so many degrees across. */
export const BAND = 120;
/** Its marks: every 5°, a figure every 15°, the four points and the four between them named. */
export const POINTS: Record<number, string> = { 0: 'N', 45: 'NE', 90: 'E', 135: 'SE', 180: 'S', 225: 'SW', 270: 'W', 315: 'NW' };
export const marks = (): { deg: number; label: string | null; big: boolean }[] =>
  Array.from({ length: 72 }, (_, i) => i * 5).map((deg) => ({ deg, label: POINTS[deg] ?? (deg % 15 === 0 ? String(deg) : null), big: deg % 45 === 0 }));

/** How far, in words: m up to a km, km with a decimal under 10. */
export const farWords = (m: number) => (m < 1000 ? `${Math.round(m)} m` : m < 10_000 ? `${(m / 1000).toFixed(1)} km` : `${Math.round(m / 1000).toLocaleString('en')} km`);

// The places worth going to (POIs). Only the gate for now; more will come (ruins, towns): each where it is on the planet.
export type Poi = { id: string; name: string; kind: string; way: V3 };
/** The gate stands where the chart's first origin was, the way up from the planet's middle (globe.ts `UP`). */
export const POIS: readonly Poi[] = [{ id: 'gate', name: 'The Stargate', kind: 'Gate', way: [0, 1, 0] }];
