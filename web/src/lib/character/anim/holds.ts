// How a character holds himself as he goes about (docs/CHARACTER_PLAN.md): walking, running and sprinting, his trunk and arms
// as measured on people (the shoulders turn against the hips, each arm goes with the other side's leg, the elbows close as
// they run, the head stays level); crouched; in the air; standing at ease on one leg, then the other. Each is a `Hold`
// (rig/pose.ts), blended by lib/character/anim/body.ts. Angles in degrees here, radians out. Pure.
import { RAD, TAU, between, mix } from '../rig/math.ts';
import { EASY_ARM, STRAIGHT, mixArm, type Arm, type Bend, type Hold } from '../rig/pose.ts';
import { LEG, type Gait } from './feet.ts';

/** What of him is a person's own: how much their hips tip and turn at each step, in a man's; how much further out their arms hang. */
export type Manner = { hips: number; clear: number };
export const MANNERS: Record<string, Manner> = { man: { hips: 1, clear: 0 }, woman: { hips: 1.35, clear: 2.5 } };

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
    arms: ([0, 1] as const).map((s) => arm({ flex: 36 - (s ? -1 : 1) * 9 * c, out: 14, turn: 34, elbow: 74, roll: 30, wrist: 8, fist: 38, up: 3, ahead: 8 })) as [Arm, Arm],
  };
}

/** In the air: `rising` 1 as he leaves the ground, -1 falling; `apart`: he leapt running, his `lead` leg ahead; `fell`: how long he has been falling, s. */
export function airHold(rising: number, apart: number, lead: 0 | 1, fell: number, time: number): Hold {
  const up = between(-0.35, 0.75, rising);
  const top = 1 - rising * rising;
  // A long fall: his arms look for something to hold.
  const flail = between(0.45, 1, fell);
  const arms = ([0, 1] as const).map((s): Arm => {
    const other = s === lead ? -1 : 1;
    const leap = arm({ flex: mix(92, 26 + 50 * other, apart), out: mix(16, 20, apart), turn: 14, elbow: mix(34, 66, apart), roll: 20, wrist: -4, fist: 30, up: 10, ahead: 4 });
    const drop = arm({ flex: mix(20, 18 + 20 * other, apart), out: 46 + 14 * flail + 10 * flail * Math.sin(time * 9 + s * 2.4), turn: 8, elbow: 38, roll: 46, wrist: -10, fist: 12, up: 9, ahead: 0 });
    return mixArm(drop, leap, up);
  }) as [Arm, Arm];
  const lean = mix(7, 12, apart) * top + 5 * (1 - up) - 5 * up * (1 - apart);
  return { ...STRAIGHT, up: LEG - 0.075 - 0.035 * (1 - Math.abs(rising)), hips: deg(lean * 0.4, 0, 0), spine: deg(lean * 0.3, 0, 0), chest: deg(lean * 0.3, 0, 0), upper: deg(2, 0, 0), neck: deg(-lean * 0.3 + 5 * (1 - up), 0, 0), head: deg(-lean * 0.3 + 6 * (1 - up), 0, 0), arms };
}

/** Standing at ease: his weight `on` his left leg (1) or his right (-1), his hips out over it, his shoulders the other way. */
export function easyHold(on: number, manner: Manner): Hold {
  const k = manner.hips;
  const arms = ([0, 1] as const).map((s) => arm({ flex: s ? 1 : -2, out: 8 + manner.clear + (s ? -1 : 1) * on * 1.5, turn: 22, elbow: s ? 19 : 15, roll: 34, wrist: 7, fist: 27, up: -1, ahead: 3 })) as [Arm, Arm];
  return {
    ...STRAIGHT,
    aside: 0.036 * on * k,
    up: LEG - 0.004 - 0.007 * Math.abs(on),
    hips: deg(1.5, 5 * on, 4 * on * k),
    spine: deg(-1, -2 * on, -3 * on * k),
    chest: deg(1, -1 * on, -2 * on * k),
    upper: deg(2.5, -2 * on, -1.6 * on * k),
    neck: deg(1, 0, 1.6 * on),
    head: deg(-2, 0, 1 * on),
    arms,
  };
}
