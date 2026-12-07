// How a character holds himself (docs/CHARACTER_PLAN.md), in words an animator uses, and every bone's turn from it: his hips
// where they are, his back bone by bone, his arms by their joints or by where his hands hold on, his legs by where his
// feet are. Whatever moves him (lib/character/anim/) makes a `Hold`; holds blend into one another. Pure.
import { NO_TURN, RAD, add, across, blend, clamp, cross, facing, length, mix, scale, sub, times, turn, turnX, turnY, turnZ, unit, type Quat, type V3 } from './math.ts';
import type { Model } from './model.ts';
import { BONE, BONES, PARENTS, sided } from './skeleton.ts';

/** How a part of him is bent: forward, turned to his left, his left side up; radians. */
export type Bend = [forward: number, left: number, roll: number];
/** An arm by its joints, radians: forward, out to the side, turned in; the elbow; the palm turned back, the wrist bent in; the fingers closed; the shoulder blade up and ahead. */
export type Arm = { flex: number; out: number; turn: number; elbow: number; roll: number; wrist: number; fist: number; up: number; ahead: number };
/** Where a hand holds on (m, in the world): its knuckles' place, the way its fingers go and the way its palm faces; where the elbow points. `share`: how much of it, 0 to 1. */
export type Grip = { at: V3; fingers: V3; palm: V3; elbow: V3; share: number };
export type Hold = {
  /** His hips from where he is, m: to his left, over the ground, ahead. */
  aside: number;
  up: number;
  ahead: number;
  hips: Bend;
  spine: Bend;
  chest: Bend;
  upper: Bend;
  neck: Bend;
  head: Bend;
  arms: [Arm, Arm];
  grips: [Grip | null, Grip | null];
  /** His chest filled, m. */
  breath: number;
};

/** Where a foot is: its ankle (m, in the world), the way it points, its sole's slope over the ground (toes up), its toes' bend; the ground's own slope there (`tilt`: how much it rises a metre towards the viewer). `knee`: which way the knee goes, when not ahead. */
export type FootAt = { x: number; y: number; z: number; heading: number; slope: number; bend: number; tilt: number; knee?: V3 };

const bend3 = (a: Bend, b: Bend, t: number): Bend => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
const ARM_KEYS = ['flex', 'out', 'turn', 'elbow', 'roll', 'wrist', 'fist', 'up', 'ahead'] as const;
export const mixArm = (a: Arm, b: Arm, t: number): Arm => {
  const out = { ...a };
  for (const k of ARM_KEYS) out[k] = mix(a[k], b[k], t);
  return out;
};
/** From one hold to another; hands let go of one thing as they reach for the next. */
export function mixHold(a: Hold, b: Hold, t: number): Hold {
  if (t <= 0) return a;
  if (t >= 1) return b;
  const grip = (i: 0 | 1): Grip | null => {
    const [p, q] = [a.grips[i], b.grips[i]];
    if (p && q) return { at: [mix(p.at[0], q.at[0], t), mix(p.at[1], q.at[1], t), mix(p.at[2], q.at[2], t)], fingers: unit(add(scale(p.fingers, 1 - t), q.fingers, t)), palm: unit(add(scale(p.palm, 1 - t), q.palm, t)), elbow: unit(add(scale(p.elbow, 1 - t), q.elbow, t)), share: mix(p.share, q.share, t) };
    return p ? { ...p, share: p.share * (1 - t) } : q ? { ...q, share: q.share * t } : null;
  };
  return {
    aside: mix(a.aside, b.aside, t),
    up: mix(a.up, b.up, t),
    ahead: mix(a.ahead, b.ahead, t),
    hips: bend3(a.hips, b.hips, t),
    spine: bend3(a.spine, b.spine, t),
    chest: bend3(a.chest, b.chest, t),
    upper: bend3(a.upper, b.upper, t),
    neck: bend3(a.neck, b.neck, t),
    head: bend3(a.head, b.head, t),
    arms: [mixArm(a.arms[0], b.arms[0], t), mixArm(a.arms[1], b.arms[1], t)],
    grips: [grip(0), grip(1)],
    breath: mix(a.breath, b.breath, t),
  };
}

export const bent = ([forward, left, roll]: Bend): Quat => times(times(turnY(left), turnX(forward)), turnZ(roll));

/** A limb of two bones from its root to where its end should be (as near as it reaches), its middle joint towards `pole`; `back`: an elbow, which folds the other way from a knee. */
export function limb(root: V3, end: V3, a: number, b: number, pole: V3, back: boolean): { upper: Quat; lower: Quat; end: V3 } {
  const line = sub(end, root);
  const d = clamp(length(line), Math.abs(a - b) + 0.02, a + b - 0.0005);
  const down = unit(line);
  let front = across(pole, down);
  // (A pole along the limb says nothing: any way across will do.)
  if (length(front) < 1e-4) front = across([0, 0, 1], down);
  front = unit(front);
  const angle = Math.acos(clamp((a * a + d * d - b * b) / (2 * a * d), -1, 1));
  const first = add(scale(down, Math.cos(angle)), front, Math.sin(angle));
  const middle = add(root, first, a);
  const last = add(root, down, d);
  const second = unit(sub(last, middle));
  const ahead = back ? scale(front, -1) : front;
  const bone = (way: V3): Quat => {
    const y = scale(way, -1);
    const x = unit(cross(y, ahead));
    return facing(x, y, cross(x, y));
  };
  return { upper: bone(first), lower: bone(second), end: last };
}

/** The turns of every bone, in the world, and where each joint is. */
export type Posed = { turns: Quat[]; at: V3[] };

/** Every bone for someone at `at` (his feet's place, the way he faces), held so, his feet there: lengths of the hold and the feet's in the average man's, `model.size` times as long for this one. */
export function posed(model: Model, at: { x: number; y: number; z: number; facing: number }, hold: Hold, feet: readonly [FootAt, FootAt]): Posed {
  const { offsets, size } = model;
  const turns: Quat[] = BONES.map(() => NO_TURN);
  const places: V3[] = [];
  const body = turnY(at.facing);
  // (His hips' middle over his hips' joints.)
  const over = offsets[0]![1] - (offsets[0]![1] + offsets[BONE.leftUpperLeg]![1]);
  places[0] = add([at.x, at.y + hold.up * size + over, at.z], turn(body, [hold.aside * size, 0, hold.ahead * size]));
  const bends: [number, Bend][] = [[BONE.hips, hold.hips], [BONE.spine, hold.spine], [BONE.chest, hold.chest], [BONE.upperChest, hold.upper], [BONE.neck, hold.neck], [BONE.head, hold.head]];
  const place = (b: number) => (places[b] = add(places[PARENTS[b]!]!, turn(turns[PARENTS[b]!]!, offsets[b]!)));
  for (const [b, how] of bends) {
    if (b > 0) place(b);
    turns[b] = times(b > 0 ? turns[PARENTS[b]!]! : body, bent(how));
  }
  places[BONE.upperChest] = add(places[BONE.upperChest]!, turn(turns[BONE.chest]!, [0, hold.breath * 0.4, hold.breath]));
  place(BONE.neck);
  place(BONE.head);
  for (const side of [0, 1] as const) {
    const s = side ? -1 : 1;
    const a = hold.arms[side];
    const [blade, arm, fore, hand, thumb, fingers, tips] = (['Shoulder', 'UpperArm', 'LowerArm', 'Hand', 'Thumb', 'Fingers', 'Fingertips'] as const).map((b) => sided(b, side)) as [number, number, number, number, number, number, number];
    place(blade);
    turns[blade] = times(turns[BONE.upperChest]!, times(turnZ(s * (a.up + hold.breath * 2)), turnY(-s * a.ahead)));
    place(arm);
    turns[arm] = times(times(times(turns[BONE.upperChest]!, turnZ(s * a.out)), turnX(-a.flex)), turnY(-s * a.turn));
    turns[fore] = times(turns[arm]!, turnX(-a.elbow));
    turns[hand] = times(times(turns[fore]!, turnY(-s * a.roll)), times(turnZ(-s * a.wrist), turnX(-0.06)));
    const g = hold.grips[side];
    if (g && g.share > 0.001) {
      // The hand as it holds: its fingers along y, down; its palm towards his middle.
      const y = scale(unit(g.fingers), -1);
      const inward = unit(across(g.palm, y));
      const x = scale(inward, -s);
      const held = facing(x, y, cross(x, y));
      const wrist = sub(g.at, turn(held, offsets[fingers]!));
      const reach = limb(places[arm]!, wrist, length(offsets[fore]!), length(offsets[hand]!), g.elbow, true);
      turns[arm] = blend(turns[arm]!, reach.upper, g.share);
      turns[fore] = blend(turns[fore]!, reach.lower, g.share);
      turns[hand] = blend(turns[hand]!, held, g.share);
    }
    for (const b of [fore, hand]) place(b);
    place(thumb);
    place(fingers);
    turns[fingers] = times(turns[hand]!, turnZ(-s * a.fist));
    place(tips);
    turns[tips] = times(turns[fingers]!, turnZ(-s * a.fist * 1.15));
    turns[thumb] = times(turns[hand]!, times(turnX(a.fist * 0.12), turnZ(-s * a.fist * 0.4)));
  }
  for (const side of [0, 1] as const) {
    const f = feet[side];
    const [thigh, shin, foot, toes] = (['UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const).map((b) => sided(b, side)) as [number, number, number, number];
    place(thigh);
    const pelvis = turn(turns[0]!, [0, 0, 1]);
    // The knee bends between the ways his hips and his foot point, a little out.
    const pole = f.knee ?? add([Math.sin(f.heading), 0, Math.cos(f.heading)], unit([pelvis[0], 0, pelvis[2]]), 0.8);
    const leg = limb(places[thigh]!, [f.x * size, f.y * size, f.z * size], length(offsets[shin]!), length(offsets[foot]!), pole, false);
    turns[thigh] = leg.upper;
    turns[shin] = leg.lower;
    turns[foot] = times(times(turnX(-Math.atan(f.tilt)), turnY(f.heading)), turnX(-f.slope));
    turns[toes] = times(turns[foot]!, turnX(-f.bend));
    for (const b of [shin, foot, toes]) place(b);
  }
  return { turns, at: places };
}

/** A hand's place and a point's on him, for a grip on himself (his cap, his belt): `p` from a bone's joint, m. */
export const onBone = ({ turns, at }: Posed, bone: number, p: V3): V3 => add(at[bone]!, turn(turns[bone]!, p));
export const wayOn = ({ turns }: Posed, bone: number, w: V3): V3 => turn(turns[bone]!, w);

/** Standing at ease, arms at his sides. */
export const EASY_ARM: Arm = { flex: -2 * RAD, out: 8 * RAD, turn: 18 * RAD, elbow: 16 * RAD, roll: 28 * RAD, wrist: 6 * RAD, fist: 24 * RAD, up: 0, ahead: 2 * RAD };
export const STRAIGHT: Hold = { aside: 0, up: 0.948, ahead: 0, hips: [0, 0, 0], spine: [0, 0, 0], chest: [0, 0, 0], upper: [0, 0, 0], neck: [0, 0, 0], head: [0, 0, 0], arms: [EASY_ARM, EASY_ARM], grips: [null, null], breath: 0 };

