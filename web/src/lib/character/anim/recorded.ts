// A character walking and running as people were recorded to (motion.ts; docs/CHARACTER_PLAN.md, "Recorded motion"). The rules
// (moves.ts) say where he is and where he is going; the recording that goes there from how his legs are now is played
// under him, a little faster or slower, kept near him; a foot on the ground stays where it came down. From one way of
// moving to another, recorded or not, what differs is eased out (`Ease`): nothing of him jumps. Pure.
import { LEVEL, gradeAt, surfaceAt, type Grade, type Ground } from '../ground.ts';
import { JOGS, MOVES, type Mover } from '../moves.ts';
import { NO_TURN, about, between, add, blend, clamp, length, mix, scale, sub, times, toward, turn, turnTo, turnY, turnZ, turnX, undo, type Quat, type V3 } from '../rig/math.ts';
import type { Model } from '../rig/model.ts';
import { limb, tiltOf, type Posed } from '../rig/pose.ts';
import { BONE, BONES, PARENTS, REFERENCE_JOINTS, sided } from '../rig/skeleton.ts';
import { CALM, styleAt, styled, type Felt } from './style.ts';
import { ankled, slackOf, stepped, type FootTo, type Footing } from './footing.ts';
import { AHEAD, KEPT, asked, best, differs, fitsLoop, fromOwn, loopFor, momentAt, type Legs, type Moment, type Motion, type Way } from './motion.ts';

export type Recorded = {
  /** Which moment, counted in moments; how long until he looks for a better one, and since he had nowhere to go, s. */
  at: number;
  look: number;
  idle: number;
  /** Where the recording is played, and the way it faces. */
  x: number;
  z: number;
  heading: number;
  rate: number;
  /** How much higher the ground is under each foot than under him. */
  under: readonly [number, number];
  /** How the ground slopes there. */
  tilts: readonly [Grade, Grade];
  want: readonly [number, number];
  /** How fast its legs carry him, m/s. */
  goes: { x: number; z: number };
  /** What carries him, how high. */
  level: number;
  /** His speed as his style goes by it (style.ts), following his own: stopped short, his arms don't jump from a run's to a walk's. */
  styled: number;
  /** His own speed, followed as gently: what he gains or loses on it is his push. */
  speed: number;
  /** What he feels, followed as gently. */
  felt: Felt;
};

const ANKLES = [BONE.leftFoot, BONE.rightFoot] as const;
const KEEP = new Map(KEPT.map((b, i) => [BONE[b], i]));

/** His way ahead by the rules, from where the recording is. */
function wayOf(m: Mover, r: { x: number; z: number; heading: number }): Way {
  let { x, z, vx, vz, facing } = m;
  const back = turnY(-r.heading);
  const out: [number, number, number][] = [];
  const wants = Math.hypot(m.goX, m.goZ);
  let t = 0;
  for (const end of AHEAD) {
    while (t < end - 1e-6) {
      const dt = Math.min(0.05, end - t);
      const [ax, az] = [m.goX - vx, m.goZ - vz];
      const gap = Math.hypot(ax, az);
      const k = Math.min(1, ((wants < 0.05 ? MOVES.stop : MOVES.start * 0.85) * dt) / (gap || 1));
      vx += ax * k;
      vz += az * k;
      x += vx * dt;
      z += vz * dt;
      if (wants > 0.05) {
        const d = turnTo(facing, Math.atan2(m.goX, m.goZ));
        facing += clamp(d * toward(8, dt), -MOVES.turn * dt, MOVES.turn * dt);
      }
      t += dt;
    }
    const p = turn(back, [x - r.x, 0, z - r.z]);
    out.push([p[0], p[2], turnTo(r.heading, facing)]);
  }
  return out;
}

/** How often he looks for a better moment, s. */
const LOOK = 0.1;
/** Another has to be this much better. */
const BETTER = 0.82;
/** The recording is played near him: further than this from him, m, it comes back faster; never further than that. */
const NEAR = 0.15;
const FARTHEST = 0.5;
/** How fast it turns to the way he faces, and comes to where he stops, a second. */
const TURNS = 9;
const STOPS = 11;
/** Played this much faster at most. */
const FASTEST = 1.35;

/** How he goes otherwise than as recorded: the man, whose recordings have strides that go round. */
const styleOf = (motion: Motion, r: Recorded) => (motion.speeds.length ? styleAt(r.styled, r.felt) : null);
/** Asked for less than this, m/s, one who jogs isn't played launching into a sprint (the camera trial's, `JOGS.above`). */
const STEADY = 4.2;
/** How fast to play it for him to go so fast. */
function rateFor(motion: Motion, at: number, speed: number): number {
  const a = momentAt(motion, at);
  const b = motion.last[Math.floor(at)]! > at + 2 ? momentAt(motion, at + 2) : a;
  const goes = (Math.hypot(b.x - a.x, b.z - a.z) * motion.rate) / 2;
  return goes > 0.7 && speed > 0.7 ? clamp(speed / goes, motion.loop[Math.floor(at)] ? 0.65 : 0.85, motion.loop[Math.floor(at)] ? 1.7 : FASTEST) : 1;
}

/** The recording `dt` s on; `null` before: he sets off from standing. `cut`: it went to another moment. */
export function played(was: Recorded | null, m: Mover, motion: Motion, dt: number, legs: () => Legs, { climb, tired }: Pick<Felt, 'climb' | 'tired'> = CALM): { r: Recorded; cut: boolean } {
  let r: Recorded = was ?? { at: -1, look: 0, idle: 0, x: m.x, z: m.z, heading: m.facing, rate: 1, under: [0, 0], tilts: [LEVEL, LEVEL], want: [m.goX, m.goZ], goes: { x: 0, z: 0 }, level: m.y, styled: Math.hypot(m.vx, m.vz), speed: Math.hypot(m.vx, m.vz), felt: { ...CALM, tired } };
  let cut = false;
  // (Round and round: near its end, back by whole strides, where it is the same.)
  const stride = r.at >= 0 ? motion.period[Math.floor(r.at)]! : 0;
  if (stride && motion.last[Math.floor(r.at)]! - r.at < motion.rate * 1.2) r = { ...r, at: r.at - stride * Math.max(1, Math.floor((r.at - motion.from[Math.floor(r.at)]!) / stride) - 1) };
  // Straight on or turning gently at a steady speed, he stays on one stride that goes round, if his recordings have one for it.
  const [wants, has] = [Math.hypot(m.goX, m.goZ), Math.hypot(m.vx, m.vz)];
  // (A jog slowed by a slope stays on the jog's stride, played slower.)
  const paced = JOGS.above && wants > JOGS.from ? Math.max(wants, 2.75) : wants;
  const heads = Math.atan2(m.goX, m.goZ);
  const straight = wants > 0.5 && Math.abs(has - wants) < 0.2 * wants + 0.1 && Math.abs(turnTo(heads, Math.atan2(m.vx, m.vz))) < 0.5 && Math.abs(turnTo(r.heading, heads)) < 0.75;
  // (His steps longer or shorter than recorded: played so much slower or faster.)
  const feels: Felt = { push: clamp((has - r.speed) * 7, -12, 12), veer: clamp(turnTo(r.heading, m.facing) * TURNS, -MOVES.turn, MOVES.turn) * has, climb: climb * between(0.3, 1, has), tired };
  const felt = Object.fromEntries(Object.entries(r.felt).map(([k, v]) => [k, v + (feels[k as keyof Felt] - v) * toward(6, dt)])) as Felt;
  // (A jog slowed by a slope is still a jog: no walker's arms.)
  const like = JOGS.above && wants > JOGS.from && r.at >= 0 && motion.runs[Math.floor(r.at)] === 2 ? Math.max(has, 3.2) : has;
  r = { ...r, styled: r.styled + (like - r.styled) * toward(7, dt), speed: r.speed + (has - r.speed) * toward(7, dt), felt };
  const longer = styleOf(motion, r)?.stride ?? 1;
  const keeps = straight && r.at >= 0 && fitsLoop(motion, Math.floor(r.at), paced);
  const changed = Math.hypot(m.goX - r.want[0], m.goZ - r.want[1]) > 0.5;
  const ends = r.at >= 0 && motion.last[Math.floor(r.at)]! - r.at < 2;
  if (!keeps && (r.at < 0 || r.look <= 0 || changed || ends)) {
    const way = wayOf(m, r);
    const now = Math.floor(r.at);
    const walks = wants > 0.05 && wants < JOGS.from && has < JOGS.from;
    const jogs = JOGS.above && wants > JOGS.from && has > JOGS.from;
    const own = turn(turnY(-r.heading), [m.vx, 0, m.vz]);
    const t = r.at < 0 ? fromOwn(motion, way, [own[0], own[2]], legs()) : asked(motion, now, way);
    const round = straight ? loopFor(motion, paced) : 0;
    const steady = round ? best(motion, t, false, false, false, round) : null;
    const found = steady ?? best(motion, t, walks, jogs, jogs && wants < STEADY);
    const here = r.at < 0 || ends || found === steady || (walks && motion.runs[now]) || (jogs && motion.runs[now]! < 2) ? Infinity : differs(motion, now, t);
    const same = r.at >= 0 && motion.from[found.i] === motion.from[now] && Math.abs(found.i - r.at) < 6;
    if (!same && found.off < here * BETTER) {
      // (From a walk to a jog or back, its own pace at once: played as fast as the walk was, a jog looks a sprint.)
      const changes = JOGS.above && r.at >= 0 && (motion.runs[now] === 2) !== (motion.runs[found.i] === 2);
      r = { ...r, at: found.i, rate: changes ? rateFor(motion, found.i, has / longer) : r.rate };
      cut = true;
    }
    r = { ...r, look: LOOK, want: [m.goX, m.goZ] };
  }
  const a = momentAt(motion, r.at);
  const speed = Math.hypot(m.vx, m.vz);
  const rate = r.rate + (rateFor(motion, r.at, speed / longer) - r.rate) * toward(8, dt);
  const next = Math.min(motion.last[Math.floor(r.at)]!, r.at + dt * motion.rate * rate);
  const b = momentAt(motion, next);
  const went = turn(turnY(r.heading - a.heading), [(b.x - a.x) * longer, 0, (b.z - a.z) * longer]);
  let heading = r.heading + b.heading - a.heading;
  heading += clamp(turnTo(heading, m.facing) * toward(TURNS, dt), -MOVES.turn * dt, MOVES.turn * dt);
  let [x, z] = [r.x + went[0], r.z + went[2]];
  // Towards where the rules have him, gently; never far from there.
  const [ex, ez] = [m.x - x, m.z - z];
  const far = Math.hypot(ex, ez);
  const stops = Math.hypot(m.goX, m.goZ) < 0.05;
  const k = far > 1e-6 ? Math.max(stops ? toward(STOPS, dt) * far : Math.min(toward(4, dt) * far, (0.15 + 0.22 * speed) * dt) + toward(9, dt) * Math.max(0, far - NEAR), far - FARTHEST) / far : 0;
  x += ex * k;
  z += ez * k;
  const c = momentAt(motion, Math.min(motion.last[Math.floor(next)]!, next + 2));
  const per = (motion.rate * rate * longer) / 2;
  const carries = turn(turnY(heading - b.heading), [(c.x - b.x) * per, 0, (c.z - b.z) * per]);
  return { r: { ...r, goes: { x: carries[0], z: carries[2] }, at: next, look: r.look - dt, idle: Math.hypot(m.goX, m.goZ) < 0.05 || speed < 0.05 ? r.idle + dt : 0, x, z, heading, rate, level: r.level + (m.y - r.level) * toward(22, dt) }, cut };
}
/** His legs as he is, facing `facing`, the ground at `level` (m): a foot near it is down. */
export function legsOf(pose: Posed, went: Going | null, facing: number, level: number, size: number): Legs {
  const back = turnY(-facing);
  return ([0, 1] as const).map((side) => {
    const ankle = pose.at[ANKLES[side]]!;
    const at = scale(turn(back, [ankle[0] - pose.at[0]![0], ankle[1] - level, ankle[2] - pose.at[0]![2]]), 1 / size);
    return [at, went && at[1] > 0.17 ? scale(turn(back, went.ankles[side]), 1 / size) : [0, 0, 0]] as const;
  });
}
/** He has stopped, and the recording too: he stands by himself again. */
export function settles(r: Recorded, m: Mover, motion: Motion): boolean {
  if (r.idle < 0.04 || Math.hypot(m.vx, m.vz) > 0.15) return false;
  const [a, b] = [momentAt(motion, r.at), momentAt(motion, Math.min(motion.last[Math.floor(r.at)]!, r.at + 2))];
  return r.idle > 0.18 || (Math.hypot(b.x - a.x, b.z - a.z) * motion.rate) / 2 < 0.6;
}

/** What differs, and how fast that changes: it goes as a spring does that never swings, from the speed it had. */
type Fading = { x: V3; v: V3 };
/** What differs as he goes from one way of moving to another: each bone's turn (as an axis as long as its angle), his hips' place; for how long, s. His feet go over by themselves (footing.ts). */
export type Ease = { turns: Fading[]; hips: Fading; gone: number };
const FADES = 15;
/** An ease is over after this long, s. */
const OVER = 0.6;
const fading = (f: Fading, t: number): V3 => scale(add(f.x, add(f.v, f.x, FADES), t), Math.exp(-FADES * t));
/** A turn as an axis as long as its angle, and back. */
const axisOf = ([x, y, z, w]: Quat): V3 => {
  const s = Math.hypot(x, y, z);
  const k = s < 1e-6 ? 2 : (2 * Math.atan2(w < 0 ? -s : s, Math.abs(w))) / s;
  return [x * k, y * k, z * k];
};
const ofAxis = (a: V3): Quat => {
  const angle = length(a);
  return angle < 1e-6 ? NO_TURN : about(scale(a, 1 / angle), angle);
};
/** How a pose goes on: how fast each bone turns, his hips and his ankles go. */
export type Going = { turns: readonly V3[] | null; hips: V3; ankles: readonly [V3, V3] };
export const goingFrom = (was: Posed, now: Posed, dt: number): Going => ({
  turns: BONES.map((_, b) => scale(axisOf(times(now.turns[b]!, undo(was.turns[b]!))), 1 / dt)),
  hips: scale(sub(now.at[0]!, was.at[0]!), 1 / dt),
  ankles: [scale(sub(now.at[ANKLES[0]]!, was.at[ANKLES[0]]!), 1 / dt), scale(sub(now.at[ANKLES[1]]!, was.at[ANKLES[1]]!), 1 / dt)],
});
/** One ease on from another `dt` s later; null once it is over. */
export const easedOn = (e: Ease | null, dt: number): Ease | null => (e && e.gone + dt < OVER ? { ...e, gone: e.gone + dt } : null);
/** From `was`, `dt` s ago, which went on as `went`, to `now`, which goes on as `goes`. */
export function easeFrom(was: Posed, went: Going | null, now: Posed, goes: Going, dt: number): Ease {
  const place = (a: V3, b: V3, va: V3 | undefined, vb: V3): Fading => ({ x: sub(va ? add(a, va, dt) : a, b), v: va ? capped(sub(va, vb), 6) : [0, 0, 0] });
  return {
    turns: BONES.map((_, b) => ({ x: axisOf(times(went?.turns ? times(ofAxis(scale(went.turns[b]!, dt)), was.turns[b]!) : was.turns[b]!, undo(now.turns[b]!))), v: went?.turns ? capped(sub(went.turns[b]!, goes.turns?.[b] ?? [0, 0, 0]), 14) : [0, 0, 0] })),
    hips: place(was.at[0]!, now.at[0]!, went?.hips, goes.hips),
    gone: 0,
  };
}
const capped = (v: V3, most: number): V3 => scale(v, Math.min(1, most / (length(v) || 1)));

/** The way a knee goes: as the thigh and the shin have it, never turned back. */
const kneeWay = (turns: readonly Quat[], thigh: number, shin: number): V3 => add(add(turn(turns[thigh]!, [0, 0, 1]), turn(turns[shin]!, [0, 0, 1]), 0.6), turn(turns[0]!, [0, 0, 1]), 0.5);
/** Every joint from the bones' turns and the hips' place; his legs to where his ankles are. */
export function jointed(model: Model, turns: Quat[], hips: V3, ankles: readonly [V3, V3] | null): Posed {
  const at: V3[] = [];
  const { offsets } = model;
  BONES.forEach((_, b) => (at[b] = b ? add(at[PARENTS[b]!]!, turn(turns[PARENTS[b]!]!, offsets[b]!)) : hips));
  if (ankles)
    for (const side of [0, 1] as const) {
      const [thigh, shin, foot, toes] = (['UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const).map((b) => sided(b, side)) as [number, number, number, number];
      const pole = kneeWay(turns, thigh, shin);
      const leg = limb(at[thigh]!, ankles[side], length(offsets[shin]!), length(offsets[foot]!), pole, false);
      turns[thigh] = leg.upper;
      turns[shin] = leg.lower;
      for (const b of [shin, foot, toes]) at[b] = add(at[PARENTS[b]!]!, turn(turns[PARENTS[b]!]!, offsets[b]!));
    }
  return { turns, at };
}
/** A pose with what is left of an ease, his feet where they hold (`tos`: where each should be; `was`, `shown`, `cut`: footing.ts; `carries`: he has just gone over to another way of moving, one foot holds until the other is down; `boots`: his ankles and toes as boots let them, else as they are; `still`: he stands). */
export function footed(model: Model, now: Posed, e: Ease | null, was: readonly [Footing | null, Footing | null], shown: { pose: Posed; goes: Going | null }, down: readonly [boolean, boolean], goes: readonly [V3, V3], until: readonly [number, number] | null, cut: boolean, top: (x: number, z: number, side: 0 | 1) => number, dt: number, carries = false, boots = false, still = false, ups?: readonly [V3, V3]): { pose: Posed; footings: [Footing, Footing] } {
  const turns = e ? now.turns.map((q, b) => times(ofAxis(fading(e.turns[b]!, e.gone)), q)) : [...now.turns];
  const hips = e ? add(now.at[0]!, fading(e.hips, e.gone)) : now.at[0]!;
  // (Standing, one that landed beside its place steps to it: one at a time, the furthest off.)
  const off = ([0, 1] as const).map((side) => Math.hypot(shown.pose.at[ANKLES[side]]![0] - now.at[ANKLES[side]]![0], shown.pose.at[ANKLES[side]]![2] - now.at[ANKLES[side]]![2]));
  const settles = still && was[0] && was[1] ? (!was[0].down ? 0 : !was[1].down ? 1 : Math.min(was[0].since, was[1].since) > 0.22 ? (off[0]! > off[1]! ? 0 : 1) : -1) : -1;
  const made = ([0, 1] as const).map((side) => {
    const [foot, b] = [sided('Foot', side), ANKLES[side]];
    const hip = add(hips, turn(turns[0]!, model.offsets[sided('UpperLeg', side)]!));
    const toes = sided('Toes', side);
    let slack = Infinity;
    if (boots) {
      // (His shin as it will be, his foot where it is, or where it goes.)
      const [thigh, shin] = [sided('UpperLeg', side), sided('LowerLeg', side)];
      const leg = limb(hip, was[side]?.down ? shown.pose.at[b]! : now.at[b]!, length(model.offsets[shin]!), length(model.offsets[foot]!), kneeWay(turns, thigh, shin), false);
      turns[foot] = ankled(leg.lower, turns[foot]!, ups?.[side]);
      slack = slackOf(leg.lower, turns[foot]!);
    }
    const to: FootTo = { ankle: now.at[b]!, foot: turns[foot]!, toes: turns[toes]!, bends: boots, slack, ...(ups ? { up: ups[side] } : {}), goes: goes[side], down: down[side], ...(settles === side ? { strict: 0.045 } : {}), ...(until ? { until: until[side] } : {}) };
    const s = stepped(was[side], { ankle: shown.pose.at[b]!, goes: shown.goes?.ankles[side] ?? [0, 0, 0] }, to, cut, hip, model, side, (x, z) => top(x, z, side), dt, carries && was[side]?.down === true && !was[1 - side]?.down);
    turns[foot] = s.foot;
    turns[toes] = s.toes;
    return s;
  }) as [ReturnType<typeof stepped>, ReturnType<typeof stepped>];
  const pose = jointed(model, turns, hips, [made[0].ankle, made[1].ankle]);
  // (Off the ground, against his shin as it came out: soon after it left.)
  if (boots)
    for (const side of [0, 1] as const) {
      const { down: stands, since, bend } = made[side].footing;
      if (stands) continue;
      const [shin, foot, toes] = [sided('LowerLeg', side), sided('Foot', side), sided('Toes', side)];
      pose.turns[foot] = blend(pose.turns[foot]!, ankled(pose.turns[shin]!, pose.turns[foot]!, ups?.[side]), clamp((since + dt) / 0.05, 0, 1));
      pose.turns[toes] = times(pose.turns[foot]!, turnX(-bend));
      pose.at[toes] = add(pose.at[foot]!, turn(pose.turns[foot]!, model.offsets[toes]!));
    }
  return { pose, footings: [made[0].footing, made[1].footing] };
}
/** How far ahead a foot coming down counts, s. */
const SOON = 0.12;
/** His body as the recording has it, in the world; whether each foot is down, and how long until it is. */
export function recordedBody(r: Recorded, motion: Motion, model: Model, g: Ground, m: Mover, dt: number): { pose: Posed; r: Recorded; down: readonly [boolean, boolean]; until: readonly [number, number]; goes: Going; ups: readonly [V3, V3] } {
  const now: Moment = momentAt(motion, r.at);
  const { size } = model;
  const { level } = r;
  const way = turnY(r.heading);
  const turns: Quat[] = BONES.map(() => NO_TURN);
  const style = styleOf(motion, r);
  const held = styled(now, style, r.styled);
  for (const [b, i] of KEEP) turns[b] = times(way, held.turns[i]!);
  for (const side of [0, 1] as const) {
    const s = side ? -1 : 1;
    const hand = turns[sided('Hand', side)]!;
    const fist = 0.55;
    turns[sided('Fingers', side)] = times(hand, turnZ(-s * fist));
    turns[sided('Fingertips', side)] = times(turns[sided('Fingers', side)]!, turnZ(-s * fist * 1.2));
    turns[sided('Thumb', side)] = times(hand, times(turnX(fist * 0.12), turnZ(-s * fist * 0.4)));
  }
  const root: V3 = [r.x, level, r.z];
  const hips = add(root, turn(way, held.hips));
  const under = [...r.under] as [number, number];
  const ankles = ([0, 1] as const).map((side): V3 => {
    const ankle = add(root, turn(way, held.ankles[side]));
    under[side] += (surfaceAt(g, ankle[0], ankle[2], m.y + 0.35) - level - under[side]) * toward(16, dt);
    return add(ankle, [0, under[side], 0]);
  }) as [V3, V3];
  // His soles along the ground, as the steps worked out lay them (feet.ts): recorded on a floor, his toes stuck out of a slope.
  const tilts = ankles.map(([x, , z], side): Grade => {
    const [had, has] = [r.tilts[side]!, gradeAt(g, x, z, m.y + 0.35)];
    return [had[0] + (has[0] - had[0]) * toward(14, dt), had[1] + (has[1] - had[1]) * toward(14, dt)];
  }) as [Grade, Grade];
  const laid = tilts.map(tiltOf) as [Quat, Quat];
  const soles = new Map(([0, 1] as const).flatMap((side) => (['Foot', 'Toes'] as const).map((b) => [sided(b, side), laid[side]] as const)));
  for (const [b, tilt] of soles) turns[b] = times(tilt, turns[b]!);
  const pose = jointed(model, turns, scale(hips, size), [scale(ankles[0], size), scale(ankles[1], size)]);
  // How it goes on, a moment later.
  const soon = momentAt(motion, Math.min(motion.last[Math.floor(r.at)]!, r.at + 1));
  const per = motion.rate * r.rate;
  const later = turnY(r.heading + soon.heading - now.heading);
  const then = styled(soon, style, r.styled);
  const longer = style?.stride ?? 1;
  const on = add(root, turn(turnY(r.heading - now.heading), [(soon.x - now.x) * longer, 0, (soon.z - now.z) * longer]));
  const turned = BONES.map((_, b): V3 => (KEEP.has(b) ? scale(axisOf(times(times(soles.get(b) ?? NO_TURN, times(later, then.turns[KEEP.get(b)!]!)), undo(turns[b]!))), per) : [0, 0, 0]));
  const foot = (side: 0 | 1): V3 => {
    if (now.down[side]) return [0, 0, 0];
    return scale(sub(add(on, turn(later, then.ankles[side])), add(root, turn(way, held.ankles[side]))), per * size);
  };
  const goes: Going = { turns: turned, hips: scale(sub(add(on, turn(later, then.hips)), hips), per * size), ankles: [foot(0), foot(1)] };
  const until = ([0, 1] as const).map((side) => {
    if (now.down[side]) return 0;
    for (let t = 0.02; t < SOON; t += 0.02) if (momentAt(motion, Math.min(motion.last[Math.floor(r.at)]!, r.at + t * per)).down[side]) return t;
    return SOON;
  }) as [number, number];
  return { pose, r: { ...r, under, tilts }, down: now.down, until, goes, ups: [turn(laid[0], [0, 1, 0]), turn(laid[1], [0, 1, 0])] };
}
