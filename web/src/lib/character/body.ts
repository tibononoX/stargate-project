// The experimental character's body (docs/CHARACTER_PLAN.md): the bones of an average man of 1.80 m, boots and cap on, or
// of an average woman of 1.68 m (`BUILDS`; the player picks one: the owner's request, 2026-12-07), and
// how they move as he stands, walks, runs, crouches, jumps and drops. She moves by the same rules, worked out in shares of
// her size (ground.ts `groundFor`), her hair swinging behind her. The gait is a person's: the foot comes down on its heel, rolls over
// its sole and leaves by the toes; its way forward, its height and the knee's follow measured walking and running
// (gait laboratories' usual curves), a step as long and as frequent as people make it at that speed. A foot on the
// ground stays where it was put, whatever he does meanwhile (on steps, each on its tread; on a slope, its sole along
// it); his legs are then bent to reach them. Pure: the same moves give the same poses.
import type { Figure } from '@stargate/shared';
import { PLATFORM } from '../mount.ts';
import { STEP, atSteps, footingAt, groundFor, slopeAt, stairLine, surfaceAt, type Ground } from './ground.ts';
import { JUMP, RUN, turnTo, type Mover } from './moves.ts';

/**
 * His measures, m (Drillis and Contini's shares of a man's height). The ankle's height over the sole; the heel's end
 * behind the ankle; the ball of the foot and the toes' tip ahead of it.
 */
export const BODY = { height: 1.8, ankle: 0.095, shin: 0.425, thigh: 0.43, hip: 0.092, heel: 0.07, ball: 0.155, toe: 0.23, arm: 0.305, forearm: 0.26 } as const;
const LEG = BODY.ankle + BODY.shin + BODY.thigh;

/** Where each joint is when he stands straight, arms down, facing the viewer: x to his left, y up, z ahead. */
export const JOINTS = {
  pelvis: [0, 0.97, 0],
  waist: [0, 1.07, -0.01],
  chest: [0, 1.22, -0.015],
  neck: [0, 1.495, -0.025],
  head: [0, 1.58, -0.005],
  shoulder: [0.185, 1.42, -0.015],
  elbow: [0.185, 1.42 - BODY.arm, -0.015],
  wrist: [0.185, 1.42 - BODY.arm - BODY.forearm, -0.015],
  knuckles: [0.185, 1.42 - BODY.arm - BODY.forearm - 0.088, -0.008],
  hip: [BODY.hip, LEG, 0],
  knee: [BODY.hip, BODY.ankle + BODY.shin, 0],
  ankle: [BODY.hip, BODY.ankle, 0],
  ball: [BODY.hip, 0.02, BODY.ball],
  /** Where her hair is tied. */
  tail: [0, 1.688, -0.1],
} as const satisfies Record<string, readonly [number, number, number]>;
type Joints = Record<keyof typeof JOINTS, readonly [number, number, number]>;

/** Her shoulders are nearer each other. */
const HER_SHOULDER = 0.162;
const herArm = ([, y, z]: readonly [number, number, number]) => [HER_SHOULDER, y, z] as const;
/**
 * Who can be picked. `size`: their height in the man's; every other length of theirs is in shares of it. `joints`: where
 * theirs are. `hips`: how much their hips tip and turn at each step, in his (women's do more). `clear`: how much further out
 * their arms hang, clear of their hips.
 */
export const BUILDS: Record<Figure, { size: number; joints: Joints; hips: number; clear: number }> = {
  man: { size: 1, joints: JOINTS, hips: 1, clear: 0 },
  woman: { size: 1.68 / BODY.height, joints: { ...JOINTS, shoulder: herArm(JOINTS.shoulder), elbow: herArm(JOINTS.elbow), wrist: herArm(JOINTS.wrist), knuckles: herArm(JOINTS.knuckles) }, hips: 1.3, clear: 2 },
};

/** The bones, by number: the trunk's, then each arm's and each leg's (his left first). `half`: halfway round a joint, for what is bent there. */
export const PELVIS = 0;
export const WAIST = 1;
export const CHEST = 2;
export const NECK = 3;
export const HEAD = 4;
export const armBones = (side: 0 | 1) => ({ shoulder: 5 + side * 6, arm: 6 + side * 6, elbow: 7 + side * 6, forearm: 8 + side * 6, hand: 9 + side * 6, fingers: 10 + side * 6 });
export const legBones = (side: 0 | 1) => ({ hip: 17 + side * 6, thigh: 18 + side * 6, knee: 19 + side * 6, shin: 20 + side * 6, foot: 21 + side * 6, toes: 22 + side * 6 });
/** Her hair, tied behind her head (his: his head). */
export const TAIL = 29;
export const BONES = 30;

const RAD = Math.PI / 180;
const TAU = Math.PI * 2;
const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const ease = (t: number) => {
  const c = clamp(t, 0, 1);
  return c * c * (3 - 2 * c);
};
const between = (lo: number, hi: number, v: number) => ease((v - lo) / (hi - lo));

// ------------------------------------------------------------------------------------------ turns

type V3 = readonly [number, number, number];
/** A turn: where it takes x, y and z. */
type Turn = readonly [V3, V3, V3];
const turnX = (a: number): Turn => [[1, 0, 0], [0, Math.cos(a), Math.sin(a)], [0, -Math.sin(a), Math.cos(a)]];
const turnY = (a: number): Turn => [[Math.cos(a), 0, -Math.sin(a)], [0, 1, 0], [Math.sin(a), 0, Math.cos(a)]];
const turnZ = (a: number): Turn => [[Math.cos(a), Math.sin(a), 0], [-Math.sin(a), Math.cos(a), 0], [0, 0, 1]];
const turned = (t: Turn, v: V3): V3 => [t[0][0] * v[0] + t[1][0] * v[1] + t[2][0] * v[2], t[0][1] * v[0] + t[1][1] * v[1] + t[2][1] * v[2], t[0][2] * v[0] + t[1][2] * v[1] + t[2][2] * v[2]];
const then = (a: Turn, ...rest: Turn[]): Turn => rest.reduce<Turn>((t, b) => [turned(t, b[0]), turned(t, b[1]), turned(t, b[2])], a);
const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const sub = (a: V3, b: V3): V3 => add(a, b, -1);
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};
/** Halfway between two turns about a joint; `wide`: as wide as a bent tube is across the bend. */
function halfway(a: Turn, b: Turn, wide = true): Turn {
  const y = unit(add(a[1], b[1]));
  const x = unit(sub(add(a[0], b[0]), [y[0] * dot(add(a[0], b[0]), y), y[1] * dot(add(a[0], b[0]), y), y[2] * dot(add(a[0], b[0]), y)]));
  const z = cross(x, y);
  const k = wide ? clamp(1 / Math.max(0.5, Math.sqrt((1 + dot(a[1], b[1])) / 2)), 1, 1.35) : 1;
  return [x, y, [z[0] * k, z[1] * k, z[2] * k]];
}

// ------------------------------------------------------------------------------------------ curves

/** A smooth curve through points (t, value), t rising. */
function curve(points: readonly (readonly [number, number])[], t: number): number {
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
const WALK_STANCE: [number, number][] = [[0, 17], [0.06, 9], [0.13, 0], [0.3, 0], [0.52, 0], [0.66, -6], [0.77, -19], [0.86, -34], [0.94, -50], [1, -62]];
const RUN_STANCE: [number, number][] = [[0, 12], [0.08, 5], [0.16, 0], [0.4, 0], [0.5, -4], [0.65, -18], [0.8, -40], [0.91, -58], [1, -72]];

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

// ------------------------------------------------------------------------------------------ the pose

/**
 * Where a foot is: its ankle (m, in the world), the way it points, its sole's slope over the ground (toes up), its toes'
 * bend; the ground's own slope there (`tilt`: how much it rises a metre towards the viewer).
 */
export type FootAt = { x: number; y: number; z: number; heading: number; slope: number; bend: number; tilt: number };
type Arm = { flex: number; out: number; turn: number; elbow: number; fist: number };
/** How the rest of him is held: lengths m, angles radians (forward, to his left, his left side up). */
type Hold = { aside: number; up: number; behind: number; pelvis: V3; waist: V3; chest: V3; head: V3; arms: [Arm, Arm]; breath: number };

const lean = ([forward, left, roll]: V3): Turn => then(turnY(left), turnX(forward), turnZ(roll));

/** A bone's place as a 3 × 4 matrix (rows): turned by `t`, its joint at `o`; `size` times as big. */
function writeBone(out: Float32Array, bone: number, t: Turn, o: V3, joint: V3, size: number) {
  const [x, y, z] = t;
  const p = sub(o, turned(t, joint));
  out.set([x[0], y[0], z[0], p[0], x[1], y[1], z[1], p[1], x[2], y[2], z[2], p[2]].map((v) => v * size), bone * 12);
}

/** Every bone's place for a hold and two feet, from him standing straight to the world (her hair's aside: `swung`). */
function bonesAt(out: Float32Array, at: { x: number; y: number; z: number; facing: number }, hold: Hold, feet: readonly [FootAt, FootAt], figure: Figure) {
  const { size, joints: J } = BUILDS[figure];
  const write = (bone: number, t: Turn, o: V3, joint: V3) => writeBone(out, bone, t, o, joint, size);
  const mirrored = (j: V3, side: 0 | 1): V3 => (side ? [-j[0], j[1], j[2]] : j);
  const body = turnY(at.facing);
  const hips = add([at.x, at.y + hold.up + (J.pelvis[1] - LEG), at.z], turned(body, [hold.aside, 0, -hold.behind]));
  const pelvis = then(body, lean(hold.pelvis));
  write(PELVIS, pelvis, hips, J.pelvis);
  const waist = then(pelvis, lean(hold.waist));
  const waistAt = add(hips, turned(pelvis, sub(J.waist, J.pelvis)));
  write(WAIST, waist, waistAt, J.waist);
  const chest = then(waist, lean(hold.chest));
  const chestAt = add(add(waistAt, turned(waist, sub(J.chest, J.waist))), [0, hold.breath, 0]);
  write(CHEST, chest, chestAt, J.chest);
  const neck = then(chest, lean([hold.head[0] * 0.5, hold.head[1] * 0.5, hold.head[2] * 0.5]));
  const neckAt = add(chestAt, turned(chest, sub(J.neck, J.chest)));
  write(NECK, neck, neckAt, J.neck);
  const head = then(neck, lean([hold.head[0] * 0.5, hold.head[1] * 0.5, hold.head[2] * 0.5]));
  const headAt = add(neckAt, turned(neck, sub(J.head, J.neck)));
  write(HEAD, head, headAt, J.head);
  write(TAIL, head, headAt, J.head);
  for (const side of [0, 1] as const) {
    const s = side ? -1 : 1;
    const b = armBones(side);
    const a = hold.arms[side];
    const arm = then(chest, turnZ(s * a.out), turnX(-a.flex), turnY(-s * a.turn));
    const shoulderAt = add(chestAt, turned(chest, sub(mirrored(J.shoulder, side), J.chest)));
    write(b.shoulder, halfway(chest, arm, false), shoulderAt, mirrored(J.shoulder, side));
    write(b.arm, arm, shoulderAt, mirrored(J.shoulder, side));
    const forearm = then(arm, turnX(-a.elbow));
    const elbowAt = add(shoulderAt, turned(arm, [0, -BODY.arm, 0]));
    write(b.elbow, halfway(arm, forearm), elbowAt, mirrored(J.elbow, side));
    write(b.forearm, forearm, elbowAt, mirrored(J.elbow, side));
    const wristAt = add(elbowAt, turned(forearm, [0, -BODY.forearm, 0]));
    const hand = then(forearm, turnX(-0.12));
    write(b.hand, hand, wristAt, mirrored(J.wrist, side));
    // His fingers fold towards his palm.
    write(b.fingers, then(hand, turnZ(-s * a.fist)), add(wristAt, turned(hand, sub(mirrored(J.knuckles, side), mirrored(J.wrist, side)))), mirrored(J.knuckles, side));
  }
  for (const side of [0, 1] as const) {
    const b = legBones(side);
    const f = feet[side];
    const hipAt = add(hips, turned(pelvis, sub(mirrored(J.hip, side), J.pelvis)));
    const ankle: V3 = [f.x, f.y, f.z];
    const line = sub(ankle, hipAt);
    const { thigh: t, shin: n } = BODY;
    const d = clamp(Math.hypot(...line), 0.25, t + n - 0.0005);
    const down = unit(line);
    // The knee bends between the ways his hips and his foot point.
    const ahead = unit(add([Math.sin(f.heading), 0, Math.cos(f.heading)], unit([pelvis[2][0], 0, pelvis[2][2]]), 1));
    const up: V3 = [-down[0], -down[1], -down[2]];
    const across = unit(cross(up, ahead));
    const front = cross(across, up);
    const bent = Math.acos(clamp((t * t + d * d - n * n) / (2 * t * d), -1, 1));
    const thighWay = add([down[0] * Math.cos(bent), down[1] * Math.cos(bent), down[2] * Math.cos(bent)], front, Math.sin(bent));
    const kneeAt = add(hipAt, thighWay, t);
    const shinWay = unit(sub(add(hipAt, down, d), kneeAt));
    const bone = (way: V3): Turn => {
      const y: V3 = [-way[0], -way[1], -way[2]];
      return [across, y, cross(across, y)];
    };
    const thigh = bone(thighWay);
    const shin = bone(shinWay);
    write(b.hip, halfway(pelvis, thigh, false), hipAt, mirrored(J.hip, side));
    write(b.thigh, thigh, hipAt, mirrored(J.hip, side));
    write(b.knee, halfway(thigh, shin), kneeAt, mirrored(J.knee, side));
    write(b.shin, shin, kneeAt, mirrored(J.knee, side));
    const foot = then(turnX(-Math.atan(f.tilt)), turnY(f.heading), turnX(-f.slope));
    const ankleAt = add(hipAt, down, d);
    write(b.foot, foot, ankleAt, mirrored(J.ankle, side));
    write(b.toes, then(foot, turnX(-f.bend)), add(ankleAt, turned(foot, sub(J.ball, J.ankle))), mirrored(J.ball, side));
  }
}

/** Her hair, tied behind her head: where it is tied and where its end is, how fast that goes (m, in the world), and for how long it has hardly moved, s. */
export type Tail = { root: V3; end: V3; v: V3; calm: number };
/** How long it is, in her lengths. */
const TAIL_LENGTH = 0.185;
/** What slows it, shares a second: the air (it streams behind her as she runs), and itself. */
const TAIL_AIR = 0.9;
const TAIL_STIFF = 3.2;

/** Her hair after `dt` s, a weight on a string behind her head and her back; `bones` has her there already, and gets its bone. */
function swung(t: Tail | null, bones: Float32Array, dt: number, figure: Figure): Tail | null {
  if (figure !== 'woman') return null;
  const { size, joints: J } = BUILDS[figure];
  const long = TAIL_LENGTH * size;
  const axis = (bone: number, i: number): V3 => [bones[bone * 12 + i]! / size, bones[bone * 12 + 4 + i]! / size, bones[bone * 12 + 8 + i]! / size];
  const root = carried(bones, HEAD, J.tail);
  // Its end stays behind her head, and behind her back.
  const walls = ([[HEAD, [0, 1.6, -0.098]], [CHEST, [0, 1.48, -0.092]]] as const).map(([bone, p]) => {
    const [x, y, z] = axis(bone, 2);
    const out: V3 = [-x, -y, -z];
    return { out, least: Math.min(0.9 * long, dot(sub(carried(bones, bone, p), root), out)) };
  });
  const kept = (way: V3): V3 => {
    let u = unit(way);
    u = [u[0] * long, u[1] * long, u[2] * long];
    for (const { out, least } of walls) {
      const d = dot(u, out);
      if (d >= least) continue;
      const along = unit(add(u, out, -d));
      const k = Math.sqrt(Math.max(0, long * long - least * least));
      u = add([along[0] * k, along[1] * k, along[2] * k], out, least);
    }
    return u;
  };
  let end = t?.end ?? root;
  let v: V3 = t?.v ?? [0, 0, 0];
  let calm = t?.calm ?? 1;
  // (Put somewhere else: it hangs.)
  if (!t || Math.hypot(...sub(root, t.root)) > 0.6) {
    end = add(root, kept([0, -1, 0]));
    v = [0, 0, 0];
  } else if (dt > 0) {
    const steps = Math.ceil(dt * 90);
    const h = dt / steps;
    const going = sub(root, t.root).map((d) => d / dt) as unknown as V3;
    for (let i = 1; i <= steps; i++) {
      const air = Math.exp(-TAIL_AIR * h);
      const own = Math.exp(-TAIL_STIFF * h);
      const free: V3 = [v[0] * air, (v[1] - 9.81 * h) * air, v[2] * air];
      v = add(going, sub(free, going), own);
      const at = add(t.root, going, i * h);
      const next = add(at, kept(sub(add(end, v, h), at)));
      v = [(next[0] - end[0]) / h, (next[1] - end[1]) / h, (next[2] - end[2]) / h];
      end = next;
    }
    calm = Math.hypot(...sub(v, going)) < 0.02 ? calm + dt : 0;
  }
  const down = unit(sub(end, root));
  const y: V3 = [-down[0], -down[1], -down[2]];
  const side = axis(HEAD, 0);
  const x = unit(add(side, y, -dot(side, y)));
  writeBone(bones, TAIL, [x, y, cross(x, y)], [root[0] / size, root[1] / size, root[2] / size], J.tail, size);
  return { root, end, v, calm };
}

// ------------------------------------------------------------------------------------------ how he moves

type Foot = FootAt & {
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

/** Lengths and speeds in shares of his or her size (`BUILDS`), but for `tail` and what `bones` gives. */
export type Walker = {
  figure: Figure;
  /** Where in his stride he is: 0 his left heel comes down, 0.5 his right. */
  phase: number;
  moving: boolean;
  /** The speed his steps are made for, m/s: his own, caught up with in a tenth of a second. */
  pace: number;
  feet: [Foot, Foot];
  /** What carries him, how high: the ground, on steps the line they follow; and his own height over it, a jump of it evened out. */
  under: number;
  level: number;
  /** In the air, 0 to 1; on the way up (1 as he leaves the ground) or down (-1), and how far apart his legs are then, 0 to 1, his `lead` foot ahead. */
  air: number;
  rising: number;
  apart: number;
  lead: 0 | 1;
  /** Crouched, 0 to 1. */
  low: number;
  grounded: boolean;
  /** His knees taking a landing: how far down, m, and how fast. */
  dip: number;
  dipping: number;
  /** His hips lowered for his feet to reach the ground, m: no faster than his knees would bend, and up again gently. */
  sink: number;
  /** Leaning into what he does: forward, aside. */
  forward: number;
  aside: number;
  /** His speed ahead and his facing the last time, and the time, s. */
  ahead: number;
  facing: number;
  time: number;
  /** Her hair. */
  tail: Tail | null;
  /** Nothing of him moves but his breath. */
  atRest: boolean;
  bones: Float32Array;
};

/** Standing, his feet are this far to each side, turned out this much, his hips this high. */
const APART = 0.105;
const OUT = 9 * RAD;
const STAND = LEG - 0.002;
/** Crouched, his hips are this high. */
const DUCKED = 0.56;
/** Standing, a foot steps to where it belongs when this far from it (m, radians), in this long (s). */
const STRAY = 0.055;
const STRAY_TURN = 24 * RAD;
const STEP_TIME = 0.21;
/** A foot on the ground slides along rather than trail further than this from its usual place, m. */
const TRAIL = 0.24;
/** The middle of the sole, ahead of the ankle. */
const MIDDLE = (BODY.toe - BODY.heel) / 2;
/** The longest stride on steps: two treads a step. */
const STAIR_STRIDE = 4 * PLATFORM.tread;

/** A place over sloping ground, `ahead` along it towards the viewer and `up` off it: how high, how far along z. */
function overSlope(tilt: number, ahead: number, up: number): { y: number; z: number } {
  const n = Math.hypot(1, tilt);
  return { y: (tilt * ahead + up) / n, z: (ahead - tilt * up) / n };
}

/** He steps down no further than this, m: past the edge of what he stands on, his foot stays on it. */
const DROP = 0.5;
/**
 * Where a foot goes down near (x, z), its sole's middle `middle` ahead along z: the ground's height under its ankle, and
 * its slope. `whole`: on steps, all of it on one tread.
 */
function putDown(g: Ground, m: Mover, x: number, z: number, middle: number, reach: number, whole = true) {
  const at = (px: number, pz: number) => (whole ? footingAt(g, px, pz, middle, reach) : { x: px, y: surfaceAt(g, px, pz + middle, reach), z: pz });
  let p = at(x, z);
  for (let k = 0.1; p.y < m.y - DROP && k < 1.05; k += 0.1) p = at(mix(x, m.x, k), mix(z, m.z - middle, k));
  const tilt = slopeAt(g, p.x, p.z + middle, reach);
  return { x: p.x, y: p.y - tilt * middle, z: p.z, tilt };
}

const ways = (heading: number) => ({ fx: Math.sin(heading), fz: Math.cos(heading), lx: Math.cos(heading), lz: -Math.sin(heading) });

/** Where a foot belongs when he stands still, and the ground there. */
function home(m: Mover, g: Ground, side: 0 | 1) {
  const s = side ? -1 : 1;
  const w = ways(m.facing);
  const stagger = s * 0.018;
  return { ...putDown(g, m, m.x + w.lx * s * APART + w.fx * stagger, m.z + w.lz * s * APART + w.fz * stagger, 0, m.y + 0.3, false), heading: m.facing + s * OUT };
}

/** Where he or she is, in shares of their size. */
const moverFor = (m: Mover, size: number): Mover => (size === 1 ? m : { ...m, x: m.x / size, y: m.y / size, z: m.z / size, vx: m.vx / size, vy: m.vy / size, vz: m.vz / size, landed: m.landed / size });

/** Him, or her, standing where `at` is. */
export function walkerAt(at: Mover, ground: Ground, figure: Figure = 'man'): Walker {
  const { size } = BUILDS[figure];
  const m = moverFor(at, size);
  const g = groundFor(ground, size);
  const foot = (side: 0 | 1): Foot => {
    const h = home(m, g, side);
    const { y, tilt } = h;
    const over = overSlope(tilt, 0, BODY.ankle);
    return { x: h.x, y: y + over.y, z: h.z + over.z, heading: h.heading, slope: 0, bend: 0, tilt, planted: true, px: h.x, py: y, pz: h.z, pt: tilt, u: 0, ox: 0, oy: 0, oz: 0, os: 0, oh: 0, ot: 0, from: y, fz: h.z, step: -1, start: null };
  };
  const w: Walker = { figure, phase: 0, moving: false, pace: 0, feet: [foot(0), foot(1)], under: m.y, level: m.y, air: 0, rising: 0, apart: 0, lead: 0, low: m.crouched ? 1 : 0, grounded: true, dip: 0, dipping: 0, sink: 0, forward: 0, aside: 0, ahead: 0, facing: m.facing, time: 0, tail: null, atRest: true, bones: new Float32Array(BONES * 12) };
  bonesAt(w.bones, { ...m, y: m.y }, holdOf(w, m, gaitOf(0), 0, true), w.feet, figure);
  w.tail = swung(null, w.bones, 0, figure);
  return w;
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
function stride(f: Foot, side: 0 | 1, w: Walker, m: Mover, g: Ground, gait: Gait, gone: number, dt: number): Foot {
  const s = side ? -1 : 1;
  const way = ways(m.facing);
  // Feet come down nearly in line, more so running.
  const line = s * mix(mix(APART, 0.055, Math.min(1, gait.full)), 0.03, gait.run);
  const t = (w.phase + side * 0.5) % 1;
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
function rest(f: Foot, side: 0 | 1, m: Mover, g: Ground, dt: number, other: boolean): Foot {
  const h = home(m, g, side);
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

/** How he holds himself: standing, walking, running, dropping, each as much as he does it. */
function holdOf(w: Walker, m: Mover, gait: Gait, speed: number, still: boolean): Hold {
  const { hips, clear } = BUILDS[w.figure];
  const going = between(0.05, 0.6, speed);
  const { run } = gait;
  // Sprinting, he leans further into it, his arms swinging wider.
  const sprint = between(4.2, 6, speed);
  const full = Math.min(1.08, gait.full);
  const p = w.phase * TAU;
  // Walking, the hips are highest over the standing leg; running, lowest.
  const bob = mix(0.016 * full * full * Math.cos(2 * (p - 0.28 * TAU)), -0.04 * Math.cos(2 * (p - 0.13 * TAU)), run);
  const height = mix(LEG - 0.005 - 0.016 * full * full, 0.905, run) + bob;
  const breathing = still ? 0 : Math.sin((w.time * TAU) / 4.2);
  const side = (a: number, at: number) => a * Math.cos(p - at * TAU);
  const arm = (s: 0 | 1): Arm => {
    // Each arm with the other side's leg.
    const c = Math.cos(p + s * Math.PI);
    const late = Math.cos(p + s * Math.PI - 0.07 * TAU);
    const walking = { flex: (-5 - 18 * c * full) * RAD, out: (7 + clear) * RAD, turn: 14 * RAD, elbow: (19 - 9 * late * full) * RAD, fist: 26 * RAD };
    const running = { flex: (-14 - (36 + 12 * sprint) * c) * RAD, out: (12 - 3 * c) * RAD, turn: (24 - 12 * c) * RAD, elbow: (92 - 14 * late) * RAD, fist: 98 * RAD };
    const standing = { flex: -2 * RAD, out: (6 + clear + 0.5 * breathing) * RAD, turn: 12 * RAD, elbow: 13 * RAD, fist: 20 * RAD };
    // In the air: thrown up ahead of him as he leaves the ground, one ahead and one behind if he ran; then out to the sides.
    const other = s === w.lead ? -1 : 1;
    const leaping = { flex: mix(62, 22 + 48 * other, w.apart) * RAD, out: 16 * RAD, turn: 14 * RAD, elbow: mix(48, 72, w.apart) * RAD, fist: 60 * RAD };
    const dropping = { flex: mix(14, 14 + 18 * other, w.apart) * RAD, out: 38 * RAD, turn: 10 * RAD, elbow: 42 * RAD, fist: 8 * RAD };
    // Crouched: ahead of his knees, swinging hardly.
    const ducked = { flex: (34 - 7 * c * full * going) * RAD, out: 13 * RAD, turn: 26 * RAD, elbow: 68 * RAD, fist: 34 * RAD };
    const up = ease(w.rising);
    const at = (k: keyof Arm) => mix(mix(mix(standing[k], mix(walking[k], running[k], run), going), ducked[k], w.low), mix(dropping[k], leaping[k], up), w.air);
    return { flex: at('flex'), out: at('out'), turn: at('turn'), elbow: at('elbow'), fist: at('fist') };
  };
  const ground = 1 - w.air;
  const turn = hips * going * ground * mix(5 * full, 8, run) * RAD * Math.cos(p);
  const drop = hips * going * ground * side(mix(3.5 * full, 4, run) * RAD, mix(0.2, 0.13, run));
  const chestTurn = going * ground * mix(9 * full, 19, run) * RAD * Math.cos(p);
  const forward = mix(1.5, mix(3, 12 + 6 * sprint, run), going) * RAD + w.forward;
  // Crouched, his hips behind his feet, his back over his knees, his head up.
  const low = w.low * ground;
  return {
    aside: going * ground * side(mix(0.02 * full, 0.008, run), mix(0.3, 0.14, run)),
    up: mix(mix(mix(STAND, height, going), mix(DUCKED, DUCKED + 0.05, going) + bob * 0.6 * going, low), LEG - 0.075 - 0.03 * (1 - Math.abs(w.rising)), w.air) + w.dip * (1 - 0.6 * low),
    behind: 0.1 * low,
    pelvis: [forward * 0.35 - w.dip * 0.55 + 20 * RAD * low, -turn, drop + w.aside * 0.6],
    waist: [forward * 0.35 - w.dip * 0.65 + 18 * RAD * low, chestTurn * 0.5, -drop * 0.7],
    chest: [forward * 0.3 - w.dip * 0.3 + 12 * RAD * low, chestTurn * 0.5, -drop * 0.4 + w.aside * 0.4],
    head: [-forward * 0.75 + w.dip - 42 * RAD * low, turn - chestTurn, -w.aside * 0.8 - drop * 0.1],
    arms: [arm(0), arm(1)],
    breath: going < 1 ? 0.0035 * breathing * (1 - going) * ground : 0,
  };
}

/** Him, or her, after `dt` s of the moves that brought them to `at`; `still`: no breathing (reduced motion). */
export function walked(w: Walker, at: Mover, ground: Ground, dt: number, still = false): Walker {
  const { size } = BUILDS[w.figure];
  const m = moverFor(at, size);
  const g = groundFor(ground, size);
  const speed = m.grounded ? Math.hypot(m.vx, m.vz) : 0;
  const pace = m.grounded ? w.pace + (speed - w.pace) * (1 - Math.exp(-dt / 0.09)) : w.pace;
  const gait = gaitOf(pace, atSteps(g, m.x, m.z, m.vz) ? STAIR_STRIDE / size : Infinity);
  // As many of those steps as take him where he goes.
  gait.period = clamp(gait.stride / Math.max(0.05, speed), 0.45, 2.2);
  const moving = m.grounded && speed > (w.moving ? 0.07 : 0.12);
  let { phase, feet } = w;
  // Come down: his feet on the ground where they are.
  const landing = m.grounded && !w.grounded;
  if (landing)
    feet = feet.map((f): Foot => {
      const roll = rocker(f.slope);
      const p = ways(f.heading);
      const at = { x: f.x - p.fx * roll.ahead, z: f.z - p.fz * roll.ahead };
      return { ...f, planted: true, px: at.x, pz: at.z, py: surfaceAt(g, at.x, at.z, m.y + 0.2), pt: slopeAt(g, at.x, at.z, m.y + 0.2), step: -1, start: null };
    }) as [Foot, Foot];
  if (moving && !w.moving) {
    // Off with the foot further behind, the other taking his weight.
    const way = { x: m.vx / speed, z: m.vz / speed };
    const ahead = feet.map((f) => f.x * way.x + f.z * way.z);
    const first = ahead[0]! <= ahead[1]! ? 0 : 1;
    phase = (gait.duty + 0.001 + (first ? 0.5 : 0)) % 1;
  }
  // (His steps hardly go on while he still slides the way he came.)
  const facing = speed > 0 ? (m.vx * Math.sin(m.facing) + m.vz * Math.cos(m.facing)) / speed : 1;
  const gone = moving && w.moving ? (dt / gait.period) * clamp(facing * 1.5 + 0.4, 0.1, 1) : 0;
  phase = (phase + gone) % 1;

  const air = clamp(w.air + (m.grounded ? -9 : 11) * dt, 0, 1);
  const rising = m.grounded ? w.rising * Math.exp(-9 * dt) : w.rising + (clamp(m.vy / JUMP, -1, 1) - w.rising) * (1 - Math.exp(-(w.grounded ? 60 : 14) * dt));
  // (Off the ground, the foot ahead stays ahead.)
  const leaving = !m.grounded && w.grounded;
  const apart = m.grounded ? w.apart : leaving ? between(1.2, RUN * 0.85, Math.hypot(m.vx, m.vz)) : w.apart;
  const lead = leaving ? ((w.phase < 0.5 ? 1 : 0) as 0 | 1) : w.lead;
  const low = w.low + ((m.crouched ? 1 : 0) - w.low) * (1 - Math.exp(-13 * dt));
  // A spring, stopped as fast as it can without swinging.
  const dipping = (landing ? -m.landed * 0.85 : w.dipping) + (-100 * w.dip - 20 * w.dipping) * dt;
  const dip = clamp(w.dip + dipping * dt, -0.3, 0.01);
  const ahead = m.vx * Math.sin(m.facing) + m.vz * Math.cos(m.facing);
  const soon = 1 - Math.exp(-9 * dt);
  const push = dt > 0 ? (ahead - w.ahead) / dt : 0;
  const veer = dt > 0 ? (turnTo(w.facing, m.facing) / dt) * speed : 0;
  const forward = w.forward + (clamp(push * 0.011, -0.13, 0.17) - w.forward) * soon;
  const aside = w.aside + (clamp(-veer * 0.009, -0.16, 0.16) - w.aside) * soon;
  // Up and down a slope or steps with them; what is a step for him alone (a kerb, a tread taken from the side), eased.
  const under = m.grounded ? (stairLine(g, m.x, m.z) ?? m.y) : m.y;
  const rode = w.level + (Math.abs(under - w.under) < 0.06 ? under - w.under : 0);
  const level = m.grounded ? rode + (under - rode) * (1 - Math.exp(-13 * dt)) : m.y;
  const next: Walker = { ...w, phase, moving, pace, air, rising, apart, lead, low: low < 1e-3 ? 0 : low > 0.999 ? 1 : low, grounded: m.grounded, dip, dipping, forward, aside, ahead, facing: m.facing, under, level, time: w.time + dt };

  if (!m.grounded) {
    // Off the ground his legs are straight, his toes the last to leave it; at the top his knees come up, the more so if
    // he ran, one leg ahead and the other behind; down, they reach for the ground.
    const way = ways(m.facing);
    const top = 1 - rising * rising;
    next.feet = feet.map((f, i): Foot => {
      const s = i ? -1 : 1;
      const ahead = i === lead ? mix(0.06 + 0.06 * top, 0.3 + 0.1 * top, apart) : mix(-0.05, -0.36 - 0.06 * top, apart);
      const knee = i === lead ? mix(0.11 * top, 0.12 + 0.16 * top, apart) : mix(0.07 * top, 0.1 + 0.1 * top, apart);
      const slope = (i === lead ? mix(-30, -8, apart) : mix(-34, -58, apart)) * RAD * mix(0.75, 1.15, ease(rising));
      const to = { x: m.x + way.lx * s * 0.09 + way.fx * ahead, z: m.z + way.lz * s * 0.09 + way.fz * ahead, y: m.y + rocker(slope).up + knee, slope };
      const k = 1 - Math.exp(-16 * dt);
      // (He falls with it: its height is eased from his feet's, not from the ground's.)
      const y = m.y + mix(f.y - w.level, to.y - m.y, k);
      return { ...f, planted: false, x: mix(f.x, to.x, k), z: mix(f.z, to.z, k), y, slope: mix(f.slope, to.slope, k), bend: f.bend * (1 - k), tilt: f.tilt * (1 - k), heading: f.heading + turnTo(f.heading, m.facing + s * 4 * RAD) * k, step: -1, start: null };
    }) as [Foot, Foot];
  } else if (moving) next.feet = [stride(feet[0], 0, next, m, g, gait, gone, dt), stride(feet[1], 1, next, m, g, gait, gone, dt)];
  else {
    const down = (f: Foot) => f.step > 0.65 || (f.planted && f.step < 0);
    const left = rest(feet[0], 0, m, g, dt, down(feet[1]));
    next.feet = [left, rest(feet[1], 1, m, g, dt, down(left))];
  }

  // (In the air he keeps the lean he ran with.)
  const hold = holdOf(next, m, gait, pace, still);
  // No higher than his legs reach: a foot on the ground stays on it (one on a step below the other), and one on its way
  // down to a step takes him down with it, from the moment it leaves the ground.
  next.sink = m.grounded ? Math.max(w.sink * Math.exp(-7 * dt), w.sink - 0.9 * dt) : 0;
  if (m.grounded) {
    const way = ways(m.facing);
    const reach = BODY.thigh + BODY.shin - 0.004;
    // (It comes down on its heel.)
    const strike = rocker(mix(WALK_STANCE[0]![1], RUN_STANCE[0]![1], gait.run) * Math.min(1, gait.full) * RAD);
    let low = next.sink;
    next.feet.forEach((f, i) => {
      const s = i ? -1 : 1;
      const [hx, hz] = [way.lx * (s * BODY.hip + hold.aside) - way.fx * hold.behind, way.lz * (s * BODY.hip + hold.aside) - way.fz * hold.behind];
      const most = (x: number, y: number, z: number) => y + Math.sqrt(Math.max(0.04, reach * reach - (hx - x) ** 2 - (hz - z) ** 2)) - level;
      const t = (phase + i * 0.5) % 1;
      // (Leaving the ground, it comes off its toes a little early rather than pull him down: up a slope, up steps.)
      const early = moving ? 0.07 * (f.planted ? ease((t / gait.duty - 0.65) / 0.35) : 1 - ease(f.u / 0.35)) : 0;
      low = Math.max(low, hold.up - most(f.x - m.x, f.y, f.z - m.z) - early);
      if (!moving || f.planted || !g.solids.length) return;
      const left = (1 - t) * gait.period;
      const then = { x: m.x + m.vx * left, z: m.z + m.vz * left };
      const down = under - (stairLine(g, then.x, then.z) ?? surfaceAt(g, then.x, then.z, m.y + STEP));
      low = Math.max(low, (hold.up - most(f.px + way.fx * strike.ahead - then.x, f.py + strike.up + down, f.pz + way.fz * strike.ahead - then.z)) * ease(f.u));
    });
    next.sink = Math.min(low, w.sink + 1.8 * dt);
    hold.up -= next.sink;
  }
  next.bones = new Float32Array(BONES * 12);
  bonesAt(next.bones, { x: m.x, y: level, z: m.z, facing: m.facing }, hold, next.feet, w.figure);
  next.tail = swung(w.tail, next.bones, dt, w.figure);
  next.atRest = (next.tail?.calm ?? 1) > 0.15 && m.grounded && !moving && pace < 0.02 && air === 0 && Math.abs(dip) < 5e-4 && Math.abs(forward) < 2e-3 && Math.abs(aside) < 2e-3 && Math.abs(next.sink - w.sink) < 1e-5 && (next.low === 0 || next.low === 1) && Math.abs(level - m.y) < 1e-3 && next.feet.every((f) => f.planted && f.step < 0 && Math.abs(f.slope) < 0.01);
  return next;
}

/** A point of him standing straight, where a bone takes it. */
export function carried(bones: Float32Array, bone: number, p: V3): V3 {
  const o = bone * 12;
  const row = (r: number) => bones[o + r * 4]! * p[0] + bones[o + r * 4 + 1]! * p[1] + bones[o + r * 4 + 2]! * p[2] + bones[o + r * 4 + 3]!;
  return [row(0), row(1), row(2)];
}
