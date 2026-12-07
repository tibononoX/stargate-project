// A character's feet (docs/CHARACTER_PLAN.md). The gait is a person's: the foot comes down on its heel, rolls over its sole
// and leaves by the toes; its way forward, its height and the knee's follow measured walking and running (gait
// laboratories' usual curves), a step as long and as frequent as people make it at that speed. A foot on the ground stays
// where it was put, whatever he does meanwhile (on steps, each on its tread; on a slope, its sole along it). Lengths in
// the average man's. Pure.
import { PLATFORM } from '../../mount.ts';
import { footingAt, slopeAt, surfaceAt, type Ground } from '../ground.ts';
import type { Mover } from '../moves.ts';
import { RAD, between, clamp, ease, mix, turnTo } from '../rig/math.ts';
import type { FootAt } from '../rig/pose.ts';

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

// ------------------------------------------------------------------------------------------ each foot

export type Foot = FootAt & {
  /** On the ground: where it was put, its sole flat (m), the ground's height under its ankle and its slope; it stays there. */
  planted: boolean;
  px: number;
  py: number;
  pz: number;
  pt: number;
  /** In the air: how far along it is, 0 to 1; how far from its usual way it left the ground (eased out on the way); the ground it left, how high and where along z. */
  u: number;
  ox: number;
  oy: number;
  oz: number;
  os: number;
  oh: number;
  ot: number;
  from: number;
  fz: number;
  /** Standing: a small step to where it belongs, 0 to 1 (under 0: none), from where. */
  step: number;
  start: FootAt | null;
};

/** Standing, a foot steps to where it belongs when this far from it (m, radians), in this long (s). */
const STRAY = 0.055;
const STRAY_TURN = 24 * RAD;
const STEP_TIME = 0.21;
/** A foot on the ground slides along rather than trail further than this from its usual place, m. */
const TRAIL = 0.24;
/** The middle of the sole, ahead of the ankle. */
const MIDDLE = (BODY.toe - BODY.heel) / 2;
/** The longest stride on steps: two treads a step. */
export const STAIR_STRIDE = 4 * PLATFORM.tread;

/** A place over sloping ground, `ahead` along it towards the viewer and `up` off it: how high, how far along z. */
export function overSlope(tilt: number, ahead: number, up: number): { y: number; z: number } {
  const n = Math.hypot(1, tilt);
  return { y: (tilt * ahead + up) / n, z: (ahead - tilt * up) / n };
}

/** He steps down no further than this, m: past the edge of what he stands on, his foot stays on it. */
const DROP = 0.5;
/**
 * Where a foot goes down near (x, z), its sole's middle `middle` ahead along z: the ground's height under its ankle, and
 * its slope. `whole`: on steps, all of it on one tread.
 */
export function putDown(g: Ground, m: Mover, x: number, z: number, middle: number, reach: number, whole = true) {
  const at = (px: number, pz: number) => (whole ? footingAt(g, px, pz, middle, reach) : { x: px, y: surfaceAt(g, px, pz + middle, reach), z: pz });
  let p = at(x, z);
  for (let k = 0.1; p.y < m.y - DROP && k < 1.05; k += 0.1) p = at(mix(x, m.x, k), mix(z, m.z - middle, k));
  const tilt = slopeAt(g, p.x, p.z + middle, reach);
  return { x: p.x, y: p.y - tilt * middle, z: p.z, tilt };
}

export const ways = (heading: number) => ({ fx: Math.sin(heading), fz: Math.cos(heading), lx: Math.cos(heading), lz: -Math.sin(heading) });

/** How he stands: each foot's place from under him (to his left, ahead, m), turned out this much (radians); his left's, his right's. */
export type Stance = readonly [readonly [number, number, number], readonly [number, number, number]];
export const EVEN: Stance = [[0.105, 0.018, 9 * RAD], [-0.105, -0.018, -9 * RAD]];

/** Where a foot belongs when he stands still, and the ground there. */
export function home(m: Mover, g: Ground, side: 0 | 1, stance: Stance = EVEN) {
  const [aside, ahead, out] = stance[side];
  const w = ways(m.facing);
  return { ...putDown(g, m, m.x + w.lx * aside + w.fx * ahead, m.z + w.lz * aside + w.fz * ahead, 0, m.y + 0.3, false), heading: m.facing + out };
}

/** A foot standing where it belongs. */
export function footAtHome(m: Mover, g: Ground, side: 0 | 1, stance: Stance = EVEN): Foot {
  const h = home(m, g, side, stance);
  const over = overSlope(h.tilt, 0, BODY.ankle);
  return { x: h.x, y: h.y + over.y, z: h.z + over.z, heading: h.heading, slope: 0, bend: 0, tilt: h.tilt, planted: true, px: h.x, py: h.y, pz: h.z, pt: h.tilt, u: 0, ox: 0, oy: 0, oz: 0, os: 0, oh: 0, ot: 0, from: h.y, fz: h.z, step: -1, start: null };
}

type Usual = { ahead: number; up: number; slope: number; bend: number };
/** A foot's usual place on the ground at `t` of its own stride, ahead of the hips: `flat`, where its ankle is with the sole flat. */
function usualStance(gait: Gait, t: number): Usual & { flat: number } {
  const w = t / gait.duty;
  const slope = mix(curve(WALK_STANCE, w), curve(RUN_STANCE, w), gait.run) * Math.min(1, gait.full) * RAD;
  const roll = rocker(slope);
  const flat = gait.front - gait.stride * t;
  return { flat, ahead: flat + roll.ahead, up: roll.up, slope, bend: roll.bend };
}

/** A foot's usual way forward through the air, `u` along it: ahead of the hips, over the ground, its sole's slope. */
function usualSwing(gait: Gait, u: number): Usual {
  const slopeAt = (end: 0 | 1) => mix(WALK_STANCE[end ? WALK_STANCE.length - 1 : 0]![1], RUN_STANCE[end ? RUN_STANCE.length - 1 : 0]![1], gait.run) * Math.min(1, gait.full) * RAD;
  const left = rocker(slopeAt(1));
  const down = rocker(slopeAt(0));
  const from = gait.front - gait.stride * gait.duty + left.ahead;
  const to = gait.front + down.ahead;
  const along = (s: Swing) => {
    const [a, b] = [s.ahead[0]![1], s.ahead[s.ahead.length - 1]![1]];
    const [p, q] = [s.up[0]![1], s.up[s.up.length - 1]![1]];
    const [m, n] = [s.pitch[0]![1], s.pitch[s.pitch.length - 1]![1]];
    const share = (curve(s.ahead, u) - a) / (b - a);
    return { ahead: from + share * (to - from), up: mix(left.up, down.up, u) + (curve(s.up, u) - mix(p, q, u)) * gait.full, slope: mix(slopeAt(1), slopeAt(0), u) + (curve(s.pitch, u) - mix(m, n, u)) * Math.min(1, gait.full) * RAD };
  };
  const walk = along(WALK_SWING);
  const run = along(RUN_SWING);
  const slope = mix(walk.slope, run.slope, gait.run);
  return { ahead: mix(walk.ahead, run.ahead, gait.run), up: mix(walk.up, run.up, gait.run), slope, bend: left.bend * (1 - ease(u / 0.3)) };
}

/** A foot as he walks or runs; `gone`: how much of a stride since the last time. */
export function stride(f: Foot, side: 0 | 1, phase: number, m: Mover, g: Ground, gait: Gait, gone: number, dt: number): Foot {
  const s = side ? -1 : 1;
  const way = ways(m.facing);
  // Feet come down nearly in line, more so running.
  const line = s * mix(mix(0.105, 0.055, Math.min(1, gait.full)), 0.03, gait.run);
  const t = (phase + side * 0.5) % 1;
  // On the ground until its share of the stride is over; once in the air, until the next stride begins.
  const grounded = f.planted ? t < gait.duty : t < gone;
  const at = (ahead: number) => ({ x: m.x + way.fx * ahead + way.lx * line, z: m.z + way.fz * ahead + way.lz * line });
  const heading = m.facing + s * mix(6, 2, gait.run) * RAD;
  const middle = MIDDLE * way.fz;
  if (grounded) {
    const n = usualStance(gait, t);
    let { px, py, pz, pt } = f;
    const here = at(n.flat);
    // (Where it was heading: what its swing eased it to.)
    if (!f.planted) ({ x: px, y: py, z: pz, tilt: pt } = putDown(g, m, here.x, here.z, middle, m.y + 0.45));
    const dx = px - here.x;
    const dz = pz - here.z;
    const far = Math.hypot(dx, dz);
    if (far > TRAIL) {
      ({ x: px, y: py, z: pz, tilt: pt } = putDown(g, m, here.x + (dx / far) * TRAIL, here.z + (dz / far) * TRAIL, middle, m.y + 0.45, false));
    }
    const point = f.planted ? f.heading + turnTo(f.heading, heading) * (1 - Math.exp(-(far > 0.12 ? 9 : 2) * dt)) : f.heading + turnTo(f.heading, heading) * 0.5;
    const slope = f.slope + (n.slope - f.slope) * (1 - Math.exp(-45 * dt));
    const roll = rocker(slope);
    const pw = ways(point);
    const over = overSlope(pt, pw.fz * roll.ahead, roll.up);
    return { ...f, planted: true, px, py, pz, pt, x: px + pw.fx * roll.ahead, z: pz + over.z, y: py + over.y, heading: point, slope, bend: roll.bend, tilt: pt, step: -1, start: null };
  }
  const u = f.planted ? clamp((t - gait.duty) / (1 - gait.duty), 0, 1) : clamp(f.u + ((1 - f.u) * gone) / Math.max(gone, 1 - t + gone), 0, 1);
  const n = usualSwing(gait, u);
  const spot = at(n.ahead);
  let { ox, oy, oz, os, oh, ot, from, fz } = f;
  if (f.planted) {
    // Leaving the ground from where it really is.
    from = f.py;
    fz = f.pz;
    ot = f.tilt;
    ox = f.x - spot.x;
    oz = f.z - spot.z;
    oy = f.y - from - ot * (f.z - fz) - n.up;
    os = f.slope - n.slope;
    oh = turnTo(heading, f.heading);
  }
  // Where it will come down, if he goes on as he does.
  const left = (1 - t) * gait.period;
  const down = { x: m.x + m.vx * left + way.fx * gait.front + way.lx * line, z: m.z + m.vz * left + way.fz * gait.front + way.lz * line };
  const put = putDown(g, m, down.x, down.z, middle, m.y + 0.45);
  const on = ease(u);
  const tilt = mix(ot, put.tilt, on);
  const early = 1 - ease(u / 0.65);
  // The ground it left goes on as it sloped there; where it comes down may be a step up or down from that.
  const on0 = (z: number) => from + ot * (z - fz);
  const rise = put.y - on0(put.z);
  const slope = n.slope + os * early;
  // (Down a step it goes out over where it will stand first, then down.)
  const out = rise < -0.05 ? ease((u - 0.15) / 0.45) : 0;
  const x = mix(spot.x + ox * (1 - on) + (put.x - down.x) * on, put.x, out);
  const z = mix(spot.z + oz * (1 - on) + (put.z - down.z) * on, put.z, out) + overSlope(put.tilt, 0, BODY.ankle).z * on;
  // Over a step up it rises early; down one it comes late.
  const floor = on0(z) + rise * (rise > 0 ? ease(u / 0.55) : ease((u - 0.45) / 0.55));
  // Over whatever its sole is over (a tread's edge, going down), and never faster up or down than a leg goes.
  const over = (ahead: number) => surfaceAt(g, x + way.fx * ahead, z + way.fz * ahead, m.y + 0.45) - tilt * way.fz * ahead;
  const clear = g.solids.length ? Math.max(over(0.03 - BODY.heel), over(BODY.toe - 0.03)) : floor;
  const lift = rocker(slope).up * 0.98 + 0.004;
  const wanted = Math.max(floor + Math.max(lift, n.up + oy * early), clear + lift);
  return {
    ...f,
    planted: false,
    u,
    ox,
    oy,
    oz,
    os,
    oh,
    ot,
    from,
    fz,
    x,
    z,
    y: g.solids.length ? clamp(wanted, f.y - 6.5 * dt, f.y + 6.5 * dt) : wanted,
    heading: heading + oh * (1 - on),
    slope,
    bend: n.bend,
    tilt,
    px: put.x,
    py: put.y,
    pz: put.z,
    pt: put.tilt,
    step: -1,
    start: null,
  };
}

/** A foot as he stands: where it is, or on a small step to where it belongs; `other`: the other one is on the ground, or nearly. */
export function rest(f: Foot, side: 0 | 1, m: Mover, g: Ground, dt: number, other: boolean, stance: Stance = EVEN): Foot {
  const h = home(m, g, side, stance);
  let { step, start } = f;
  if (step < 0) {
    const stray = Math.hypot(f.px - h.x, f.pz - h.z) > STRAY || Math.abs(turnTo(f.heading, h.heading)) > STRAY_TURN;
    if (f.planted && (!stray || !other)) {
      // Its heel comes down where it stands.
      const slope = f.slope * Math.exp(-14 * dt);
      const roll = rocker(slope);
      const w = ways(f.heading);
      const over = overSlope(f.pt, w.fz * roll.ahead, roll.up);
      return { ...f, x: f.px + w.fx * roll.ahead, z: f.pz + over.z, y: f.py + over.y, slope, bend: roll.bend, tilt: f.pt };
    }
    step = 0;
    start = { x: f.x, y: f.y, z: f.z, heading: f.heading, slope: f.slope, bend: f.bend, tilt: f.tilt };
  }
  step = Math.min(1, step + dt / STEP_TIME);
  const a = start!;
  const k = ease(step);
  const { y: ground, tilt } = h;
  const over = overSlope(tilt, 0, BODY.ankle);
  const far = Math.min(1, Math.hypot(a.x - h.x, a.z - h.z) / 0.3);
  const arc = Math.sin(Math.PI * step);
  const done = step >= 1;
  return {
    ...f,
    x: mix(a.x, h.x, k),
    z: mix(a.z, h.z + over.z, k),
    y: mix(a.y, ground + over.y, k) + arc * mix(0.02, 0.055, far),
    heading: a.heading + turnTo(a.heading, h.heading) * k,
    slope: a.slope * (1 - k) - arc * mix(4, 14, far) * RAD * (1 - k),
    bend: a.bend * (1 - k),
    tilt: mix(a.tilt, tilt, k),
    planted: done,
    px: h.x,
    py: ground,
    pz: h.z,
    pt: tilt,
    from: ground,
    fz: h.z,
    step: done ? -1 : step,
    start: done ? null : start,
  };
}

