// How the man goes otherwise than his recordings have it (motion.ts, recorded.ts): the player's eye on him, set by hand with sliders on the camera's trial
// (src/tuner/camera), which changes `STYLE` live; the game's are `STYLE_DEFAULTS`. Walking, jogging and sprinting each have theirs, one turning into the next between them.
// A foot on the ground still stays there (footing.ts): longer steps are played slower. The woman goes by her recordings as they are. Pure.
import kept from '../../../defaults/style.ts';
import { saved } from '../../saved.ts';
import { RAD, about, add, between, clamp, dot, mix, sub, unit, times, turn, turnX, turnY, turnZ, type Quat, type V3 } from '../rig/math.ts';
import { BONE, REFERENCE_JOINTS, sided } from '../rig/skeleton.ts';
import { KEPT, jointAt, type Moment } from './motion.ts';

export type Style = {
  /** His feet: how far apart they come down, how long his steps are, how high they are lifted (shares of the recording's); how far out his toes point, degrees. */
  apart: number;
  stride: number;
  lift: number;
  toes: number;
  /** His hips: how much they go up and down, tip, turn (shares); how much higher they are, cm. */
  bob: number;
  tip: number;
  twist: number;
  rise: number;
  /** His back: how far it leans ahead (degrees more), how much his shoulders turn (a share); his head, degrees up. */
  lean: number;
  shoulders: number;
  head: number;
  /** His arms: how far they swing (a share), how much further ahead, out from him, and how much more his elbows bend, degrees. */
  swing: number;
  ahead: number;
  out: number;
  elbow: number;
  /** The same, of the arm that is ahead of him, and of the one behind. */
  elbowAhead: number;
  elbowBehind: number;
  /** How far his forearms swing at the elbow, folding as the arm comes ahead and opening as it goes back (a share of the recording's). */
  forearm: number;
  /** His elbows pointing out, his hands where they are; his hands out (under 0: in), his elbows where they are; degrees. */
  elbowsOut: number;
  handsOut: number;
  /** His balance: how much further ahead of his feet his hips are, cm: they land nearer under him, and his legs go further back. */
  balance: number;
  /** From side to side, over the foot he is on (under 0: away from it): how much further his hips go, cm. How much his upper body tips from side to side, a share of the recording's. */
  sway: number;
  tipping: number;
};
export const GAITS = ['walk', 'jog', 'sprint'] as const;
export type Styles = Record<(typeof GAITS)[number], Style>;
const PLAIN: Style = { apart: 1, stride: 1, lift: 1, toes: 0, bob: 1, tip: 1, twist: 1, rise: 0, lean: 0, shoulders: 1, head: 0, swing: 1, ahead: 0, out: 0, elbow: 0, elbowAhead: 0, elbowBehind: 0, forearm: 1, elbowsOut: 0, handsOut: 0, balance: 0, sway: 0, tipping: 1 };
export const STYLE_DEFAULTS: Readonly<Styles> = saved({ walk: { ...PLAIN, apart: 0.65, lift: 0.5, bob: 1.35, tip: 0.8, twist: 0.8, rise: -0.25, lean: 6.5, shoulders: 0.25, swing: 0.2, ahead: -10, out: 6.5, elbow: -3 }, jog: { ...PLAIN, apart: 0.75 }, sprint: PLAIN }, kept);
export const STYLE: Styles = { walk: { ...STYLE_DEFAULTS.walk }, jog: { ...STYLE_DEFAULTS.jog }, sprint: { ...STYLE_DEFAULTS.sprint } };

/**
 * What he is like, over those settings, which are the baseline (the owner's request, 2026-12-08: a few settings, the rest following from them); each changes all that goes with it, at every pace, standing too.
 * `energy`: how much of him moves (a share); `stride`: how long his steps are (a share); `lean`: degrees; `width`: how broadly he holds himself (a share); `arms`: his elbows' bend, degrees;
 * `weight`: -1 light on his feet, 1 heavy; `senses`: how much he answers to what he feels (a share).
 */
export type Traits = { energy: number; stride: number; lean: number; width: number; arms: number; weight: number; senses: number };
export const TRAITS_DEFAULTS: Traits = saved({ energy: 1, stride: 1, lean: 0, width: 1, arms: 0, weight: 0, senses: 1 }, kept.traits);
export const TRAITS: Traits = { ...TRAITS_DEFAULTS };
/** What he feels: gathering speed (under 0: braking) and turning (to his left; under 0: his right), m/s²; the ground rising ahead of him, a grade; how tired he is, 0 to 1. */
export type Felt = { push: number; veer: number; climb: number; tired: number };
export const CALM: Felt = { push: 0, veer: 0, climb: 0, tired: 0 };

/** How much he puts into it by his speed, m/s: 0 an easy walk, 1 a jog, 2 a sprint; a little more or less within each. */
const VIGOUR = [[0.8, -0.1], [1.5, 0], [2, 0.05], [3, 0.97], [3.8, 1.02], [4.2, 1.06], [5.4, 1.94], [6, 2], [8.4, 2.1]] as const;
const along = (line: readonly (readonly [number, number])[], v: number) => line.reduce((was, [at, d], k) => (k ? mix(was, d, between(line[k - 1]![0], at, v)) : d), 0);

/** (A stride pushes him on and holds him back by itself, under 1.5 m/s²: nothing he answers to.) */
const beyond = (a: number) => Math.sign(a) * Math.max(0, Math.abs(a) - 1.5);

/** At a speed, m/s, with what he feels: the gaits' settings along one line, what he is like and what he does about it over them. `bank`: how far he leans into a turn, degrees; `inward`: his hips, cm. */
export function styleAt(speed: number, felt: Felt = CALM): Style & { bank: number; inward: number } {
  const { energy, stride, lean, width, arms, weight, senses } = TRAITS;
  const [push, veer] = [beyond(felt.push) * senses, beyond(felt.veer) * senses];
  const up = clamp(felt.climb * senses, -0.6, 0.6);
  const [rising, falling] = [Math.max(0, up), Math.max(0, -up)];
  // (Tired, he shows it as he walks it off: running, he goes on as he does.)
  const tired = between(0.25, 0.9, felt.tired) * senses * (1 - between(2, 3, speed));
  const v = clamp(along(VIGOUR, speed) + clamp(0.03 * push + 0.6 * rising, -0.2, 0.2), -0.2, 2.2);
  const s = Object.fromEntries(Object.keys(PLAIN).map((key) => {
    const k = key as keyof Style;
    return [k, v < 1 ? mix(STYLE.walk[k], STYLE.jog[k], v) : mix(STYLE.jog[k], STYLE.sprint[k], v - 1)];
  })) as Style;
  const livelier = (share: number) => 1 + (energy - 1) * share;
  const long = stride * stride - 1;
  return {
    ...s,
    apart: s.apart * width,
    stride: s.stride * stride * (1 - 0.5 * rising - 0.25 * falling) * (1 - 0.06 * tired),
    lift: s.lift * livelier(0.3) * (1 - 0.25 * weight) * (1 - 0.15 * tired) + 0.8 * rising,
    // (His hips rise over each leg as much as his steps are long, squared; his arms and hips turn against his legs.)
    bob: s.bob * livelier(0.5) * (1 + 0.3 * weight) * (1 + long),
    tip: s.tip * livelier(0.8),
    twist: s.twist * livelier(0.8) * stride,
    tipping: s.tipping * livelier(0.6) * (1 + 0.3 * weight),
    shoulders: s.shoulders * livelier(0.8) * stride,
    swing: s.swing * livelier(0.8) * stride * (1 - 0.15 * weight) * (1 - 0.2 * tired),
    forearm: s.forearm * livelier(0.6),
    rise: s.rise - 3 * long - 2 * weight - rising - 3 * falling - 0.6 * tired,
    lean: s.lean + lean + clamp(0.5 * push, -6, 6) + 24 * rising + 4 * tired,
    head: s.head - 5 * tired,
    // (Down a slope he goes as he was recorded, the owner's choice: each foot finds the ground lower, his back upright.)
    // (His back ahead, his hips go back: his weight stays over his feet. Gathering speed, his feet push from behind him; braking, they come down ahead.)
    balance: s.balance - 0.35 * lean + clamp(0.8 * push, -10, 4) + 4 * rising,
    sway: s.sway + 2 * (width - 1),
    out: s.out + 8 * (width - 1),
    elbowsOut: s.elbowsOut + 15 * (width - 1),
    elbow: s.elbow + arms,
    bank: clamp(0.7 * veer, -9, 9),
    inward: clamp(0.7 * veer, -6, 6),
  };
}

const AT = new Map(KEPT.map((b, i) => [BONE[b], i]));
/** About where his arms swing from, degrees ahead, walking and running; how high his hips are on the whole, m. */
const ARMS = [4, -16] as const;
const HIPS = [0.945, 0.935] as const;
/** How bent his elbows are on the whole, degrees, by his speed; how straight and how folded the sliders may make them. */
const ELBOWS = [[2, 35], [3.2, 92], [4.8, 113], [6, 98]] as const;
const FOLDS = [3, 150] as const;

/** A moment in a style: his bones' turns, his hips, his ankles (from where he is, the way he faces). */
export function styled(m: Moment, s: ReturnType<typeof styleAt> | null, speed: number): { turns: readonly Quat[]; hips: V3; ankles: [V3, V3] } {
  const ankles = ([0, 1] as const).map((side) => jointAt(m.turns, m.hips, sided('Foot', side))) as [V3, V3];
  if (!s) return { turns: m.turns, hips: m.hips, ankles };
  const run = between(2, 3, speed);
  const turns = [...m.turns];
  const by = (b: number, q: Quat) => {
    const i = AT.get(b)!;
    turns[i] = times(q, turns[i]!);
  };
  const yaw = (b: number) => {
    const z = turn(turns[AT.get(b)!]!, [0, 0, 1]);
    return Math.atan2(z[0], z[2]);
  };
  const roll = (b: number) => {
    const x = turn(turns[AT.get(b)!]!, [1, 0, 0]);
    return Math.atan2(x[1], Math.hypot(x[0], x[2]));
  };
  // (Which foot he is on: the lower one, 1 his left, -1 his right, one becoming the other as he steps.)
  const on = Math.tanh((ankles[1][1] - ankles[0][1]) / 0.12);
  const side = turn(turns[AT.get(BONE.hips)!]!, [1, 0, 0]);
  by(BONE.hips, times(turnY(yaw(BONE.hips) * (s.twist - 1)), turnZ(Math.atan2(side[1], Math.hypot(side[0], side[2])) * (s.tip - 1))));
  for (const [b, k] of [[BONE.spine, 0.5], [BONE.chest, 1], [BONE.upperChest, 1]] as const) by(b, times(turnZ(roll(b) * (s.tipping - 1) - k * s.bank * RAD), times(turnY(yaw(b) * (s.shoulders - 1)), turnX(k * s.lean * RAD))));
  by(BONE.neck, times(turnZ(-0.5 * s.bank * RAD), turnX((0.5 * s.lean - 0.5 * s.head) * RAD)));
  by(BONE.head, turnX(-s.head * RAD));
  const elbows = along(ELBOWS, speed);
  for (const i of [0, 1] as const) {
    const out = i ? -1 : 1;
    const arm = turn(turns[AT.get(sided('UpperArm', i))!]!, [0, -1, 0]);
    const now = Math.atan2(arm[2], Math.max(0.15, -arm[1]));
    const off = now - mix(ARMS[0], ARMS[1], run) * RAD;
    const more = off * (s.swing - 1) + s.ahead * RAD;
    const arms = ['UpperArm', 'LowerArm', 'Hand'] as const;
    const of = (b: (typeof arms)[number]) => turns[AT.get(sided(b, i))!]!;
    const bone = (from: 'UpperArm' | 'LowerArm', to: 'LowerArm' | 'Hand') => turn(of(from), sub(REFERENCE_JOINTS[sided(to, i)]!, REFERENCE_JOINTS[sided(from, i)]!));
    const bent = Math.acos(clamp(dot(unit(bone('UpperArm', 'LowerArm')), unit(bone('LowerArm', 'Hand'))), -1, 1)) / RAD;
    const set = s.elbow + s.elbowAhead * between(0, 0.5, off) + s.elbowBehind * between(0, 0.5, -off) + (bent - elbows) * (s.forearm - 1);
    const elbow = clamp(set, Math.min(0, FOLDS[0] - bent), Math.max(0, FOLDS[1] - bent));
    const whole = times(turnZ(out * s.out * RAD), turnX(-more));
    by(sided('UpperArm', i), whole);
    for (const b of ['LowerArm', 'Hand'] as const) by(sided(b, i), times(whole, turnX(-elbow * RAD)));
    // (Round his upper arm, as a shoulder turns; then round the line from his shoulder to his wrist.)
    const hand = about(unit(turn(of('UpperArm'), [0, 1, 0])), out * s.handsOut * RAD);
    for (const b of arms) by(sided(b, i), hand);
    const pointing = about(unit(add(bone('UpperArm', 'LowerArm'), bone('LowerArm', 'Hand'))), out * s.elbowsOut * RAD);
    for (const b of arms) by(sided(b, i), pointing);
    for (const b of ['UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const) by(sided(b, i), turnY(out * s.toes * RAD));
  }
  const rest = mix(HIPS[0], HIPS[1], run);
  const hips: V3 = [m.hips[0] + (s.sway * on + s.inward) / 100, rest + (m.hips[1] - rest) * s.bob + s.rise / 100, m.hips[2]];
  const placed = ankles.map(([x, y, z]): V3 => [x * s.apart, 0.095 + (y - 0.095) * s.lift, m.hips[2] + (z - m.hips[2]) * s.stride - s.balance / 100]) as [V3, V3];
  return { turns, hips, ankles: placed };
}
