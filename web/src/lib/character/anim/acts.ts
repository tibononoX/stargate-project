// How a character's acts look (docs/CHARACTER_PLAN.md; their rules: lib/character/acts.ts): keys along each act, a few
// moments of it, by where his hips, hands and feet are from the edge he climbs; between them he goes smoothly, and his
// limbs reach what they hold (rig/pose.ts). Heights come from the edge, so one set of keys does for any of them. A new act
// is a new list of keys. Pure.
import { PAST, REACH, type Act, type ActKind } from '../acts.ts';
import { RAD, add, clamp, ease, mix, scale, unit, type V3 } from '../rig/math.ts';
import { EASY_ARM, STRAIGHT, type Arm, type FootAt, type Grip, type Hold } from '../rig/pose.ts';
import { curve, rocker } from './feet.ts';

/**
 * One moment: `t`, its share of the act. Places are from the edge: `u` m past it, `v` m over the ground he left, `s` m to his
 * left. His hips (their joints' height), how far he leans forward in all and to his left, turns; each foot (its sole's
 * place under the ankle, its slope in degrees, toes up), each hand (its knuckles, and how much it holds, 0 to 1).
 */
type Key = { t: number; hips: [u: number, v: number, s?: number]; lean: number; roll?: number; yaw?: number; look?: number; feet: [FootKey, FootKey]; hands: [HandKey, HandKey] };
type FootKey = [u: number, v: number, s: number, slope: number];
type HandKey = [u: number, v: number, s: number, holds: number];

type Keys = (a: { high: number; rail: number; from: number; size: number }) => Key[];
const LEG = 0.948;

/** Up on something his hands reach: they push, a foot follows, he stands. Low things take a foot and hardly a hand. */
const up: Keys = ({ high: h, from, size: k }) => {
  const hands = ease((h - 0.35) / 0.25);
  const stand = LEG * k;
  const w = 0.23 * k;
  return [
    { t: 0, hips: [-from, stand], lean: 4, feet: [[-from, 0, 0.1, 0], [-from, 0, -0.1, 0]], hands: [[-from + 0.1, 0.8 * k, 0.28, 0], [-from + 0.1, 0.8 * k, -0.28, 0]] },
    { t: 0.17, hips: [-0.36, stand - 0.09], lean: 26, look: -10, feet: [[-0.38, 0, 0.1, 0], [-0.46, 0.02, -0.1, -24]], hands: [[0.07, h, w, hands], [0.07, h, -w, hands]] },
    { t: 0.4, hips: [-0.2, Math.max(stand * 0.96, h + 0.2 * k)], lean: 42, look: -16, feet: [[-0.2, mix(h, h * 0.62, hands), 0.12, -8], [-0.36, Math.max(0.03, h - 0.72), -0.1, -55]], hands: [[0.07, h, w, hands], [0.07, h, -w, hands]] },
    { t: 0.6, hips: [0.02, h + 0.5 * k], lean: 46, look: -12, feet: [[0.17, h, 0.1, 0], [-0.24, h - 0.3, -0.1, -62]], hands: [[0.09, h, w, hands], [0.09, h, -w, hands * 0.9]] },
    { t: 0.82, hips: [0.22, h + 0.79 * k], lean: 22, feet: [[0.19, h, 0.1, 0], [0.1, h + 0.13, -0.1, -18]], hands: [[0.3, h + 0.45, 0.3, hands * 0.15], [0.34, h + 0.5, -0.3, 0]] },
    { t: 1, hips: [PAST, h + stand], lean: 5, feet: [[PAST - 0.1, h, 0.1, -6], [PAST + 0.08, h, -0.1, 0]], hands: [[0.4, h + 0.8 * k, 0.28, 0], [0.4, h + 0.8 * k, -0.28, 0]] },
  ];
};

/** Up on something over his head's height or near it: a jump for the edge, a pull, then as above. */
const pull: Keys = ({ high: h, from, size: k }) => {
  const stand = LEG * k;
  const w = 0.24 * k;
  const hang = h - 1.06 * k;
  const wall = (v: number) => Math.max(0.02, v);
  return [
    { t: 0, hips: [-from, stand], lean: 4, feet: [[-from, 0, 0.1, 0], [-from, 0, -0.1, 0]], hands: [[-from, 0.8 * k, 0.28, 0], [-from, 0.8 * k, -0.28, 0]] },
    { t: 0.1, hips: [-0.42, stand - 0.2], lean: 30, look: 22, feet: [[-0.36, 0, 0.11, 0], [-0.44, 0, -0.11, -12]], hands: [[-0.75, 0.75 * k, 0.3, 0], [-0.75, 0.75 * k, -0.3, 0]] },
    { t: 0.22, hips: [-0.34, Math.max(hang, stand * 0.9) + 0.03], lean: 6, look: 30, feet: [[-0.28, wall(hang - 0.8 * k), 0.1, -50], [-0.36, wall(hang - 0.84 * k), -0.1, -55]], hands: [[0.03, h, w, 1], [0.03, h, -w, 1]] },
    { t: 0.34, hips: [-0.38, Math.max(hang, 0.62)], lean: -4, look: 26, feet: [[-0.13, wall(hang - 0.5 * k), 0.13, 28], [-0.13, wall(hang - 0.66 * k), -0.13, 24]], hands: [[0.03, h, w, 1], [0.03, h, -w, 1]] },
    { t: 0.5, hips: [-0.32, h - 0.6 * k], lean: 12, look: 8, feet: [[-0.12, wall(h - 1.06 * k), 0.13, 16], [-0.13, wall(h - 1.3 * k), -0.13, 10]], hands: [[0.04, h, w, 1], [0.04, h, -w, 1]] },
    { t: 0.66, hips: [-0.2, h + 0.08 * k], lean: 48, look: -14, feet: [[-0.13, h - 0.62 * k, 0.14, -6], [-0.26, h - 0.82 * k, -0.11, -50]], hands: [[0.08, h, w, 1], [0.08, h, -w, 1]] },
    { t: 0.8, hips: [0.02, h + 0.5 * k], lean: 48, look: -12, feet: [[0.17, h, 0.11, 0], [-0.24, h - 0.3, -0.1, -62]], hands: [[0.09, h, w, 1], [0.09, h, -w, 0.9]] },
    { t: 0.91, hips: [0.22, h + 0.79 * k], lean: 22, feet: [[0.19, h, 0.1, 0], [0.1, h + 0.13, -0.1, -18]], hands: [[0.3, h + 0.45, 0.3, 0.15], [0.34, h + 0.5, -0.3, 0]] },
    { t: 1, hips: [PAST, h + stand], lean: 5, feet: [[PAST - 0.1, h, 0.1, -6], [PAST + 0.08, h, -0.1, 0]], hands: [[0.4, h + 0.8 * k, 0.28, 0], [0.4, h + 0.8 * k, -0.28, 0]] },
  ];
};

/** Over a railing from outside: its bar in both hands, up on the edge outside it (where he can wait), one leg over, then the other. */
const over: Keys = ({ high: h, rail: r, from, size: k }) => {
  const stand = LEG * k;
  const bar = h + r;
  const w = 0.22 * k;
  const on = 0.05;
  return [
    { t: 0, hips: [-from, stand], lean: 4, feet: [[-from, 0, 0.1, 0], [-from, 0, -0.1, 0]], hands: [[-from, 0.8 * k, 0.28, 0], [-from, 0.8 * k, -0.28, 0]] },
    { t: 0.13, hips: [-0.4, stand + Math.max(0, bar - 2.0 * k) * 0.8], lean: 2, look: 16, feet: [[-0.36, Math.max(0, bar - 2.0 * k) * 0.8, 0.1, -10], [-0.42, Math.max(0, bar - 2.0 * k) * 0.8, -0.1, -14]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.28, hips: [-0.45, mix(stand, h + 0.5 * k, 0.6)], lean: 20, look: 4, feet: [[-0.1, h, 0.12, -12], [-0.4, 0.12 + h * 0.1, -0.1, -50]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.4, hips: [-0.36, h + 0.72 * k], lean: 20, feet: [[-0.1, h, 0.12, -14], [-0.16, h + 0.06, -0.11, -32]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.5, hips: [-0.31, h + 0.87 * k], lean: 13, feet: [[-0.1, h, 0.12, -14], [-0.1, h, -0.12, -14]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.63, hips: [-0.16, h + 0.97 * k, 0.06], lean: 34, roll: 12, yaw: -24, look: -14, feet: [[-0.1, h, 0.1, -26], [0.02, bar + 0.1, -0.34, -30]], hands: [[on, bar, w + 0.06, 1], [on, bar, -0.02, 1]] },
    { t: 0.75, hips: [0.06, h + 0.93 * k, 0.04], lean: 30, roll: 6, yaw: -38, look: -14, feet: [[-0.06, h + 0.1, 0.12, -56], [0.36, h, -0.2, 0]], hands: [[on, bar, w + 0.04, 1], [on, bar, -0.04, 0.9]] },
    { t: 0.87, hips: [0.26, h + 0.93 * k, -0.03], lean: 24, roll: -8, yaw: -26, feet: [[0.08, bar + 0.06, 0.3, -44], [0.4, h, -0.14, 0]], hands: [[on, bar, w, 1], [0.35, bar + 0.1, -0.3, 0]] },
    { t: 1, hips: [PAST + 0.1, h + stand], lean: 5, feet: [[PAST + 0.02, h, 0.1, -4], [PAST + 0.14, h, -0.1, 0]], hands: [[0.4, h + 0.8 * k, 0.28, 0], [0.4, h + 0.8 * k, -0.28, 0]] },
  ];
};

/** A railing vaulted from inside: a hand on it, both legs swung over beside it. */
const vault: Keys = ({ rail: r, from, size: k }) => {
  const stand = LEG * k;
  return [
    { t: 0, hips: [-from, stand], lean: 8, feet: [[-from + 0.1, 0, 0.1, 0], [-from - 0.15, 0.05, -0.1, -30]], hands: [[-from, 0.85 * k, 0.28, 0], [-from, 0.85 * k, -0.28, 0]] },
    { t: 0.24, hips: [-0.34, stand + 0.02], lean: 26, roll: -8, yaw: 12, look: -10, feet: [[-0.3, 0, 0.08, -32], [-0.3, 0.3, -0.16, -44]], hands: [[0, r, 0.2, 1], [-0.1, r + 0.35, -0.42, 0]] },
    { t: 0.52, hips: [0.02, r + 0.4 * k, -0.12], lean: 22, roll: -38, yaw: 26, feet: [[0.06, r + 0.2, -0.62, -24], [0.16, r + 0.3, -0.72, -24]], hands: [[0, r, 0.2, 1], [0.15, r + 0.8, -0.5, 0]] },
    { t: 0.78, hips: [0.36, r + 0.36 * k, -0.05], lean: 12, roll: -14, yaw: 12, feet: [[0.55, r - 0.18, -0.22, -18], [0.62, r - 0.1, -0.34, -20]], hands: [[0.02, r, 0.2, 0.8], [0.5, r + 0.7, -0.5, 0]] },
    { t: 1, hips: [0.6, 0.12 + stand * 0.97], lean: 8, feet: [[0.68, 0.16, 0.1, -16], [0.6, 0.13, -0.12, -22]], hands: [[0.5, r + 0.5, 0.5, 0], [0.6, r + 0.5, -0.5, 0]] },
  ];
};

const KEYS: Record<ActKind, (a: Act) => Keys> = { mantle: (a) => (a.top - a.base > REACH ? pull : up), over: () => over, vault: () => vault };

/** A hand on an edge or a bar: its fingers over it, its palm down, the elbow behind and out. */
const FREE: Arm = { ...EASY_ARM, flex: 24 * RAD, out: 20 * RAD, elbow: 42 * RAD, fist: 30 * RAD };

export type ActPose = { hold: Hold; feet: [FootAt, FootAt]; at: { x: number; y: number; z: number; facing: number }; holds: [boolean, boolean]; stands: [boolean, boolean] };

/** Him at a moment of an act (`size`: how long his legs are, in the average man's), in the world; what his hands and feet rest on then. */
export function actPose(a: Act, size: number): ActPose {
  const keys = KEYS[a.kind](a)({ high: a.top - a.base, rail: a.rail, from: a.from, size });
  const t = clamp(a.t / a.long, 0, 1);
  const read = (get: (k: Key) => number) => curve(keys.map((k) => [k.t, get(k)] as const), t);
  const n: V3 = [Math.sin(a.way), 0, Math.cos(a.way)];
  const l: V3 = [n[2], 0, -n[0]];
  /** Hand over hand along the edge: each in turn behind, then ahead. */
  const step = (side: 0 | 1, hand: boolean) => {
    if (!a.clings) return { by: 0, up: 0 };
    const reach = 0.3;
    const cycle = (((a.along / reach + (side ? 0.5 : 0) + (hand ? 0 : 0.25)) % 1) + 1) % 1;
    // (Half of it held, half on its way.)
    const held = cycle < 0.55;
    return { by: (held ? 0.5 - cycle / 0.55 : ease((cycle - 0.55) / 0.45) - 0.5) * reach * 0.5, up: held ? 0 : Math.sin((Math.PI * (cycle - 0.55)) / 0.45) * 0.05 };
  };
  const world = (u: number, v: number, s: number): V3 => add(add([a.x, a.base + v, a.z], n, u), l, s);
  const hips = world(read((k) => k.hips[0]), read((k) => k.hips[1]), read((k) => k.hips[2] ?? 0));
  const yaw = read((k) => k.yaw ?? 0) * RAD;
  const lean = read((k) => k.lean) * RAD;
  const roll = read((k) => k.roll ?? 0) * RAD;
  const look = read((k) => k.look ?? 0) * RAD;
  const next = keys.findIndex((k) => k.t >= t);
  const grips = ([0, 1] as const).map((side): Grip | null => {
    const held = clamp(read((k) => k.hands[side][3]), 0, 1);
    if (held < 0.01) return null;
    const by = step(side, true);
    // (Where it holds, it stays: no drift between two keys that say the same place.)
    const s = side ? -1 : 1;
    return { at: world(read((k) => k.hands[side][0]), read((k) => k.hands[side][1]) + 0.012 + by.up, read((k) => k.hands[side][2]) + by.by), fingers: unit(add(scale(n, 1), [0, a.rail ? -0.55 : -0.12, 0])), palm: unit(add([0, -1, 0], n, a.rail ? -0.5 : 0)), elbow: unit(add(add(scale(n, -0.8), l, s * 0.75), [0, -0.35, 0])), share: held };
  }) as [Grip | null, Grip | null];
  const feet = ([0, 1] as const).map((side): FootAt => {
    const slope = read((k) => k.feet[side][3]) * RAD;
    const by = step(side, false);
    const [u, v, s] = [read((k) => k.feet[side][0]), read((k) => k.feet[side][1]), read((k) => k.feet[side][2]) + by.by];
    const r = rocker(slope);
    const at = world(u + r.ahead * size, v + r.up * size + by.up, s);
    const out = side ? -1 : 1;
    return { x: at[0] / size, y: at[1] / size, z: at[2] / size, heading: a.way + yaw * 0.6 + out * 8 * RAD, slope, bend: r.bend, tilt: 0, knee: unit(add(n, l, out * 0.45)) };
  }) as [FootAt, FootAt];
  const hold: Hold = {
    ...STRAIGHT,
    up: 0,
    hips: [lean * 0.34, 0, roll * 0.6],
    spine: [lean * 0.24, 0, roll * 0.15],
    chest: [lean * 0.22, 0, roll * 0.15],
    upper: [lean * 0.2, 0, roll * 0.1],
    neck: [-lean * 0.3 - look * 0.4, 0, -roll * 0.3],
    head: [-lean * 0.3 - look * 0.6, 0, -roll * 0.4],
    arms: [{ ...FREE, fist: (grips[0]?.share ?? 0) > 0.5 ? (a.rail ? 70 : 8) * RAD : FREE.fist }, { ...FREE, fist: (grips[1]?.share ?? 0) > 0.5 ? (a.rail ? 70 : 8) * RAD : FREE.fist }],
    grips,
  };
  const rests = (get: (k: Key) => readonly number[]) => {
    const [p, q] = [keys[Math.max(0, next - 1)]!, keys[Math.max(0, next)]!].map(get) as [readonly number[], readonly number[]];
    return Math.abs(p[0]! - q[0]!) + Math.abs(p[1]! - q[1]!) < 0.05;
  };
  return {
    hold,
    feet,
    at: { x: hips[0], y: hips[1], z: hips[2], facing: a.way + yaw },
    holds: [0, 1].map((i) => (grips[i]?.share ?? 0) > 0.5) as [boolean, boolean],
    stands: [0, 1].map((i) => rests((k) => k.feet[i]!)) as [boolean, boolean],
  };
}

