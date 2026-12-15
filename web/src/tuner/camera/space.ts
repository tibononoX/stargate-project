// Play in 3D's eye out in its star system (docs/real-sky-plan/10 phase 6; docs/REAL_SKY_PLAN.md item 7, space as it is). Near its planet (within FAR_FROM
// of its radii) the free camera turns with it, in its frame (flight.ts); farther out it keeps still among the stars and sees the planet turn under it:
// where it is is kept from the middle of the body whose pull holds it (the planet's, one of its system's other planets', the giant's, else the sun's: as
// Kerbal Space Program's spheres of influence), in the system's own axes, in doubles; the planet's frame made from it each beat as the sky has the planet
// turned (heavens.ts `axes`). Everything is drawn from where it is: each body's way, size and light worked out here, on the processor, never on the card,
// whose floats would never hold an astronomical unit.
// And Supercruise (the owner, 2026-12-14: "We'll have the ships go fast in a similar way Supercruise does in Elite Dangerous"; docs/real-sky-plan/10, "How
// a ship goes fast between them"): into it clear of every body's edge; its speed growing on its own as one goes; at each place a most it may go, by how
// far every body is, how heavy it is and whether one heads towards it; out of it at a body's edge. Its numbers ours. Pure, tested (test/space.test.ts).
import type { Heavens, V3 } from './heavens.ts';

const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
const minus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const plus = (a: readonly number[], b: readonly number[]): V3 => [a[0]! + b[0]!, a[1]! + b[1]!, a[2]! + b[2]!];
const times = (a: readonly number[], k: number): V3 => [a[0]! * k, a[1]! * k, a[2]! * k];
const unit = (a: readonly number[]): V3 => times(a, 1 / (Math.hypot(a[0]!, a[1]!, a[2]!) || 1));

/** Light's speed, m/s. */
export const LIGHT = 299_792_458;
/** Out past so many of the planet's radii from its middle the eye keeps still among the stars (mapLevels.ts SPACE_FROM: "out in space"); back in under FAR_TO. */
export const FAR_FROM = 30;
export const FAR_TO = 29;
/**
 * Out past so many of its radii the planet is drawn as its system's other planets are, a disc and then a dot (world.ts skyFrom), and nothing of its land: the
 * card's floats no longer hold its ball's edge (globeGlsl.ts `meets`: its error grows as the square of the distance, some 1 % of a radius out there).
 */
export const HOME_DISC = 200;

/**
 * A body of the system as the eye's frames and Supercruise have it: where it is (m, from the planet's middle, in its land's frame), its radius (m), its mass (the
 * Earth's 1), how far its pull holds (m: 0 never a frame, Infinity the sun's, round all); a frame's id on the star system map (maps/you.ts: where the player is drawn).
 */
/** (A moon's `of`: its planet's place in the system's planets; -1 the giant the page's world goes round; none, the page's world.) */
export type Body = { key: string; id?: string; kind: 'home' | 'sun' | 'star' | 'planet' | 'giant' | 'moon'; at: V3; radius: number; mass: number; sphere: number; index?: number; of?: number };

/** Every body of the sky, the planet first (`radius` its own, m). */
export function bodiesOf(h: Heavens, radius: number): Body[] {
  return [
    { key: 'home', id: h.home.id, kind: 'home', at: [0, 0, 0], radius, mass: h.home.mass, sphere: h.home.sphere },
    { key: 'sun', id: h.sunId, kind: 'sun', at: times(h.sun, h.sunFar), radius: h.sunRadius * h.sunFar, mass: h.sunMass, sphere: Infinity },
    ...h.suns.map((s, i): Body => ({ key: `star${i}`, kind: 'star', at: times(s.way, s.far), radius: s.radius * s.far, mass: s.mass, sphere: 0 })),
    ...(h.giant ? [{ key: 'giant', id: h.giant.id, kind: 'giant', at: h.giant.at, radius: h.giant.radius, mass: h.giant.mass, sphere: h.giant.sphere } satisfies Body] : []),
    ...h.planets.map((p): Body => ({ key: `planet${p.index}`, id: p.id, kind: 'planet', at: times(p.way, p.far), radius: p.radius, mass: p.mass, sphere: p.sphere, index: p.index })),
    ...h.moons.map((m, i): Body => ({ key: `moon${i}`, id: m.id, kind: 'moon', at: m.at, radius: m.radius, mass: m.mass, sphere: 0, index: i })),
    // (And its other planets' moons: phase 7.)
    ...h.planets.flatMap((p) => p.moons.map((m, i): Body => ({ key: `planet${p.index}moon${i}`, id: m.id, kind: 'moon', at: m.at, radius: m.radius, mass: m.mass, sphere: 0, index: i, of: p.index }))),
    // (The giant's other moons, the world's sisters: the owner, 2026-12-14, "get the other moons of the gas giants sorted out".)
    ...(h.giant ? h.giant.moons.map((m, i): Body => ({ key: `giantmoon${i}`, id: m.id, kind: 'moon', at: m.at, radius: m.radius, mass: m.mass, sphere: 0, index: i, of: -1 })) : []),
  ];
}

/**
 * A moon's own sphere (m): within it its pull holds a ship more than its planet's, Hill's (its distance from what it goes round times the cube root of its
 * mass over three of that one's). Its own page takes the ship there, if it has one (docs/real-sky-plan/11 phase 5). Not its `sphere` among the bodies,
 * which stays 0: the eye far out is kept still from its planet, as before.
 */
export function moonSphere(moon: Body, bodies: readonly Body[]): number {
  const round = bodies.find((b) => (moon.of === undefined ? b.kind === 'home' : moon.of < 0 ? b.kind === 'giant' : b.key === `planet${moon.of}`));
  if (!round) return 0;
  return Math.hypot(...minus(moon.at, round.at)) * Math.cbrt(moon.mass / (3 * round.mass));
}

/** The body whose pull holds a place (m, from the planet's middle, in its land's frame): the one of the smallest sphere it is in, else the sun. */
export function frameOf(bodies: readonly Body[], at: V3): Body {
  let best = bodies.find((b) => b.kind === 'sun')!;
  for (const b of bodies) if (b.sphere > 0 && b.sphere < best.sphere && Math.hypot(...minus(at, b.at)) < b.sphere) best = b;
  return best;
}

/** The eye out in space: the body it is kept from (its key), where it is from its middle (m), its way ahead and its own up, all in the system's axes. */
export type FarEye = { of: string; at: V3; ahead: V3; up: V3 };
/** A craft (flight.ts: from the planet's middle, m, in its land's frame). */
export type Seen = { at: V3; ahead: V3; up: V3 };

/** From the system's axes to the land's (heavens.ts `into`), and back. */
export const intoLand = (h: Pick<Heavens, 'axes'>, v: readonly number[]): V3 => [dot(v, h.axes[0]), dot(v, h.axes[1]), dot(v, h.axes[2])];
export const outOfLand = (h: Pick<Heavens, 'axes'>, v: readonly number[]): V3 => plus(plus(times(h.axes[0], v[0]!), times(h.axes[1], v[1]!)), times(h.axes[2], v[2]!));

/** The eye out in space as the planet's frame has it now: a craft (where its frame's body is from the planet now, its way turned as the planet is). */
export function craftFrom(h: Pick<Heavens, 'axes'>, bodies: readonly Body[], e: FarEye): Seen {
  const of = bodies.find((b) => b.key === e.of) ?? bodies.find((b) => b.kind === 'sun')!;
  return { at: plus(of.at, intoLand(h, e.at)), ahead: intoLand(h, e.ahead), up: intoLand(h, e.up) };
}
/** A craft kept out in space: from the body whose pull holds it now (a sphere crossed, it is kept from the next one), in the system's axes. */
export function farFrom(h: Pick<Heavens, 'axes'>, bodies: readonly Body[], c: Seen): FarEye {
  const of = frameOf(bodies, c.at);
  return { of: of.key, at: outOfLand(h, minus(c.at, of.at)), ahead: outOfLand(h, c.ahead), up: outOfLand(h, c.up) };
}
/**
 * Over which place of a planet a way from its middle is (`v`; its axis and where its prime meridian faces, as heavens.ts has them, in the same axes): its
 * latitude and its longitude east of its prime meridian, radians (where a ship comes down on it: docs/real-sky-plan/10 phase 8).
 */
export function latLonUnder(v: readonly number[], axis: V3, meridian: V3): [number, number] {
  const r = Math.hypot(v[0]!, v[1]!, v[2]!);
  const east = [axis[1] * meridian[2] - axis[2] * meridian[1], axis[2] * meridian[0] - axis[0] * meridian[2], axis[0] * meridian[1] - axis[1] * meridian[0]];
  return [Math.asin(Math.max(-1, Math.min(1, dot(v, axis) / r))), Math.atan2(dot(v, east), dot(v, meridian))];
}
/** Whether the eye is out in space (it keeps still among the stars): past FAR_FROM radii, or past FAR_TO if it was already. */
export const isFar = (at: V3, radius: number, was: boolean) => Math.hypot(...at) > (was ? FAR_TO : FAR_FROM) * radius;

/** How far out it goes: as far again from the sun as the farthest of its bodies, at least an astronomical unit (m). */
export function reachOf(bodies: readonly Body[]): number {
  const sun = bodies.find((b) => b.kind === 'sun')!;
  return Math.max(1.495978707e11, 2 * Math.max(...bodies.map((b) => Math.hypot(...minus(b.at, sun.at)))));
}
/** A place kept within its reach of the sun (m, from the planet's middle, in its land's frame). */
export function withinReach(bodies: readonly Body[], at: V3): V3 {
  const sun = bodies.find((b) => b.kind === 'sun')!;
  const off = minus(at, sun.at);
  const far = Math.hypot(...off);
  const reach = reachOf(bodies);
  return far <= reach ? at : plus(sun.at, times(off, reach / far));
}

/**
 * A place kept within the sphere the page's own world's pull holds (`sphere`, m, its Hill sphere: heavens.ts `home`), from its middle: in play the free
 * camera's (docs/real-sky-plan/10 phase 9, "only by ship"): the other worlds are reached by flying a ship there.
 */
export function withinSphere(at: V3, sphere: number): V3 {
  const far = Math.hypot(...at);
  return far <= sphere ? at : times(at, sphere / far);
}

/** The sun from the eye (m, from the planet's middle, in its land's frame): its way, its radius (radians), its light at the eye beside the planet's. */
export function sunFrom(h: Pick<Heavens, 'sun' | 'sunFar' | 'sunRadius'>, eye: V3): { way: V3; radius: number; light: number } {
  const to = minus(times(h.sun, h.sunFar), eye);
  const far = Math.hypot(...to);
  return { way: unit(to), radius: Math.asin(Math.min(0.9999, (h.sunRadius * h.sunFar) / far)), light: (h.sunFar / far) ** 2 };
}
/** Its other suns from the eye: each one's way, radius (radians), its light at the eye as a share of the sun's at the planet, whether it is farther than the sun. */
export function sunsFrom(h: Pick<Heavens, 'sun' | 'sunFar' | 'suns'>, eye: V3): { way: V3; radius: number; share: number; behind: boolean }[] {
  const sunFar = Math.hypot(...minus(times(h.sun, h.sunFar), eye));
  return h.suns.map((s) => {
    const to = minus(times(s.way, s.far), eye);
    const far = Math.hypot(...to);
    return { way: unit(to), radius: Math.max(1e-7, Math.asin(Math.min(0.9999, (s.radius * s.far) / far))), share: s.share * (s.far / far) ** 2, behind: far > sunFar };
  });
}

// Supercruise.
/** At most so fast, out of reach of every body (Elite Dangerous's own most, 2,001 c). */
export const CRUISE_TOP = 2001 * LIGHT;
/** Going in, at least so fast (m/s); and the least it ever goes in it. */
export const CRUISE_LEAST = 30_000;
/** Heading straight at a body, the most it allows takes one to its surface's own distance in so long, s (a well: one slows as one nears it). */
export const WELL_TIME = 7;
/**
 * A heavier body holds one longer: its time by its mass over the Earth's to this power (the Sun's some 8 times an Earth's, Jupiter's some 2.6). With it, at full
 * throttle on a straight line, a tight system's nearest neighbour is half a minute to a minute and a half away, a wide one's planets a minute and a half to
 * four and a half (test/space.test.ts); a fourth power held one twice as long by its sun, three minutes from a red dwarf's near neighbour.
 */
export const MASS_HOLD = 1 / 6;
/** Heading away from a body it allows so many times what it does heading at it (across it, half that: 1 + 2 (1 − cos)). */
export const AWAY = 5;
/** A body's edge, so many of its radii from its middle: one goes in only beyond every body's, and drops out on coming to one's (a star's, its own). */
export const EDGE = 3;
export const STAR_EDGE = 2;
/** Its speed grows on its own: by so much of itself a second, at least CRUISE_LEAST's worth (so many seconds to double, some); above the most, it falls to it in about FALL s. */
export const GROW = 2;
export const FALL = 1;

/** How far out from its middle a body's edge is (m). */
export const edgeOf = (b: Body) => b.radius * (b.kind === 'sun' || b.kind === 'star' ? STAR_EDGE : EDGE);
/** The body whose edge a place is within, if any. */
export const withinEdge = (bodies: readonly Body[], at: V3): Body | null => bodies.find((b) => Math.hypot(...minus(at, b.at)) < edgeOf(b)) ?? null;

/** A body's time by its mass over the Earth's (MASS_HOLD): heavier, longer. */
export const heldFor = (b: Body): number => Math.max(1e-6, b.mass) ** MASS_HOLD;
/** What one body allows at a place, heading `ahead` (a unit long), m/s: its distance over its surface over its time (WELL_TIME, by its mass), more heading away from it (AWAY). */
export function allowedBy(b: Body, at: V3, ahead: V3): number {
  const to = minus(b.at, at);
  const far = Math.hypot(...to);
  const heading = far > 0 ? dot(to, ahead) / far : 1;
  return ((1 + ((AWAY - 1) * (1 - heading)) / 2) * Math.max(0, far - b.radius)) / (WELL_TIME * heldFor(b));
}
/** The most one may go at a place, heading `ahead`, m/s, and the body that holds it there (none: open space): the least of what each allows, never past CRUISE_TOP. */
export function mostAt(bodies: readonly Body[], at: V3, ahead: V3): { most: number; by: Body | null } {
  let [most, by] = [CRUISE_TOP, null as Body | null];
  for (const b of bodies) {
    const allows = allowedBy(b, at, ahead);
    if (allows < most) [most, by] = [allows, b];
  }
  return { most, by };
}
/** Its speed a beat later (`dt` s): growing towards `to` (the throttle's share of the most), at least CRUISE_LEAST a second's worth; falling to it if over it. */
export function cruised(speed: number, to: number, dt: number): number {
  if (speed <= to) return Math.min(to, speed + Math.max(CRUISE_LEAST, speed / GROW) * dt);
  return to + (speed - to) * Math.exp(-dt / FALL);
}
