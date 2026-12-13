// A character's body in motion (docs/CHARACTER_PLAN.md): from where the rules put him (lib/character/moves.ts, acts.ts) to where
// every bone of his model is. His feet step (feet.ts), his hips go with them, his trunk and arms too (holds.ts), his hands
// find something to do (gestures.ts) or hold what he climbs (acts.ts), his pack and her hair swing (springs.ts); landings,
// leans, breath and tiredness over it all; what he does that is heard or leaves a trace comes out as cues (cues.ts).
// Nothing of him starts or stops at once (rig/math.ts `chase`): what the rules change in a moment, he takes a moment over.
// Any model with a person's skeleton moves by it (rig/model.ts), by how long its legs are. Pure: the same moves give the
// same poses.
import type { CueKind } from '../cues.ts';
import { carriedAt, edgeOf, groundFor, steepAt, surfaceAt, topNear, topOf, type Ground } from '../ground.ts';
import { JUMP, RUN, WALK, type Mover } from '../moves.ts';
import { RAD, add, between, chase, clamp, ease, eased, length, mix, scale, sub, toward, turn, turnTo, type Eased, type V3 } from '../rig/math.ts';
import { skinOf, type Model } from '../rig/model.ts';
import { mixArm, mixHold, posed, type Bend, type FootAt, type Hold, type Posed } from '../rig/pose.ts';
import { BONE, REFERENCE_JOINTS, sided } from '../rig/skeleton.ts';
import { actPose, inReach } from './acts.ts';
import { BODY, LEG, REACHES, evenAt, STAIR_STRIDE, comeDown, footAtHome, gaitOf, heelFor, home, lifted, putDown, rocker, stanceSlope, stays, swings, tooHigh, ways, type Foot, type Stance } from './feet.ts';
import { GESTURES, IDLE, gestured, intoGesture, type GestureName } from './gestures.ts';
import { MANNERS, airFoot, airHold, crouchedHold, easyHold, goingHold, shares, type Manner } from './holds.ts';
import { motionNow } from './motion.ts';
import { easeFrom, easedOn, footed, goingFrom, jointed, legsOf, played, recordedBody, settles, type Ease, type Going, type Recorded } from './recorded.ts';
import type { Footing } from './footing.ts';
import { swung, type Swings } from './springs.ts';

/** What is round him that he answers to: the wind at him (m/s), how cold it is (°C), sand, hail or heavy rain in the air (0 to 1), how long since the gate burst open before him (s), what he looks at. */
export type Scene = { wind: { x: number; z: number }; celsius: number; beaten: number; burst: number; look: V3 | null };
export const CALM: Scene = { wind: { x: 0, z: 0 }, celsius: 15, beaten: 0, burst: Infinity, look: null };

/** Something he did (cues.ts): where, how hard, which foot or hand. */
export type Did = { kind: CueKind; at: V3; force: number; side: 0 | 1; part?: 'heel' | 'ball'; seconds?: number };

/**
 * What of him follows the rest, each with a speed of its own: the ways his hips and his shoulders face (radians); crouched,
 * off the ground, his arms then, his knees bent for a jump, 0 to 1; leaning ahead and aside; how far over what carries him he still is, and
 * his hips lowered for his feet to reach, m; which leg his weight is on, -1 to 1; where he looks, from straight ahead; the
 * weather's and the cold's hold on him, 0 to 1; how much he is on steps;
 * the speed his back and arms go at (m/s), how much they run, and how fully they go (his legs change sooner);
 * how far his hips still are from where they should be, into an act, out of one or stopped by a wall, m.
 */
const FOLLOWS = ['taller', 'hips', 'shoulders', 'low', 'air', 'wound', 'forward', 'aside', 'lift', 'sink', 'on', 'left', 'up', 'shield', 'chill', 'arms', 'steep', 'goes', 'run', 'full', 'slipX', 'slipY', 'slipZ'] as const;
type Follows = Record<(typeof FOLLOWS)[number], Eased>;

/** Lengths and speeds in shares of the model's size, but for what `skin` and `pose` give. */
export type Walker = {
  model: Model;
  manner: Manner;
  /** Where in his stride he is: 0 his left heel comes down, 0.5 his right; his arms and back, a moment behind when his feet are hurried. */
  phase: number;
  beat: number;
  moving: boolean;
  /** The speed his steps are made for, m/s: his own, caught up with in a tenth of a second; how much he hurries them, 0 to 1. */
  pace: number;
  hurry: number;
  feet: [Foot, Foot];
  follows: Follows;
  /** Where he was the last time, how fast he went, and what carried him, how high. */
  last: { x: number; y: number; z: number; vx: number; vz: number; carried: number; facing: number };
  /** His speed's own change, m/s². */
  ax: number;
  az: number;
  /** On the way up (1 as he leaves the ground) or down (-1), how far apart his legs are then, his `lead` foot ahead; how long he has been falling, s. */
  rising: number;
  apart: number;
  lead: 0 | 1;
  fell: number;
  grounded: boolean;
  /** His knees taking a landing: how far down, m, and how fast; a hard one, his hands and back with it, 0 to 1. */
  dip: number;
  dipping: number;
  hard: number;
  time: number;
  /** Standing: which leg his weight is going to, when he next shifts it; his hands' business and when it began. */
  onto: -1 | 1;
  shift: number;
  gesture: { name: GestureName; t: number } | null;
  /** How tired he is, 0 to 1; his breath, 0 to 1 round. */
  tired: number;
  breath: number;
  /** In an act: which hands hold on; how he held himself and where his feet were as it began or ended, fading out over `left` s. */
  acts: boolean;
  /** How far along it he was, s. */
  act: number;
  held: [boolean, boolean];
  before: { hold: Hold; feet: [FootAt, FootAt]; left: number } | null;
  hold: Hold;
  /** How far each hand is pushed clear of him and of walls, from his chest, m. */
  pushed: readonly (readonly [Eased, Eased, Eased])[];
  /** Walking or running as recorded (recorded.ts); what is left of going from one way of moving to another. */
  recorded: Recorded | null;
  ease: Ease | null;
  /** How his pose was going on. */
  goes: Going | null;
  /** How each foot holds the ground (footing.ts); none: his gait has them, and they are there. */
  footings: readonly [Footing | null, Footing | null];
  swings: Swings | null;
  random: number;
  /** Nothing of him moves but his breath. */
  atRest: boolean;
  pose: Posed;
  /** How fast his hips go, m/s in the world. */
  hipsV: V3;
  /** Every joint of the model, for the card. */
  skin: Float32Array;
  /** What he did since the last time. */
  did: Did[];
};

/** Into an act and out of it, s. */
const FADE = 0.22;
/** A run's one strike is at least this hard (cues.ts): softer, it would be a walk's sole. */
const STRIKE = 0.45;
/** His sole is down under this slope, radians. */
const FLAT = 2 * RAD;
/** Landing this hard, m/s, his hands and back take some of it; this hard, all they can. */
const HARD = 4.4;
const HARDEST = 8;
/** Standing, a foot steps to where it belongs when this far from it (m, radians), in this long (s). */
const STRAY = 0.06;
const STRAY_TURN = 26 * RAD;
const STEP_TIME = 0.26;
/** A foot on the ground turns on its ball once his hips are turned this far from it, this fast, radians a second; past `TWISTED` it has to leave. */
const PIVOTS = 20 * RAD;
const PIVOT = 6.5;
const TWISTED = 62 * RAD;
/** Further from under him than this, m, a foot on the ground has to leave. */
const TRAILS = 0.78;
/** His shortest stride (two steps), s. */
const QUICKEST = 0.38;
/** His speed changes no faster than this of his own, m/s². */
const STOPPED = 45;
/** Landing on his way this fast, m/s, he runs on from one foot. */
const RUNS_ON = 1.3;

/** Him with what his legs do, for the rules (moves.ts): it is his feet that move him. */
export const driven = (m: Mover, w: Walker): Mover => ({ ...m, legs: w.recorded ? { x: w.recorded.goes.x * w.model.size, z: w.recorded.goes.z * w.model.size, push: w.feet[0].planted || w.feet[1].planted } : null });
/** Walking and running as recorded: on in the game; off, by the gait worked out here (the development page's switch). */
export const RECORDED = { on: true };
/** Nothing to step on, off or into just round him. */
const openGround = (g: Ground, m: Mover) => !g.solids.length || (steepAt(g, m.x, m.z, m.y, { x: 0, z: 1 }) === 0 && ROUND.every(([x, z]) => Math.abs(surfaceAt(g, m.x + x, m.z + z, m.y + 2.5) - m.y) < 0.14));
const ROUND = [[0, 0.4], [0, -0.4], [0.4, 0], [-0.4, 0]] as const;

/** Where he or she is, in shares of their size. */
const moverFor = (m: Mover, size: number): Mover => (size === 1 ? m : { ...m, x: m.x / size, y: m.y / size, z: m.z / size, vx: m.vx / size, vy: m.vy / size, vz: m.vz / size, goX: m.goX / size, goZ: m.goZ / size, landed: m.landed / size });

/** The next of a walker's own numbers, 0 to 1 (the same walker, the same numbers). */
const next = (seed: number) => {
  const s = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
  return [s, s / 4294967296] as const;
};

/** Standing on one leg more than the other: the free foot a little ahead and turned out. */
const stanceOn = (onto: -1 | 1): Stance => (onto > 0 ? [[0.088, -0.02, 8 * RAD], [-0.135, 0.045, -20 * RAD]] : [[0.135, 0.045, 20 * RAD], [-0.088, -0.02, -8 * RAD]]);

/** What a place of a hand must move by to be clear of what stands round him: out of it on his side of it. */
function clearOfWalls(g: Ground, m: { x: number; y: number; z: number }): ((p: V3) => V3) | undefined {
  const near = g.blocks.filter((b) => m.x > b.x0 - 0.9 && m.x < b.x1 + 0.9 && m.z > b.z0 - 0.9 && m.z < b.z1 + 0.9 && (b.low ?? -9) < m.y + 2 && !(b.poly ? edgeOf(b, m.x, m.z).within : m.x > b.x0 && m.x < b.x1 && m.z > b.z0 && m.z < b.z1));
  if (!near.length) return undefined;
  const off = 0.05;
  return (p) => {
    let by: V3 = [0, 0, 0];
    for (const b of near) {
      const [x, z] = [p[0] + by[0], p[2] + by[2]];
      if (b.poly) {
        // (A rock: out through its side nearest the hand, as far as its top there.)
        const e = edgeOf(b, x, z);
        const under = topNear(b, x, z) + off - p[1];
        if ((!e.within && Math.hypot(x - e.x, z - e.z) >= off) || under <= 0) continue;
        const way: V3 = [e.x + e.nx * off - x, 0, e.z + e.nz * off - z];
        by = add(by, way, ease(under / 0.12) * Math.min(1, 0.3 / Math.max(0.3, length(way))));
        continue;
      }
      const under = topOf(b, z) + off - p[1];
      if (x <= b.x0 - off || x >= b.x1 + off || z <= b.z0 - off || z >= b.z1 + off || under <= 0 || p[1] < (b.low ?? -9) - off) continue;
      // (The side he is on: it doesn't change as his hand swings.)
      const [fx, fz] = [Math.max(b.x0 - m.x, m.x - b.x1), Math.max(b.z0 - m.z, m.z - b.z1)];
      const way: V3 = fx > fz ? [(m.x < b.x0 ? b.x0 - off : b.x1 + off) - x, 0, 0] : [0, 0, (m.z < b.z0 ? b.z0 - off : b.z1 + off) - z];
      // (Gently in over its top, and no further than an arm gives.)
      by = add(by, way, ease(under / 0.12) * Math.min(1, 0.3 / Math.max(0.3, length(way))));
    }
    return by;
  };
}

/** Someone standing where `at` is. */
export function walkerAt(at: Mover, ground: Ground, model: Model, who = model.name, seed = 1): Walker {
  const m = moverFor(at, model.size);
  const g = groundFor(ground, model.size);
  const manner = MANNERS[who] ?? MANNERS.man!;
  const feet = [footAtHome(m, g, 0, evenAt(manner.apart)), footAtHome(m, g, 1, evenAt(manner.apart))] as [Foot, Foot];
  const hold = easyHold(0, manner);
  const pose = posed(model, { x: at.x, y: at.y, z: at.z, facing: at.facing }, hold, feet);
  const swings = swung(model, pose, null, 0);
  const follows = Object.fromEntries(FOLLOWS.map((f) => [f, eased(f === 'hips' || f === 'shoulders' ? m.facing : f === 'low' && m.crouched ? 1 : 0)])) as Follows;
  return { model, manner, phase: 0, beat: 0, moving: false, pace: 0, hurry: 0, feet, follows, last: { x: m.x, y: m.y, z: m.z, vx: m.vx, vz: m.vz, carried: m.y, facing: m.facing }, ax: 0, az: 0, rising: 0, apart: 0, lead: 0, fell: 0, grounded: true, dip: 0, dipping: 0, hard: 0, time: 0, onto: 1, shift: 0.9, gesture: null, tired: 0, breath: 0, acts: false, act: 0, held: [false, false], before: null, hold, pushed: [0, 1].map(() => [eased(), eased(), eased()] as const), recorded: null, ease: null, goes: null, footings: [null, null], swings, random: (seed * 2654435761) >>> 0, atRest: true, pose, hipsV: [0, 0, 0], skin: skinOf(model, pose.turns, pose.at[0]!, swings.turns), did: [] };
}

const plus = (b: Bend, forward: number, left = 0, roll = 0): Bend => [b[0] + forward, b[1] + left, b[2] + roll];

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
  const follows = { ...w.follows };
  const follow = (what: keyof Follows, to: number, rate: number) => (follows[what] = chase(follows[what], to, rate, dt)).v;

  // Tired by running and climbing, rested by standing; his breath goes with it.
  const effort = m.act ? 0.16 : between(4, 6, speed) * 0.1 + between(2.4, 3.6, speed) * 0.025;
  const tired = clamp(w.tired + (effort > 0.01 ? effort * (1 - w.tired) : -0.055) * dt, 0, 1);
  const breath = (w.breath + dt / mix(4.2, 1.45, tired)) % 1;
  // (In for two fifths of it, out for the rest.)
  const filled = breath < 0.4 ? ease(breath / 0.4) : 1 - ease((breath - 0.4) / 0.5);
  const head = w.pose.at[BONE.head]!;
  if (w.breath < 0.4 && breath >= 0.4) did.push({ kind: 'exhale', at: head, force: 0.15 + 0.85 * tired, side: 0, seconds: mix(2, 0.7, tired) });
  if (breath < w.breath) did.push({ kind: 'inhale', at: head, force: 0.1 + 0.8 * tired, side: 0, seconds: mix(1.6, 0.55, tired) });

  const last = { x: m.x, y: m.y, z: m.z, vx: m.vx, vz: m.vz, carried: m.y, facing: m.facing };
  // Climbing: his keys say where everything is.
  if (m.act) {
    const a = inReach(w.model, actPose(m.act, size));
    // (One after another: he goes on from where the last left him.)
    const begins = !w.acts || m.act.t < w.act - 0.05;
    const before = !begins ? (w.before && w.before.left > dt ? { ...w.before, left: w.before.left - dt } : null) : { hold: w.hold, feet: w.feet, left: FADE };
    const k = before ? ease(1 - before.left / FADE) : 1;
    const hold = { ...(before ? mixHold({ ...before.hold, up: 0, aside: 0, ahead: 0 }, a.hold, k) : a.hold), breath: still ? 0 : 0.011 * filled };
    const feet = a.feet.map((f, i) => (before ? mixFoot(before.feet[i as 0 | 1], f, k) : f)) as [FootAt, FootAt];
    // (As his keys had them, not as they fade in.)
    const was = !begins && w.held;
    a.hold.grips.forEach((grip, i) => {
      const had = was && was[i as 0 | 1];
      const has = (grip?.share ?? 0) > 0.55;
      if (has && !had) did.push({ kind: 'grab', at: grip!.at, force: 0.45, side: i as 0 | 1 });
      if (!has && had) did.push({ kind: 'release', at: w.pose.at[i ? BONE.rightHand : BONE.leftHand]!, force: 0.2, side: i as 0 | 1 });
    });
    w.feet.forEach((f, i) => {
      if (!begins && a.stands[i as 0 | 1] && !f.planted) did.push({ kind: 'step', at: world(a.feet[i as 0 | 1]), force: 0.35, side: i as 0 | 1, part: 'ball' });
    });
    if (begins) did.push({ kind: 'effort', at: head, force: 0.3 + 0.3 * Math.min(1, m.act.top - m.act.base), side: 0 }, { kind: 'cloth', at: w.pose.at[0]!, force: 0.5, side: 0 });
    const held = a.hold.grips.map((grip) => (grip?.share ?? 0) > 0.55) as [boolean, boolean];
    const turned = follow('hips', follows.hips.v + turnTo(follows.hips.v, a.at.facing), 16);
    for (const f of ['low', 'air', 'arms', 'wound', 'forward', 'aside', 'lift', 'sink', 'on', 'left', 'up', 'shield', 'chill'] as const) follows[f] = eased();
    follows.shoulders = eased(turned);
    return finish({ ...w, recorded: null, time, tired, breath, acts: true, act: m.act.t, held, before, moving: false, pace: 0, hurry: 0, grounded: false, rising: 0, fell: 0, dip: 0, dipping: 0, hard: 0, gesture: null, last, ax: 0, az: 0, shift: 2, follows, feet: feet.map((f, i) => ({ ...w.feet[i as 0 | 1], ...f, planted: a.stands[i as 0 | 1], from: null, u: 0 })) as [Foot, Foot], did }, { ...a.at, facing: turned }, hold, feet, dt, scene, false, begins, undefined, w.recorded !== null);
  }
  const climbed = w.acts;
  if (climbed) w = { ...w, acts: false, feet: w.feet.map((f) => comeDown(f, g, m)) as [Foot, Foot], last: { ...last, carried: m.y }, grounded: m.grounded, before: { hold: w.hold, feet: w.feet, left: FADE }, phase: 0.1, beat: 0.1 };

  // Walking and running on open ground, he goes as people were recorded to.
  const motion = RECORDED.on ? motionNow(w.manner.motion) : null;
  const goes = Math.hypot(m.goX, m.goZ);
  if (motion && dt > 0 && m.grounded && m.wind === 0 && !m.crouched && w.follows.low.v < 0.2 && openGround(g, m) && (w.recorded ? !settles(w.recorded, m, motion) : goes > 0.3 && speed > 0.02)) {
    // (How much the ground rises the way he goes, over a step.)
    const [dx, dz] = speed > 0.3 ? [(m.vx / speed) * 0.4, (m.vz / speed) * 0.4] : [0, 0];
    const climb = (surfaceAt(g, m.x + dx, m.z + dz, m.y + 0.35) - surfaceAt(g, m.x - dx, m.z - dz, m.y + 0.35)) / 0.8;
    const { r, cut } = played(w.recorded, m, motion, dt, () => legsOf(w.pose, w.goes, m.facing, at.y, size), { climb, tired });
    const anew = cut || !w.recorded;
    const body = recordedBody(r, motion, model, g, m, dt);
    const eases = anew ? easeFrom(w.pose, w.goes, body.pose, body.goes, dt) : easedOn(w.ease, dt);
    const { pose, footings } = footed(model, body.pose, eases, w.footings, w, body.down, body.goes.ankles, body.until, anew, (x, z) => surfaceAt(ground, x, z, at.y + 0.3), dt, eases !== null && eases.gone < CARRIES, true, false, body.ups);
    const runs = speed > 2.2;
    const force = Math.max(runs ? STRIKE : 0, mix(0.1, 0.88, between(0.4, 6, speed)));
    const feet = w.feet.map((f, i): Foot => {
      const side = i as 0 | 1;
      const [foot, ball] = [side ? BONE.rightFoot : BONE.leftFoot, side ? BONE.rightToes : BONE.leftToes];
      const [ankle, toes, ahead] = [scale(pose.at[foot]!, 1 / size), scale(pose.at[ball]!, 1 / size), turn(pose.turns[foot]!, [0, 0, 1])];
      const heading = Math.atan2(ahead[0], ahead[2]);
      const { down: planted, part } = footings[side];
      const on = planted && f.planted && w.recorded ? f.on : { x: toes[0] - Math.sin(heading) * BODY.ball, y: surfaceAt(g, toes[0], toes[2], m.y + 0.35), z: toes[2] - Math.cos(heading) * BODY.ball, grade: f.on.grade };
      // (Walking, the heel comes down before the sole: `u` says the sole has.)
      const flat = planted && (runs || (f.planted && (!w.recorded || part > 0 || f.u > 0)));
      if (flat && f.planted && w.recorded && f.u === 0 && !runs) did.push({ kind: 'step', at: world(on), force, side, part: 'ball' });
      if (planted && !f.planted) {
        did.push({ kind: 'step', at: world(on), force, side, part: flat ? 'ball' : 'heel' });
        if (runs || side === 0) did.push({ kind: 'gear', at: w.pose.at[BONE.upperChest]!, force, side });
      } else if (!planted && f.planted) did.push({ kind: 'push', at: world(on), force, side, part: 'ball' }, { kind: 'cloth', at: w.pose.at[0]!, force, side });
      return { ...f, x: ankle[0], y: ankle[1], z: ankle[2], heading, slope: Math.asin(clamp(ahead[1], -1, 1)), bend: 0, planted, on, aim: on, u: flat ? 1 : 0, from: null };
    }) as [Foot, Foot];
    const swings = swung(model, pose, w.swings, dt, scene.wind);
    for (const f of FOLLOWS) follows[f] = eased(f === 'hips' || f === 'shoulders' ? r.heading : f === 'goes' ? speed : 0);
    return { ...w, recorded: body.r, ease: eases, footings, goes: goingFrom(w.pose, pose, dt), pose, feet, follows, swings, skin: skinOf(model, pose.turns, pose.at[0]!, swings.turns), hipsV: scale(sub(pose.at[0]!, w.pose.at[0]!), 1 / dt), time, tired, breath, moving: true, pace: speed, hurry: 0, grounded: true, rising: 0, fell: 0, dip: 0, dipping: 0, hard: 0, gesture: null, shift: 2, before: null, acts: false, held: [false, false], last, ax: 0, az: 0, phase: 0, beat: 0, atRest: false, did };
  }
  const left = w.recorded !== null;
  if (left) {
    // (A foot on its way goes on; one left far behind as he was stopped short is drawn under him.)
    const stopped = speed < 0.3;
    const feet = w.feet.map((f, i): Foot => {
      const here = comeDown(f, g, m);
      const far = Math.hypot(here.x - m.x, here.z - m.z);
      if (far < (stopped ? 0.38 : 0.36) && (f.planted || !stopped)) return f.planted ? here : lifted(here);
      const under = footAtHome(m, g, i as 0 | 1);
      if (!f.planted && m.grounded) did.push({ kind: 'step', at: world(under.on), force: 0.3, side: i as 0 | 1, part: 'ball' });
      return under;
    }) as [Foot, Foot];
    // (His steps go on from where his legs are: the foot that carries him as far along, else the one about to come down.)
    let { phase } = w;
    if (speed > 1) {
      const gait = gaitOf(speed);
      const ahead = feet.map((f) => ((f.x - m.x) * m.vx + (f.z - m.z) * m.vz) / speed);
      feet.forEach((f, i) => {
        // (Left behind: on its way already.)
        if (f.planted && ahead[i]! < gait.front - gait.stride * gait.duty - 0.05) feet[i as 0 | 1] = f = lifted(f);
        if (!f.planted) feet[i as 0 | 1] = { ...f, u: 0.9 * between(-0.45, 0.45, ahead[i]!) };
      });
      const carries = feet.findIndex((f) => f.planted);
      const side = carries >= 0 ? carries : feet[0].u >= feet[1].u ? 0 : 1;
      const t = carries >= 0 ? gait.duty * clamp((gait.front - ahead[side]!) / (gait.stride * gait.duty), 0, 0.95) : gait.duty + feet[side]!.u * (1 - gait.duty);
      phase = (t - side * 0.5 + 1) % 1;
    }
    w = { ...w, recorded: null, moving: speed > 1, phase, beat: phase, feet, last: { ...w.last, carried: m.y } };
  }

  // --------------------------------------------------------------------------------------------- his steps

  const gain = dt > 0 && m.grounded && w.grounded ? [(m.vx - w.last.vx) / dt, (m.vz - w.last.vz) / dt] : [0, 0];
  const most = Math.hypot(gain[0]!, gain[1]!);
  if (most > STOPPED) {
    // A wall stopped him at once: he goes on into it a little.
    follows.slipX = { v: follows.slipX.v, d: follows.slipX.d - gain[0]! * dt * size };
    follows.slipZ = { v: follows.slipZ.v, d: follows.slipZ.d - gain[1]! * dt * size };
  }
  const sane = most > STOPPED ? 12 / most : 1;
  const ax = w.ax + (gain[0]! * sane - w.ax) * toward(40, dt);
  const az = w.az + (gain[1]! * sane - w.az) * toward(40, dt);
  // (Getting going, he steps for the speed he is about to have.)
  const gains = speed > 0.01 ? Math.max(0, (ax * m.vx + az * m.vz) / speed) : 0;
  const pace = m.grounded ? w.pace + (speed + Math.min(gains, 11) * 0.2 - w.pace) * toward(13, dt) : w.pace;
  const travel = speed > 0.2 ? { x: m.vx / speed, z: m.vz / speed } : { x: Math.sin(m.facing), z: Math.cos(m.facing) };
  const steep = m.grounded ? steepAt(g, m.x, m.z, m.y, travel) : 0;
  // (On steps his strides are shorter, never hurried off his feet.)
  const stairs = follow('steep', steep, 12);
  const gait = gaitOf(pace, stairs > 0.02 ? mix(3.4, Math.max(STAIR_STRIDE / size, pace * QUICKEST * 1.2), Math.min(1, stairs * 1.3)) : Infinity);
  const moving = m.grounded && speed > (w.moving ? 0.07 : 0.12);
  const hipsFace = follow('hips', follows.hips.v + turnTo(follows.hips.v, m.facing), m.grounded ? 17 : 11);
  const shoulders = follow('shoulders', follows.shoulders.v + turnTo(follows.shoulders.v, m.facing), 30);
  let { phase, beat, feet } = w;
  // Come down: standing, both feet where they are; on his way, the foot ahead, and he runs on.
  const landing = m.grounded && !w.grounded;
  if (landing) {
    feet = feet.map((f) => comeDown(f, g, m)) as [Foot, Foot];
    if (speed > RUNS_ON) {
      const ahead = feet.map((f) => f.on.x * travel.x + f.on.z * travel.z);
      const first = ahead[0]! >= ahead[1]! ? 0 : 1;
      phase = (first ? 0.5 : 0) + 0.02;
      feet[1 - first] = lifted(feet[1 - first]!);
    }
    // (Heard with his gear and his clothes: lib/ambience/foley.ts.)
    did.push({ kind: 'land', at: [at.x, at.y, at.z], force: clamp(m.landed / HARDEST, 0.15, 1), side: 0 });
    if (m.landed > HARD) did.push({ kind: 'effort', at: head, force: clamp(m.landed / HARDEST, 0.3, 1), side: 0 });
  }
  if (moving && !w.moving && !landing) {
    // Off with the foot already on its way, else with the one further behind, the other taking his weight.
    const going = feet[0].planted && feet[1].planted ? -1 : feet[0].planted || (!feet[1].planted && feet[1].u > feet[0].u) ? 1 : 0;
    const ahead = feet.map((f) => f.x * travel.x + f.z * travel.z);
    const first = going >= 0 ? going : ahead[0]! <= ahead[1]! ? 0 : 1;
    phase = (gait.duty + 0.001 + (first ? 0.5 : 0)) % 1;
  }
  /** How badly a foot on the ground needs to leave it: his hips turned away from it, or too far from it. */
  const needs = (f: Foot) => (f.planted ? Math.max((Math.abs(turnTo(f.heading, hipsFace)) - 0.6 * TWISTED) / (0.4 * TWISTED), (Math.hypot(f.on.x - m.x, f.on.z - m.z) - 0.88 * TRAILS) / (0.12 * TRAILS)) : 0);
  const strained = m.crouched || follows.low.v > 0.2 ? 0 : (follows.sink.v - 0.05) / 0.08;
  // He hurries his steps to turn, to brake, or to keep his feet under him.
  const brakes = speed > 0.3 ? between(5, 12, -(ax * m.vx + az * m.vz) / speed) : 0;
  const hurry = moving ? w.hurry + (clamp(Math.max(needs(feet[0]), needs(feet[1]), strained, brakes * 0.75), 0, 1) - w.hurry) * toward(28, dt) : 0;
  const quick = Math.max(1, Math.min(1 + 1.7 * hurry, gait.period / QUICKEST));
  const gone = moving && (w.moving || landing) ? (dt / gait.period) * quick : 0;
  phase = (phase + gone) % 1;
  if (moving)
    for (const side of [0, 1] as const) {
      const t = (phase + side * 0.5) % 1;
      // (One foot at least on the ground, but at a run.)
      if (needs(feet[side]) >= 1 && t < gait.duty && (gait.run > 0.5 || (feet[1 - side]!.planted && t > 0.02))) phase = (gait.duty + 1e-6 + side * 0.5) % 1;
    }
  // (No faster than arms swing: they don't hurry with his feet.)
  beat = (beat + gone / quick + 1) % 1;
  beat = (beat + clamp((((phase - beat + 1.5) % 1) - 0.5) * toward(11, dt), (-0.5 * dt) / gait.period, (0.8 * dt) / gait.period) + 1) % 1;
  // (From standing: turning back, he stops for a beat, his arms don't.)
  if (!w.moving && !landing && moving && w.follows.goes.v < 0.12) beat = phase;

  const leaving = !m.grounded && w.grounded;
  if (leaving && m.vy > 0.5) did.push({ kind: 'jump', at: [at.x, at.y, at.z], force: 0.5, side: 0 }, { kind: 'gear', at: w.pose.at[BONE.upperChest]!, force: 0.4, side: 0 });
  const air = follow('air', m.grounded ? 0 : 1, m.grounded ? 22 : 24);
  const rising = m.grounded ? w.rising * Math.exp(-7 * dt) : w.rising + (clamp(m.vy / JUMP, -1, 1) - w.rising) * toward(w.grounded ? 60 : 14, dt);
  const fell = m.grounded ? 0 : m.vy < 0 ? w.fell + dt : 0;
  // (Off the ground, the foot ahead stays ahead.)
  const apart = m.grounded ? w.apart : leaving ? between(1.2, RUN * 0.9, Math.hypot(m.vx, m.vz)) : w.apart;
  // (Off again before his legs and arms were back from the last leap, into another one: they go over to it; `finish`.)
  const lead = leaving ? ((w.feet[0].x * travel.x + w.feet[0].z * travel.z >= w.feet[1].x * travel.x + w.feet[1].z * travel.z ? 0 : 1) as 0 | 1) : w.lead;
  const low = follow('low', m.crouched ? 1 : 0, 15);
  const wound = follow('wound', m.wind > 0 ? 1 : 0, m.wind > 0 ? 45 : m.grounded ? 16 : 34);
  // A spring, stopped as fast as it can without swinging.
  const dipping = (landing ? -m.landed * 0.97 : w.dipping) + (-90 * w.dip - 18.5 * w.dipping) * dt;
  const hard = landing ? between(HARD, HARDEST, m.landed) : Math.max(0, w.hard - dt * 1.5);
  const ahead = m.vx * Math.sin(m.facing) + m.vz * Math.cos(m.facing);
  const push = m.grounded ? ax * Math.sin(hipsFace) + az * Math.cos(hipsFace) : 0;
  const veer = dt > 0 ? (turnTo(w.last.facing, m.facing) / dt) * speed * clamp(speed > 0 ? ahead / speed : 0, 0, 1) : 0;
  const forward = follow('forward', clamp(push * 0.014, -0.17, 0.19), 13);
  const aside = follow('aside', clamp(-veer * 0.0085, -0.2, 0.2), 11);
  // Up and down with what carries him; what changes at once (a kerb, the top of a jump), he takes a moment over.
  const carried = m.grounded ? carriedAt(g, m.x, m.z, m.y, travel) : m.y;
  const went = carried - w.last.carried;
  // (He comes down in the middle of a beat: his knees give for what is left of it.)
  const dip = clamp(w.dip + (landing ? Math.min(0, dipping * dt - Math.min(0, went)) : dipping * dt), -0.42, 0.012);
  const steady = m.grounded && w.grounded ? clamp(went, -(0.3 * speed * dt + 0.002), 0.3 * speed * dt + 0.002) : m.grounded ? clamp(went, -m.landed * dt, 0) : m.vy * dt;
  follows.lift = { v: clamp(follows.lift.v - (dt > 0 ? went - steady : 0), -0.5, 0.5), d: follows.lift.d - (leaving && m.vy > 0 ? 0.7 * m.vy : 0) };
  const level = carried + follow('lift', 0, 15);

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
    const t = gesture.t + dt;
    // (Called away: his hands come back as fast as they went.)
    gesture = t >= of.long ? null : { ...gesture, t: !standing && t < of.long - of.into * 0.8 ? of.long - of.into * 0.8 * intoGesture(of, Math.max(0, t)) : t };
  }
  const on = follow('on', standing ? onto : 0, standing ? 4.5 : 12);
  const stance = standing ? manner.motion === 'man' ? evenAt(manner.apart) : stanceOn(onto) : evenAt(manner.apart);
  // The wind in his face, what it carries, the cold, the gate's burst.
  const gust = Math.hypot(scene.wind.x, scene.wind.z);
  const against = gust > 0.5 ? -(scene.wind.x * Math.sin(m.facing) + scene.wind.z * Math.cos(m.facing)) : 0;
  const across = gust > 0.5 ? scene.wind.x * Math.cos(m.facing) - scene.wind.z * Math.sin(m.facing) : 0;
  const struck = scene.burst >= 0 && scene.burst < 1.5 && m.z > 0 && m.z < 9 ? 1 : 0;
  const shielded = follow('shield', m.grounded && pace < RUN * 0.8 && !m.crouched ? Math.max(struck, between(12, 20, against) * between(0.25, 0.6, scene.beaten)) : 0, struck ? 20 : 8);
  const chilled = follow('chill', standing && scene.celsius < -12 && shift > 1 && shielded < 0.2 ? 1 : 0, 4.5);
  if (chilled > 0.3) gesture = null;

  if (!m.grounded) {
    const way = ways(hipsFace);
    const k = toward(w.grounded ? 30 : 15, dt);
    const by = { x: m.x - w.last.x, z: m.z - w.last.z };
    feet = feet.map((f, i): Foot => {
      const s = i ? -1 : 1;
      const leg = airFoot(rising, apart, i === lead);
      const slope = leg.slope * RAD;
      const to = { x: m.x + way.lx * s * 0.095 + way.fx * leg.ahead, z: m.z + way.lz * s * 0.095 + way.fz * leg.ahead, y: rocker(slope).up + leg.up };
      // His toes are the last to leave the ground: his hips go first, his legs straighten.
      const hip = w.pose.at[i ? BONE.rightUpperLeg : BONE.leftUpperLeg]![1] / size + m.y - w.last.y;
      const hangs = shares(rising)[0] * (i === lead ? 1 - apart : 1);
      to.y = Math.max(mix(to.y, Math.min(to.y, hip - 0.835 - m.y), hangs), surfaceAt(g, f.x, f.z, m.y + 0.02) + rocker(f.slope).up - m.y);
      // (He goes with it: it is eased from where it was under him.)
      return { ...f, planted: false, from: null, u: 0, x: mix(f.x + by.x, to.x, k), z: mix(f.z + by.z, to.z, k), y: m.y + mix(f.y - w.last.y, to.y, k), slope: mix(f.slope, slope, k), bend: f.bend * (1 - k), grade: [f.grade[0] * (1 - k), f.grade[1] * (1 - k)], heading: f.heading + turnTo(f.heading, hipsFace + s * 4 * RAD) * k };
    }) as [Foot, Foot];
  } else {
    const way = ways(m.facing);
    const step = (side: 0 | 1): Foot => {
      let f = feet[side];
      const other = feet[1 - side]!;
      const s = side ? -1 : 1;
      const round = { x: Math.cos(hipsFace) * s, z: -Math.sin(hipsFace) * s };
      const twist = turnTo(f.heading, hipsFace + s * 6 * RAD);
      const pivot = Math.abs(twist) > PIVOTS ? PIVOT * dt : 0;
      const turned = f.heading + Math.sign(twist) * Math.max(0, Math.abs(twist) - PIVOTS);
      if (!moving) {
        const h = home(m, g, side, stance);
        // (A stride he no longer makes: a small step, from where the foot is.)
        if (!f.planted && !f.from!.small) f = lifted(f, true);
        if (f.planted) {
          const stray = Math.hypot(f.on.x - h.x, f.on.z - h.z) > STRAY || Math.abs(turnTo(f.heading, h.heading)) > STRAY_TURN;
          if (!stray || !(other.planted || other.u > 0.7)) return stays(f, 0, dt, turned, pivot);
          f = lifted(f, true);
        }
        return swings(f, dt / STEP_TIME, h, h.heading, null, other.planted ? other : null, round, g, m, dt);
      }
      const t = (phase + side * 0.5) % 1;
      const heading = m.facing + s * mix(6, 2, gait.run) * RAD;
      if (f.planted) {
        // (At a run the other foot is well on its way before this one leaves.)
        if (t < gait.duty || (!other.planted && other.u < 0.6 && needs(f) < 1)) {
          // (Over its toes only as far as he goes the way it points.)
          const along = speed > 0 ? (m.vx * Math.sin(f.heading) + m.vz * Math.cos(f.heading)) / speed : 0;
          const slope = stanceSlope(gait, Math.min(1, t / gait.duty)) * clamp(along * 1.3, 0, 1) - (pivot ? 9 * RAD : 0);
          // (Its heel up early rather than pull him down: up a slope, up steps, round a turn.)
          const was = w.pose.at[side ? BONE.rightUpperLeg : BONE.leftUpperLeg]!;
          const heel = slope > 0.1 ? 0 : heelFor(f, [was[0] / size + m.x - w.last.x, was[1] / size, was[2] / size + m.z - w.last.z]);
          return stays(f, Math.min(slope, heel || Infinity), dt, turned, pivot);
        }
        f = lifted(f);
      } else if (f.from!.small) f = lifted(f);
      const how = (far: number, onward: number) => ({ gait, ahead: onward, long: clamp(far / Math.max(0.3, gait.stride * 0.9), 0.1, 1) });
      const stepTo = (p: { x: number; z: number }) => {
        const [dx, dz] = [p.x - f.from!.x, p.z - f.from!.z];
        const far = Math.hypot(dx, dz);
        return how(far, far > 0.05 ? (dx * Math.sin(heading) + dz * Math.cos(heading)) / far : 1);
      };
      // Where his hips will be as it comes down, and how fast he goes then.
      const left = ((1 - f.u) * (1 - gait.duty) * gait.period) / quick;
      const slows = speed > 0 ? -(ax * m.vx + az * m.vz) / speed : 0;
      const stops = slows > 1 ? speed / slows : Infinity;
      const then = Math.min(left, stops);
      const share = stops < left ? 0 : slows > 1 ? 1 - left / stops : 1;
      const speeds = { x: m.vx * share + (slows > 1 ? 0 : ax * 0.5 * left), z: m.vz * share + (slows > 1 ? 0 : az * 0.5 * left) };
      const reach = gait.front / Math.max(0.4, pace);
      const line = s * mix(mix(0.105, 0.06, Math.min(1, gait.full)), 0.035, gait.run);
      const spot = { x: m.x + ((m.vx + m.vx * share) / 2) * then + speeds.x * reach + way.lx * line, z: m.z + ((m.vz + m.vz * share) / 2) * then + speeds.z * reach + way.lz * line };
      const to = putDown(g, m, spot.x, spot.z, heading, { x: spot.x - way.lx * line, z: spot.z - way.lz * line });
      const step = stepTo(to);
      // (A short one is over sooner.)
      const rate = (quick / gait.period / (1 - gait.duty)) * mix(1.7, 1, clamp(step.long * 1.4, 0, 1));
      f = { ...f, rate: f.u === 0 ? rate : f.rate + (rate - f.rate) * toward(9, dt) };
      return swings(f, f.rate * dt, to, heading, step, other.planted ? other : null, round, g, m, dt, w.pose.at[side ? BONE.rightUpperLeg : BONE.leftUpperLeg]![1] / size - 0.34);
    };
    // (A foot that comes down begins its stride.)
    const took = (side: 0 | 1) => {
      const was = feet[side];
      const now = step(side);
      feet = side ? [feet[0], now] : [now, feet[1]];
      if (moving && now.planted && !was.planted) phase = side * 0.5;
    };
    // (Standing, the one further from him comes first.)
    const far = (f: Foot) => Math.hypot(f.on.x - m.x, f.on.z - m.z);
    const first = !moving && far(feet[1]) > far(feet[0]) ? 1 : 0;
    took(first);
    took(first ? 0 : 1);
  }
  // Each foot as it comes down, and leaves.
  if (w.grounded && m.grounded && !climbed)
    feet.forEach((f, i) => {
      const was = w.feet[i as 0 | 1];
      const side = i as 0 | 1;
      const force = moving ? Math.max(gait.run > 0.5 ? STRIKE : 0, mix(mix(0.1, 0.3, between(0.4, WALK, pace)), mix(0.6, 0.88, between(RUN, 6, pace)), gait.run) * (m.crouched ? 0.35 : 1)) : 0.12;
      if (f.planted && !was.planted) {
        did.push({ kind: moving ? 'step' : 'scuff', at: world(f.on), force, side, part: gait.run > 0.5 ? 'ball' : 'heel' });
        // (His gear shakes at every step of a run, every other one of a walk.)
        if (moving && (gait.run > 0.5 || side === 0)) did.push({ kind: 'gear', at: w.pose.at[BONE.upperChest]!, force, side });
      } else if (!f.planted && was.planted && moving) did.push({ kind: 'push', at: world(was.on), force, side, part: 'ball' }, { kind: 'cloth', at: w.pose.at[0]!, force, side });
      // Walking, the sole comes down after the heel.
      else if (f.planted && moving && gait.run <= 0.5 && was.slope > FLAT && f.slope <= FLAT) did.push({ kind: 'step', at: world(f.on), force, side, part: 'ball' });
    });
  // Stopping hard from a sprint, he skids.
  if (m.grounded && push < -9 && Math.hypot(w.last.vx, w.last.vz) > 3.6 && speed > 1.5 && Math.floor(time * 6) !== Math.floor(w.time * 6)) did.push({ kind: 'skid', at: [at.x, at.y, at.z], force: between(2, 5, speed), side: 0, seconds: 0.2 });

  // ---------------------------------------------------------------------------------------- how he holds himself

  const going = between(0.05, 0.8, follow('goes', pace, 16));
  const swinging = { ...gait, run: follow('run', gait.run, 11), full: follow('full', gait.full, 12) };
  let hold = mixHold(easyHold(on, manner), goingHold(beat, swinging, pace, manner, tired), going);
  hold = mixHold(hold, crouchedHold(beat, going, Math.min(1, swinging.full)), low);
  // (Up from a crouch, he unfolds on the way.)
  const flying = airHold(rising, apart, lead, fell, time);
  const grounded = hold;
  hold = mixHold(hold, flying, air * (1 - 0.9 * low));
  // (His arms take longer than his legs.)
  const thrown = follow('arms', m.grounded ? 0 : 1, 14) * (1 - 0.9 * low);
  hold = { ...hold, arms: [mixArm(grounded.arms[0], flying.arms[0], thrown), mixArm(grounded.arms[1], flying.arms[1], thrown)] };
  // (A landing bends his back as his legs take it, not all at once.)
  const jarred = hard * (1 - ease(air));
  const bowed = dip * (1 - ease(air));
  const settle = 1 - 0.55 * low;
  // His shoulders lead his hips round a turn, his head both.
  const lag = clamp(turnTo(hipsFace, shoulders), -0.9, 0.9);
  const looks = clamp(turnTo(shoulders, m.facing), -0.6, 0.6);
  hold = {
    ...hold,
    up: hold.up + dip * settle - 0.02 * tired * (1 - going) - 0.16 * wound,
    hips: plus(hold.hips, forward * 0.35 - bowed * 0.75 + 0.1 * jarred + 0.16 * wound, 0, aside * 0.6 - across * 0.0022),
    spine: plus(hold.spine, forward * 0.25 - bowed * 0.55 + 0.12 * jarred + 0.1 * wound + 0.0035 * clamp(against, -12, 26) + 0.05 * tired * (1 - going), lag * 0.3),
    chest: plus(hold.chest, forward * 0.22 - bowed * 0.4 + 0.12 * jarred + 0.08 * wound + 0.0035 * clamp(against, -12, 26) + 0.05 * tired * (1 - going), lag * 0.4, aside * 0.25 - across * 0.0018),
    upper: plus(hold.upper, forward * 0.18 - dip * 0.2 - 0.045 * filled * tired, lag * 0.3, aside * 0.15),
    neck: plus(hold.neck, -forward * 0.4 + bowed * 0.6 - 0.16 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4),
    head: plus(hold.head, -forward * 0.4 + bowed * 0.7 - 0.12 * jarred - 0.14 * wound, looks * 0.5, -aside * 0.4 + across * 0.002),
    arms: hold.arms.map((a) => ({ ...a, flex: a.flex - dip * 1.1 + 0.5 * jarred - 0.5 * wound * (1 - 0.75 * going), out: a.out - dip * 0.9 + Math.max(0, -forward) * 1.4, elbow: a.elbow - dip * 1.6, up: a.up + 0.045 * filled * (0.3 + tired) })) as Hold['arms'],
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
  const gaze = [follow('left', yaw * heed, 7), follow('up', pitch * heed, 7)] as const;
  hold = { ...hold, upper: plus(hold.upper, 0, gaze[0] * 0.16), neck: plus(hold.neck, -gaze[1] * 0.4, gaze[0] * 0.34), head: plus(hold.head, -gaze[1] * 0.6, gaze[0] * 0.5, -gaze[0] * 0.06) };
  let { before } = w;
  if (before) {
    before = before.left > dt ? { ...before, left: before.left - dt } : null;
    if (before) hold = { ...mixHold(before.hold, hold, ease(1 - before.left / FADE)), up: hold.up, aside: hold.aside, ahead: hold.ahead };
  }

  // No higher than his legs reach: a foot on the ground stays on it.
  let need = 0;
  if (m.grounded) {
    const way = ways(hipsFace);
    feet.forEach((f, i) => {
      const s = i ? -1 : 1;
      // (The hip of the side that tips down is lower.)
      const hip: V3 = [m.x + way.lx * (s * BODY.hip + hold.aside) + way.fx * hold.ahead, level + hold.up + Math.sin(hold.hips[2]) * s * BODY.hip, m.z + way.lz * (s * BODY.hip + hold.aside) + way.fz * hold.ahead];
      // (One about to come down takes him down with it.)
      need = Math.max(need, tooHigh(hip, [f.x, f.y, f.z], mix(LEG - BODY.ankle - manner.bent, REACHES, going)) * (f.planted ? 1 : ease((f.u - 0.45) / 0.5)));
    });
  }
  const sink = follow('sink', Math.min(0.5, need), need > follows.sink.v ? 34 : m.grounded ? 10 : 16);
  hold = { ...hold, up: hold.up - sink };

  const spot = { x: at.x, y: level * size, z: at.z, facing: hipsFace };
  const busy = gesture ? { of: GESTURES[gesture.name], share: intoGesture(GESTURES[gesture.name], Math.max(0, gesture.t)) * (1 - going), t: Math.max(0, gesture.t) } : null;
  // (His knees come back from how he climbed.)
  const legs = before ? (feet.map((f, i) => (before.feet[i as 0 | 1].knee ? { ...f, knee: mixKnee(before.feet[i as 0 | 1], f, ease(1 - before.left / FADE)) } : f)) as [Foot, Foot]) : feet;
  const pose = (h: Hold) => posed(model, spot, h, legs);
  if (busy) hold = gestured(hold, pose, busy.of, busy.share, busy.t, size);
  hold = gestured(hold, pose, GESTURES.cold, chilled, time, size);
  hold = gestured(hold, pose, GESTURES.shield, shielded, time, size);
  const resting = FOLLOWS.every((f) => Math.abs(follows[f].d) < (f === 'on' ? 0.02 : f === 'left' || f === 'up' ? 0.03 : 2e-3));
  const quiet = m.grounded && !moving && pace < 0.02 && !before && Math.abs(dip) < 5e-4 && hard === 0 && !gesture && chilled < 0.01 && shielded < 0.01 && tired < 0.25 && gust < 9 && resting && feet.every((f) => f.planted && Math.abs(f.slope) < 0.01);
  return finish({ ...w, phase, beat, moving, pace, hurry, feet, follows, last: { ...last, carried }, ax, az, rising, apart, lead, fell, grounded: m.grounded, dip, dipping, hard, time, onto, shift, gesture, tired, breath, before, random, did }, spot, hold, legs, dt, scene, quiet, climbed, clearOfWalls(ground, at), left || ((lead !== w.lead || Math.abs(apart - w.apart) > 0.2) && w.follows.air.v > 0.1), (x, z) => surfaceAt(ground, x, z, at.y + 0.02));
}

/** A foot this far from where it was going, m, has jumped. */
const JUMPS = 0.25;
/** For this long after he goes over to another way of moving, a foot holds until the other is down, s. */
const CARRIES = 0.2;
/** How fast a hand gives way to what is there. */
const PUSHED = 26;
/** His pose from his hold, what swings on him with it; `cut`: into an act, or out of one: his hips go on from where they were, as fast. */
function finish(w: Walker, spot: { x: number; y: number; z: number; facing: number }, hold: Hold, feet: readonly [FootAt, FootAt], dt: number, scene: Scene, quiet: boolean, cut: boolean, clear?: (p: V3) => V3, left = false, under: (x: number, z: number) => number = () => -Infinity): Walker {
  const { follows } = w;
  const slips = ['slipX', 'slipY', 'slipZ'] as const;
  const was = w.pose.at[0]!;
  if (cut) {
    const to = posed(w.model, spot, hold, feet).at[0]!;
    slips.forEach((f, i) => (follows[f] = { v: clamp(was[i]! - to[i]!, -0.6, 0.6), d: clamp(w.hipsV[i]!, -5, 5) }));
  }
  const slip = slips.map((f) => (follows[f] = chase(follows[f], 0, 13, dt)).v);
  const pushed = [...w.pushed];
  const own = posed(w.model, { ...spot, x: spot.x + slip[0]!, y: spot.y + slip[1]!, z: spot.z + slip[2]! }, hold, feet, clear, (side, push) => {
    const p = w.pushed[side]!;
    const [x, y, z] = [chase(p[0], push[0], PUSHED, dt), chase(p[1], push[1], PUSHED, dt), chase(p[2], push[2], PUSHED, dt)];
    pushed[side] = [x, y, z];
    return [x.v, y.v, z.v];
  });
  const anew = () => easeFrom(w.pose, w.goes, own, { turns: null, hips: [w.last.vx * w.model.size, 0, w.last.vz * w.model.size], ankles: [[0, 0, 0], [0, 0, 0]] }, dt);
  let eases = left ? anew() : easedOn(w.ease, dt);
  // (Into an act his hips are eased already: `slips`.)
  if (cut && eases) eases = { ...eases, hips: { ...eases.hips, x: [0, 0, 0], v: [0, 0, 0] } };
  const { size } = w.model;
  const { goes } = w;
  let pose = own;
  let footings = w.footings;
  const jumped = (p: Posed) => dt > 0 && goes !== null && [BONE.leftFoot, BONE.rightFoot].some((b, side) => length(sub(p.at[b]!, add(w.pose.at[b]!, goes.ankles[side]!, dt))) > JUMPS);
  let jumps = !footings[0] && jumped(own);
  if (dt > 0 && (left || eases || footings[0] || jumps)) {
    // (A foot suddenly needed elsewhere, as he lands on steps or is stopped, goes there, rather than be there. On steps a
    // heel may lie over the edge of the one before: a foot that is down is as high as where it stands.)
    if (jumps && !left) eases = anew();
    const top = (x: number, z: number, side: 0 | 1) => {
      // (Climbing, his feet are where the act has them.)
      if (w.acts) return -Infinity;
      const { planted, on } = w.feet[side];
      return planted ? (on.y + on.grade[0] * (x / size - on.x) + on.grade[1] * (z / size - on.z)) * size : under(x, z);
    };
    const by = (side: 0 | 1): V3 => (w.feet[side].planted ? [0, 0, 0] : [w.last.vx * size, 0, w.last.vz * size]);
    // (A foot that stands is down at once: held clear of the ground until later, it never landed, and he stood 2 cm over it, his knees bent.)
    const stands = [!w.acts && w.feet[0].planted, !w.acts && w.feet[1].planted] as const;
    const step = () => footed(w.model, own, eases, w.footings, w, stands, [by(0), by(1)], [stands[0] ? 0 : 0.05, stands[1] ? 0 : 0.05], left || jumps, top, dt, false, false, w.manner.motion === 'man' && stands[0] && stands[1] && !w.moving && w.pace < 0.1);
    let f = step();
    if (!left && !jumps && jumped(f.pose)) {
      jumps = true;
      f = step();
    }
    pose = f.pose;
    // (Until each is where his gait has it.)
    const there = [BONE.leftFoot, BONE.rightFoot].every((b) => length(sub(pose.at[b]!, own.at[b]!)) < 0.004);
    footings = !eases && there ? [null, null] : f.footings;
  }
  // (The man standing, his legs as straight as he has them, wherever his feet came to rest: a millimetre is 7 degrees of a knee.)
  const stood = w.manner.motion === 'man' && !w.acts && !w.moving && w.pace < 0.1 && w.grounded && w.feet[0].planted && w.feet[1].planted;
  const spare = ([0, 1] as const).map((side) => {
    const [hip, ankle] = [pose.at[sided('UpperLeg', side)]!, pose.at[sided('Foot', side)]!];
    const reach = length(w.model.offsets[sided('LowerLeg', side)]!) + length(w.model.offsets[sided('Foot', side)]!) - w.manner.bent * size;
    return ankle[1] + Math.sqrt(Math.max(0, reach ** 2 - (hip[0] - ankle[0]) ** 2 - (hip[2] - ankle[2]) ** 2)) - hip[1];
  });
  follows.taller = chase(follows.taller, stood ? clamp(Math.min(spare[0]!, spare[1]!), 0, 0.006) : 0, 12, dt);
  if (follows.taller.v > 1e-5) pose = jointed(w.model, [...pose.turns], add(pose.at[0]!, [0, follows.taller.v, 0]), [pose.at[BONE.leftFoot]!, pose.at[BONE.rightFoot]!]);
  const swings = swung(w.model, pose, w.swings, dt, scene.wind);
  return { ...w, ease: eases, footings, goes: dt > 0 ? goingFrom(w.pose, pose, dt) : w.goes, hold, pose, pushed, hipsV: dt > 0 ? scale(sub(pose.at[0]!, was), 1 / dt) : w.hipsV, swings, skin: skinOf(w.model, pose.turns, pose.at[0]!, swings.turns), atRest: quiet && !eases && !footings[0] && swings.calm };
}

function mixFoot(a: FootAt, b: FootAt, t: number): FootAt {
  return { x: mix(a.x, b.x, t), y: mix(a.y, b.y, t), z: mix(a.z, b.z, t), heading: a.heading + turnTo(a.heading, b.heading) * t, slope: mix(a.slope, b.slope, t), bend: mix(a.bend, b.bend, t), grade: [mix(a.grade[0], b.grade[0], t), mix(a.grade[1], b.grade[1], t)], ...(a.knee || b.knee ? { knee: mixKnee(a, b, t) } : {}) };
}
/** The way a knee goes, from one to another: ahead, with its foot, when nothing says. */
const kneeOf = (f: FootAt): V3 => f.knee ?? [Math.sin(f.heading), 0, Math.cos(f.heading)];
const mixKnee = (a: FootAt, b: FootAt, t: number): V3 => add(scale(kneeOf(a), 1 - t), kneeOf(b), t + 1e-3);

/** A point of the average man standing straight, where someone's bone takes it, m in the world. */
export const pointOf = (w: Walker, bone: number, p: V3): V3 => {
  const d = scale(sub(p, REFERENCE_JOINTS[bone]!), w.model.size);
  const [x, y, z, q] = w.pose.turns[bone]!;
  const t: V3 = [2 * (y * d[2] - z * d[1]), 2 * (z * d[0] - x * d[2]), 2 * (x * d[1] - y * d[0])];
  return add(w.pose.at[bone]!, [d[0] + q * t[0] + y * t[2] - z * t[1], d[1] + q * t[1] + z * t[0] - x * t[2], d[2] + q * t[2] + x * t[1] - y * t[0]]);
};
