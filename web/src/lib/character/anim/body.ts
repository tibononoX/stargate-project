// A character's body in motion (docs/CHARACTER_PLAN.md): from where the rules put him (lib/character/moves.ts, acts.ts) to where
// every bone of his model is. His feet walk (feet.ts), his trunk and arms go with them (holds.ts), his hands find something to
// do (gestures.ts) or hold what he climbs (acts.ts), his pack and her hair swing (springs.ts); landings, leans, breath and
// tiredness over it all; what he does that is heard or leaves a trace comes out as cues (cues.ts). Any model with a person's
// skeleton moves by it (rig/model.ts), by how long its legs are. Pure: the same moves give the same poses.
import type { CueKind } from '../cues.ts';
import { STEP, atSteps, groundFor, slopeAt, stairLine, surfaceAt, type Ground } from '../ground.ts';
import { JUMP, RUN, WALK, type Mover } from '../moves.ts';
import { RAD, add, between, clamp, ease, mix, scale, sub, toward, turnTo, type V3 } from '../rig/math.ts';
import { skinOf, type Model } from '../rig/model.ts';
import { mixHold, posed, type Bend, type FootAt, type Hold, type Posed } from '../rig/pose.ts';
import { BONE, REFERENCE_JOINTS } from '../rig/skeleton.ts';
import { actPose, inReach } from './acts.ts';
import { BODY, EVEN, RUN_STANCE, STAIR_STRIDE, WALK_STANCE, footAtHome, gaitOf, rest, rocker, stride, ways, type Foot, type Gait, type Stance } from './feet.ts';
import { GESTURES, IDLE, gestured, intoGesture, type GestureName } from './gestures.ts';
import { MANNERS, airHold, crouchedHold, easyHold, goingHold, type Manner } from './holds.ts';
import { swung, type Swings } from './springs.ts';

/** What is round him that he answers to: the wind at him (m/s), how cold it is (°C), sand, hail or heavy rain in the air (0 to 1), how long since the gate burst open before him (s), what he looks at. */
export type Scene = { wind: { x: number; z: number }; celsius: number; beaten: number; burst: number; look: V3 | null };
export const CALM: Scene = { wind: { x: 0, z: 0 }, celsius: 15, beaten: 0, burst: Infinity, look: null };

/** Something he did (cues.ts): where, how hard, which foot or hand. */
export type Did = { kind: CueKind; at: V3; force: number; side: 0 | 1; part?: 'heel' | 'ball'; seconds?: number };

/** Lengths and speeds in shares of the model's size, but for what `skin` and `pose` give. */
export type Walker = {
  model: Model;
  manner: Manner;
  /** Where in his stride he is: 0 his left heel comes down, 0.5 his right. */
  phase: number;
  moving: boolean;
  /** The speed his steps are made for, m/s: his own, caught up with in a tenth of a second. */
  pace: number;
  feet: [Foot, Foot];
  /** What carries him, how high: the ground, on steps the line they follow; and his own height over it, a jump of it evened out. */
  under: number;
  level: number;
  /** In the air, 0 to 1; on the way up (1 as he leaves the ground) or down (-1), how far apart his legs are then, his `lead` foot ahead; how long he has been falling, s. */
  air: number;
  rising: number;
  apart: number;
  lead: 0 | 1;
  fell: number;
  /** Crouched, 0 to 1. */
  low: number;
  grounded: boolean;
  /** His knees taking a landing: how far down, m, and how fast; a hard one, his hands and back with it, 0 to 1. */
  dip: number;
  dipping: number;
  hard: number;
  /** His hips lowered for his feet to reach the ground, m: no faster than his knees would bend, and up again gently. */
  sink: number;
  /** Leaning into what he does: forward, aside; his speed ahead and his facing the last time. */
  forward: number;
  aside: number;
  ahead: number;
  facing: number;
  time: number;
  /** Standing: which leg his weight is on (-1 to 1) and is going to, when he next shifts it; his hands' business and when it began. */
  on: number;
  onto: -1 | 1;
  shift: number;
  gesture: { name: GestureName; t: number } | null;
  /** The cold's, the weather's and the gate's hold on him, 0 to 1 each. */
  chilled: number;
  shielded: number;
  /** Where he looks, from straight ahead: to his left, up; radians. */
  gaze: [number, number];
  /** How tired he is, 0 to 1; his breath, 0 to 1 round. */
  tired: number;
  breath: number;
  /** In an act: which hands hold on; what he was like as it began or ended, fading out over `left` s. */
  acts: boolean;
  held: [boolean, boolean];
  before: { hold: Hold; feet: [FootAt, FootAt]; at: { x: number; y: number; z: number; facing: number }; left: number } | null;
  hold: Hold;
  swings: Swings | null;
  random: number;
  /** Nothing of him moves but his breath. */
  atRest: boolean;
  pose: Posed;
  /** Every joint of the model, for the card. */
  skin: Float32Array;
  /** What he did since the last time. */
  did: Did[];
};

/** Into an act and out of it, s. */
const FADE = 0.17;
/** A run's one strike is at least this hard (cues.ts): softer, it would be a walk's sole. */
const STRIKE = 0.45;
/** His sole is down under this slope, radians. */
const FLAT = 2 * RAD;
/** Landing this hard, m/s, his hands and back take some of it; this hard, all they can. */
const HARD = 4.4;
const HARDEST = 8;

/** Where he or she is, in shares of their size. */
const moverFor = (m: Mover, size: number): Mover => (size === 1 ? m : { ...m, x: m.x / size, y: m.y / size, z: m.z / size, vx: m.vx / size, vy: m.vy / size, vz: m.vz / size, landed: m.landed / size });

/** The next of a walker's own numbers, 0 to 1 (the same walker, the same numbers). */
const next = (seed: number) => {
  const s = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return [s, s / 4294967296] as const;
};

/** Standing on one leg more than the other: the free foot a little ahead and turned out. */
const stanceOn = (onto: -1 | 1): Stance => (onto > 0 ? [[0.088, -0.02, 8 * RAD], [-0.135, 0.045, -20 * RAD]] : [[0.135, 0.045, 20 * RAD], [-0.088, -0.02, -8 * RAD]]);

/** Someone standing where `at` is. */
export function walkerAt(at: Mover, ground: Ground, model: Model, who = model.name, seed = 1): Walker {
  const m = moverFor(at, model.size);
  const g = groundFor(ground, model.size);
  const manner = MANNERS[who] ?? MANNERS.man!;
  const feet = [footAtHome(m, g, 0), footAtHome(m, g, 1)] as [Foot, Foot];
  const hold = easyHold(0, manner);
  const pose = posed(model, { x: at.x, y: at.y, z: at.z, facing: at.facing }, hold, feet);
  const swings = swung(model, pose, null, 0);
  return { model, manner, phase: 0, moving: false, pace: 0, feet, under: m.y, level: m.y, air: 0, rising: 0, apart: 0, lead: 0, fell: 0, low: m.crouched ? 1 : 0, grounded: true, dip: 0, dipping: 0, hard: 0, sink: 0, forward: 0, aside: 0, ahead: 0, facing: m.facing, time: 0, on: 0, onto: 1, shift: 0.9, gesture: null, chilled: 0, shielded: 0, gaze: [0, 0], tired: 0, breath: 0, acts: false, held: [false, false], before: null, hold, swings, random: (seed * 2654435761) >>> 0, atRest: true, pose, skin: skinOf(model, pose.turns, pose.at[0]!, swings.turns), did: [] };
}

const plus = (b: Bend, forward: number, left = 0, roll = 0): Bend => [b[0] + forward, b[1] + left, b[2] + roll];

/** A foot of an act, on the ground where it is. */
const putFoot = (f: FootAt, g: Ground, y: number): Foot => {
  const roll = rocker(f.slope);
  const p = ways(f.heading);
  const at = { x: f.x - p.fx * roll.ahead, z: f.z - p.fz * roll.ahead };
  const py = surfaceAt(g, at.x, at.z, y + 0.25);
  return { x: f.x, y: f.y, z: f.z, heading: f.heading, slope: f.slope, bend: f.bend, tilt: f.tilt, planted: true, px: at.x, py, pz: at.z, pt: slopeAt(g, at.x, at.z, y + 0.25), u: 0, ox: 0, oy: 0, oz: 0, os: 0, oh: 0, ot: 0, from: py, fz: at.z, step: -1, start: null };
};

/** Him `dt` s of the moves that brought him to `at` later; `still`: nothing of his own accord (reduced motion). */
export function walked(w: Walker, at: Mover, ground: Ground, dt: number, still = false, scene: Scene = CALM): Walker {
  const { model, manner } = w;
  const { size } = model;
  const m = moverFor(at, size);
  const g = groundFor(ground, size);
  // (As he comes: what hears him gets this ground's sounds ready for his first step.)
  const did: Did[] = w.time === 0 && dt > 0 ? [{ kind: 'cloth', at: w.pose.at[0]!, force: 0.15, side: 0 }] : [];
  const world = (f: { x: number; y: number; z: number }): V3 => [f.x * size, f.y * size, f.z * size];
  const time = w.time + dt;
  const speed = m.grounded ? Math.hypot(m.vx, m.vz) : 0;

  // Tired by running and climbing, rested by standing; his breath goes with it.
  const effort = m.act ? 0.16 : between(4, 6, speed) * 0.1 + between(2.4, 3.6, speed) * 0.025;
  const tired = clamp(w.tired + (effort > 0.01 ? effort * (1 - w.tired) : -0.055) * dt, 0, 1);
  const breath = (w.breath + dt / mix(4.2, 1.45, tired)) % 1;
  // (In for two fifths of it, out for the rest.)
  const filled = breath < 0.4 ? ease(breath / 0.4) : 1 - ease((breath - 0.4) / 0.5);
  const head = w.pose.at[BONE.head]!;
  if (w.breath < 0.4 && breath >= 0.4) did.push({ kind: 'exhale', at: head, force: 0.15 + 0.85 * tired, side: 0, seconds: mix(2, 0.7, tired) });
  if (breath < w.breath) did.push({ kind: 'inhale', at: head, force: 0.1 + 0.8 * tired, side: 0, seconds: mix(1.6, 0.55, tired) });

  // Climbing: his keys say where everything is.
  if (m.act) {
    const a = inReach(w.model, actPose(m.act, size));
    const before = w.acts ? (w.before && w.before.left > dt ? { ...w.before, left: w.before.left - dt } : null) : { hold: w.hold, feet: w.feet, at: { x: w.pose.at[0]![0], y: w.pose.at[0]![1], z: w.pose.at[0]![2], facing: w.facing }, left: FADE };
    const k = before ? ease(1 - before.left / FADE) : 1;
    const hold = { ...(before ? mixHold({ ...before.hold, up: 0, aside: 0, ahead: 0 }, a.hold, k) : a.hold), breath: still ? 0 : 0.011 * filled };
    const feet = a.feet.map((f, i) => (before ? mixFoot(before.feet[i as 0 | 1], f, k) : f)) as [FootAt, FootAt];
    const spot = before ? { x: mix(before.at.x, a.at.x, k), y: mix(before.at.y, a.at.y, k), z: mix(before.at.z, a.at.z, k), facing: before.at.facing + turnTo(before.at.facing, a.at.facing) * k } : a.at;
    // (As his keys had them, not as they fade in.)
    const was = w.acts && w.held;
    a.hold.grips.forEach((grip, i) => {
      const had = was && was[i as 0 | 1];
      const has = (grip?.share ?? 0) > 0.55;
      if (has && !had) did.push({ kind: 'grab', at: grip!.at, force: 0.45, side: i as 0 | 1 });
      if (!has && had) did.push({ kind: 'release', at: w.pose.at[i ? BONE.rightHand : BONE.leftHand]!, force: 0.2, side: i as 0 | 1 });
    });
    w.feet.forEach((f, i) => {
      if (w.acts && a.stands[i as 0 | 1] && !f.planted) did.push({ kind: 'step', at: world(a.feet[i as 0 | 1]), force: 0.35, side: i as 0 | 1, part: 'ball' });
    });
    if (!w.acts) did.push({ kind: 'effort', at: head, force: 0.3 + 0.3 * Math.min(1, m.act.top - m.act.base), side: 0 }, { kind: 'cloth', at: w.pose.at[0]!, force: 0.5, side: 0 });
    const held = a.hold.grips.map((grip) => (grip?.share ?? 0) > 0.55) as [boolean, boolean];
    return finish({ ...w, time, tired, breath, acts: true, held, before, moving: false, pace: 0, grounded: false, air: 0, rising: 0, fell: 0, low: 0, dip: 0, dipping: 0, hard: 0, sink: 0, gesture: null, level: m.y, under: m.y, facing: m.facing, forward: 0, aside: 0, ahead: 0, on: 0, shift: 2, feet: feet.map((f, i) => ({ ...w.feet[i as 0 | 1], ...f, planted: a.stands[i as 0 | 1] })) as [Foot, Foot], did }, spot, hold, feet, dt, scene, false);
  }
  if (w.acts) w = { ...w, acts: false, feet: w.feet.map((f) => putFoot(f, g, m.y)) as [Foot, Foot], level: m.y, under: m.y, grounded: m.grounded, before: { hold: w.hold, feet: w.feet, at: { x: 0, y: 0, z: 0, facing: 0 }, left: FADE }, facing: m.facing };

  const pace = m.grounded ? w.pace + (speed - w.pace) * toward(11, dt) : w.pace;
  const gait = gaitOf(pace, atSteps(g, m.x, m.z, m.vz) ? STAIR_STRIDE / size : Infinity);
  // As many of those steps as take him where he goes.
  gait.period = clamp(gait.stride / Math.max(0.05, speed), 0.45, 2.2);
  const moving = m.grounded && speed > (w.moving ? 0.07 : 0.12);
  let { phase, feet } = w;
  // Come down: his feet on the ground where they are.
  const landing = m.grounded && !w.grounded;
  if (landing) {
    feet = feet.map((f) => putFoot(f, g, m.y)) as [Foot, Foot];
    // (Heard with his gear and his clothes: lib/ambience/foley.ts.)
    did.push({ kind: 'land', at: [at.x, at.y, at.z], force: clamp(m.landed / HARDEST, 0.15, 1), side: 0 });
    if (m.landed > HARD) did.push({ kind: 'effort', at: head, force: clamp(m.landed / HARDEST, 0.3, 1), side: 0 });
  }
  if (moving && !w.moving && w.pace < 0.8) {
    // Off with the foot further behind, the other taking his weight. (Turning back at a run, he goes on with the step he is in.)
    const way = { x: m.vx / speed, z: m.vz / speed };
    const ahead = feet.map((f) => f.x * way.x + f.z * way.z);
    const first = ahead[0]! <= ahead[1]! ? 0 : 1;
    phase = (gait.duty + 0.001 + (first ? 0.5 : 0)) % 1;
  }
  // (His steps hardly go on while he still slides the way he came.)
  const along = speed > 0 ? (m.vx * Math.sin(m.facing) + m.vz * Math.cos(m.facing)) / speed : 1;
  const gone = moving && w.moving ? (dt / gait.period) * clamp(along * 1.5 + 0.4, 0.1, 1) : 0;
  phase = (phase + gone) % 1;

  const leaving = !m.grounded && w.grounded;
  if (leaving && m.vy > 0.5) did.push({ kind: 'jump', at: [at.x, at.y, at.z], force: 0.5, side: 0 }, { kind: 'gear', at: w.pose.at[BONE.upperChest]!, force: 0.4, side: 0 });
  const air = clamp(w.air + (m.grounded ? -9 : 10) * dt, 0, 1);
  const rising = m.grounded ? w.rising * Math.exp(-9 * dt) : w.rising + (clamp(m.vy / JUMP, -1, 1) - w.rising) * toward(w.grounded ? 60 : 14, dt);
  const fell = m.grounded ? 0 : m.vy < 0 ? w.fell + dt : 0;
  // (Off the ground, the foot ahead stays ahead.)
  const apart = m.grounded ? w.apart : leaving ? between(1.2, RUN * 0.9, Math.hypot(m.vx, m.vz)) : w.apart;
  const lead = leaving ? ((w.phase < 0.5 ? 1 : 0) as 0 | 1) : w.lead;
  const low = w.low + ((m.crouched ? 1 : 0) - w.low) * toward(10, dt);
  // A spring, stopped as fast as it can without swinging.
  const dipping = (landing ? -m.landed * 0.95 : w.dipping) + (-90 * w.dip - 18 * w.dipping) * dt;
  const dip = clamp(w.dip + dipping * dt, -0.42, 0.012);
  const hard = landing ? between(HARD, HARDEST, m.landed) : Math.max(0, w.hard - dt * 1.5);
  const ahead = m.vx * Math.sin(m.facing) + m.vz * Math.cos(m.facing);
  const push = dt > 0 ? (ahead - w.ahead) / dt : 0;
  const veer = dt > 0 ? (turnTo(w.facing, m.facing) / dt) * speed : 0;
  const forward = w.forward + (clamp(push * 0.014, -0.19, 0.2) - w.forward) * toward(9, dt);
  const aside = w.aside + (clamp(-veer * 0.0095, -0.2, 0.2) - w.aside) * toward(8, dt);
  // Up and down a slope or steps with them; what is a step for him alone (a kerb, a tread taken from the side), eased.
  const under = m.grounded ? (stairLine(g, m.x, m.z) ?? m.y) : m.y;
  const rode = w.level + (Math.abs(under - w.under) < 0.06 ? under - w.under : 0);
  const level = m.grounded ? rode + (under - rode) * toward(13, dt) : m.y;

  // Standing: his weight from one leg to the other, his hands finding something to do.
  const standing = m.grounded && !moving && !m.crouched && !still;
  let { random, onto, shift, gesture } = w;
  const roll = () => {
    const [s, v] = next(random);
    random = s;
    return v;
  };
  if (standing) {
    shift -= dt;
    if (shift <= 0) {
      onto = onto > 0 ? -1 : 1;
      shift = 7 + roll() * 9;
      if (!gesture && roll() < 0.62) gesture = { name: IDLE[Math.floor(roll() * IDLE.length)]!, t: -0.4 - roll() * 1.5 };
    }
  } else shift = Math.max(shift, 0.9);
  if (gesture) {
    const of = GESTURES[gesture.name];
    const t = gesture.t + dt * (standing || gesture.t < of.into ? 1 : 1);
    // (Called away: his hands come back as fast as they went.)
    gesture = t >= of.long ? null : { ...gesture, t: !standing && t < of.long - of.into * 0.8 ? of.long - of.into * 0.8 * intoGesture(of, Math.max(0, t)) : t };
  }
  const on = w.on + ((standing ? onto : 0) - w.on) * toward(standing ? 2.6 : 8, dt);
  const stance = standing ? stanceOn(onto) : EVEN;
  // The wind in his face, what it carries, the cold, the gate's burst.
  const gust = Math.hypot(scene.wind.x, scene.wind.z);
  const against = gust > 0.5 ? -(scene.wind.x * Math.sin(m.facing) + scene.wind.z * Math.cos(m.facing)) : 0;
  const across = gust > 0.5 ? scene.wind.x * Math.cos(m.facing) - scene.wind.z * Math.sin(m.facing) : 0;
  const struck = scene.burst >= 0 && scene.burst < 1.5 && m.z > 0 && m.z < 9 ? 1 : 0;
  const shield = m.grounded && pace < RUN * 0.8 && !m.crouched ? Math.max(struck, between(12, 20, against) * between(0.25, 0.6, scene.beaten)) : 0;
  const shielded = w.shielded + (shield - w.shielded) * toward(struck ? 14 : 5, dt);
  const chilled = w.chilled + ((standing && scene.celsius < -12 && shift > 1 && shielded < 0.2 ? 1 : 0) - w.chilled) * toward(2.2, dt);
  if (chilled > 0.3) gesture = null;

  if (!m.grounded) {
    // Off the ground his legs are straight, his toes the last to leave it; at the top his knees come up, the more so if
    // he ran, one leg ahead and the other behind; down, they reach for the ground.
    const way = ways(m.facing);
    const top = 1 - rising * rising;
    feet = feet.map((f, i): Foot => {
      const s = i ? -1 : 1;
      const ahead = i === lead ? mix(0.07 + 0.07 * top, 0.32 + 0.1 * top, apart) : mix(-0.06, -0.38 - 0.06 * top, apart);
      const knee = i === lead ? mix(0.13 * top, 0.13 + 0.17 * top, apart) : mix(0.08 * top, 0.11 + 0.1 * top, apart);
      const slope = (i === lead ? mix(-28, -8, apart) : mix(-32, -58, apart)) * RAD * mix(0.6, 1.15, ease(rising));
      const to = { x: m.x + way.lx * s * 0.09 + way.fx * ahead, z: m.z + way.lz * s * 0.09 + way.fz * ahead, y: m.y + rocker(slope).up + knee, slope };
      const k = toward(16, dt);
      // (He falls with it: its height is eased from his feet's, not from the ground's.)
      const y = m.y + mix(f.y - w.level, to.y - m.y, k);
      return { ...f, planted: false, x: mix(f.x, to.x, k), z: mix(f.z, to.z, k), y, slope: mix(f.slope, to.slope, k), bend: f.bend * (1 - k), tilt: f.tilt * (1 - k), heading: f.heading + turnTo(f.heading, m.facing + s * 4 * RAD) * k, step: -1, start: null };
    }) as [Foot, Foot];
  } else if (moving) feet = [stride(feet[0], 0, phase, m, g, gait, gone, dt), stride(feet[1], 1, phase, m, g, gait, gone, dt)];
  else {
    const down = (f: Foot) => f.step > 0.65 || (f.planted && f.step < 0);
    const left = rest(feet[0], 0, m, g, dt, down(feet[1]), stance);
    feet = [left, rest(feet[1], 1, m, g, dt, down(left), stance)];
  }
  // Each foot as it comes down, and leaves.
  if (w.grounded && m.grounded)
    feet.forEach((f, i) => {
      const was = w.feet[i as 0 | 1];
      const side = i as 0 | 1;
      const force = moving ? Math.max(gait.run > 0.5 ? STRIKE : 0, mix(mix(0.1, 0.3, between(0.4, WALK, pace)), mix(0.6, 0.88, between(RUN, 6, pace)), gait.run) * (m.crouched ? 0.35 : 1)) : 0.12;
      if (f.planted && !was.planted) {
        did.push({ kind: moving ? 'step' : 'scuff', at: world({ x: f.px, y: f.py, z: f.pz }), force, side, part: gait.run > 0.5 ? 'ball' : 'heel' });
        // (His gear shakes at every step of a run, every other one of a walk.)
        if (moving && (gait.run > 0.5 || side === 0)) did.push({ kind: 'gear', at: w.pose.at[BONE.upperChest]!, force, side });
      } else if (!f.planted && was.planted && moving) did.push({ kind: 'push', at: world({ x: f.px, y: f.py, z: f.pz }), force, side, part: 'ball' }, { kind: 'cloth', at: w.pose.at[0]!, force, side });
      // Walking, the sole comes down after the heel.
      else if (f.planted && moving && gait.run <= 0.5 && was.slope > FLAT && f.slope <= FLAT) did.push({ kind: 'step', at: world({ x: f.px, y: f.py, z: f.pz }), force, side, part: 'ball' });
    });
  // Stopping hard from a sprint, he skids.
  if (m.grounded && push < -9 && w.ahead > 3.6 && speed > 1.5 && Math.floor(time * 6) !== Math.floor(w.time * 6)) did.push({ kind: 'skid', at: [at.x, at.y, at.z], force: between(2, 5, speed), side: 0, seconds: 0.2 });

  // ---------------------------------------------------------------------------------------- how he holds himself

  const going = between(0.05, 0.7, pace);
  let hold = mixHold(easyHold(on, manner), goingHold(phase, gait, pace, manner, tired), going);
  hold = mixHold(hold, crouchedHold(phase, going, Math.min(1, gait.full)), low * (1 - air));
  hold = mixHold(hold, airHold(rising, apart, lead, fell, time), ease(air));
  // (A landing bends his back as his legs take it, not all at once.)
  const jarred = hard * (1 - ease(air));
  const bowed = dip * (1 - ease(air));
  const settle = 1 - 0.55 * low;
  hold = {
    ...hold,
    up: hold.up + dip * settle - 0.02 * tired * (1 - going),
    hips: plus(hold.hips, forward * 0.35 - bowed * 0.75 + 0.1 * jarred, 0, aside * 0.6 - across * 0.0022),
    spine: plus(hold.spine, forward * 0.25 - bowed * 0.55 + 0.12 * jarred + 0.0035 * clamp(against, -12, 26) + 0.05 * tired * (1 - going)),
    chest: plus(hold.chest, forward * 0.22 - bowed * 0.4 + 0.12 * jarred + 0.0035 * clamp(against, -12, 26) + 0.05 * tired * (1 - going), 0, aside * 0.25 - across * 0.0018),
    upper: plus(hold.upper, forward * 0.18 - dip * 0.2 - 0.045 * filled * tired, 0, aside * 0.15),
    neck: plus(hold.neck, -forward * 0.4 + bowed * 0.6 - 0.16 * jarred, 0, -aside * 0.4),
    head: plus(hold.head, -forward * 0.4 + bowed * 0.7 - 0.12 * jarred, 0, -aside * 0.4 + across * 0.002),
    arms: hold.arms.map((a) => ({ ...a, flex: a.flex - dip * 1.1 + 0.5 * jarred, out: a.out - dip * 0.9 + Math.max(0, -forward) * 1.4, elbow: a.elbow - dip * 1.6, up: a.up + 0.045 * filled * (0.3 + tired) })) as Hold['arms'],
    breath: still ? 0 : mix(0.0042, 0.014, tired) * filled,
  };

  // Where he looks: at what there is to see, if it isn't behind him; now and then about him.
  let [yaw, pitch] = [0, 0];
  if (scene.look && !still) {
    const d = sub(scene.look, head);
    const turned = turnTo(m.facing, Math.atan2(d[0], d[2]));
    const far = Math.hypot(d[0], d[2]);
    if (Math.abs(turned) < 1.9 && far > 0.5) [yaw, pitch] = [clamp(turned, -1.15, 1.15), clamp(Math.atan2(d[1], far), -0.5, 0.6)];
  } else if (standing) {
    const t = time * 0.23 + (w.random % 997) * 0.01;
    yaw = 0.5 * Math.sin(t) * ease((Math.sin(t * 2.7) + 0.35) * 1.2);
    pitch = 0.06 * Math.sin(t * 1.7);
  }
  const heed = (1 - going * 0.45) * (1 - air * 0.7) * (1 - between(4, 6, pace) * 0.8) * (1 - shielded);
  const gaze: [number, number] = [w.gaze[0] + (yaw * heed - w.gaze[0]) * toward(4.5, dt), w.gaze[1] + (pitch * heed - w.gaze[1]) * toward(4.5, dt)];
  hold = { ...hold, upper: plus(hold.upper, 0, gaze[0] * 0.16), neck: plus(hold.neck, -gaze[1] * 0.4, gaze[0] * 0.34), head: plus(hold.head, -gaze[1] * 0.6, gaze[0] * 0.5, -gaze[0] * 0.06) };

  // No higher than his legs reach: a foot on the ground stays on it (one on a step below the other), and one on its way
  // down to a step takes him down with it, from the moment it leaves the ground.
  let sink = m.grounded ? Math.max(w.sink * Math.exp(-7 * dt), w.sink - 0.9 * dt) : 0;
  if (m.grounded) {
    sink = Math.min(lowered({ feet, hold, m, g, gait, phase, moving, level, under, least: sink }), w.sink + 1.8 * dt);
    hold = { ...hold, up: hold.up - sink };
  }
  let { before } = w;
  if (before) {
    before = before.left > dt ? { ...before, left: before.left - dt } : null;
    if (before) hold = { ...mixHold(before.hold, hold, ease(1 - before.left / FADE)), up: hold.up, aside: hold.aside, ahead: hold.ahead };
  }
  const spot = { x: at.x, y: level * size, z: at.z, facing: m.facing };
  const busy = gesture ? { of: GESTURES[gesture.name], share: intoGesture(GESTURES[gesture.name], Math.max(0, gesture.t)) * (1 - going), t: Math.max(0, gesture.t) } : null;
  const pose = (h: Hold) => posed(model, spot, h, feet);
  if (busy) hold = gestured(hold, pose, busy.of, busy.share, busy.t, size);
  hold = gestured(hold, pose, GESTURES.cold, chilled, time, size);
  hold = gestured(hold, pose, GESTURES.shield, shielded, time, size);
  const quiet = m.grounded && !moving && pace < 0.02 && air === 0 && !before && Math.abs(dip) < 5e-4 && hard === 0 && Math.abs(forward) < 2e-3 && Math.abs(aside) < 2e-3 && Math.abs(sink - w.sink) < 1e-5 && (low < 1e-3 || low > 0.999) && Math.abs(level - m.y) < 1e-3 && Math.abs(on - (standing ? onto : 0)) < 0.02 && !gesture && chilled < 0.01 && shielded < 0.01 && Math.abs(gaze[0] - w.gaze[0]) < 4e-4 && tired < 0.25 && gust < 9 && feet.every((f) => f.planted && f.step < 0 && Math.abs(f.slope) < 0.01);
  return finish({ ...w, phase, moving, pace, feet, under, level, air, rising, apart, lead, fell, low: low < 1e-3 ? 0 : low > 0.999 ? 1 : low, grounded: m.grounded, dip, dipping, hard, sink, forward, aside, ahead, facing: m.facing, time, on, onto, shift, gesture, chilled, shielded, gaze, tired, breath, before, random, did }, spot, hold, feet, dt, scene, quiet);
}

/** His pose from his hold, what swings on him with it. */
function finish(w: Walker, spot: { x: number; y: number; z: number; facing: number }, hold: Hold, feet: readonly [FootAt, FootAt], dt: number, scene: Scene, quiet: boolean): Walker {
  const pose = posed(w.model, spot, hold, feet);
  const swings = swung(w.model, pose, w.swings, dt, scene.wind);
  return { ...w, hold, pose, swings, skin: skinOf(w.model, pose.turns, pose.at[0]!, swings.turns), atRest: quiet && swings.calm };
}

function mixFoot(a: FootAt, b: FootAt, t: number): FootAt {
  return { x: mix(a.x, b.x, t), y: mix(a.y, b.y, t), z: mix(a.z, b.z, t), heading: a.heading + turnTo(a.heading, b.heading) * t, slope: mix(a.slope, b.slope, t), bend: mix(a.bend, b.bend, t), tilt: mix(a.tilt, b.tilt, t), ...(b.knee ? { knee: b.knee } : {}) };
}

/** How much lower his hips must be for his legs to reach his feet. */
function lowered({ feet, hold, m, g, gait, phase, moving, level, under, least }: { feet: readonly Foot[]; hold: Hold; m: Mover; g: Ground; gait: Gait; phase: number; moving: boolean; level: number; under: number; least: number }): number {
  const way = ways(m.facing);
  const reach = BODY.thigh + BODY.shin - 0.004;
  // (It comes down on its heel.)
  const strike = rocker(mix(WALK_STANCE[0]![1], RUN_STANCE[0]![1], gait.run) * Math.min(1, gait.full) * RAD);
  let low = least;
  feet.forEach((f, i) => {
    const s = i ? -1 : 1;
    const [hx, hz] = [way.lx * (s * BODY.hip + hold.aside) + way.fx * hold.ahead, way.lz * (s * BODY.hip + hold.aside) + way.fz * hold.ahead];
    // (The hip of the side that tips down is lower.)
    const tip = Math.sin(hold.hips[2]) * s * BODY.hip;
    const most = (x: number, y: number, z: number) => y + Math.sqrt(Math.max(0.04, reach * reach - (hx - x) ** 2 - (hz - z) ** 2)) - level - tip;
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
  return low;
}

/** A point of the average man standing straight, where someone's bone takes it, m in the world. */
export const pointOf = (w: Walker, bone: number, p: V3): V3 => {
  const d = scale(sub(p, REFERENCE_JOINTS[bone]!), w.model.size);
  const [x, y, z, q] = w.pose.turns[bone]!;
  const t: V3 = [2 * (y * d[2] - z * d[1]), 2 * (z * d[0] - x * d[2]), 2 * (x * d[1] - y * d[0])];
  return add(w.pose.at[bone]!, [d[0] + q * t[0] + y * t[2] - z * t[1], d[1] + q * t[1] + z * t[0] - x * t[2], d[2] + q * t[2] + x * t[1] - y * t[0]]);
};
