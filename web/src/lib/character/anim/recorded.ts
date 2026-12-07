// A character walking and running as people were recorded to (motion.ts; docs/CHARACTER_PLAN.md, "Recorded motion"). The rules
// (moves.ts) say where he is and where he is going; the recording that goes there from how his legs are now is played
// under him, a little faster or slower, kept near him; a foot on the ground stays where it came down. From one way of
// moving to another, recorded or not, what differs is eased out (`Ease`): nothing of him jumps. Pure.
import { surfaceAt, type Ground } from '../ground.ts';
import { MOVES, type Mover } from '../moves.ts';
import { NO_TURN, about, add, clamp, length, mix, scale, sub, times, toward, turn, turnTo, turnY, turnZ, turnX, undo, type Quat, type V3 } from '../rig/math.ts';
import type { Model } from '../rig/model.ts';
import { limb, type Posed } from '../rig/pose.ts';
import { BONE, BONES, PARENTS, REFERENCE_JOINTS, sided } from '../rig/skeleton.ts';
import { BODY } from './feet.ts';
import { AHEAD, KEPT, asked, best, differs, fromOwn, jointAt, momentAt, type Legs, type Moment, type Motion, type Way } from './motion.ts';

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
  /** Where each foot's ball came down, while it is down; how far each is from the recording's own, easing out. */
  held: readonly [V3 | null, V3 | null];
  off: readonly [V3, V3];
  want: readonly [number, number];
  /** What carries him, how high. */
  level: number;
};

/** A boot's ball over the ground, m. */
const BALL = REFERENCE_JOINTS[BONE.leftToes]![1];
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

/** The recording `dt` s on; `null` before: he sets off from standing. `cut`: it went to another moment. */
export function played(was: Recorded | null, m: Mover, motion: Motion, dt: number, legs: () => Legs): { r: Recorded; cut: boolean } {
  let r: Recorded = was ?? { at: -1, look: 0, idle: 0, x: m.x, z: m.z, heading: m.facing, rate: 1, held: [null, null], off: [[0, 0, 0], [0, 0, 0]], want: [m.goX, m.goZ], level: m.y };
  let cut = false;
  const changed = Math.hypot(m.goX - r.want[0], m.goZ - r.want[1]) > 0.5;
  const ends = r.at >= 0 && motion.last[Math.floor(r.at)]! - r.at < 2;
  if (r.at < 0 || r.look <= 0 || changed || ends) {
    const way = wayOf(m, r);
    const now = Math.floor(r.at);
    const walks = Math.hypot(m.goX, m.goZ) > 0.05 && Math.hypot(m.goX, m.goZ) < 2.1 && Math.hypot(m.vx, m.vz) < 2.1;
    const own = turn(turnY(-r.heading), [m.vx, 0, m.vz]);
    const t = r.at < 0 ? fromOwn(motion, way, [own[0], own[2]], legs()) : asked(motion, now, way);
    const found = best(motion, t, walks);
    const here = r.at < 0 || ends || (walks && motion.runs[now]) ? Infinity : differs(motion, now, t);
    const same = r.at >= 0 && motion.from[found.i] === motion.from[now] && Math.abs(found.i - r.at) < 6;
    if (!same && found.off < here * BETTER) {
      r = { ...r, at: found.i };
      cut = true;
    }
    r = { ...r, look: LOOK, want: [m.goX, m.goZ] };
  }
  const a = momentAt(motion, r.at);
  const speeds = motion.last[Math.floor(r.at)]! > r.at + 2 ? momentAt(motion, r.at + 2) : a;
  const goes = (Math.hypot(speeds.x - a.x, speeds.z - a.z) * motion.rate) / 2;
  const speed = Math.hypot(m.vx, m.vz);
  const rate = r.rate + ((goes > 0.7 && speed > 0.7 ? clamp(speed / goes, 0.85, 1.28) : 1) - r.rate) * toward(8, dt);
  const next = Math.min(motion.last[Math.floor(r.at)]!, r.at + dt * motion.rate * rate);
  const b = momentAt(motion, next);
  const went = turn(turnY(r.heading - a.heading), [b.x - a.x, 0, b.z - a.z]);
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
  return { r: { ...r, at: next, look: r.look - dt, idle: Math.hypot(m.goX, m.goZ) < 0.05 || speed < 0.05 ? r.idle + dt : 0, x, z, heading, rate, level: r.level + (m.y - r.level) * toward(22, dt) }, cut };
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
type Fading = { x: V3; v: V3; rate: number };
/** What differs as he goes from one way of moving to another: each bone's turn (as an axis as long as its angle), his hips' place, his ankles'; for how long, s. */
export type Ease = { turns: Fading[]; hips: Fading; ankles: readonly [Fading, Fading]; gone: number };
const FADES = 15;
/** A foot far from where it goes, m, gets there slower. */
const FAR = 0.25;
/** An ease is over after this long, s. */
const OVER = 0.75;
const fading = (f: Fading, t: number): V3 => scale(add(f.x, add(f.v, f.x, f.rate), t), Math.exp(-f.rate * t));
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
  const place = (a: V3, b: V3, va: V3 | undefined, vb: V3): Fading => ({ x: sub(va ? add(a, va, dt) : a, b), v: va ? capped(sub(va, vb), 6) : [0, 0, 0], rate: FADES });
  // (The ground stops a foot coming down.)
  const foot = (side: 0 | 1): Fading => {
    const f = place(was.at[ANKLES[side]]!, now.at[ANKLES[side]]!, went?.ankles[side], goes.ankles[side]);
    return { x: f.x, v: [f.v[0], Math.max(0, f.v[1]), f.v[2]], rate: FADES - 3 * clamp((length(f.x) - FAR) / 0.4, 0, 1) };
  };
  return {
    turns: BONES.map((_, b) => ({ x: axisOf(times(went?.turns ? times(ofAxis(scale(went.turns[b]!, dt)), was.turns[b]!) : was.turns[b]!, undo(now.turns[b]!))), v: went?.turns ? capped(sub(went.turns[b]!, goes.turns?.[b] ?? [0, 0, 0]), 14) : [0, 0, 0], rate: FADES })),
    hips: place(was.at[0]!, now.at[0]!, went?.hips, goes.hips),
    ankles: [foot(0), foot(1)],
    gone: 0,
  };
}
const capped = (v: V3, most: number): V3 => scale(v, Math.min(1, most / (length(v) || 1)));

/** Every joint from the bones' turns and the hips' place; his legs to where his ankles are. */
export function jointed(model: Model, turns: Quat[], hips: V3, ankles: readonly [V3, V3] | null): Posed {
  const at: V3[] = [];
  const { offsets } = model;
  BONES.forEach((_, b) => (at[b] = b ? add(at[PARENTS[b]!]!, turn(turns[PARENTS[b]!]!, offsets[b]!)) : hips));
  if (ankles)
    for (const side of [0, 1] as const) {
      const [thigh, shin, foot, toes] = (['UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const).map((b) => sided(b, side)) as [number, number, number, number];
      // (Its knee as the thigh and the shin have it, never turned back.)
      const pole = add(add(turn(turns[thigh]!, [0, 0, 1]), turn(turns[shin]!, [0, 0, 1]), 0.6), turn(turns[0]!, [0, 0, 1]), 0.5);
      const leg = limb(at[thigh]!, ankles[side], length(offsets[shin]!), length(offsets[foot]!), pole, false);
      turns[thigh] = leg.upper;
      turns[shin] = leg.lower;
      for (const b of [shin, foot, toes]) at[b] = add(at[PARENTS[b]!]!, turn(turns[PARENTS[b]!]!, offsets[b]!));
    }
  return { turns, at };
}
/** A pose with what is left of an ease, its soles not in the ground (`top`, m, at a place, for a foot). */
export function eased2(model: Model, now: Posed, e: Ease | null, top: (x: number, z: number, side: 0 | 1) => number): Posed {
  const turns = e ? now.turns.map((q, b) => times(ofAxis(fading(e.turns[b]!, e.gone)), q)) : [...now.turns];
  const ankles = ([0, 1] as const).map((side): V3 => {
    const left: V3 = e ? fading(e.ankles[side], e.gone) : [0, 0, 0];
    // (With some way to go, it is lifted there, not dragged.)
    const lift = e ? Math.min(0.07, 0.4 * Math.max(0, Math.hypot(left[0], left[2]) - 0.06)) * (1 - Math.exp(-25 * e.gone)) : 0;
    const ankle = add(now.at[ANKLES[side]]!, [left[0], left[1] + lift, left[2]]);
    const [foot, toes] = [turns[sided('Foot', side)]!, turns[sided('Toes', side)]!];
    const k = model.size;
    const ball = add(ankle, turn(foot, model.offsets[sided('Toes', side)]!));
    const sole = [add(ankle, turn(foot, [0, -BODY.ankle * k, -BODY.heel * k])), add(ankle, turn(foot, [0, -BODY.ankle * k, BODY.ball * k])), add(ball, turn(toes, [0, -BALL * k, (BODY.toe - BODY.ball) * k]))];
    const under = Math.max(...sole.map((p) => top(p[0], p[2], side) - p[1]));
    return under > 0 ? [ankle[0], ankle[1] + Math.min(under, 0.25), ankle[2]] : ankle;
  }) as [V3, V3];
  return jointed(model, turns, e ? add(now.at[0]!, fading(e.hips, e.gone)) : now.at[0]!, ankles);
}
/** How far over where it goes an ease has a foot, m. */
export const overIn = (e: Ease | null, side: 0 | 1) => (e ? fading(e.ankles[side], e.gone)[1] : 0);
/** A foot coming down where an ease has it, up to a step's length aside: it stays there, rather than slide to where it was going. */
export function landedIn(e: Ease | null, side: 0 | 1): { by: V3; e: Ease | null } {
  if (!e) return { by: [0, 0, 0], e };
  const left = fading(e.ankles[side], e.gone);
  const by = capped([left[0], 0, left[2]], 0.12);
  const k = 1 - length(by) / (Math.hypot(left[0], left[2]) || 1);
  const { x, v, rate } = e.ankles[side];
  const ankle: Fading = { x: [x[0] * k, x[1], x[2] * k], v: [v[0] * k, v[1], v[2] * k], rate };
  return { by, e: { ...e, ankles: side ? [e.ankles[0], ankle] : [ankle, e.ankles[1]] } };
}

/** A foot that is down stays there while the recording has it no further than this, m. */
const HOLDS = 0.2;
/** Walking, a sole is down this long after its heel, s. */
export const SOLE = 0.13;
/** His body as the recording has it, in the world; his feet down stay where they came down. */
export function recordedBody(r: Recorded, motion: Motion, model: Model, g: Ground, m: Mover, dt: number, e: Ease | null): { pose: Posed; r: Recorded; e: Ease | null; down: readonly [boolean, boolean]; soon: readonly [boolean, boolean]; goes: Going } {
  const now: Moment = momentAt(motion, r.at);
  const { size } = model;
  const { level } = r;
  const way = turnY(r.heading);
  const turns: Quat[] = BONES.map(() => NO_TURN);
  for (const [b, i] of KEEP) turns[b] = times(way, now.turns[i]!);
  for (const side of [0, 1] as const) {
    const s = side ? -1 : 1;
    const hand = turns[sided('Hand', side)]!;
    const fist = 0.55;
    turns[sided('Fingers', side)] = times(hand, turnZ(-s * fist));
    turns[sided('Fingertips', side)] = times(turns[sided('Fingers', side)]!, turnZ(-s * fist * 1.2));
    turns[sided('Thumb', side)] = times(hand, times(turnX(fist * 0.12), turnZ(-s * fist * 0.4)));
  }
  const root: V3 = [r.x, level, r.z];
  const hips = add(root, turn(way, now.hips));
  const held = [...r.held] as [V3 | null, V3 | null];
  const off = [...r.off] as [V3, V3];
  const ankles = ([0, 1] as const).map((side): V3 => {
    const inIt = (b: number) => add(root, turn(way, jointAt(now.turns, now.hips, b)));
    const ankle = inIt(sided('Foot', side));
    const ball = inIt(sided('Toes', side));
    const ground = surfaceAt(g, ball[0], ball[2], m.y + 0.35);
    if (now.down[side]) {
      let at = held[side];
      if (!at) {
        const down = landedIn(e, side);
        at = [ball[0] + off[side][0] + down.by[0] / size, ground + BALL, ball[2] + off[side][2] + down.by[2] / size];
        if (Math.hypot(at[0] - ball[0], at[2] - ball[2]) <= HOLDS) e = down.e;
      }
      const by = sub(at, ball);
      // (Too far from where the recording has it: it goes.)
      held[side] = Math.hypot(by[0], by[2]) > HOLDS ? null : at;
      off[side] = held[side] ? [by[0], mix(off[side][1], by[1], toward(30, dt)), by[2]] : scale(off[side], Math.exp(-12 * dt));
    } else {
      held[side] = null;
      // (Over the ground there, higher or lower than under him.)
      const under = Math.max(ground - level, ground + BALL - ball[1]);
      off[side] = [off[side][0] * Math.exp(-11 * dt), mix(off[side][1], under, toward(16, dt)), off[side][2] * Math.exp(-11 * dt)];
    }
    return add(ankle, off[side]);
  }) as [V3, V3];
  const pose = jointed(model, turns, scale(hips, size), [scale(ankles[0], size), scale(ankles[1], size)]);
  // How it goes on, a moment later.
  const soon = momentAt(motion, Math.min(motion.last[Math.floor(r.at)]!, r.at + 1));
  const per = motion.rate * r.rate;
  const later = turnY(r.heading + soon.heading - now.heading);
  const on = add(root, turn(turnY(r.heading - now.heading), [soon.x - now.x, 0, soon.z - now.z]));
  const turned = BONES.map((_, b): V3 => (KEEP.has(b) ? scale(axisOf(times(times(later, soon.turns[KEEP.get(b)!]!), undo(turns[b]!))), per) : [0, 0, 0]));
  const foot = (side: 0 | 1): V3 => {
    if (held[side]) return [0, 0, 0];
    const b = sided('Foot', side);
    return scale(sub(add(on, turn(later, jointAt(soon.turns, soon.hips, b))), add(root, turn(way, jointAt(now.turns, now.hips, b)))), per * size);
  };
  const goes: Going = { turns: turned, hips: scale(sub(add(on, turn(later, soon.hips)), hips), per * size), ankles: [foot(0), foot(1)] };
  return { pose, r: { ...r, held, off }, e, down: [held[0] !== null, held[1] !== null], soon: momentAt(motion, Math.min(motion.last[Math.floor(r.at)]!, r.at + SOLE * per)).down, goes };
}
