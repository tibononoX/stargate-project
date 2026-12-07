// A character's weight (docs/CHARACTER_PLAN.md, "Muscles and balance"; the owner's request, 2026-12-07). His body has the weight of
// a person's, part by part, and only his feet move it: they press on the ground somewhere under his soles, and the ground
// pushes him from there. What the player asks (lib/character/moves.ts) is where he means to be; he gets there by leaning and by
// where he puts his feet, as a person does: a step lands where it catches his weight and sends it on at the speed he
// wants. Off the ground nothing pushes him. Lengths in shares of his size, a kilo of him at a time. Pure.
import { inWay, type Ground } from '../ground.ts';
import { clamp, type V3 } from '../rig/math.ts';
import type { Posed } from '../rig/pose.ts';
import { BONE } from '../rig/skeleton.ts';
import { BODY, ways, type Foot, type Gait } from './feet.ts';

/** On in the game; off, his body goes wherever the rules put it, as it did before (the development page's switch, to compare). */
export const BALANCE = { on: true };

const G = 9.81;
/** Each part of him: between which joints, how far along, its share of his weight (de Leva's measures). */
type Part = readonly [from: number, to: number, along: number, share: number];
const PARTS: readonly Part[] = [
  [BONE.hips, BONE.spine, 0.3, 0.14],
  [BONE.spine, BONE.upperChest, 0.6, 0.16],
  [BONE.upperChest, BONE.neck, 0.5, 0.2],
  [BONE.head, BONE.head, 0, 0.078],
  ...(['left', 'right'] as const).flatMap((s): Part[] => [
    [BONE[`${s}UpperLeg`], BONE[`${s}LowerLeg`], 0.43, 0.1],
    [BONE[`${s}LowerLeg`], BONE[`${s}Foot`], 0.43, 0.0465],
    [BONE[`${s}Foot`], BONE[`${s}Toes`], 0.5, 0.0145],
    [BONE[`${s}UpperArm`], BONE[`${s}LowerArm`], 0.44, 0.028],
    [BONE[`${s}LowerArm`], BONE[`${s}Hand`], 0.43, 0.016],
    [BONE[`${s}Hand`], BONE[`${s}Hand`], 0, 0.006],
  ]),
];
const ALL = PARTS.reduce((sum, p) => sum + p[3], 0);
/** The middle of his weight, m in the world. */
export function weightOf({ at }: Posed): V3 {
  let [x, y, z] = [0, 0, 0];
  for (const [a, b, t, share] of PARTS) {
    const [p, q, k] = [at[a]!, at[b]!, share / ALL];
    x += (p[0] * (1 - t) + q[0] * t) * k;
    y += (p[1] * (1 - t) + q[1] * t) * k;
    z += (p[2] * (1 - t) + q[2] * t) * k;
  }
  return [x, y, z];
}

/** His weight: where its middle is and how fast it goes; `helped`: how hard something besides his feet had to push him, m/s². */
export type Weight = { x: number; y: number; z: number; vx: number; vy: number; vz: number; helped: number };
/** Where he means to be, how fast and how that changes. */
export type Aim = { x: number; z: number; vx: number; vz: number; ax: number; az: number };
type Spot2 = readonly [x: number, z: number];

/** Where his soles can press: a heel as it comes down, the toes as it leaves, else all of it; its sides this far out, m. */
const WIDE = 0.035;
export function soles(feet: readonly Foot[]): Spot2[] {
  return feet.flatMap((f): Spot2[] => {
    if (!f.planted) return [];
    const w = ways(f.heading);
    const [from, to] = f.slope > 0.1 ? [-0.06, 0.03] : f.slope < -0.1 ? [BODY.ball - 0.03, BODY.toe - 0.02] : [-0.05, BODY.toe - 0.03];
    return [[f.on.x + w.fx * from, f.on.z + w.fz * from], [f.on.x + w.fx * to, f.on.z + w.fz * to]];
  });
}
const inside = (p: Spot2, a: Spot2, b: Spot2, c: Spot2) => {
  const side = (u: Spot2, v: Spot2) => (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
  const [x, y, z] = [side(a, b), side(b, c), side(c, a)];
  return (x >= 0 && y >= 0 && z >= 0) || (x <= 0 && y <= 0 && z <= 0);
};
/** The place nearest to `p` his soles can press, between his feet when both are down. */
export function pressedAt(p: Spot2, on: readonly Spot2[]): Spot2 {
  if (on.length === 4) for (const [i, j, k] of [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]] as const) if (inside(p, on[i]!, on[j]!, on[k]!)) return p;
  let best: Spot2 = p;
  let least = Infinity;
  for (let i = 0; i < on.length; i++)
    for (let j = i + 1; j < on.length; j++) {
      const [a, b] = [on[i]!, on[j]!];
      const [dx, dz] = [b[0] - a[0], b[1] - a[1]];
      const t = clamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (dx * dx + dz * dz || 1), 0, 1);
      const q: Spot2 = [a[0] + dx * t, a[1] + dz * t];
      const off = Math.hypot(p[0] - q[0], p[1] - q[1]);
      if (off < least) [best, least] = [q, off];
    }
  return least <= WIDE ? p : [best[0] + ((p[0] - best[0]) * WIDE) / least, best[1] + ((p[1] - best[1]) * WIDE) / least];
}

/** How he corrects himself, a second squared and a second: gently, as ankles do; his steps do the rest. */
const PULL = 16;
const EASE = 8;
/** One `dt` of his weight over his soles, the ground pushing up with `up` m/s² in all, `high` m under it. */
function pushed(w: Weight, aim: Aim, on: readonly Spot2[], up: number, high: number, dt: number) {
  if (on.length && up > 0.5) {
    const k = up / high;
    const want = [aim.ax + EASE * (aim.vx - w.vx) + PULL * (aim.x - w.x), aim.az + EASE * (aim.vz - w.vz) + PULL * (aim.z - w.z)] as const;
    const p = pressedAt([w.x - want[0] / k, w.z - want[1] / k], on);
    w.vx += (w.x - p[0]) * k * dt;
    w.vz += (w.z - p[1]) * k * dt;
  }
  w.x += w.vx * dt;
  w.z += w.vz * dt;
}
const onward = (a: Aim, t: number): Aim => ({ ...a, x: a.x + a.vx * t + (a.ax * t * t) / 2, z: a.z + a.vz * t + (a.az * t * t) / 2, vx: a.vx + a.ax * t, vz: a.vz + a.az * t });
/** Where what he means to do takes him `t` s from now: stopping, he stops. */
export function meant(a: Aim, t: number): Aim {
  const speed = Math.hypot(a.vx, a.vz);
  const slows = speed > 0.01 ? -(a.ax * a.vx + a.az * a.vz) / speed : 0;
  // (A turn back, he means to go on the other way; a stop ends there.)
  if (slows > 0.5 && speed / slows < t && Math.hypot(a.ax, a.az) < slows * 1.05) return { ...onward(a, speed / slows), vx: 0, vz: 0, ax: 0, az: 0 };
  return onward(a, Math.min(t, 0.5));
}

/**
 * What the player asks is a little more than a body can do: some of it is given him, `GIVEN` m/s² at most, once he is `SLACK` m from
 * where he should be; past `LEASH`, as much as it takes. On steps and by edges he is kept nearer: `uneven`.
 */
const GIVEN = 2.6;
const SLACK = 0.06;
const LEASH = 0.3;
const HELP = 60;
/** The longest step of time worked out at once, s. */
const TICK = 1 / 240;
/** His weight `dt` s later, his feet so; `up`: how hard the ground pushes up (m/s², 9.81 holds him), worked out from where his weight is and how fast it goes. */
export function weighed(was: Weight, aim: Aim, feet: readonly Foot[], up: (w: Weight, t: number) => number, floor: number, dt: number, uneven = false): Weight {
  const [given, leash] = uneven ? [4 * GIVEN, 0.09] : [GIVEN, LEASH];
  const w = { ...was, helped: 0 };
  const on = soles(feet);
  const n = Math.max(1, Math.ceil(dt / TICK));
  const h = dt / n;
  for (let i = 0; i < n; i++) {
    const push = on.length ? up(w, i * h) : 0;
    const now = onward(aim, (i + 1) * h - dt);
    pushed(w, now, on, push, Math.max(0.45, w.y - floor), h);
    w.vy += (push - G) * h;
    w.y += w.vy * h;
    const [ex, ez] = [now.x - w.x, now.z - w.z];
    const far = Math.hypot(ex, ez);
    if (far > SLACK) {
      const [gx, gz] = [PULL * ex + EASE * (now.vx - w.vx), PULL * ez + EASE * (now.vz - w.vz)];
      const k = (Math.min(1, (far - SLACK) / 0.06) * Math.min(given, Math.hypot(gx, gz))) / (Math.hypot(gx, gz) || 1);
      w.vx += gx * k * h;
      w.vz += gz * k * h;
      w.helped = Math.max(w.helped, Math.hypot(gx, gz) * k);
    }
    if (far > leash) {
      const k = ((far - leash) / far) * HELP;
      const ease = 2 * Math.sqrt(HELP) * Math.min(1, (far - leash) / 0.05);
      const [ax, az] = [ex * k + (now.vx - w.vx) * ease, ez * k + (now.vz - w.vz) * ease];
      w.vx += ax * h;
      w.vz += az * h;
      w.helped = Math.max(w.helped, Math.hypot(ax, az));
    }
  }
  return w;
}

/** His weight, kept out of what stands there (his mover keeps further off). */
const OFF_WALLS = 0.15;
export function outOfWalls(w: Weight, g: Ground, y: number, tall: number): Weight {
  let { x, z, vx, vz } = w;
  for (const b of g.blocks) {
    const nx = clamp(x, b.x0, b.x1);
    const nz = clamp(z, b.z0, b.z1);
    const off = Math.hypot(x - nx, z - nz);
    if (off >= OFF_WALLS || off < 1e-6 || !inWay(b, nz, y, tall)) continue;
    const [ux, uz] = [(x - nx) / off, (z - nz) / off];
    x = nx + ux * OFF_WALLS;
    z = nz + uz * OFF_WALLS;
    const into = Math.min(0, vx * ux + vz * uz);
    vx -= ux * into;
    vz -= uz * into;
  }
  return x === w.x && z === w.z ? w : { ...w, x, z, vx, vz };
}

/** How much wider than his way a foot comes down, from under his weight, m: walking, running. */
const BESIDE = [0.075, 0.035] as const;
/** A foot comes down no further from under his weight than this, m: behind it (further from standing, to push off), to its side. */
const BEHIND = 0.26;
const PUSHES_OFF = 0.42;
const ASIDE = 0.42;
/**
 * Where a foot should come down, `left` s from now, for the ground to send him on as he means to go: from where his weight
 * will be then, his other foot leaving the ground in `lifts` s. `reach`: how far ahead his leg goes, his hips so high. `facing`: his hips' way; `side`: 1 his left foot, -1 his right.
 */
export function catches(w: Weight, aim: Aim, feet: readonly Foot[], left: number, lifts: number, gait: Gait, quick: number, high: number, reach: number, facing: number, side: 1 | -1): Spot2 {
  const then = { ...w };
  const on = soles(feet);
  const n = Math.max(1, Math.min(8, Math.ceil(left / 0.03)));
  for (let i = 0; i < n; i++) {
    const t = ((i + 0.5) * left) / n;
    pushed(then, meant(aim, t), t < lifts ? on : [], G, high, left / n);
  }
  const step = gait.period / 2 / quick;
  const lasts = Math.max(0.1, Math.min(step, (gait.duty * gait.period) / quick));
  // (Running, the ground pushes harder, for less long.)
  const omega = Math.sqrt((G * Math.max(1, step / lasts)) / high);
  const [c, s] = [Math.cosh(omega * lasts), Math.sinh(omega * lasts)];
  const there = meant(aim, left);
  const after = meant(aim, left + lasts);
  const want = [after.vx + 2.2 * (there.x - then.x), after.vz + 2.2 * (there.z - then.z)] as const;
  const d = ways(facing);
  const speed = Math.hypot(after.vx, after.vz);
  // What presses goes from his heel to his toes meanwhile, the way he goes.
  const along = speed > 0.1 ? (after.vx * d.fx + after.vz * d.fz) / speed : 1;
  const roll = 0.2 * (1 - 0.55 * gait.run) * Math.min(1, speed / 1.2) * Math.max(0, along);
  const beside = BESIDE[0] + (BESIDE[1] - BESIDE[0]) * gait.run;
  const sways = beside * omega * Math.tanh((omega * lasts) / 2);
  const fromTo = (v0: number, v1: number) => (v0 * c - v1) / (omega * s);
  const ahead = clamp(fromTo(then.vx * d.fx + then.vz * d.fz - roll / lasts, want[0] * d.fx + want[1] * d.fz - roll / lasts), Math.hypot(w.vx, w.vz) < 0.5 ? -PUSHES_OFF : -BEHIND, reach - 0.04);
  // (His weight comes over this foot, then goes back to the other.)
  const aside = clamp(fromTo(then.vx * d.lx + then.vz * d.lz, want[0] * d.lx + want[1] * d.lz - side * sways), -ASIDE, ASIDE);
  const heel = roll > 0 ? 0.04 : -0.05;
  // (No further than his leg goes.)
  const k = Math.min(1, Math.max(reach, 0.5) / Math.hypot(ahead + heel, aside));
  let [x, z] = [then.x + (d.fx * (ahead + heel) + d.lx * aside) * k, then.z + (d.fz * (ahead + heel) + d.lz * aside) * k];
  // (On its own side of the foot he stands on.)
  const other = feet.find((f) => f.planted);
  if (other) {
    const apart = side * ((x - other.on.x) * d.lx + (z - other.on.z) * d.lz);
    const more = Math.max(0, (gait.run > 0.5 ? 0 : 0.07) - apart) * side;
    x += d.lx * more;
    z += d.lz * more;
  }
  return [x, z];
}

/** How hard the ground pushes up on one who runs, `s` through his foot's time on the ground (0 to 1), `rest` s of it left, to leave it at `leaves` m/s up. */
export const springs = (vy: number, leaves: number, s: number, rest: number, lasts: number) => {
  const pulse = Math.max(0.02, (1 + Math.cos(Math.PI * Math.min(1, s))) / 2);
  return clamp(((leaves - vy + G * rest) * (Math.PI / (2 * lasts)) * Math.sin(Math.PI * Math.min(1, s))) / pulse, 0, MOST);
};
/** The hardest his legs push, m/s². */
export const MOST = 5 * G;
export const GRAVITY = G;
