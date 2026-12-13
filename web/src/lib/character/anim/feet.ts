// A character's feet (docs/CHARACTER_PLAN.md). The gait is a person's: the foot comes down on its heel, rolls over its sole
// and leaves by the toes; its way forward, its height and the knee's follow measured walking and running (gait
// laboratories' usual curves), a step as long and as frequent as people make it at that speed. A foot on the ground stays
// where it was put, whatever he does meanwhile (on steps, each on its tread; on a slope, its sole along it). Lengths in
// the average man's. Pure.
import { PLATFORM } from '../../mount.ts';
import { LEVEL, STEP, edgeOf, gradeAt, surfaceAt, topNear, topOf, type Grade, type Ground, type Solid } from '../ground.ts';
import type { Mover } from '../moves.ts';
import { RAD, between, chase, clamp, ease, eased, mix, toward, turn, turnTo, type Eased, type V3 } from '../rig/math.ts';
import { tiltOf, type FootAt } from '../rig/pose.ts';

/** His measures, m: the ankle's height over the sole; the heel's end behind the ankle; the ball of the foot and the toes' tip ahead of it. */
export const BODY = { height: 1.8, ankle: 0.095, shin: 0.425, thigh: 0.43, hip: 0.092, heel: 0.07, ball: 0.155, toe: 0.222 } as const;
export const LEG = BODY.ankle + BODY.shin + BODY.thigh;

/** A smooth curve through points (t, value), t rising. */
export function curve(points: readonly (readonly [number, number])[], t: number): number {
  const n = points.length;
  if (t <= points[0]![0]) return points[0]![1];
  if (t >= points[n - 1]![0]) return points[n - 1]![1];
  let i = 1;
  while (points[i]![0] < t) i++;
  const [t0, a] = points[i - 1]!;
  const [t1, b] = points[i]!;
  const slope = (j: number) => {
    const p = points[Math.max(0, j - 1)]!;
    const q = points[Math.min(n - 1, j + 1)]!;
    return (q[1] - p[1]) / (q[0] - p[0]);
  };
  const h = t1 - t0;
  const s = (t - t0) / h;
  const s2 = s * s;
  const s3 = s2 * s;
  return (2 * s3 - 3 * s2 + 1) * a + (s3 - 2 * s2 + s) * h * slope(i - 1) + (3 * s2 - 2 * s3) * b + (s3 - s2) * h * slope(i);
}

type Swing = { ahead: [number, number][]; up: [number, number][]; pitch: [number, number][] };
const table = (rows: [number, number, number, number][]): Swing => ({ ahead: rows.map((r) => [r[0], r[1]]), up: rows.map((r) => [r[0], r[2]]), pitch: rows.map((r) => [r[0], r[3]]) });
/**
 * A foot's way forward through the air, from the toes leaving the ground (0) to the heel coming down (1): the ankle
 * ahead of the hip and over the ground (m), the sole's slope (degrees, toes up), from the hip's, knee's and ankle's
 * measured angles. A walk at 1.4 m/s; a run at 5.
 */
const WALK_SWING = table([[0, -0.43, 0.222, -62], [0.1, -0.401, 0.258, -55], [0.23, -0.33, 0.256, -38], [0.36, -0.24, 0.224, -20], [0.49, -0.119, 0.166, -6], [0.615, 0.037, 0.121, 2], [0.745, 0.176, 0.106, 8], [0.87, 0.245, 0.11, 14], [1, 0.261, 0.111, 17]]);
const RUN_SWING = table([[0, -0.467, 0.215, -72], [0.086, -0.543, 0.31, -80], [0.181, -0.557, 0.425, -92], [0.277, -0.47, 0.48, -96], [0.372, -0.35, 0.487, -93], [0.454, -0.234, 0.437, -82], [0.536, -0.106, 0.352, -61], [0.618, 0.056, 0.286, -37], [0.7, 0.228, 0.264, -14], [0.782, 0.366, 0.257, 4], [0.864, 0.43, 0.236, 13], [0.932, 0.41, 0.186, 14], [1, 0.33, 0.112, 12]]);
/** The sole's slope while the foot is on the ground, from the heel's strike (0) to the toes leaving (1), degrees. */
export const WALK_STANCE: [number, number][] = [[0, 17], [0.06, 9], [0.13, 0], [0.3, 0], [0.52, 0], [0.66, -6], [0.77, -19], [0.86, -34], [0.94, -50], [1, -62]];
export const RUN_STANCE: [number, number][] = [[0, 12], [0.08, 5], [0.16, 0], [0.4, 0], [0.5, -4], [0.65, -18], [0.8, -40], [0.91, -58], [1, -72]];

/** How far the toes bend up as the heel rises, before the foot goes over their tip. */
const TOES_BEND = 35 * RAD;

/**
 * A foot on the ground at a slope (radians, toes up): how far its ankle is ahead of where it is with the sole flat, how
 * high, and how far its toes are bent. On its heel's end toes up; heel up, on the ball of the foot, then the toes' tip.
 */
export function rocker(slope: number): { ahead: number; up: number; bend: number } {
  const { ankle: h, heel, ball, toe } = BODY;
  if (slope >= 0) return { ahead: heel * Math.cos(slope) - h * Math.sin(slope) - heel, up: h * Math.cos(slope) + heel * Math.sin(slope), bend: 0 };
  const bend = Math.min(-slope, TOES_BEND);
  const a = h * Math.sin(bend) - ball * Math.cos(bend);
  const u = h * Math.cos(bend) + ball * Math.sin(bend);
  const over = -slope - bend;
  if (over <= 0) return { ahead: a + ball, up: u, bend };
  const back = a - (toe - ball);
  return { ahead: back * Math.cos(over) + u * Math.sin(over) + toe, up: u * Math.cos(over) - back * Math.sin(over), bend };
}

export type Gait = {
  /** A stride (two steps): its time, s, and its length, m. */
  period: number;
  stride: number;
  /** How much of it each foot is on the ground. */
  duty: number;
  /** How far ahead of the hips a foot comes down, its sole flat, m. */
  front: number;
  /** 0 a walk, 1 a run. */
  run: number;
  /** How full the motion is: small at small steps. */
  full: number;
};

/** How people go at a speed, m/s: longer and quicker steps as they walk faster, then running; a stride at most `longest` m (on steps: quicker ones). */
export function gaitOf(speed: number, longest = Infinity): Gait {
  const run = between(1.95, 2.8, speed);
  // Walking, a step's length is in proportion to its pace (0.0065 m for each step a minute); running, the pace hardly changes.
  const steps = mix(Math.max(62, Math.sqrt((60 * speed) / 0.0065)), 150 + 4.4 * speed, run);
  const stride = Math.min(longest, Math.max(0.02, (speed * 120) / steps));
  const period = speed * (120 / steps) > longest ? longest / speed : 120 / steps;
  const walking = { front: 0.198 * stride, duty: clamp(0.685 - 0.053 * speed, 0.58, 0.67) };
  const running = { front: 0.27 + 0.011 * speed, duty: 0 };
  running.duty = clamp((running.front + 0.605) / stride, 0.22, 0.6);
  return { period, stride, duty: mix(walking.duty, running.duty, run), front: mix(Math.min(0.32, walking.front), running.front, run), run, full: mix(clamp(stride / 1.45, 0.12, 1.08), clamp(0.5 + 0.1 * speed, 0.6, 1.1), run) };
}

/** The longest stride on steps: two treads a step. */
export const STAIR_STRIDE = 4 * PLATFORM.tread;

// ------------------------------------------------------------------------------------------ the ground under a foot

/** A place for a sole: under its ankle, the ground's height and its slope there. */
export type Spot = { x: number; y: number; z: number; grade: Grade };
export const ways = (heading: number) => ({ fx: Math.sin(heading), fz: Math.cos(heading), lx: Math.cos(heading), lz: -Math.sin(heading) });

/** Where the ankle is, the foot on that place, pointing there, its sole at that slope. */
export function ankleOn(s: Spot, heading: number, slope: number): V3 {
  const roll = rocker(slope);
  const w = ways(heading);
  const off = turn(tiltOf(s.grade), [w.fx * roll.ahead, roll.up, w.fz * roll.ahead]);
  return [s.x + off[0], s.y + off[1], s.z + off[2]];
}

/** He steps up no higher and down no further than this, m: past the edge of what he stands on, his foot stays on it. */
const UP = 0.45;
const DROP = 0.5;
/** Along the sole from the ankle: what must bear it, what must be clear of a riser. */
const BEARS = [0.01, 0.13];
const CLEARS = [0.02 - BODY.heel, BODY.toe - 0.01];
/** How far a foot is moved to find a better place, m, and by how much at a time. */
const SEEKS = [0, 0.05, -0.05, 0.1, -0.1, 0.15, -0.15, 0.2, -0.2, 0.26, -0.26];

const NEARER = [0.34, 0.67, 1, 1.5, 1.9, 2.33, 2.67, 3];

/** How badly a sole would lie there, 0: well; `level`: how high what he goes along is there. */
function badly(g: Ground, s: Spot, w: ReturnType<typeof ways>, reach: number, m: Mover, level: number): number {
  if (s.y < m.y - DROP) return 9;
  const off = (d: number) => {
    const [x, z] = [s.x + w.fx * d, s.z + w.fz * d];
    return surfaceAt(g, x, z, reach) - (s.y + s.grade[0] * w.fx * d + s.grade[1] * w.fz * d);
  };
  // (Beside steps or a ledge, his foot stays on them.)
  let bad = Math.max(0, Math.abs(s.y - level) - 0.1) * 4;
  for (const d of BEARS) bad += Math.max(0, Math.abs(off(d)) - 0.03);
  // (Nor half over a drop to its side.)
  for (const d of [-0.035, 0.035]) if (surfaceAt(g, s.x + w.lx * d, s.z + w.lz * d, reach) < s.y - 0.1) bad += 0.25;
  for (const d of CLEARS) bad += Math.max(0, off(d) - 0.03) * 2;
  // (Its toes, or all of it, in what it can't step on.)
  const within = (b: Solid, x: number, z: number) => (b.poly ? edgeOf(b, x, z).within && topNear(b, x, z) > s.y + 0.04 : x > b.x0 && x < b.x1 && z > b.z0 && z < b.z1 && topOf(b, z) > s.y + 0.04) && (b.low ?? -9) < s.y + 0.2;
  for (const b of g.blocks) bad += (within(b, s.x + w.fx * (BODY.toe + 0.01), s.z + w.fz * (BODY.toe + 0.01)) ? 1 : 0) + (within(b, s.x, s.z) ? 3 : 0);
  return bad;
}

/** Where a foot goes down near (x, z), pointing there, his own way passing at `mid`: on steps, all of it on one; at an edge, on what he stands on. */
export function putDown(g: Ground, m: Mover, x: number, z: number, heading: number, mid: { x: number; z: number }): Spot {
  if (!g.solids.length) return { x, y: surfaceAt(g, x, z), z, grade: gradeAt(g, x, z) };
  // How high what he goes along is there: step by step from where he is.
  let level = m.y;
  for (let i = 1; i <= 5; i++) {
    const next = surfaceAt(g, mix(m.x, mid.x, i / 5), mix(m.z, mid.z, i / 5), level + STEP);
    if (Math.abs(next - level) <= STEP) level = next;
  }
  const reach = Math.max(m.y + UP, level + 0.1);
  const at = (px: number, pz: number): Spot => ({ x: px, y: surfaceAt(g, px, pz, reach), z: pz, grade: gradeAt(g, px, pz, reach) });
  const first = at(x, z);
  const w = ways(heading);
  let best = first;
  let least = Infinity;
  for (const d of SEEKS) {
    const s = d ? at(x + w.fx * d, z + w.fz * d) : first;
    const bad = badly(g, s, w, reach, m, level) + Math.abs(d) * 0.1;
    if (bad < least - 1e-6) [best, least] = [s, bad];
    if (bad <= Math.abs(d) * 0.1 + 1e-6) return s;
  }
  // Nothing good there: nearer to his way, a little across it (he goes along an edge), then to under him.
  for (const k of least > 0.2 ? NEARER : []) {
    const s = k < 2 ? at(mix(x, mid.x, k), mix(z, mid.z, k)) : at(mix(mid.x, m.x, k - 2), mix(mid.z, m.z, k - 2));
    const bad = badly(g, s, w, reach, m, level) + k * 0.05;
    if (bad < least - 1e-6) [best, least] = [s, bad];
  }
  return best;
}

// ------------------------------------------------------------------------------------------ each foot

/** On its way: where its ankle was as it left, how it was turned and bent, the ground it left; whether it is a stride's or a small step of one who stands. */
type Leaving = { x: number; y: number; z: number; heading: number; slope: number; bend: number; ground: Spot; small: boolean };
export type Foot = FootAt & {
  /** On the ground: at `on`, where it stays. On its way: how far along, 0 to 1, from where, and where to (`on`). */
  planted: boolean;
  on: Spot;
  u: number;
  from: Leaving | null;
  /** How much of its way it goes a second. */
  rate: number;
  /** On its way, where it makes for: `on` follows it. */
  aim: Spot;
  /** How much higher it goes than it would, to clear what is in between, m. */
  over: Eased;
};

/** How he stands: each foot's place from under him (to his left, ahead, m), turned out this much (radians); his left's, his right's. */
export type Stance = readonly [readonly [number, number, number], readonly [number, number, number]];
export const EVEN: Stance = [[0.105, 0.018, 9 * RAD], [-0.105, -0.018, -9 * RAD]];

/** Where a foot belongs when he stands still, and the ground there. */
export function home(m: Mover, g: Ground, side: 0 | 1, stance: Stance = EVEN): Spot & { heading: number } {
  const [aside, ahead, out] = stance[side];
  const w = ways(m.facing);
  return { ...putDown(g, m, m.x + w.lx * aside + w.fx * ahead, m.z + w.lz * aside + w.fz * ahead, m.facing + out, m), heading: m.facing + out };
}

const placed = (f: Foot, on: Spot, heading: number, slope: number): Foot => {
  const [x, y, z] = ankleOn(on, heading, slope);
  return { ...f, planted: true, on, u: 0, from: null, x, y, z, heading, slope, bend: rocker(slope).bend, grade: on.grade };
};

/** A foot standing where it belongs. */
export function footAtHome(m: Mover, g: Ground, side: 0 | 1, stance: Stance = EVEN): Foot {
  const h = home(m, g, side, stance);
  const blank = { x: 0, y: 0, z: 0, heading: 0, slope: 0, bend: 0, grade: LEVEL, planted: true, on: h, u: 0, from: null, rate: 0, aim: h, over: eased() };
  return placed(blank, { x: h.x, y: h.y, z: h.z, grade: h.grade }, h.heading, 0);
}

/** A foot come down where it is (off a jump, out of a climb): its sole on what is under it. */
export function comeDown(f: FootAt, g: Ground, m: Mover, over = eased()): Foot {
  const w = ways(f.heading);
  const roll = rocker(f.slope);
  const [x, z] = [f.x - w.fx * roll.ahead, f.z - w.fz * roll.ahead];
  let on: Spot = { x, y: surfaceAt(g, x, z, m.y + 0.25), z, grade: gradeAt(g, x, z, m.y + 0.25) };
  // (Beside something narrow he came down on: on it, with him.)
  if (on.y < m.y - 0.25) on = putDown(g, m, x, z, f.heading, m);
  // (Its knee goes ahead again, whatever he climbed.)
  return { x: f.x, y: f.y, z: f.z, heading: f.heading, slope: f.slope, bend: f.bend, grade: f.grade, planted: true, on, u: 0, from: null, rate: 0, aim: on, over };
}

/** Off the ground, from where it is. */
export const lifted = (f: Foot, small = false): Foot => ({ ...f, planted: false, u: 0, from: { x: f.x, y: f.y, z: f.z, heading: f.heading, slope: f.slope, bend: f.bend, ground: f.on, small }, over: eased() });

/** His legs reach this far, m, from the hip's joint to the ankle. */
export const REACHES = BODY.thigh + BODY.shin - 0.004;
/** Standing with their feet so far from their middle (m), the legs even. */
export const evenAt = (apart: number): Stance => [[apart, 0.018, 9 * RAD], [-apart, -0.018, -9 * RAD]];
/** How much too high a hip is to reach an ankle there. */
export const tooHigh = (hip: V3, a: V3, reach = REACHES) => hip[1] - a[1] - Math.sqrt(Math.max(0.03, reach * reach - (hip[0] - a[0]) ** 2 - (hip[2] - a[2]) ** 2));
/** Over its toes no further than this. */
const TIPTOE = -70 * RAD;
/** The sole's slope a foot on the ground needs for the hip to reach it: its heel up, as little as does. */
export function heelFor(f: Foot, hip: V3): number {
  const high = (slope: number) => tooHigh(hip, ankleOn(f.on, f.heading, slope));
  const flat = high(0);
  if (flat <= 0 || high(TIPTOE) > flat - 0.01) return 0;
  let [lo, hi] = [0, TIPTOE];
  for (let n = 0; n < 7; n++) {
    const mid = (lo + hi) / 2;
    if (high(mid) > 0) lo = mid;
    else hi = mid;
  }
  return hi;
}

/** How fast a foot on its way can be steered elsewhere, m/s. */
const STEERS = 4;

/** On the ground: it stays there, its sole at `slope`, turning on its ball towards `heading` at most `pivot` radians. */
export function stays(f: Foot, slope: number, dt: number, heading = f.heading, pivot = 0): Foot {
  let { on } = f;
  let h = f.heading;
  const round = clamp(turnTo(h, heading), -pivot, pivot);
  if (Math.abs(round) > 1e-4) {
    const [a, b] = [ways(h), ways(h + round)];
    on = { ...on, x: on.x + (a.fx - b.fx) * BODY.ball, z: on.z + (a.fz - b.fz) * BODY.ball };
    h += round;
  }
  const to = f.slope + (slope - f.slope) * toward(38, dt);
  return placed(f, on, h, Math.abs(to) < 1e-4 ? 0 : to);
}

/** What a stride asks of a foot in the air: its gait, how much the step goes the way the foot points (1 ahead, -1 back), how long it is against the gait's own, 0 to 1. */
export type Manner = { gait: Gait; ahead: number; long: number };

/** How far along the ground a foot is, `u` through the air: from the hips' and the ankle's measured ways. */
function alongAt(gait: Gait, u: number): number {
  const one = (s: Swing, run: boolean) => {
    const [a, b] = [s.ahead[0]![1], s.ahead[s.ahead.length - 1]![1]];
    const c = (curve(s.ahead, u) - a) / (b - a);
    // (The hips' way meanwhile, against the foot's under them.)
    const hips = gait.stride * (1 - gait.duty);
    const own = run ? 0.75 : 0.62 * Math.min(1, gait.full);
    return (hips * u + own * c) / (hips + own);
  };
  return mix(one(WALK_SWING, false), one(RUN_SWING, true), gait.run);
}
/** How high it goes over a straight way, and how much its sole turns more, at `u`. */
function liftAt(gait: Gait, u: number): { up: number; pitch: number } {
  const one = (s: Swing) => ({ up: curve(s.up, u) - mix(s.up[0]![1], s.up.at(-1)![1], u), pitch: (curve(s.pitch, u) - mix(s.pitch[0]![1], s.pitch.at(-1)![1], u)) * RAD });
  const [w, r] = [one(WALK_SWING), one(RUN_SWING)];
  return { up: mix(w.up, r.up, gait.run), pitch: mix(w.pitch, r.pitch, gait.run) };
}

/** The sole's slope as it comes down, and through its time on the ground, `t` 0 to 1. */
export const stanceSlope = (gait: Gait, t: number) => mix(curve(WALK_STANCE, t), curve(RUN_STANCE, t), gait.run) * Math.min(1, gait.full) * RAD;

/**
 * In the air, `by` further along (0 to 1 in all), to come down on `to` pointing `heading`; `other`: the one on the ground, which it
 * goes round; `aside`: which way that is. `how`: a stride's; none: a small step. `roof`: no higher
 * than this, if it can (his knees deep in a landing, it would be at his hip).
 */
export function swings(f: Foot, by: number, to: Spot, heading: number, how: Manner | null, other: Foot | null, aside: { x: number; z: number }, g: Ground, m: Mover, dt: number, roof = Infinity): Foot {
  const a = f.from!;
  const u = Math.min(1, f.u + by);
  // (Where it is going changes as he does: it follows, but for a step it is already over.)
  const [tx, tz] = [to.x - f.aim.x, to.z - f.aim.z];
  const aim = f.u === 0 || u < 0.55 || Math.abs(to.y - f.aim.y) < 0.04 || Math.hypot(tx, tz) > 0.4 || Math.abs(tx * Math.cos(heading) - tz * Math.sin(heading)) > 0.15 ? to : f.aim;
  const off = Math.hypot(aim.x - f.on.x, aim.z - f.on.z);
  const s = how ? alongAt(how.gait, u) : ease(u);
  // (No faster than a leg goes.)
  const k = f.u === 0 ? 1 : Math.min(toward(22, dt), (STEERS * dt) / Math.max(0.1, s) / Math.max(1e-3, off));
  let on: Spot = { x: mix(f.on.x, aim.x, k), y: mix(f.on.y, aim.y, k), z: mix(f.on.z, aim.z, k), grade: [mix(f.on.grade[0], aim.grade[0], k), mix(f.on.grade[1], aim.grade[1], k)] };
  // (It comes down on what is really there, never between two steps.)
  if (u >= 1) on = off < 0.2 ? aim : { ...on, y: surfaceAt(g, on.x, on.z, Math.max(m.y + UP, aim.y + 0.1)) };
  // (It turns as it goes, there before it comes down.)
  const point = f.heading + turnTo(f.heading, heading) * Math.min(1, (2.4 * by) / Math.max(by, 1 - f.u));
  const lands = how ? stanceSlope(how.gait, 0) * clamp(how.ahead, 0, 1) * how.long : 0;
  if (u >= 1) return placed({ ...f, over: eased() }, on, point, lands);
  const end = ankleOn(on, heading, lands);
  const far = Math.hypot(end[0] - a.x, end[2] - a.z);
  let [x, z] = [mix(a.x, end[0], s), mix(a.z, end[2], s)];
  // Round the leg he stands on, not through it.
  if (other) {
    const near = Math.hypot(x - other.x, z - other.z);
    const apart = 0.155 * Math.sin(Math.PI * Math.min(1, u * 1.15 + 0.05)) ** 0.5;
    if (near < apart) {
      x += aside.x * (apart - near);
      z += aside.z * (apart - near);
    }
  }
  const rise = on.y - a.ground.y;
  // Up a step it rises early, down one it comes late.
  const base = mix(a.y, end[1], rise > 0.05 ? mix(u, ease(u / 0.6), 0.8) : rise < -0.05 ? mix(u, ease((u - 0.3) / 0.7), 0.85) : u);
  const lift = how ? liftAt(how.gait, u) : { up: Math.sin(Math.PI * u) * mix(0.022, 0.06, Math.min(1, far / 0.3)), pitch: -Math.sin(Math.PI * u) * (1 - u) * mix(5, 16, Math.min(1, far / 0.3)) * RAD };
  const full = how ? how.gait.full * mix(0.35, 1, how.long) : 1;
  const ahead = how ? clamp(how.ahead, 0, 1) : 1;
  const slope = mix(a.slope, lands, how ? ease(u / 0.9) : ease(u * 1.6)) + lift.pitch * Math.min(1, full) * mix(0.25, 1, ahead);
  const path = base + lift.up * full * mix(0.6, 1, ahead);
  // Over whatever its sole is over.
  const r = rocker(slope);
  const w = ways(point);
  // (What is too high for it he goes beside, not over.)
  const high = Math.max(a.ground.y, on.y, m.y) + STEP + 0.02;
  const under = (d: number) => surfaceAt(g, x + w.fx * d, z + w.fz * d, high);
  const floor = g.solids.length ? Math.max(under(0), under(0.04 - BODY.heel), under(BODY.toe), under(BODY.toe + 0.1) - 0.05) : surfaceAt(g, x, z);
  const need = floor + r.up * 0.97 + 0.012 * Math.sin(Math.PI * u);
  const over = chase(f.over, Math.max(0, need - path), 45, dt);
  const y = Math.max(Math.min(path + over.v, roof), need - 0.02);
  return { ...f, planted: false, u, on, aim, over, x, y, z, heading: point, slope, bend: mix(a.bend, 0, ease(u / 0.3)), grade: [mix(a.ground.grade[0], on.grade[0], u), mix(a.ground.grade[1], on.grade[1], u)] };
}
