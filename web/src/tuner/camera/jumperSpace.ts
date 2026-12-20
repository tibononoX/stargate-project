// The puddle jumper's space mode (docs/jumper-plan/12 phase 2; the owner: "rename supercruise to be a 3rd mode "space mode" basically. Transitions between
// modes should be smooth and only hover to flight mode is manual, the flight to space modes are automatic"). In flight mode, out of its world's air, it
// is in space mode by itself: its drive carries it faster than its own speed, by as much as the bodies round it allow there (space.ts allowedBy, the free
// camera's Supercruise's numbers, growing as it gets away from them). One speed is where the two modes meet (the owner, 2026-12-15: "The space mode lowest
// speed should be the flight mode highest speed, that's when the transition happen"; `handsAt`): what flight mode can stop from in the height where space
// begins. Space mode grows from it out to as high again (SPACE_BLEND), so its speed never steps, nor falls below it and rises again as it comes in. Its
// own speed stays a real one, the one gravity pulls on (jumperFly.ts flown), its limits flight mode's at the top of its air; what the drive adds is the
// drive's alone, gone at once when it is powered off. Out past space.ts FAR_FROM it is kept in the space frames as the free camera's eye is: from the body whose
// pull holds it, in the system's axes, still among the stars. Pure.
import { FLIGHT, closingAt, guardOf, limitsAt, quatOf, type Aloft, type Flight, type Q } from './jumperFly.ts';
import { CRUISE_LEAST, CRUISE_TOP, FALL, GROW, allowedBy, heldFor, type Body as SpaceBody } from './space.ts';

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
 * Flight mode's highest speed and space mode's lowest, m/s, where space begins over a world (`top`, m over its sea: airSpeed.ts spaceFrom): what it can stop
 * from in that height (jumperFly.ts closingAt, braking at its guard's), never past its own engines' most there (`own`). An Earth's 3 km/s, the Moon's 1.3.
 */
export const handsAt = (top: number, own = ownMost(top), f: Flight = FLIGHT): number => Math.min(own, closingAt(top, guardOf(f)));
/**
 * The fastest flight mode goes so high over the sea, m/s, on its way up to `hands` where space begins (`top`): from half of it, from a quarter of the way up,
 * what it could stop from there, so that it gathers speed evenly all the way (an Earth's some 4.7 g) and space mode takes it on from there. (Held at `hands` as
 * soon as its air let it, 37 km up, it stood at 3 km/s for twenty seconds, then leapt: the owner's video, 2026-12-15.)
 */
export const climbMost = (altitude: number, top: number, hands: number): number => hands * Math.sqrt(Math.min(1, Math.max(0.25, altitude / Math.max(1, top))));
/**
 * How fast its own speed closes on that world while its drive carries it in, m/s (jumperFly.ts World `closes`): what flight mode is asked where it takes
 * over, by its throttle, from its least there to its highest (`hands`).
 */
export function closesAt(throttle: number, top: number, hands: number, f: Flight = FLIGHT): number {
  const least = Math.min(hands, limitsAt(f, 0, top, 1).least);
  return least + Math.max(0, Math.min(1, throttle)) * (hands - least);
}
/** A body as space mode meets it: where space begins over it, m over its ground; that ground over its radius, m (its sea's); its own engines' most there, m/s. */
export type Meets = { top: number; ground: number; own: number };
/**
 * The most it may go in space mode at a place, heading `ahead` (a unit long), m/s, and the body that holds it back there (none: open space): by each body,
 * what it could stop from over it, as flight mode does (so that where space begins it is flight mode's highest, `handsAt`, and falls on as that does), and
 * from there out to as high again what the body allows (space.ts allowedBy); the least of them all.
 */
export function spaceMost(bodies: readonly SpaceBody[], at: V3, ahead: V3, meets: (b: SpaceBody) => Meets, f: Flight = FLIGHT): { most: number; by: SpaceBody | null } {
  let [most, by] = [CRUISE_TOP, null as SpaceBody | null];
  for (const b of bodies) {
    const { top, ground, own } = meets(b);
    const height = Math.hypot(at[0] - b.at[0], at[1] - b.at[1], at[2] - b.at[2]) - b.radius - ground;
    const stops = Math.min(own, closingAt(height, guardOf(f)));
    const here = stops + spaceShare(height, top) * Math.max(0, allowedBy(b, at, ahead) - stops);
    if (here < most) [most, by] = [here, b];
  }
  return { most, by };
}
/**
 * What its drive goes for past its own speed, m/s: its throttle's share (0 to 1) of space mode's most there (`most`: `spaceMost`), past how fast it goes
 * ahead by itself now (`own`): the two together that share, whatever its own is; what it still goes backwards counted as far as space mode has come in
 * (`share`: `spaceShare`; none of it by where flight mode takes over). (Past its own engines' most, as it was, they were never that: coming in, its own
 * kept from closing, the drive let go some hundreds of km up and its speed fell to nothing: the owner, 2026-12-15.)
 */
export const driveTo = (throttle: number, most: number, own: number, share: number): number =>
  Math.max(0, Math.max(0, Math.min(1, throttle)) * most - (own > 0 ? own : share * own));
/** Its drive grows in full from so much of space mode's most come in (`spaceShare`): a fifth of the way out to as high again. */
export const DRIVE_IN = 0.1;
/**
 * Its drive's part a beat later (`dt` s), m/s, going for `to` (`driveTo`): grown by so much a second of all it goes by then, its own speed ahead with it
 * (space.ts GROW), as far as it is out of where space begins (`DRIVE_IN`: from nothing there, no leap), and, as space mode's most has come in (`share`:
 * `spaceShare`), by as much as the free camera's Supercruise at least (CRUISE_LEAST);
 * fallen to it in about a second, sooner by a lighter body (`by`, what holds it back: space.ts heldFor), or it came in on one past what it allowed.
 */
export function drivenOn(drive: number, to: number, own: number, share: number, by: SpaceBody | null, dt: number): number {
  if (drive <= to) return Math.min(to, drive + Math.max(share * CRUISE_LEAST, (Math.min(1, share / DRIVE_IN) * (drive + Math.max(0, own))) / GROW) * dt);
  return to + (drive - to) * Math.exp(-dt / (FALL * Math.min(1, by ? heldFor(by) : 1)));
}
/**
 * What its drive hands on to its own speed along its nose as it comes in to where flight mode takes over, m/s (taken from the drive's part: the two together
 * as they were): so that there its own is what flight mode is asked (`closes`: `closesAt`), however short the way in. Too slow (turned back near the
 * world, its engines needing a minute to undo how it went), given what it lacks, the more the nearer (`share`: `spaceShare`); too fast for what it could
 * stop from, that taken over by the drive, which falls as fast as it must. `own`: its own speed ahead; `down`: how much its nose points at that world's
 * ground, 0 (along it, or away: nothing handed) to 1.
 */
export function handedOver(own: number, drive: number, share: number, down: number, closes: number): number {
  if (down <= 0 || share >= 1) return 0;
  const lacks = (1 - share) * closes - own;
  if (lacks > 0) return Math.min(lacks, Math.max(0, drive));
  return Math.min(0, closes / ((1 - share) * down) - own);
}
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
 * The moons go round on the clock's pace (dayClock.ts): as life goes at 1x; at 60x, as it was till 2026-12-17, sixty times as fast as its worlds' own day. Then, in the frame the jumper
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

/**
 * Within so many of a moon's radii of its middle its ground's turning carries the jumper wholly; from twice that, none (docs/real-sky-plan/11 phase 2: the
 * owner, "Fix all those", of a moon's ground not turning under it). Its turning in the frame the jumper is flown in is the sky's, at the clock's pace,
 * as its motion is (`carryOf`): carried, not pushed by its drive.
 */
export const SPIN_NEAR = 3;
/** How much a moon's ground's turning carries the jumper so far from its middle (`d`, m; its `radius`), 0 to 1: `SPIN_NEAR`. */
export function spinShare(d: number, radius: number): number {
  const t = Math.min(1, Math.max(0, (2 * SPIN_NEAR * radius - d) / (SPIN_NEAR * radius)));
  return t * t * (3 - 2 * t);
}
/**
 * What the jumper's speed is held against round its planet, m/s, in the land's frame, which turns with it (`spin`, radians a second; `p`, from its middle, m):
 * the stars, which go round in that frame the faster the farther (world 3000's: 14 km/s 40 of its radii out, where its ground goes 0.35), less and less from
 * twice SPIN_NEAR of its radii in, and the ground itself within them (`spinShare`). Held against the ground from 30 radii, it took on those 14 km/s to lose
 * them again, two minutes at its 12 g, and landed still going aside (the owner, 2026-12-15: "The matching ground speed needs to be more efficient").
 */
export const starsWay = (p: V3, spin: V3, radius: number): V3 => {
  const way = cross(spin, p);
  const k = spinShare(Math.hypot(...p), radius) - 1;
  return [way[0] * k, way[1] * k, way[2] * k];
};
/**
 * It moved by what its drive adds (`by`, m, in the land's frame), its own speed the same as the stars see it: in a frame that turns (`spin`), the less of the
 * turning in it the nearer the middle it is brought.
 */
export const movedBy = <A extends { p: V3; v: V3 }>(a: A, by: V3, spin: V3): A => ({ ...a, p: add(a.p, by), v: add(a.v, cross(spin, by), -1) });
/** In space mode its drive brings its own speed round to its nose in about so long, s. */
export const SQUARES = 1;
/**
 * Its own speed a beat later (`dt` s) as its drive brings it round to its nose (`still`: what it is held against, `starsWay`): what goes aside of it taken
 * off, what goes along it left; not felt, as nothing of the drive's is. What is left of the ground's turning to match is gone well before flight mode.
 */
export function squared(v: V3, nose: V3, still: V3, dt: number): V3 {
  const held = add(v, still, -1);
  const aside = add(held, nose, -dot(held, nose));
  return add(v, aside, Math.exp(-dt / SQUARES) - 1);
}
/** A moon's ground as it lies now (its rows, in the frame the jumper is kept in): its prime meridian, the way east of it, its axis. */
export type GroundFrame = readonly [V3, V3, V3];
export const groundFrameOf = (axis: V3, face: V3): GroundFrame => [face, cross(axis, face), axis];
/**
 * How a moon's ground turned from one beat to the next (`was` to `now`, `groundFrameOf`), so much of it (`share`): the way about which it turned and by how
 * much, radians (none, a zero way). A place fixed on its ground then is where `turnedAbout` takes it now.
 */
export function groundTurn(was: GroundFrame, now: GroundFrame, share: number): { way: V3; angle: number } {
  // (Its turn as a matrix: now's rows' transpose times was's rows, a way's ground numbers then put back where the ground is now.)
  const r = [0, 1, 2].map((i) => [0, 1, 2].map((j) => now[0][i]! * was[0][j]! + now[1][i]! * was[1][j]! + now[2][i]! * was[2][j]!));
  const c = Math.min(1, Math.max(-1, (r[0]![0]! + r[1]![1]! + r[2]![2]! - 1) / 2));
  const angle = Math.acos(c);
  const axis: V3 = [r[2]![1]! - r[1]![2]!, r[0]![2]! - r[2]![0]!, r[1]![0]! - r[0]![1]!];
  const l = Math.hypot(...axis);
  if (!(angle > 1e-15) || !(l > 0)) return { way: [0, 0, 0], angle: 0 };
  return { way: [axis[0] / l, axis[1] / l, axis[2] / l], angle: angle * share };
}
/** A way turned about `way` by `angle` (Rodrigues'). */
export function turnedAbout(v: V3, way: V3, angle: number): V3 {
  if (angle === 0) return v;
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const k = cross(way, v);
  const d = dot(way, v) * (1 - c);
  return [v[0] * c + k[0] * s + way[0] * d, v[1] * c + k[1] * s + way[1] * d, v[2] * c + k[2] * s + way[2] * d];
}
/** The jumper carried with a moon's ground's turn (`groundTurn`) about its middle (`centre`): where it is, how it goes, which way it faces; its own turning as it was. */
export function turnedWith<A extends { p: V3; v: V3; q: Q }>(a: A, centre: V3, turn: { way: V3; angle: number }): A {
  if (turn.angle === 0) return a;
  const h = turn.angle / 2;
  const q: Q = [Math.cos(h), turn.way[0] * Math.sin(h), turn.way[1] * Math.sin(h), turn.way[2] * Math.sin(h)];
  return { ...a, p: add(centre, turnedAbout(add(a.p, centre, -1), turn.way, turn.angle)), v: turnedAbout(a.v, turn.way, turn.angle), q: unitQ(times(q, a.q)) };
}
/**
 * While a moon's ground's turning is not yet carrying it wholly, how fast its ground there goes against it, m/s (its turning, radians a second, `spin`,
 * about its middle, `centre`, times how far it is from its axis, as much as is not carried), and how long till it is, at the speed it closes on it (`v`);
 * none once wholly carried or under `least`. Told on its HUD as MATCHING GROUND SPIN, as near its planet (jumperHud.ts matchingOf).
 */
export function spinMatching(p: V3, v: V3, centre: V3, radius: number, spin: { way: V3; rate: number }, share: number, least: number): { speed: number; seconds: number | null } | null {
  if (share >= 1 || !(spin.rate > 0)) return null;
  const off = add(p, centre, -1);
  const along = dot(off, spin.way);
  const fromAxis = Math.hypot(off[0] - spin.way[0] * along, off[1] - spin.way[1] * along, off[2] - spin.way[2] * along);
  const speed = (1 - share) * spin.rate * fromAxis;
  if (speed < least) return null;
  const d = Math.hypot(...off);
  const closing = -dot(v, off) / Math.max(1, d);
  return { speed, seconds: closing > 1 ? Math.max(0, d - SPIN_NEAR * radius) / closing : null };
}
