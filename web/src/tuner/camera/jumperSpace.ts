// The puddle jumper's space mode (docs/jumper-plan/12 phase 2; the owner: "rename supercruise to be a 3rd mode "space mode" basically. Transitions between
// modes should be smooth and only hover to flight mode is manual, the flight to space modes are automatic"). In flight mode, out of its world's air, it
// is in space mode by itself: its drive carries it faster than its own speed, by as much as the bodies round it allow there (space.ts mostAt, the free
// camera's Supercruise's numbers, growing as it gets away from them), that most coming in from the top of its air out to as high again (SPACE_BLEND),
// so its speed never steps. Its own speed
// stays a real one, the one gravity pulls on (jumperFly.ts flown), its limits flight mode's at the top of its air; what the drive adds is the drive's
// alone, gone at once when it is powered off. Out past space.ts FAR_FROM it is kept in the space frames as the free camera's eye is: from the body whose
// pull holds it, in the system's axes, still among the stars. Pure.
import { FLIGHT, limitsAt, quatOf, type Aloft, type Flight, type Q } from './jumperFly.ts';
import type { Body as SpaceBody } from './space.ts';

type V3 = readonly [number, number, number];

/**
 * Space mode's most comes in from the top of its world's air out to so many times as high again over it (an Earth's from some 100 km to 200): the bodies'
 * own wells (space.ts mostAt) then grow it as it gets away. Over a few of its radii, as first planned, it held the drive back for minutes.
 */
export const SPACE_BLEND = 1;
/** The Earth's mass times the gravitational constant, m³/s² (space.ts masses are the Earth's 1). */
export const GM_EARTH = 3.986004418e14;

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const unitV = (a: V3): V3 => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};
const conj = (q: Q): Q => [q[0], -q[1], -q[2], -q[3]];
const times = (a: Q, b: Q): Q => [
  a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
  a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
  a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
  a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
];
const unitQ = (q: Q): Q => {
  const n = Math.hypot(...q) || 1;
  return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
};
/** A way turned by a turn (its own frame's into the one it is turned into). */
const turnedBy = (q: Q, v: V3): V3 => {
  const r = times(times(q, [0, v[0], v[1], v[2]]), conj(q));
  return [r[1], r[2], r[3]];
};
/** From the land's ways to the system's (`axes`, heavens.ts: the system's x, y, z in the land's frame, read as space.ts outOfLand does), and back. */
const outOfLand = (axes: readonly V3[], v: V3): V3 => add(add([axes[0]![0] * v[0], axes[0]![1] * v[0], axes[0]![2] * v[0]], axes[1]!, v[1]), axes[2]!, v[2]);
const intoLand = (axes: readonly V3[], v: V3): V3 => [dot(v, axes[0]!), dot(v, axes[1]!), dot(v, axes[2]!)];

/** Out in space, kept as the free camera's eye is (space.ts FarEye): the body whose pull holds it (its key), and it from that body's middle, in the system's axes. */
export type Far = Aloft & { of: string };

/** A frame level where it is, any way round (its right, its up, its back): what `flownAloft` flies it in out in space, where no land lies under it. */
export function levelFrame(up: V3): V3[] {
  const u = unitV(up);
  const right = unitV(cross(u, Math.abs(u[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0]));
  return [right, u, cross(right, u)];
}

/**
 * Its planet's pull out there, as `flownAloft` takes it: its gravity at its radius (m/s², m). Its own world's as the page has it (`gravity`, `radius`);
 * another body's by its mass (the Earth's 1) and its radius.
 */
export function pullOf(b: Pick<SpaceBody, 'kind' | 'mass' | 'radius'>, gravity: number, radius: number): { gravity: number; radius: number } {
  if (b.kind === 'home') return { gravity, radius };
  return { gravity: (GM_EARTH * b.mass) / (b.radius * b.radius), radius: b.radius };
}

/**
 * Kept from its world's middle in its land's frame, which turns with the planet (`spin`, radians a second, in that frame), to the space frames: from the
 * same middle, in the system's axes, as the stars see it (its speed with the land's turning added, its turning too).
 */
export function farOf(a: Aloft, axes: readonly V3[], spin: V3): Far {
  const qA = quatOf(axes[0]!, axes[1]!, axes[2]!);
  return {
    of: 'home',
    p: outOfLand(axes, a.p),
    v: outOfLand(axes, add(a.v, cross(spin, a.p))),
    q: unitQ(times(qA, a.q)),
    w: add(a.w, turnedBy(conj(a.q), spin)),
  };
}
/** And back, from its world's middle (`f` from the home's middle, as `rebased` has it there). */
export function aloftOfFar(f: Aloft, axes: readonly V3[], spin: V3): Aloft {
  const qA = quatOf(axes[0]!, axes[1]!, axes[2]!);
  const p = intoLand(axes, f.p);
  const q = unitQ(times(conj(qA), f.q));
  return { p, v: add(intoLand(axes, f.v), cross(spin, p), -1), q, w: add(f.w, turnedBy(conj(q), spin), -1) };
}
/**
 * Kept from another body from now on (`from`, `to`: where each is from the home's middle, in the land's frame, m): its place from the new one's middle; its
 * speed carried over as it is (their own motions round the sun not added: in the game their years are hours, and they go round far faster than in life).
 */
export function rebased(f: Far, of: string, from: V3, to: V3, axes: readonly V3[]): Far {
  return { ...f, of, p: add(f.p, outOfLand(axes, add(from, to, -1))) };
}

/** How far space mode's most has come in, so high over its world's radius (m: `top`, the top of its air there, airSpeed.ts spaceFrom, over the radius), 0 to 1. */
export function spaceShare(height: number, top: number): number {
  const t = Math.min(1, Math.max(0, (height - top) / Math.max(1, SPACE_BLEND * top)));
  return t * t * (3 - 2 * t);
}
/**
 * The most its own speed goes ahead, m/s: flight mode's at the top of its air (`top`, m over its sea), growing no further out there (jumperFly.ts World
 * `top`); its pods out.
 */
export const ownMost = (top: number, f: Flight = FLIGHT): number => limitsAt(f, 0, top, 1).forward;
/**
 * What its drive goes for past its own speed, m/s: its throttle's share (0 to 1) of space mode's most there as far as it has come in (`share`, `most`:
 * space.ts mostAt), past its own most (`own`); none in the air.
 */
export const driveTo = (throttle: number, share: number, most: number, own: number): number => Math.max(0, Math.min(1, throttle)) * Math.max(0, share * most - own);
/** Its nose's way out there (its turn's own z). */
export const noseOf = (q: Q): V3 => turnedBy(q, [0, 0, 1]);

/**
 * How much of its sun it sees from where it is (`at`), 0 to 1, as anything is lit anywhere in the system (the owner, 2026-12-14: "The sun should light
 * anything, anywhere in the system as long as it has direct line of sight with it"): all of it unless a body stands between (its planet, a moon, another
 * planet: each as wide as it looks from there against the sun as wide as it looks, a body smaller than the sun at most hiding its own share of its disc).
 * All in one frame, m.
 */
export function sunShown(at: V3, sun: { at: V3; radius: number }, bodies: readonly { at: V3; radius: number }[]): number {
  const to = add(sun.at, at, -1);
  const far = Math.hypot(...to);
  if (!(far > 0)) return 1;
  const way: V3 = [to[0] / far, to[1] / far, to[2] / far];
  const sunWide = Math.asin(Math.min(1, sun.radius / far));
  let shown = 1;
  for (const b of bodies) {
    const off = add(b.at, at, -1);
    const d = Math.hypot(...off);
    // (Only what is nearer than the sun, its way.)
    if (!(d > b.radius) || d > far || dot(off, way) <= 0) {
      if (d <= b.radius) return 0;
      continue;
    }
    const wide = Math.asin(Math.min(1, b.radius / d));
    const apart = Math.acos(Math.max(-1, Math.min(1, dot(off, way) / d)));
    if (apart >= wide + sunWide) continue;
    const most = Math.min(1, (wide / Math.max(1e-12, sunWide)) ** 2);
    const lo = Math.abs(wide - sunWide);
    const t = Math.min(1, Math.max(0, (apart - lo) / Math.max(1e-12, wide + sunWide - lo)));
    shown = Math.min(shown, 1 - most * (1 - t * t * (3 - 2 * t)));
  }
  return shown;
}

/** How far over a body's surface it is put back when it has come into it, m (its belly's height over its floor, near enough). */
export const KEPT_OVER = 3;
/**
 * Never into another body (the owner: "Fix all three", of its flying through a moon): come into one (unpowered, or carried there by its drive faster
 * than it could stop), it is put back on its surface, KEPT_OVER over it, what took it in undone, as the body goes (`v`, its own speed, none unless
 * given); `hit` says so (its drive's part is gone then). All in one frame, m and m/s. Powered, it never comes so far: jumperFly.ts `closingAt`.
 */
export function keptOut(p: V3, v: V3, bodies: readonly { at: V3; radius: number; v?: V3 }[]): { p: V3; v: V3; hit: boolean } {
  for (const b of bodies) {
    const off = add(p, b.at, -1);
    const d = Math.hypot(...off);
    if (d >= b.radius + KEPT_OVER) continue;
    const way: V3 = d > 0 ? [off[0] / d, off[1] / d, off[2] / d] : [0, 1, 0];
    const inward = dot(v, way) - (b.v ? dot(b.v, way) : 0);
    return { p: add(b.at, way, b.radius + KEPT_OVER), v: inward < 0 ? add(v, way, -inward) : v, hit: true };
  }
  return { p, v, hit: false };
}

/**
 * How near a moon carries the jumper with it wholly, m (docs/jumper-plan/12, after phase 3; the owner: "the jumper didn't automatically match the moon's
 * orbit speed relative to its parent planet. It should happen on its own just like the ground matching"): its sphere of influence round its planet
 * (Laplace's, a (m/M)^(2/5): our Moon's some 66,000 km, 38 of its radii), never under MOON_REACH_LEAST of its own radii. From twice that it comes in.
 * `from`, how far it is from its planet's middle, m; the masses, Earth's.
 */
export function moonReach(moon: { radius: number; mass: number }, from: number, planetMass: number): number {
  const sphere = from * Math.pow(Math.max(0, moon.mass) / Math.max(1e-12, planetMass), 0.4);
  return Math.max(MOON_REACH_LEAST * moon.radius, sphere);
}
/** Never nearer than so many of its radii does a moon carry the jumper wholly (a moon too light to hold much round it). */
export const MOON_REACH_LEAST = 6;

/**
 * A moon carrying the jumper with it: which (its key), how much (0 to 1: wholly within its reach, `moonReach`, none from twice that, smoothly between),
 * where it is and how fast it goes in the frame the jumper is kept in (m, m/s), its radius, its pull (m³/s²: G times its mass), its reach.
 *
 * In the game the moons go round on its clock, which turns its sky sixty times as fast as its worlds' own day (shared EARTH_PACE): in the frame the jumper
 * is flown in (its world's, turning with its own day), a moon goes by at hundreds of km/s on a curve no drive could follow (some hundreds of g). So, as the
 * planets' motions round the sun are not added when another one's pull holds it (`rebased`), near a moon it goes with it: carried along with the moon,
 * its own speed from then on the moon's way of seeing it; its drive holding it still by the moon, the moon's pull on it in place of its planet's.
 */
export type Carry = { key: string; share: number; at: V3; v: V3; moved: V3; radius: number; mu: number; reach: number };
export function carryOf(p: V3, moons: readonly { key: string; at: V3; v: V3; moved?: V3; radius: number; mass: number; reach: number }[]): Carry | null {
  let best: Carry | null = null;
  for (const m of moons) {
    const d = Math.hypot(...add(p, m.at, -1));
    const t = Math.min(1, Math.max(0, (2 * m.reach - d) / m.reach));
    const share = t * t * (3 - 2 * t);
    if (share > 0 && (!best || share > best.share)) best = { key: m.key, share, at: m.at, v: m.v, moved: m.moved ?? [0, 0, 0], radius: m.radius, mu: GM_EARTH * m.mass, reach: m.reach };
  }
  return best;
}
/**
 * How far the jumper is carried this beat, m: as far as the moon moved, by how much it carries it (`moved`: the sky worked out again now and then, its
 * moon stepping with it, the jumper stepping with the moon, both drawn where they are).
 */
export const carriedBy = (c: Carry | null): V3 => (c ? [c.moved[0] * c.share, c.moved[1] * c.share, c.moved[2] * c.share] : [0, 0, 0]);
/** The frame the jumper is flown in, carried so much with a moon (`carryOf`): how fast it goes, m/s (none, `[0, 0, 0]`). */
export const carriedV = (c: Carry | null): V3 => (c ? [c.v[0] * c.share, c.v[1] * c.share, c.v[2] * c.share] : [0, 0, 0]);
/** Every body's speed as the carried frame sees it (`carriedV`). */
export function seenCarried<B extends { v: V3 }>(bodies: readonly B[], c: Carry | null): B[] {
  const k = carriedV(c);
  return bodies.map((b) => ({ ...b, v: add(b.v, k, -1) }));
}
/**
 * While a moon is not yet carrying it wholly, how much of its speed is still not taken on, m/s, and how long till it is, s, at the speed the jumper closes
 * on it there (`v`, its own in the carried frame, with its drive's part); none if it is not closing; none at all once wholly carried, or under `least`.
 */
export function moonMatching(c: Carry | null, p: V3, v: V3, least: number): { speed: number; seconds: number | null } | null {
  if (!c || c.share >= 1) return null;
  const speed = (1 - c.share) * Math.hypot(...c.v);
  if (speed < least) return null;
  const off = add(p, c.at, -1);
  const d = Math.hypot(...off);
  // (Its speed against the moon's: the moon goes by as much of its own as is not carried yet.)
  const closing = -dot(add(v, c.v, -(1 - c.share)), off) / Math.max(1, d);
  return { speed, seconds: closing > 1 ? Math.max(0, d - c.reach) / closing : null };
}
