// How a character holds himself as he goes about (docs/CHARACTER_PLAN.md): walking, running and sprinting, his trunk and arms
// as measured on people (the shoulders turn against the hips, each arm goes with the other side's leg, the elbows close as
// they run, the head stays level); crouched; in the air; standing at ease on one leg, then the other. Each is a `Hold`
// (rig/pose.ts), blended by lib/character/anim/body.ts. Angles in degrees here, radians out. Pure.
import type { Figure } from '@stargate/shared';
import kept from '../../../defaults/style.ts';
import { saved } from '../../saved.ts';
import { RAD, TAU, between, mix } from '../rig/math.ts';
import { EASY_ARM, STRAIGHT, mixArm, type Arm, type Bend, type Hold } from '../rig/pose.ts';
import { BODY, LEG, type Gait } from './feet.ts';
import { TRAITS_DEFAULTS, type Traits } from './style.ts';

/**
 * What of him is a person's own: how much their hips tip and turn at each step; how much further out their arms hang; standing, how far apart their feet are (m, from their
 * middle), how much they tip their hips over one leg, and how short of straight their legs stay (m); `motion`: whose recordings they go by (motion.ts).
 */
export type Manner = { hips: number; clear: number; apart: number; ease: number; bent: number; motion: Figure };
/** How short of straight a knee bent so much keeps a leg, m. */
export const shortBy = (degrees: number) => (BODY.thigh + BODY.shin) * (1 - Math.cos((degrees * RAD) / 2));
/** How the man stands, as set by hand; and with what he is like (style.ts). */
type Stand = Pick<Manner, 'clear' | 'apart' | 'bent'>;
export const STAND_DEFAULTS: Stand = saved({ clear: 0, apart: 0.14, bent: shortBy(2) }, kept.stand);
export const stoodAs = (s: Stand, { width, weight }: Traits): Stand => ({ clear: s.clear + 8 * (width - 1), apart: s.apart * width, bent: s.bent + shortBy(12) * Math.max(0, weight) });
export const MANNERS: Record<string, Manner> = {
  // (The owner's request, 2026-12-08: he moved as a woman does. He has a man's recordings, and stands on both legs, straight.)
  man: { hips: 0.6, ...stoodAs(STAND_DEFAULTS, TRAITS_DEFAULTS), ease: 0.12, motion: 'man' },
  woman: { hips: 1.35, clear: 2.5, apart: 0.105, ease: 1.35, bent: 0.004, motion: 'woman' },
};

const deg = (...v: [number, number, number]): Bend => [v[0] * RAD, v[1] * RAD, v[2] * RAD];
const arm = (a: Partial<Record<keyof Arm, number>>): Arm => {
  const out = { ...EASY_ARM };
  for (const k of Object.keys(a) as (keyof Arm)[]) out[k] = a[k]! * RAD;
  return out;
};

/** Going at a pace: `phase` of his stride (0: his left heel comes down), `speed` m/s; `load`: how tired he is, 0 to 1. */
export function goingHold(phase: number, gait: Gait, speed: number, manner: Manner, load = 0): Hold {
  const p = phase * TAU;
  const { run } = gait;
  const sprint = between(4.4, 6, speed);
  const full = Math.min(1.1, gait.full);
  /** A wave of one stride, at its most at `at` of it; of one step. */
  const wave = (at: number) => Math.cos(p - at * TAU);
  const twice = (at: number) => Math.cos(2 * (p - at * TAU));
  // Walking, the hips are highest over the standing leg; running, lowest.
  const bob = mix(0.018 * full * full * twice(0.28), -0.043 * twice(0.13), run);
  const height = mix(LEG - 0.007 - 0.018 * full * full, 0.902 - 0.012 * sprint, run) + bob;
  const lean = mix(3.4 + 1.2 * full, mix(7.5, 15, sprint), run) + 3 * load * (1 - sprint);
  const nod = mix(1.1 * full * twice(0.04), 2.2 * twice(0.2), run);
  const turned = mix(5.2 * full, 7.5, run) * manner.hips * wave(0);
  const against = mix(7 * full, mix(13, 15, sprint), run) * wave(0.01);
  const drop = mix(3.8 * full, 4.2, run) * manner.hips * wave(mix(0.2, 0.13, run));
  // His weight goes over the standing leg, his shoulders with it.
  const over = mix(1.8 * full, 2.4, run) * wave(mix(0.3, 0.15, run));
  const arms = ([0, 1] as const).map((s): Arm => {
    const at = s * 0.5;
    // 1: as far back as it goes (his heel of that side down), -1 ahead.
    const c = wave(at);
    const late = wave(at + 0.07);
    const later = wave(at + 0.16);
    const walking = arm({ flex: -4 - 19 * c * full, out: 8 + manner.clear - 1.5 * c, turn: 20 - 8 * c * full, elbow: 20 - 11 * late * full, roll: 34 - 8 * c, wrist: 5 + 9 * later * full, fist: 27 + 5 * later, up: 0.5 - 1.2 * twice(0.28) * full, ahead: -4.5 * c * full });
    const jogging = arm({ flex: -13 - 35 * c, out: 15 - 4 * c, turn: 32 - 15 * c, elbow: 88 - 15 * late, roll: 14, wrist: 4 + 7 * later, fist: 66, up: 2 + 2.5 * twice(0.16), ahead: -7.5 * c });
    const racing = arm({ flex: -8 - 55 * c, out: 13 - 3 * c, turn: 22 - 12 * c, elbow: 90 - 20 * late, roll: 4, wrist: 2 + 8 * later, fist: 34, up: 3 + 3 * twice(0.16), ahead: -9 * c });
    return mixArm(walking, mixArm(jogging, racing, sprint), run);
  }) as [Arm, Arm];
  return {
    ...STRAIGHT,
    aside: mix(0.021 * full, 0.009, run) * wave(mix(0.3, 0.14, run)),
    up: height,
    ahead: 0,
    hips: deg(lean * 0.3 + nod * 0.4, -turned, drop),
    spine: deg(lean * 0.26 + nod * 0.3, turned * 0.6 + against * 0.25, -drop * 0.6 - over * 0.4),
    chest: deg(lean * 0.24 + nod * 0.3, turned * 0.4 + against * 0.4, -drop * 0.3 - over * 0.4),
    upper: deg(lean * 0.2 + 1, against * 0.35, -drop * 0.1 - over * 0.2),
    neck: deg(-lean * 0.42 - nod * 0.4, -against * 0.5, over * 0.5),
    head: deg(-lean * 0.4 - nod * 0.5, -against * 0.5, over * 0.5),
    arms,
  };
}

/** Crouched, his hips this high. */
export const DUCKED = 0.55;
/** Crouched: his hips behind his feet, his back over his knees, his head up; `going`: 0 waiting, 1 on his way. */
export function crouchedHold(phase: number, going: number, full: number): Hold {
  const c = Math.cos(phase * TAU) * full * going;
  const bob = 0.014 * Math.cos(2 * (phase * TAU - 1.7)) * going;
  return {
    ...STRAIGHT,
    up: mix(DUCKED, DUCKED + 0.055, going) + bob,
    ahead: -0.1,
    hips: deg(21, -5 * c, 2 * c),
    spine: deg(13, 4 * c, -1 * c),
    chest: deg(11, 5 * c, -1 * c),
    upper: deg(8, 3 * c, 0),
    neck: deg(-20, -3 * c, 0),
    head: deg(-24, -4 * c, 0),
    arms: ([0, 1] as const).map((s) => arm({ flex: 60 - (s ? -1 : 1) * 10 * c, out: 17, turn: 30, elbow: 92 + (s ? -1 : 1) * 5 * c, roll: 24, wrist: 6, fist: 42, up: 4, ahead: 8 })) as [Arm, Arm],
  };
}

/** In the air, how much of it is leaving the ground, the top, and coming down (one in all): `rising` 1 as he leaves it, -1 falling. */
export const shares = (rising: number) => {
  const [up, down] = [between(0.4, 0.97, rising), between(0.05, 0.7, -rising)];
  return [up, 1 - up - down, down] as const;
};
type Three = readonly [number, number, number];
const of = (k: Three, v: Three) => k[0] * v[0] + k[1] * v[1] + k[2] * v[2];

/** In the air: his legs straight as he leaves the ground, his arms thrown up; his arms out on the way down. `apart`: he leapt running, his `lead` leg ahead; `fell`: how long he has been falling, s. */
export function airHold(rising: number, apart: number, lead: 0 | 1, fell: number, time: number): Hold {
  const k = shares(rising);
  // A long fall: his arms look for something to hold.
  const flail = between(0.5, 1.1, fell);
  const arms = ([0, 1] as const).map((s): Arm => {
    const other = s === lead ? -1 : 1;
    const jump = arm({ flex: of(k, [112, 30, 18]) + (s ? 5 : -5), out: of(k, [16, 40, 50]), turn: of(k, [6, -8, -20]), elbow: of(k, [40, 62, 42]), roll: of(k, [10, 24, 44]), wrist: of(k, [-6, 2, -8]), fist: of(k, [22, 34, 16]), up: of(k, [12, 5, 8]), ahead: of(k, [6, 3, 0]) });
    const leap = arm({ flex: of(k, [26 + 56 * other, 22 + 46 * other, 22 + 18 * other]), out: of(k, [16, 26, 46]), turn: of(k, [16, 8, -14]), elbow: of(k, [72, 64, 48]), roll: of(k, [14, 22, 40]), wrist: of(k, [0, 0, -8]), fist: of(k, [40, 34, 18]), up: of(k, [6, 5, 8]), ahead: 8 * other * (1 - k[2]) });
    const own = mixArm(jump, leap, apart);
    return { ...own, out: own.out + flail * (22 + 12 * Math.sin(time * 9 + s * 2.4)) * RAD, flex: own.flex + flail * 16 * Math.cos(time * 9 + s * 2.4) * RAD };
  }) as [Arm, Arm];
  const lean = mix(of(k, [-3, 9, 11]), of(k, [9, 12, 9]), apart);
  const twist = apart * (lead ? -1 : 1) * of(k, [9, 7, 2]);
  return { ...STRAIGHT, up: mix(of(k, [1.02, 0.935, 0.952]), of(k, [1, 0.94, 0.945]), apart), hips: deg(lean * 0.4, -twist * 0.6, 0), spine: deg(lean * 0.3, twist * 0.8, 0), chest: deg(lean * 0.3, twist * 0.6, 0), upper: deg(2, twist * 0.2, 0), neck: deg(-lean * 0.35 + of(k, [-6, 2, 9]), -twist * 0.5, 0), head: deg(-lean * 0.35 + of(k, [-8, 2, 11]), -twist * 0.5, 0), arms };
}
/** A foot then, the one ahead or the other: how far ahead of his hips, how much higher than the ground he left, m; its sole's slope, degrees. */
export function airFoot(rising: number, apart: number, leads: boolean): { ahead: number; up: number; slope: number } {
  const k = shares(rising);
  const one = (jump: Three, leap: Three) => mix(of(k, jump), of(k, leap), apart);
  return leads
    ? { ahead: one([-0.02, 0.06, 0.08], [0.3, 0.42, 0.32]), up: one([0, 0.14, 0.01], [0.24, 0.25, 0.02]), slope: one([-56, -24, -16], [-18, -6, 4]) }
    : { ahead: one([-0.06, -0.2, -0.03], [-0.42, -0.4, -0.2]), up: one([0, 0.07, 0.02], [0.02, 0.17, 0.17]), slope: one([-60, -42, -26], [-64, -62, -46]) };
}

/** Standing at ease: his weight `on` his left leg (1) or his right (-1), his hips out over it, his shoulders the other way. */
export function easyHold(on: number, manner: Manner): Hold {
  const k = manner.ease;
  // (The man's as high as his legs reach from where his feet are: body.ts lowers them by as much as it takes.)
  const eased = manner.motion === 'man' ? 0 : Math.min(0.007, manner.bent * 1.75) * Math.abs(on);
  const arms = ([0, 1] as const).map((s) => arm({ flex: s ? 1 : -2, out: 8 + manner.clear + (s ? -1 : 1) * on * 1.5, turn: 22, elbow: s ? 19 : 15, roll: 34, wrist: 7, fist: 27, up: -1, ahead: 3 })) as [Arm, Arm];
  return {
    ...STRAIGHT,
    aside: 0.036 * on * k,
    up: LEG - manner.bent - eased,
    hips: deg(1.5, 5 * on * Math.min(1, k), manner.motion === 'man' ? 0 : 4 * on * k),
    spine: deg(-1, -2 * on, -3 * on * k),
    chest: deg(1, -1 * on, -2 * on * k),
    upper: deg(2.5, -2 * on, -1.6 * on * k),
    neck: deg(1, 0, 1.6 * on),
    head: deg(-2, 0, 1 * on),
    arms,
  };
}
