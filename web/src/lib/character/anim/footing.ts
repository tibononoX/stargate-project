// A character's feet on the ground (docs/CHARACTER_PLAN.md, "Feet that hold"; the owner's rule, 2026-12-07: a foot on the
// ground stays there, it is what moves him). Whatever says where his feet should be (a recording, his gait, a climb), each is
// either down, and the part of its sole that touches the ground does not move, rolling from its heel to its ball to its
// toes; or in the air, clear of the ground. One too far from where it should be steps there. Pure; m in the world.
import { RAD, about, add, blend, clamp, cross, dot, facing, length, sub, times, turn, turnX, turnY, undo, unit, type Quat, type V3 } from '../rig/math.ts';
import type { Model } from '../rig/model.ts';
import { sided } from '../rig/skeleton.ts';
import { BODY } from './feet.ts';

export type Footing = {
  down: boolean;
  /** The part of the sole that touches: its heel, its ball, its toes' tip; and where. */
  part: 0 | 1 | 2;
  x: number;
  z: number;
  /** In the air: how far its ankle is from where it should be, and how fast that changes. */
  off: V3;
  d: V3;
  /** How far its toes are bent up, radians. */
  bend: number;
  /** How far its heel is up for his leg to reach it, radians. */
  raised: number;
  /** How long it has been in the air, or down, s. */
  since: number;
};
/** Where a foot should be: its ankle, how it and its toes are turned, how fast its ankle goes; whether it is down, and how long until it is, s (none: it is clear of the ground by itself); `bends`: its toes bend with the ground, not as said; `slack`: how much further its heel can come up, radians. */
export type FootTo = { ankle: V3; foot: Quat; toes: Quat; goes: V3; down: boolean; until?: number; bends?: boolean; slack?: number; /** The way up from the ground there: a slope leans it. */ up?: V3; /** He stands: one that came down further off than this, m, steps there now, and right there. */ strict?: number };

/** A foot on the ground further than this from where it should be, m, steps there. */
const FAR = 0.24;
/** How fast one in the air comes to where it should be. */
const COMES = 15;
/** In the air its sole is this high over the ground at least, m. */
const CLEAR = 0.034;
/** One that should be down comes down after this long in the air, s, a little off if need be. */
const LATE = 0.12;
/** How fast it comes down then, m/s. */
const LANDS = 1.4;
/** How fast a heel that came up for his leg to reach goes down again. */
const LOWERS = 26;
/** How fast it comes up, radians a second. */
const RISES = 13;
/** A boot's ball joint over the ground, m. */
const BALL = 0.02;

/** How far a boot bends at the ball. */
const BENDS = 48 * RAD;
/** How far an ankle in a boot goes against the shin: its toes down and up, turned in and out. */
const ANKLE = { down: -36 * RAD, up: 24 * RAD, out: 16 * RAD };
/** A number held between two, gently at its ends. */
const within = (v: number, lo: number, hi: number, soft = 6 * RAD) => (v > hi ? hi + soft * (1 - Math.exp(-(v - hi) / soft)) : v < lo ? lo - soft * (1 - Math.exp(-(lo - v) / soft)) : v);
/** A foot as an ankle can hold it under a shin, its sole along the ground (`ground`: the way up from it) from side to side. */
export function ankled(shin: Quat, foot: Quat, ground: V3 = [0, 1, 0]): Quat {
  const ahead = turn(undo(shin), turn(foot, [0, 0, 1]));
  // (Up a slope it gives further, his weight on it: his heel stays down.)
  const z0 = turn(shin, [0, 0, 1]);
  const rises = Math.max(0, -(z0[0] * ground[0] + z0[2] * ground[2]));
  const up = within(Math.asin(clamp(ahead[1], -1, 1)), ANKLE.down, ANKLE.up + Math.min(14 * RAD, rises * 0.8));
  const out = within(Math.abs(ahead[1]) > 0.97 ? 0 : Math.atan2(ahead[0], ahead[2]), -ANKLE.out, ANKLE.out);
  const held = times(shin, times(turnY(out), turnX(-up)));
  // (Not with its heel up behind him: there it is as the shin has it.)
  const level = clamp((dot(turn(held, [0, 1, 0]), ground) - 0.45) / 0.35, 0, 1);
  if (level === 0) return held;
  const z = turn(held, [0, 0, 1]);
  const side = unit(cross(ground, z));
  return blend(held, facing(side, cross(z, side), z), level);
}

/** How much further an ankle lets the heel up, reaching for the ground. */
export const slackOf = (shin: Quat, foot: Quat) => Math.max(0, Math.asin(clamp(turn(undo(shin), turn(foot, [0, 0, 1]))[1], -1, 1)) + 46 * RAD);

/** The parts of a sole, from its ankle. */
function soleOf(model: Model, side: 0 | 1, foot: Quat, toes: Quat): [V3, V3, V3] {
  const k = model.size;
  const ball = turn(foot, model.offsets[sided('Toes', side)]!);
  return [turn(foot, [0, -BODY.ankle * k, -BODY.heel * k]), turn(foot, [0, -BODY.ankle * k, BODY.ball * k]), add(ball, turn(toes, [0, -BALL * k, (BODY.toe - BODY.ball) * k]))];
}

/**
 * A foot `dt` s on. `shown`: its ankle as last drawn, and how fast it went; `cut`: where it should be comes from somewhere
 * else than before; `hip`: its leg's joint; `top`: how high the ground is;
 * `needed`: the other foot is not down yet, this one carries him until it is, as long as his leg reaches.
 */
export function stepped(was: Footing | null, shown: { ankle: V3; goes: V3 }, to: FootTo, cut: boolean, hip: V3, model: Model, side: 0 | 1, top: (x: number, z: number) => number, dt: number, needed = false): { footing: Footing; ankle: V3; foot: Quat; toes: Quat } {
  const k = model.size;
  const leg = (length(model.offsets[sided('LowerLeg', side)]!) + length(model.offsets[sided('Foot', side)]!)) * 0.998;
  let raised = (was?.raised ?? 0) * Math.exp(-LOWERS * dt);
  const aside = turn(to.foot, [1, 0, 0]);
  const tipped = (a: number) => (a > 1e-3 ? times(about(aside, a), to.foot) : to.foot);
  let foot = tipped(raised);
  // His boot bends at the ball: his heel up, his toes stay flat on the ground; in the air they come back.
  let bend = was?.bend ?? 0;
  const toesOf = (): Quat => {
    if (!to.bends) return to.toes;
    const down = -Math.asin(clamp(dot(turn(foot, [0, 0, 1]), to.up ?? [0, 1, 0]), -1, 1));
    const flat = now?.down ? clamp(down, 0, BENDS) : 0.12;
    bend = (was?.bend ?? 0) + (flat - (was?.bend ?? 0)) * (1 - Math.exp(-(now?.down ? 40 : 12) * dt));
    return times(foot, turnX(-bend));
  };
  let now = was;
  let toes = toesOf();
  let sole = soleOf(model, side, foot, toes);
  /** The lowest part with its ankle there, over the ground; the one it was on unless another is lower still. */
  const lowest = (ankle: V3, kept = -1): { part: 0 | 1 | 2; over: number } => {
    const over = sole.map((p, i) => ankle[1] + p[1] - top(ankle[0] + p[0], ankle[2] + p[2]) - (i === kept ? 0.002 : 0));
    const part = over.indexOf(Math.min(...over)) as 0 | 1 | 2;
    return { part, over: over[part]! + (part === kept ? 0.002 : 0) };
  };
  const landed = (ankle: V3, part: 0 | 1 | 2): Footing => ({ down: true, part, x: ankle[0] + sole[part][0], z: ankle[2] + sole[part][2], off: [0, 0, 0], d: [0, 0, 0], bend, raised, since: 0 });

  if (!now) {
    // (As he was: down where it stands, if it stands.)
    const here = lowest(shown.ankle);
    now = here.over < 0.015 * k && length(shown.goes) < 0.6 ? landed(shown.ankle, here.part) : { ...landed(shown.ankle, here.part), down: false };
    cut = true;
  }
  if (now.down && (to.down || needed)) {
    let { part, x, z } = now;
    let ankle: V3 = [x - sole[part][0], to.ankle[1], z - sole[part][2]];
    const rolls = lowest(ankle, part).part;
    if (rolls !== part) [part, x, z] = [rolls, ankle[0] + sole[rolls][0], ankle[2] + sole[rolls][2]];
    const stands = () => {
      ankle = [x - sole[part][0], 0, z - sole[part][2]];
      ankle = [ankle[0], -lowest(ankle).over, ankle[2]];
    };
    stands();
    // His leg doesn't reach: his heel comes up.
    if (length(sub(hip, ankle)) > leg) {
      if (part === 0) [part, x, z] = [1, ankle[0] + sole[1][0], ankle[2] + sole[1][2]];
      let [lo, hi] = [raised, Math.min(55 * RAD, raised + RISES * dt, Math.max(raised, to.slack ?? Infinity))];
      for (let i = 0; i < 7; i++) {
        raised = i ? (lo + hi) / 2 : hi;
        foot = tipped(raised);
        toes = toesOf();
        sole = soleOf(model, side, foot, toes);
        stands();
        if (length(sub(hip, ankle)) > leg) {
          if (!i) break;
          lo = raised;
        } else hi = raised;
      }
    }
    const strained = length(sub(hip, ankle)) - leg;
    if (Math.hypot(ankle[0] - to.ankle[0], ankle[2] - to.ankle[2]) < (needed ? 2 : 1) * (to.strict ?? FAR) * k && strained < 0.01 * k) return { footing: { ...now, part, x, z, bend, raised, since: now.since + dt }, ankle, foot, toes };
    shown = { ankle, goes: [0, 0, 0] };
  }
  // In the air: off the ground from where it was, or on its way.
  let { off, d } = now;
  if (now.down || cut) {
    off = sub(add(shown.ankle, shown.goes, dt), to.ankle);
    d = sub(shown.goes, to.goes);
    d = [clamp(d[0], -6, 6), clamp(d[1], -2, 4), clamp(d[2], -6, 6)];
  } else {
    const e = Math.exp(-COMES * dt);
    const v = add(d, off, COMES);
    off = [0, 1, 2].map((i) => (off[i]! + v[i]! * dt) * e) as unknown as V3;
    d = [0, 1, 2].map((i) => (d[i]! - v[i]! * COMES * dt) * e) as unknown as V3;
  }
  const since = now.down ? 0 : now.since + dt;
  const far = Math.hypot(off[0], off[2]);
  // (Lifted the further it still has to go; clear of the ground but just after it left and just before it lands.)
  // It lands where it should, or near there if that takes long: he needs it.
  const near = (to.strict !== undefined ? 0.02 : since > LATE ? 0.19 : 0.05) * k;
  const lift = Math.min(0.07 * k, 0.45 * Math.max(0, far - near + 0.01 * k)) * Math.min(1, (since + dt) / 0.05);
  const clear = Math.max(to.down ? lift : 0, to.until === undefined ? 0 : CLEAR * k * clamp((since + dt) / 0.05, 0, 1) * clamp(to.until / 0.07, 0, 1));
  let ankle: V3 = add(to.ankle, off);
  // (Over where it lands, it comes down.)
  if (to.down && far < near && off[1] > 0) {
    const by = Math.min(off[1], LANDS * k * dt);
    off = [off[0], off[1] - by, off[2]];
    ankle = add(ankle, [0, -by, 0]);
  }
  const low = lowest(ankle);
  if (low.over < clear) ankle = [ankle[0], ankle[1] + clear - low.over, ankle[2]];
  if (to.down && since > 0.03 && far < near && Math.max(low.over, clear) < 0.012 * k) {
    const footing = landed(ankle, low.part);
    return { footing, ankle: [ankle[0], ankle[1] - lowest(ankle).over, ankle[2]], foot, toes };
  }
  return { footing: { ...now, down: false, off, d, bend, raised, since }, ankle, foot, toes };
}
