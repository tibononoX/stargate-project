// How a character's acts look (docs/CHARACTER_PLAN.md; their rules: lib/character/acts.ts): keys along each act, a few
// moments of it, by where his hips, hands and feet are from the edge he climbs; between them he goes smoothly, and his
// limbs reach what they hold (rig/pose.ts). Heights come from the edge, so one set of keys does for any of them. A new act
// is a new list of keys. Pure.
import { PAST, REACH, STEPS_UP, type Act, type ActKind } from '../acts.ts';
import { LEVEL } from '../ground.ts';
import { RAD, add, clamp, ease, mix, scale, sub, unit, type V3 } from '../rig/math.ts';
import type { Model } from '../rig/model.ts';
import { EASY_ARM, STRAIGHT, posed, type Arm, type FootAt, type Grip, type Hold } from '../rig/pose.ts';
import { sided } from '../rig/skeleton.ts';
import { curve, rocker } from './feet.ts';

/**
 * One moment: `t`, its share of the act. Places are from the edge: `u` m past it, `v` m over the ground he left, `s` m to his
 * left. His hips (their joints' height), how far he leans forward in all and to his left, turns; each foot (its sole's
 * place under the ankle, its slope in degrees, toes up), each hand (its knuckles, and how much it holds, 0 to 1), and how
 * an arm that holds nothing is (degrees: ahead, out, its elbow).
 */
type Key = { t: number; hips: [u: number, v: number, s?: number]; lean: number; roll?: number; yaw?: number; look?: number; feet: [FootKey, FootKey]; hands: [HandKey, HandKey]; arms?: [ArmKey, ArmKey] };
type FootKey = [u: number, v: number, s: number, slope: number];
type HandKey = [u: number, v: number, s: number, holds: number];
type ArmKey = [ahead: number, out: number, elbow: number];
/** At his sides. */
const EASE: ArmKey = [6, 11, 24];

type Keys = (a: { high: number; rail: number; from: number; size: number }) => Key[];
const LEG = 0.948;

/** As he is before it, `from` m from the edge; as he ends, standing past it, the left foot where it came down. */
const before = (from: number, k: number): Key => ({ t: 0, hips: [-from, LEG * k], lean: 4, feet: [[-from, 0, 0.1, 0], [-from, 0, -0.1, 0]], hands: [[-from + 0.1, 0.8 * k, 0.28, 0], [-from + 0.1, 0.8 * k, -0.28, 0]] });
const ONTO = PAST - 0.12;
const after = (h: number, k: number, aside: number): Key => ({ t: 1, hips: [PAST, h + LEG * k], lean: 5, feet: [[ONTO, h, aside, 0], [PAST + 0.08, h, -0.1, 0]], hands: [[0.4, h + 0.8 * k, 0.28, 0], [0.4, h + 0.8 * k, -0.28, 0]] });

/** Knee-high: one long step up, his weight over that foot, the other after it. */
const stepUp: Keys = ({ high: h, from, size: k }) => {
  const free: [HandKey, HandKey] = [[-0.1, 0.9 * k, 0.28, 0], [-0.1, 0.9 * k, -0.28, 0]];
  const against: [ArmKey, ArmKey] = [[-14, 20, 22], [34, 14, 44]];
  return [
    before(from, k),
    { t: 0.24, hips: [-from * 0.82, LEG * k - 0.02], lean: 10, look: -14, feet: [[-from * 0.6, h * 0.75 + 0.08, 0.1, -22], [-from, 0, -0.1, -4]], hands: free, arms: [[-8, 18, 22], [22, 13, 36]] },
    { t: 0.42, hips: [-from * 0.55, LEG * k], lean: 20, look: -14, feet: [[ONTO, h, 0.1, 0], [-from, 0, -0.1, -22]], hands: free, arms: against },
    { t: 0.62, hips: [0.02, h + mix(0.8, 0.66, h) * k], lean: 27, look: -8, feet: [[ONTO, h, 0.1, 0], [-from + 0.04, 0.08, -0.1, -58]], hands: free, arms: [[6, 18, 26], [30, 14, 40]] },
    { t: 0.82, hips: [0.24, h + 0.86 * k], lean: 16, feet: [[ONTO, h, 0.1, 0], [0, h + 0.13, -0.1, -40]], hands: free, arms: [[20, 13, 30], [2, 14, 24]] },
    after(h, k, 0.1),
  ];
};

/**
 * From his arms straight on the edge, his legs hanging, to standing on it, at these moments: a leg swung up beside him, his
 * weight over that foot, then his hands let go.
 */
const onto = ([press, swing, foot, rise, steps]: [number, number, number, number, number], h: number, k: number): Key[] => {
  const w = 0.24 * k;
  const held: [HandKey, HandKey] = [[0.06, h, w, 1], [0.06, h, -w, 1]];
  const hang = (by: number) => Math.max(0.03, h - by * k);
  return [
    { t: press, hips: [-0.23, h + 0.08 * k], lean: 30, look: -14, feet: [[-0.36, hang(0.68), 0.1, -56], [-0.42, hang(0.7), -0.1, -60]], hands: held },
    { t: swing, hips: [-0.2, h + 0.13 * k, -0.05], lean: 46, roll: 12, look: -16, feet: [[-0.1, h + 0.07, 0.42, -22], [-0.44, hang(0.6), -0.12, -62]], hands: held },
    { t: foot, hips: [-0.15, h + 0.2 * k, -0.02], lean: 60, roll: 6, look: -16, feet: [[ONTO, h, 0.17, 0], [-0.4, hang(0.48), -0.11, -62]], hands: held },
    { t: mix(foot, rise, 0.5), hips: [-0.11, h + 0.28 * k], lean: 64, look: -14, feet: [[ONTO, h, 0.17, 0], [-0.34, hang(0.34), -0.1, -64]], hands: [[0.06, h, w, 0.75], [0.06, h, -w, 0.6]], arms: [[46, 14, 20], [46, 14, 20]] },
    { t: rise, hips: [0.04, h + 0.5 * k], lean: 54, look: -10, feet: [[ONTO, h, 0.17, 0], [-0.24, h - 0.14, -0.1, -66]], hands: [[0.12, h + 0.04, w, 0], [0.16, h + 0.1, -w, 0]], arms: [[44, 16, 26], [40, 16, 30]] },
    { t: steps, hips: [0.23, h + 0.8 * k], lean: 26, feet: [[ONTO, h, 0.17, 0], [0.08, h + 0.13, -0.1, -30]], hands: [[0.3, h + 0.45, 0.3, 0], [0.34, h + 0.5, -0.3, 0]] },
    after(h, k, 0.17),
  ];
};

/** Up on something his hands reach: on them, a dip, a spring, his arms straight; then as above. */
const up: Keys = (a) => {
  const { high: h, from, size: k } = a;
  if (h < STEPS_UP) return stepUp(a);
  const stand = LEG * k;
  const held: [HandKey, HandKey] = [[0.06, h, 0.24 * k, 1], [0.06, h, -0.24 * k, 1]];
  const near = clamp(from, 0.36, 0.44);
  return [
    before(from, k),
    { t: 0.15, hips: [-near, stand - 0.08], lean: mix(46, 24, ease((h - 0.6) / 0.4)), look: -12, feet: [[-near + 0.03, 0, 0.1, 0], [-near - 0.05, 0, -0.1, -10]], hands: held },
    { t: 0.24, hips: [-near + 0.02, stand - 0.19], lean: mix(48, 34, ease((h - 0.6) / 0.4)), look: -12, feet: [[-near + 0.03, 0, 0.1, -10], [-near - 0.05, 0, -0.1, -20]], hands: held },
    ...onto([0.42, 0.55, 0.64, 0.77, 0.89], h, k),
  ];
};

/** Up on something near his head's height or over it: a jump for the edge, hanging from it, a pull, his legs kicking, a press; then as above. */
const pull: Keys = ({ high: h, from, size: k }) => {
  const stand = LEG * k;
  const w = 0.25 * k;
  const held: [HandKey, HandKey] = [[0.05, h, w, 1], [0.05, h, -w, 1]];
  // (His arms straight over his head; a lower edge, his knees bent.)
  const hang = h - 0.97 * k;
  const near = clamp(from, 0.36, 0.46);
  /** A foot hanging this far under his hips, its toes by the wall (his knee not in it). */
  const under = (hips: number, by: number, s: number, u = -0.3): FootKey => [u, Math.max(0.02, hips - by * k), s, -42];
  const low = Math.max(hang, 0.9 * k);
  return [
    { ...before(from, k), hands: [[-from, 0.8 * k, 0.3, 0], [-from, 0.8 * k, -0.3, 0]] },
    { t: 0.09, hips: [-near, stand - 0.2], lean: 28, look: 26, feet: [[-near + 0.05, 0, 0.11, -4], [-near - 0.03, 0, -0.11, -16]], hands: [[-near - 0.2, 0.7 * k, 0.32, 0], [-near - 0.2, 0.7 * k, -0.32, 0]], arms: [[-34, 16, 26], [-34, 16, 26]] },
    { t: 0.14, hips: [-near + 0.05, stand * 0.96], lean: 12, look: 30, feet: [[-near + 0.02, 0.02, 0.11, -50], [-near - 0.05, 0.02, -0.11, -56]], hands: [[0, h, w, 0], [0, h, -w, 0]], arms: [[84, 14, 62], [84, 14, 62]] },
    { t: 0.19, hips: [-0.3, Math.max(hang + 0.06, stand * 0.98)], lean: 0, look: 30, feet: [under(Math.max(hang + 0.06, stand * 0.98), 0.95, 0.1, -0.36), under(Math.max(hang + 0.06, stand * 0.98), 0.96, -0.1, -0.42)], hands: held, arms: [[110, 14, 50], [110, 14, 50]] },
    { t: 0.34, hips: [-0.3, low], lean: -3, look: 24, feet: [under(low, 0.93, 0.11), under(low, 0.95, -0.11, -0.34)], hands: held },
    { t: 0.46, hips: [-0.29, h - 0.78 * k], lean: 4, look: 14, feet: [under(h - 0.78 * k, 0.8, 0.14), under(h - 0.78 * k, 0.94, -0.11, -0.4)], hands: held },
    { t: 0.58, hips: [-0.27, h - 0.34 * k], lean: 20, look: -2, feet: [under(h - 0.34 * k, 0.94, 0.11, -0.4), under(h - 0.34 * k, 0.83, -0.14, -0.34)], hands: held },
    ...onto([0.69, 0.775, 0.83, 0.895, 0.95], h, k),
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
    { t: 0.13, hips: [-0.36, stand + Math.max(0, bar - 1.86 * k)], lean: 2, look: 16, feet: [[-0.34, Math.max(0, bar - 1.86 * k), 0.1, -10], [-0.4, Math.max(0, bar - 1.86 * k), -0.1, -14]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.28, hips: [-0.45, mix(stand, h + 0.5 * k, 0.6)], lean: 20, look: 4, feet: [[-0.1, h, 0.12, -12], [-0.4, 0.12 + h * 0.1, -0.1, -50]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.4, hips: [-0.36, h + 0.72 * k], lean: 20, feet: [[-0.1, h, 0.12, -14], [-0.16, h + 0.06, -0.11, -32]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.5, hips: [-0.33, h + 0.85 * k], lean: 24, feet: [[-0.1, h, 0.12, -14], [-0.1, h, -0.12, -14]], hands: [[on, bar, w, 1], [on, bar, -w, 1]] },
    { t: 0.63, hips: [-0.19, h + 0.88 * k, 0.06], lean: 48, roll: 12, yaw: -24, look: -14, feet: [[-0.1, h, 0.1, -26], [0.02, bar + 0.1, -0.34, -30]], hands: [[on, bar, w + 0.06, 1], [on, bar, -0.02, 1]] },
    { t: 0.75, hips: [0.0, h + 0.83 * k, 0.04], lean: 46, roll: 6, yaw: -38, look: -14, feet: [[-0.06, h + 0.1, 0.12, -56], [0.36, h, -0.2, 0]], hands: [[on, bar, w + 0.04, 1], [on, bar, -0.04, 0.9]] },
    { t: 0.87, hips: [0.2, h + 0.86 * k, -0.03], lean: 28, roll: -8, yaw: -26, feet: [[0.08, bar + 0.06, 0.3, -44], [0.4, h, -0.14, 0]], hands: [[on, bar, w, 0.6], [0.35, bar + 0.1, -0.3, 0]], arms: [EASE, [30, 30, 40]] },
    { t: 1, hips: [PAST + 0.1, h + stand], lean: 5, feet: [[PAST + 0.02, h, 0.1, -4], [PAST + 0.14, h, -0.1, 0]], hands: [[0.4, h + 0.8 * k, 0.28, 0], [0.4, h + 0.8 * k, -0.28, 0]] },
  ];
};

/** A railing vaulted from inside: a hand on it, both legs swung over beside it. */
const vault: Keys = ({ rail: r, from, size: k }) => {
  const stand = LEG * k;
  return [
    { t: 0, hips: [-from, stand], lean: 8, feet: [[-from + 0.1, 0, 0.1, 0], [-from - 0.15, 0.05, -0.1, -30]], hands: [[-from, 0.85 * k, 0.28, 0], [-from, 0.85 * k, -0.28, 0]] },
    { t: 0.24, hips: [-0.42, Math.min(stand + 0.03, r + 0.17 * k)], lean: 28, roll: -8, yaw: 12, look: -10, feet: [[-0.36, 0, 0.08, -32], [-0.5, 0.3, -0.2, -50]], hands: [[0, r, 0.2, 1], [-0.1, r + 0.35, -0.42, 0]], arms: [EASE, [30, 46, 50]] },
    { t: 0.5, hips: [-0.02, r + 0.33 * k, -0.12], lean: 24, roll: -38, yaw: 26, feet: [[0.06, r + 0.2, -0.62, -24], [0.16, r + 0.3, -0.72, -24]], hands: [[0, r, 0.2, 1], [0.15, r + 0.8, -0.5, 0]], arms: [EASE, [46, 78, 40]] },
    { t: 0.63, hips: [0.15, r + 0.33 * k, -0.1], lean: 20, roll: -28, yaw: 20, feet: [[0.32, r + 0.08, -0.46, -22], [0.42, r + 0.16, -0.58, -22]], hands: [[0, r, 0.2, 0.8], [0.3, r + 0.8, -0.5, 0]], arms: [[-24, 24, 14], [46, 76, 40]] },
    { t: 0.8, hips: [0.38, r + 0.36 * k, -0.05], lean: 12, roll: -14, yaw: 12, feet: [[0.55, r - 0.18, -0.22, -18], [0.62, r - 0.1, -0.34, -20]], hands: [[0, r, 0.2, 0], [0.5, r + 0.7, -0.5, 0]], arms: [[-12, 38, 24], [40, 66, 40]] },
    { t: 1, hips: [0.6, 0.12 + stand * 0.97], lean: 8, feet: [[0.68, 0.16, 0.1, -16], [0.6, 0.13, -0.12, -22]], hands: [[0.5, r + 0.5, 0.5, 0], [0.6, r + 0.5, -0.5, 0]], arms: [[10, 46, 34], [30, 50, 40]] },
  ];
};

/**
 * The same, his body moved to where his arms reach what his hands hold: a longer or a shorter one than the keys were made
 * for, a bar higher or lower, and his hands are on it all the same.
 */
export function inReach(model: Model, a: ActPose): ActPose {
  const shares = a.hold.grips.map((g) => ease(((g?.share ?? 0) - 0.7) / 0.3));
  const held = shares[0]! + shares[1]!;
  if (held < 0.001) return a;
  const full: Hold = { ...a.hold, grips: a.hold.grips.map((g) => g && { ...g, share: 1 }) as [Grip | null, Grip | null] };
  let at = a.at;
  for (let i = 0; i < 4; i++) {
    const him = posed(model, at, full, a.feet);
    let by: V3 = [0, 0, 0];
    a.hold.grips.forEach((g, side) => {
      if (g) by = add(by, sub(g.at, him.at[sided('Fingers', side as 0 | 1)]!), shares[side]! / Math.max(1, held));
    });
    at = { ...at, x: at.x + by[0], y: at.y + by[1], z: at.z + by[2] };
  }
  // (Letting go, he is no longer held by it.)
  const off: V3 = [at.x - a.at.x, at.y - a.at.y, at.z - a.at.z];
  const most = mix(0.04, 0.5, ease((Math.max(...a.hold.grips.map((g) => g?.share ?? 0)) - 0.95) / 0.05));
  const k = Math.min(1, most / Math.max(1e-6, Math.hypot(...off)));
  return { ...a, at: { ...a.at, x: a.at.x + off[0] * k, y: a.at.y + off[1] * k, z: a.at.z + off[2] * k } };
}

const KEYS: Record<ActKind, (a: Act) => Keys> = { mantle: (a) => (a.top - a.base > REACH ? pull : up), over: () => over, vault: () => vault };


export type ActPose = { hold: Hold; feet: [FootAt, FootAt]; at: { x: number; y: number; z: number; facing: number }; holds: [boolean, boolean]; stands: [boolean, boolean] };

/** Him at a moment of an act (`size`: how long his legs are, in the average man's), in the world; what his hands and feet rest on then. */
export function actPose(a: Act, size: number): ActPose {
  const keys = KEYS[a.kind](a)({ high: a.top - a.base, rail: a.rail, from: a.from, size });
  const t = clamp(a.t / a.long, 0, 1);
  const read = (get: (k: Key) => number) => curve(keys.map((k) => [k.t, get(k)] as const), t);
  // (Where it holds or stands, it stays: no drift between two keys that say the same place.)
  const next = keys.findIndex((k) => k.t >= t);
  const kept = (get: (k: Key) => number) => {
    const [p, q] = [get(keys[Math.max(0, next - 1)]!), get(keys[Math.max(0, next)]!)];
    return Math.abs(p - q) < 1e-6 ? p : read(get);
  };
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
  const grips = ([0, 1] as const).map((side): Grip | null => {
    const held = clamp(kept((k) => k.hands[side][3]), 0, 1);
    if (held < 0.01) return null;
    const by = step(side, true);
    const s = side ? -1 : 1;
    return { at: world(kept((k) => k.hands[side][0]), kept((k) => k.hands[side][1]) + 0.012 + by.up, kept((k) => k.hands[side][2]) + by.by), fingers: unit(add(scale(n, 1), [0, a.rail ? -0.55 : -0.12, 0])), palm: unit(add([0, -1, 0], n, a.rail ? -0.5 : 0)), elbow: unit(add(add(scale(n, -0.8), l, s * 0.75), [0, -0.35, 0])), share: held };
  }) as [Grip | null, Grip | null];
  const feet = ([0, 1] as const).map((side): FootAt => {
    const slope = kept((k) => k.feet[side][3]) * RAD;
    const by = step(side, false);
    // (Between two keys the curve may dip: never into the ground.)
    const [u, v, s] = [kept((k) => k.feet[side][0]), Math.max(0, kept((k) => k.feet[side][1])), kept((k) => k.feet[side][2]) + by.by];
    const r = rocker(slope);
    const at = world(u + r.ahead * size, v + r.up * size + by.up, s);
    const out = side ? -1 : 1;
    return { x: at[0] / size, y: at[1] / size, z: at[2] / size, heading: a.way + yaw * 0.6 + out * 8 * RAD, slope, bend: r.bend, grade: LEVEL, knee: unit(add(add(n, l, out * 0.5), [0, 1.5, 0])) };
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
    arms: ([0, 1] as const).map((side): Arm => {
      const [flex, out, elbow] = [0, 1, 2].map((i) => read((q) => (q.arms?.[side] ?? EASE)[i]!) * RAD);
      // (A hand on an edge lies flat, round a bar it closes.)
      return { ...EASY_ARM, flex: flex!, out: out!, elbow: elbow!, fist: mix(EASY_ARM.fist, (a.rail ? 70 : 8) * RAD, ease(grips[side]?.share ?? 0)) };
    }) as [Arm, Arm],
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

