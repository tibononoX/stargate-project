// How a character holds himself (docs/CHARACTER_PLAN.md), in words an animator uses, and every bone's turn from it: his hips
// where they are, his back bone by bone, his arms by their joints or by where his hands hold on, his legs by where his
// feet are. Whatever moves him (lib/character/anim/) makes a `Hold`; holds blend into one another. Pure.
import type { Grade } from '../ground.ts';
import { NO_TURN, RAD, add, across, arc, blend, clamp, cross, dot, facing, length, mix, scale, sub, times, turn, turnX, turnY, turnZ, undo, unit, type Quat, type V3 } from './math.ts';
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

/** Where a foot is: its ankle (m, in the world), the way it points, its sole's slope over the ground (toes up), its toes' bend; the ground's own slope there (`grade`). `knee`: which way the knee goes, when not ahead. */
export type FootAt = { x: number; y: number; z: number; heading: number; slope: number; bend: number; grade: Grade; knee?: V3 };
/** Level, laid along the ground there. */
export const tiltOf = ([x, z]: Grade): Quat => (x === 0 && z === 0 ? NO_TURN : arc([0, 1, 0], unit([-x, 1, -z])));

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
  const d = clamp(length(line), Math.abs(a - b) + 0.02, a + b - 0.0001);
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

/** From one way an elbow points to another, round the arm's line `axis`, by way of `outward`. */
function swept(a: V3, b: V3, t: number, axis: V3, outward: V3): V3 {
  const x = unit(across(outward, axis));
  const y = cross(axis, x);
  const angle = (v: V3) => Math.atan2(dot(v, y), dot(v, x));
  const at = mix(angle(a), angle(b), t);
  return add(scale(x, Math.cos(at)), y, Math.sin(at));
}

/** The turns of every bone, in the world, and where each joint is. */
export type Posed = { turns: Quat[]; at: V3[] };

/** How far a hand keeps from the middle of a thigh, and how wide and deep his hips are to it, m (on the average man). */
const THIGH = 0.135;
const HIPS = { wide: 0.215, deep: 0.185, low: -0.16, high: 0.4 };
/** What a place of a hand must move by to be clear of his hips and thighs. */
function clearOfHim(p: V3, turns: readonly Quat[], at: readonly V3[], size: number): V3 {
  let by: V3 = [0, 0, 0];
  const own = turn(undo(turns[0]!), sub(p, at[0]!));
  if (own[1] > HIPS.low * size && own[1] < HIPS.high * size) {
    const round = Math.hypot(own[0] / (HIPS.wide * size), own[2] / (HIPS.deep * size));
    // (Gently in at its ends.)
    const share = Math.min(1, (own[1] / size - HIPS.low) / 0.08, (HIPS.high - own[1] / size) / 0.12);
    if (round < 1 && round > 0.05) by = add(by, turn(turns[0]!, [own[0] * (1 / round - 1) * share, 0, own[2] * (1 / round - 1) * share]));
  }
  for (const side of [0, 1] as const) {
    const [a, b] = [at[sided('UpperLeg', side)]!, at[sided('LowerLeg', side)]!];
    const bone = sub(b, a);
    const along = clamp(dot(sub(add(p, by), a), bone) / dot(bone, bone), 0, 1);
    const off = sub(add(p, by), add(a, bone, along));
    const far = length(off);
    if (far < THIGH * size && far > 1e-4) by = add(by, off, (THIGH * size) / far - 1);
  }
  return by;
}

/**
 * Every bone for someone at `at` (his feet's place, the way he faces), held so, his feet there: lengths of the hold and the
 * feet's in the average man's, `model.size` times as long for this one. `clear`: what a place of a hand must move by to be
 * clear of what is round him; `gently`: how much of a hand's push it takes now (from his chest), not all at once.
 */
export function posed(model: Model, at: { x: number; y: number; z: number; facing: number }, hold: Hold, feet: readonly [FootAt, FootAt], clear?: (p: V3) => V3, gently?: (side: 0 | 1, push: V3) => V3): Posed {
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
    const f = feet[side];
    const [thigh, shin, foot, toes] = (['UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const).map((b) => sided(b, side)) as [number, number, number, number];
    place(thigh);
    const pelvis = turn(turns[0]!, [0, 0, 1]);
    // The knee bends between the ways his hips and his foot point, a little out.
    const pole = f.knee ?? add([Math.sin(f.heading), 0, Math.cos(f.heading)], unit([pelvis[0], 0, pelvis[2]]), 0.8);
    const leg = limb(places[thigh]!, [f.x * size, f.y * size, f.z * size], length(offsets[shin]!), length(offsets[foot]!), pole, false);
    turns[thigh] = leg.upper;
    turns[shin] = leg.lower;
    turns[foot] = times(times(tiltOf(f.grade), turnY(f.heading)), turnX(-f.slope));
    turns[toes] = times(turns[foot]!, turnX(-f.bend));
    for (const b of [shin, foot, toes]) place(b);
  }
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
    for (const b of [fore, hand]) place(b);
    const g = hold.grips[side];
    const share = g && g.share > 0.001 ? g.share : 0;
    // Where his hand is by his joints; from there to what it holds, or clear of himself and of what he stands by.
    const crook = add(across(sub(places[fore]!, places[arm]!), unit(sub(places[hand]!, places[arm]!))), turn(turns[arm]!, [0, 0, -0.02]));
    // (Out, down and back: where an elbow goes from one way to another, never in through him.)
    const outward = turn(turns[BONE.upperChest]!, [s, -0.7, -0.4]);
    let pole = crook;
    const reach = (wrist: V3, elbow: V3) => {
      pole = elbow;
      const to = limb(places[arm]!, wrist, length(offsets[fore]!), length(offsets[hand]!), elbow, true);
      turns[arm] = to.upper;
      turns[fore] = to.lower;
      for (const b of [fore, hand]) place(b);
    };
    if (share > 0) {
      // The hand as it holds: its fingers along y, down; its palm towards his middle.
      const y = scale(unit(g!.fingers), -1);
      const inward = unit(across(g!.palm, y));
      const x = scale(inward, -s);
      const held = facing(x, y, cross(x, y));
      // (On his forearm, it turns from one way to the other as a wrist does.)
      const own = times(undo(turns[fore]!), turns[hand]!);
      const from = places[hand]!;
      const wrist = sub(g!.at, turn(held, offsets[fingers]!));
      reach(wrist, g!.elbow);
      const then = times(undo(turns[fore]!), held);
      if (share < 0.999) {
        // (Round his shoulder, not through it.)
        const [a, b] = [sub(from, places[arm]!), sub(wrist, places[arm]!)];
        const to = add(places[arm]!, turn(blend(NO_TURN, arc(unit(a), unit(b)), share), unit(a)), mix(length(a), length(b), share));
        reach(to, swept(crook, g!.elbow, share, unit(sub(to, places[arm]!)), outward));
      }
      turns[hand] = times(turns[fore]!, blend(own, then, share));
    }
    const own = places[hand]!;
    const tip = turn(turns[hand]!, scale(offsets[fingers]!, 1.4));
    let push: V3 = [0, 0, 0];
    for (let i = 0; i < 2 && share < 0.999; i++) {
      const points = [add(own, push), add(add(own, push), tip)];
      const by = points.map((p) => add(clearOfHim(p, turns, places, size), clear ? clear(p) : [0, 0, 0])).reduce((a, b) => (length(a) > length(b) ? a : b));
      if (length(by) < 1e-4) break;
      push = add(push, by, 1 - share);
    }
    if (gently) push = turn(turns[BONE.upperChest]!, gently(side, turn(undo(turns[BONE.upperChest]!), push)));
    if (length(push) > 1e-4) {
      // (Its elbow goes out the further it has to move: never across him.)
      const wrist = turns[fore]!;
      const held = turns[hand]!;
      reach(add(own, push), add(unit(pole), outward, 0.8 * Math.min(1, length(push) / (0.1 * size))));
      turns[hand] = times(turns[fore]!, times(undo(wrist), held));
    }
    place(thumb);
    place(fingers);
    turns[fingers] = times(turns[hand]!, turnZ(-s * a.fist));
    place(tips);
    turns[tips] = times(turns[fingers]!, turnZ(-s * a.fist * 1.15));
    turns[thumb] = times(turns[hand]!, times(turnX(a.fist * 0.12), turnZ(-s * a.fist * 0.4)));
  }
  return { turns, at: places };
}

/** A hand's place and a point's on him, for a grip on himself (his cap, his belt): `p` from a bone's joint, m. */
export const onBone = ({ turns, at }: Posed, bone: number, p: V3): V3 => add(at[bone]!, turn(turns[bone]!, p));
export const wayOn = ({ turns }: Posed, bone: number, w: V3): V3 => turn(turns[bone]!, w);

/** Standing at ease, arms at his sides. */
export const EASY_ARM: Arm = { flex: -2 * RAD, out: 8 * RAD, turn: 18 * RAD, elbow: 16 * RAD, roll: 28 * RAD, wrist: 6 * RAD, fist: 24 * RAD, up: 0, ahead: 2 * RAD };
export const STRAIGHT: Hold = { aside: 0, up: 0.948, ahead: 0, hips: [0, 0, 0], spine: [0, 0, 0], chest: [0, 0, 0], upper: [0, 0, 0], neck: [0, 0, 0], head: [0, 0, 0], arms: [EASY_ARM, EASY_ARM], grips: [null, null], breath: 0 };

