// The puddle jumper as a thing of its own, a body (docs/jumper-plan/10-flying.md, phases 2 and 3; the owner, 2026-12-14: "The jumper should have mass, proper
// physics regarding the planet's gravity"; "the flight etc should be tied to the jumper itself, so it needs to work anywhere and react to local conditions
// ... the jumper itself is the "entity""). Where it is and how it is turned, its speed and its turning, its power; each beat it meets the world where it is,
// its gravity and the land under it (`World`), the same by every gate of every world. Its mass and how it turns (a box of its size); its belly's points
// on the ground, pressed into it as springs with their friction; its drive, while it is powered and not resting, a flight computer: what the controls ask
// is a speed along each of its ways and a turning about each of its axes, reached as fast as its drive can, gravity met (the owner: "it doesn't start moving
// straight away. You need to translate UP manually to lift the jumper, with its pods still closed. The speeds are limited when the pods are closed").
// Powered off anywhere, in flight too, it falls as it was going (the owner: "he'll drop like a rock, maintaining whatever inertia he had when the power went
// out, until he turns it back on again"). At rest and unpowered it sleeps: parked, nothing of it changes. No air yet. Pure.
import kept from '../../defaults/jumperFlight.ts';
import { saved } from '../../lib/saved.ts';
import { JUMPER } from '../ships/shape.ts';
import { turnOf, type Parked } from '../ships/glShip.ts';
import { podsOn } from '../ships/pods.ts';
import type { FlightAxis } from './binds.ts';

type V3 = readonly [number, number, number];
/** A turn as a quaternion (w, x, y, z). */
export type Q = readonly [number, number, number, number];

/**
 * Its numbers (Options > Debug > The jumper's flight, "Save as new defaults": the owner, "I'll need to try and fine tune so you can build me a menu to edit
 * those and save them as new defaults"): its mass, kg; with its pods in, how fast it goes each way, m/s, and turns about each axis, degrees a second; how
 * soon it reaches a speed asked, and a turning, s; how long its power takes to come up, s. `high`: its speeds grow with its height over the land under it (the
 * owner: "The jumper is smart, so its speed adapts to how close it is to the ground (radioaltimeter measured), current speeds are good when close to the
 * ground but as soon as you get above 6/7 meters it needs to start scaling up progressively"): from so high, m, all of them once more every so many metres
 * higher, to so many times at most (`speedsAt`); from 7 m (the owner: "make it the height at which the jumper starts scaling, even in hover mode, instead of
 * 6.5m"), as high as flight mode can be engaged.
 * `open`: its pods out, in flight mode (the owner, 2026-12-14: "Opening the pod activates Flight mode, which gives a forward minimum motion by default. The
 * Flight mode then can scale up the speed very far depending on planet's gravity well like supercruise in Elite Dangerous"): its limits at 7 m, its
 * least speed ahead (`least`: where its throttle's setting starts), how soon it reaches a speed, s; `well`: all of them once more every so many metres
 * higher over the sea, on every world alike ("make the speed scaling depending on the altitude not the ground distance (needs to keep same speeds through
 * all planets, the ratio of speed/altitude)"), up to the top of its air (`wellAt`, World `top`: past it its space mode's drive carries it, docs/jumper-plan/12;
 * up to its world's orbital speed till then, the owner: "only orbit speeds should be achievable for now"). Near the sea, 1000 m/s at most, reached in some 10 s ("At sea level the jumper should be able to reach
 * 1000m/s But make its overall accelleration take longer"); growing as a power of its altitude (`well.curve`), twice as fast at `well.per` m ("Make
 * the altitude vs speed ratio non linear, it should go slower for longer when close to the ground and progressively accellerate faster and faster as it
 * goes up"): squared, 1.25 times at 10 km, twice at 20, five times at 40, an Earth's orbital speed at some 52 km.
 * `ease` (pods in; `open.ease`, out): how long its push ahead takes to grow to all it has, s, as it speeds up (the owner: "make ist accelleration curve
 * less linear, ease it in a little bit"): it gathers way gently, then at its full rate.
 * `grip`: how soon it undoes what it drifts aside, up or down, more than is asked, s, whatever its speed (the owner: "the jumper drifts way too much when
 * turning, it should compensate very easily those kind of things and barely drift at all"): turned, its way follows its nose.
 * `bear`: the most its drive speeds it up or brakes it along its way, g (docs/jumper-plan/12, the owner: "Fix all three", of its braking and speeding
 * up at hundreds of G from orbital speeds): 12, as flight mode near the sea already does (1000 m/s in some 10 s); but clearing the land ahead as hard as
 * it must, its turns and its grip as tuned. It never closes on the ground, nor on another body, faster than it could stop from in time at a share of
 * that (`GUARD`).
 */
export const FLIGHT_DEFAULTS = saved(
  {
    mass: 10000,
    closed: { up: 3, down: 2, forward: 12, back: 4, side: 3, yaw: 30, pitch: 20, roll: 40 },
    high: { from: 7, per: 20, most: 6 },
    open: { up: 15, down: 15, forward: 1000, side: 15, yaw: 60, pitch: 45, roll: 90, least: 30, reach: 10, ease: 2 },
    well: { per: 20_000, curve: 2 },
    grip: 0.35,
    reach: 1.5,
    ease: 0.4,
    turnReach: 0.8,
    powerUp: 1.5,
    bear: 12,
  },
  kept,
);
export type Flight = typeof FLIGHT_DEFAULTS;
export const FLIGHT: Flight = structuredClone(FLIGHT_DEFAULTS);

/** How high its own frame's middle is over the ground parked (jumperHere.ts STANDS: its belly just off it). */
const STANDS = JUMPER.hang + 0.03;
/** Its belly's points that meet the ground, in its own frame (its tray under it). */
export const FEET: readonly V3[] = [-3.2, 0, 3.3].flatMap((z) => [-1, 1].map((x): V3 => [x, -JUMPER.hang, z]));
/** Its size as a box, for how it turns: across, up, along, m. */
const BOX = [JUMPER.wide, 2.9, JUMPER.long] as const;

export type Body = {
  /** Its own frame's middle on the chart (its floor's height, its middle along and across). */
  at: V3;
  /** Its speed on the chart, m/s. */
  v: V3;
  /** How it is turned: its own frame to the chart's. */
  q: Q;
  /** Its turning, about its own axes (across to its left, up, along to its nose), radians a second. */
  w: V3;
  /** Powered; how far its power has come up (0 to 1). */
  on: boolean;
  drive: number;
  /** Nothing moving it, nothing asked of it: not worked out till something is. */
  asleep: boolean;
  /** Some of its belly on the ground. */
  touching: boolean;
  /** Its push ahead now, m/s² (its own frame), grown gently as it speeds up (FLIGHT `ease`). */
  ahead?: number;
  /** In flight mode, its pods asked out (`flightMode`); how far out they are and going (pods.ts `podsOn`: 0 in, 1 out). */
  flies: boolean;
  pods: { at: number; speed: number };
  /**
   * What it felt over the last beat, on the chart, m/s²: all that pushed it but gravity (its drive, the ground), as one in it feels it (1 g up at rest);
   * of that its drive's alone. For its HUD (jumperHud.ts).
   */
  felt?: V3;
  drove?: V3;
};
/**
 * Where it is in the world: its gravity, m/s²; the land's height on the chart; what its radio altimeter meets there (the sea's top over it; the land's unless
 * given); the fastest it goes there, m/s (flight mode's highest speed, where space mode takes over, and in space the most there: jumperSpace.ts; none
 * unless given); its sea's height on the chart, what its altitude counts from (its height over the land unless given); the fastest its air lets it go so high over its sea, m/s (airSpeed.ts airLimit; none unless given); the top of its
 * air, m over its sea, past which its limits grow no further with its altitude (`wellAt`: out there its drive's own part carries it, docs/jumper-plan/12
 * phase 2, jumperSpace.ts; none unless given).
 */
export type World = {
  gravity: number;
  ground: (x: number, z: number) => number;
  radio?: (x: number, z: number) => number;
  fastest?: number;
  sea?: number;
  air?: (altitude: number) => number;
  field?: Field;
  top?: number;
  /**
   * Other bodies about it (out of the air: moons, planets, suns), in its frame: the way out from each one's middle where it is, how high it is over it,
   * m, and how fast the body itself goes that way, m/s (a moon going round: what it closes on is the body as it goes).
   */
  bodies?: readonly { way: V3; height: number; goes?: number }[];
  /**
   * What else carries it, m/s, in its frame: its space mode's drive's part, which gravity does not pull on (docs/jumper-plan/12). It closes on the
   * bodies too: its own speed is kept from them as much less, or it would come in past what it could stop from as that drive drops.
   */
  drift?: V3;
  /**
   * How fast its own speed closes on its world's ground while that drive carries it in, m/s: what flight mode is asked where it takes over, no more (or it
   * would come in past what it could stop from) and no less (or the drive gone, its speed fell to nothing and rose again: the owner, 2026-12-15).
   */
  closes?: number;
  /**
   * What its flight computer holds its speed against, m/s, in its frame: the ground where none (the frame turns with it); far from a planet the stars, which
   * go round it there at many km/s (jumperSpace.ts `starsWay`).
   */
  still?: V3;
};
/**
 * What pulls it as it falls freely, where it is and as fast as it goes, m/s² (docs/jumper-plan/12 phase 1: Newton's; none given, the world's gravity
 * straight down): what it falls by unpowered, what its drive meets powered.
 */
export type Field = (at: V3, v: V3) => V3;

const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** Its turn as a matrix, column by column (its x, y, z on the chart). */
export function matrixOf([w, x, y, z]: Q): number[] {
  return [1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y), 2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x), 2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)];
}
const outOf = (r: readonly number[], p: V3): V3 => [r[0]! * p[0] + r[3]! * p[1] + r[6]! * p[2], r[1]! * p[0] + r[4]! * p[1] + r[7]! * p[2], r[2]! * p[0] + r[5]! * p[1] + r[8]! * p[2]];
const into = (r: readonly number[], p: V3): V3 => [r[0]! * p[0] + r[1]! * p[1] + r[2]! * p[2], r[3]! * p[0] + r[4]! * p[1] + r[5]! * p[2], r[6]! * p[0] + r[7]! * p[1] + r[8]! * p[2]];
/** Turned round the chart's up, so far (radians, as glShip.ts `parkedMatrix` turns by its yaw). */
export const roundUp = (yaw: number): Q => [Math.cos(yaw / 2), 0, Math.sin(yaw / 2), 0];
const times = (a: Q, b: Q): Q => [
  a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
  a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
  a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
  a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
];
const unit = (q: Q): Q => {
  const n = Math.hypot(...q) || 1;
  return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
};

/** Asleep where it is parked (jumperHere.ts parkedOn): level, its floor so high over the ground. */
export const bodyAt = (p: Parked): Body => ({ at: [p.at[0], p.at[1] + STANDS, p.at[2]], v: [0, 0, 0], q: roundUp(p.yaw), w: [0, 0, 0], on: false, drive: 0, asleep: true, touching: true, flies: false, pods: { at: 0, speed: 0 } });
/** Where it stands, as the ship is drawn and met (glShip.ts Parked): its frame's foot so far under its middle along its own up; its nose's way round. */
export function parkedOf(b: Body): Parked {
  const m = matrixOf(b.q);
  const at = add(b.at, [m[3]!, m[4]!, m[5]!], -STANDS);
  return { at, yaw: Math.atan2(m[6]!, m[8]!), m };
}

/** How much a point of its belly is pressed into the ground for its weight on six, m: what the ground's springs are made by. */
const SINKS = 0.01;
/** Its legs never softer than its weight makes them on the Moon, m/s² (`flown`): on a small moon's thousandth of a g they would give way. */
export const GEAR_LEAST = 1.62;
const FRICTION = 0.8;
/** Its turns worked out so often, s. */
const STEP = 1 / 240;
/** How soon its flight computer goes for what is asked, before its limits, s. */
const FIRM = 0.25;
/** A g, m/s² (what its drive's push is counted in: `bear`). */
const G0 = 9.80665;
/** It closes on the ground, or on another body, no faster than it could stop from in time braking at so much of the most its drive pushes. */
export const GUARD = 0.4;
/** How hard it brakes for what it closes on, m/s²: GUARD of the most its drive pushes. */
export const guardOf = (f: Flight = FLIGHT): number => GUARD * f.bear * G0;
/** The most it closes on what is so far under it (m), braking at so much (m/s²): the speed it could stop from in that height. */
export const closingAt = (height: number, brake: number): number => Math.sqrt(2 * Math.max(0, brake) * Math.max(0, height));

/** How many times its speeds near the ground it goes so high over the land under it (its radio altimeter's), m: 1 up to `high.from`, then growing. */
export const speedsAt = (height: number, f: Flight = FLIGHT): number => Math.min(Math.max(1, f.high.most), 1 + Math.max(0, height - f.high.from) / Math.max(0.1, f.high.per));
/** How many times its pods-out speeds near the sea it goes so high over it, m (its altitude; every world alike: `well`), slowly low, faster and faster higher. */
export const wellAt = (altitude: number, f: Flight = FLIGHT): number => 1 + (Math.max(0, altitude - f.high.from) / Math.max(0.1, f.well.per)) ** Math.max(0.5, f.well.curve);
/** The world's orbital speed at its ground (its gravity, m/s², its radius, m): √(G·M / R), by its gravity and its mass (airSpeed.ts spaceFrom). */
export const orbitOf = (gravity: number, radius: number): number => Math.sqrt(Math.max(0, gravity) * Math.max(0, radius));
/**
 * Its ways' and turns' limits now, so high over the land (`height`) and over the sea (`altitude`), its pods so far out (`open`, 0 to 1): m/s and radians a
 * second; pods in, its ways' grown with its height over the land (`speedsAt`), out, with its altitude (`wellAt`), none past `fastest` (World's) nor past
 * what the air there lets it go (`air`: airSpeed.ts airLimit); between, as far as they are out. `least`: its least speed ahead, pods out;
 * `reach`: how soon it reaches a speed, s.
 */
export function limitsAt(f: Flight, height: number, altitude: number, open: number, fastest = Infinity, air = Infinity) {
  const [c, o] = [f.closed, f.open];
  const rad = Math.PI / 180;
  const k = speedsAt(height, f);
  const kw = wellAt(altitude, f);
  const most = Math.min(fastest, air);
  const mix = (a: number, b: number) => Math.min(most, a + (b - a) * open);
  return {
    up: mix(c.up * k, o.up * kw),
    down: mix(c.down * k, o.down * kw),
    forward: mix(c.forward * k, o.forward * kw),
    back: c.back * k * (1 - open),
    side: mix(c.side * k, o.side * kw),
    least: Math.min(most, o.least * kw) * open,
    yaw: (c.yaw + (o.yaw - c.yaw) * open) * rad,
    pitch: (c.pitch + (o.pitch - c.pitch) * open) * rad,
    roll: (c.roll + (o.roll - c.roll) * open) * rad,
    reach: f.reach + (o.reach - f.reach) * open,
    ease: f.ease + (o.ease - f.ease) * open,
  };
}
/** How far ahead its radio altimeter looks, s on: flying low and fast, it rises before the land does. */
const LOOKS_AHEAD = [0.25, 0.5, 1, 2, 3] as const;

/**
 * Its power on or off (its key or button: binds.ts `power`): on, it comes up over `powerUp` s and takes hold where it is (at rest, it stays asleep till it is
 * asked up: nothing of it moves); off, at once, anywhere.
 */
export const powered = (b: Body, on: boolean): Body => ({ ...b, on, drive: on ? b.drive : 0, flies: on && b.flies });
/**
 * Its flight mode, its pods out, or hover, pods in (binds.ts `mode`: the owner, "Default keybinds to Toggle between flight mode and hover mode should be X"):
 * flight only powered, off the ground, `high.from` (7 m) over the land under it or more ("Flight mode shouldn't be able to be engaged under 7 meters").
 */
export function flightMode(b: Body, flies: boolean, ground: World['ground'], f: Flight = FLIGHT): Body {
  if (!flies) return { ...b, flies: false };
  return b.on && !b.touching && heightOver(b, ground) >= f.high.from ? { ...b, flies: true, asleep: false } : b;
}

/** It, `dt` s on, asked so much of each way and turn (-1 to 1; binds.ts `flightOf`), where it is in the world. */
export function flown(b: Body, ask: Readonly<Record<FlightAxis, number>>, world: World, dt: number, f: Flight = FLIGHT): Body {
  const drive = b.on ? Math.min(1, b.drive + dt / Math.max(0.05, f.powerUp)) : 0;
  if (b.asleep && !(b.on && ask.lift > 0.02)) return drive === b.drive ? b : { ...b, drive };
  // (Its pods out as it flies, in as it hovers, moved by its power alone.)
  const pods = drive > 0 ? podsOn(b.pods, b.flies ? 1 : 0, dt) : b.pods;
  const radio = world.radio ?? world.ground;
  const high = Math.max(0, heightOver(b, radio));
  const altitude = world.sea === undefined ? high : Math.max(0, b.at[1] - STANDS - world.sea);
  const lim = limitsAt(f, high, Math.min(altitude, world.top ?? Infinity), Math.min(1, Math.max(0, pods.at)), world.fastest, world.air?.(altitude));
  // (In flight mode, never under 7 m over the land, nor where it will be a few seconds on, as its radio altimeter sees ahead: it rises as fast as it
  // must to clear it, its comfort set aside.)
  let rise = -Infinity;
  if (b.flies) {
    rise = high < f.high.from ? (f.high.from - high) / 0.6 : -Infinity;
    for (const s of LOOKS_AHEAD) rise = Math.max(rise, (f.high.from + STANDS + radio(b.at[0] + b.v[0] * s, b.at[2] + b.v[2] * s) - b.at[1]) / s);
    if (rise <= 0 && high >= f.high.from) rise = -Infinity;
  }
  const m = Math.max(100, f.mass);
  const g = world.gravity;
  // (Its legs as stiff as they sink so much under its weight, but never softer than on the Moon: on a rock's thousandth of a g they would give under a
  // walking pace's landing, docs/real-sky-plan/11 phase 3.)
  const k = (m * Math.max(g, GEAR_LEAST)) / FEET.length / SINKS;
  const c = 2 * 0.7 * Math.sqrt(k * (m / FEET.length));
  const inertia: V3 = [(m / 12) * (BOX[1] ** 2 + BOX[2] ** 2), (m / 12) * (BOX[0] ** 2 + BOX[2] ** 2), (m / 12) * (BOX[0] ** 2 + BOX[1] ** 2)];
  let { at, v, q, w } = b;
  let touching = false;
  let pushAhead = b.ahead ?? 0;
  let felt: V3 = [0, 0, 0];
  let drove: V3 = [0, 0, 0];
  const n = Math.min(40, Math.max(1, Math.ceil(dt / STEP)));
  const h = dt / n;
  for (let i = 0; i < n; i++) {
    const r = matrixOf(q);
    // (What it falls by there, as fast as it goes: Newton's, docs/jumper-plan/12 phase 1.)
    const fall: V3 = world.field ? world.field(at, v) : [0, -g, 0];
    // (The ground under each of its belly's points: pressed into it, a spring and its damping; along it, friction, no more than so much of its weight.)
    let force: V3 = [fall[0] * m, fall[1] * m, fall[2] * m];
    let torque: V3 = [0, 0, 0];
    touching = false;
    for (const foot of FEET) {
      const arm = outOf(r, foot);
      const p = add(at, arm);
      const into_ = world.ground(p[0], p[2]) - p[1];
      if (into_ > -0.03) touching = true;
      if (into_ <= 0) continue;
      const pv = add(v, outOf(r, cross(w, foot)));
      const up = Math.max(0, k * Math.min(into_, 0.5) - c * pv[1]);
      const side: V3 = [-pv[0] * c, 0, -pv[2] * c];
      const most = FRICTION * up;
      const s = Math.hypot(side[0], side[2]);
      const kept_: V3 = s > most && s > 0 ? [(side[0] * most) / s, 0, (side[2] * most) / s] : side;
      const push: V3 = [kept_[0], up, kept_[2]];
      force = add(force, push);
      torque = add(torque, cross(arm, push));
    }
    // Its drive: what is asked reached as fast as it can, gravity met; nothing while it rests on the ground, nothing asked up (it does not move at once).
    const resting = touching && ask.lift <= 0.02;
    let spin: V3 = [0, 0, 0];
    if (drive > 0 && !resting) {
      const held = world.still ? add(v, world.still, -1) : v;
      const own = into(r, held);
      // (Ahead, in flight mode, its throttle's setting (0 to 1) from its least speed to its most; else as far as it is pushed.)
      const ahead_ = b.flies ? lim.least + Math.min(1, Math.max(0, ask.throttle)) * Math.max(0, lim.forward - lim.least) : ask.throttle >= 0 ? ask.throttle * lim.forward : ask.throttle * lim.back;
      let want: V3 = [-ask.strafe * lim.side, ask.lift >= 0 ? ask.lift * lim.up : ask.lift * lim.down, ahead_];
      if (rise > -Infinity) {
        const out = outOf(r, want);
        if (out[1] < rise) want = into(r, [out[0], rise, out[2]]);
      }
      // (Never closing on the ground, nor on another body, faster than it could stop from in time (`closingAt`, braking at GUARD of `bear`): coming down
      // from space it slows as it nears the air, never into the ground; a moon is not flown into. Its flight mode's 7 m kept; its hover lands.)
      // (Its height there as it is now, a step on, and as it will be once its flight computer has caught up (FIRM).)
      const brake = guardOf(f);
      const moved = add(at, b.at, -1);
      for (const near of [{ way: [0, 1, 0] as V3, height: high - (b.flies ? f.high.from : 0), goes: 0, closes: world.closes }, ...(world.bodies ?? []).map((o) => ({ ...o, height: o.height - f.high.from, closes: undefined }))]) {
        const out = outOf(r, want);
        const goes = near.goes ?? 0;
        // (What its drive's part closes on it takes from what its own speed may: never so far that it must go away, only not come in at all. On its
        // world's ground, what flight mode is asked where it takes over: World `closes`.)
        const carried = world.drift ? dot(world.drift, near.way) : 0;
        const stops = closingAt(near.height + dot(moved, near.way) - goes * i * h + Math.min(0, dot(v, near.way) + carried - goes) * FIRM, brake);
        const most = near.closes !== undefined ? -Math.min(stops, near.closes) : Math.min(0, -stops - Math.min(0, carried));
        const toward = dot(out, near.way) - goes;
        if (toward < most) want = into(r, add(out, near.way, most - toward));
      }
      // (As strong as the limit or the speed it has to undo: coming down from high, it brakes as fast as its limit falls near the ground.)
      // (Aside and up and down, what it drifts past what is asked undone in its grip's time; along its nose, its speed reached in its own.)
      const drifts = (j: 0 | 1) => Math.abs(want[j]!) < Math.abs(own[j]!) || want[j]! * own[j]! < 0;
      const most: [number, number, number] = [
        Math.max(lim.side, Math.abs(own[0])) / (drifts(0) ? Math.min(lim.reach, f.grip) : lim.reach),
        Math.max(ask.lift >= 0 ? lim.up : lim.down, Math.abs(own[1])) / (drifts(1) ? Math.min(lim.reach, f.grip) : lim.reach),
        Math.max(ask.throttle >= 0 || b.flies ? lim.forward : lim.back, Math.abs(own[2])) / lim.reach,
      ];
      // (Clearing the land, as hard as it must along its axes that rise.)
      if (rise > -Infinity) {
        const upward = into(r, [0, 1, 0]);
        for (const j of [0, 1, 2]) if (Math.abs(upward[j]!) > 0.2) most[j] = Infinity;
      }
      const a = [0, 1, 2].map((j) => Math.max(-most[j]!, Math.min(most[j]!, (want[j]! - own[j]!) / FIRM))) as unknown as [number, number, number];
      // (Its push ahead grown gently as it speeds up, the same way as before: never more each moment than all of it over its ease; less at once.)
      if (a[2] * pushAhead >= 0 && Math.abs(a[2]) > Math.abs(pushAhead) && lim.ease > 0) a[2] = pushAhead + Math.sign(a[2]) * Math.min(Math.abs(a[2]) - Math.abs(pushAhead), (most[2] / lim.ease) * h);
      pushAhead = a[2];
      // (Its way turned with it as it turns, its speed kept along its own axes: what turning would leave behind, met before it drifts.)
      const carry = cross(outOf(r, w), held);
      // (What it asks of its drive past turning its way with it and meeting the pull, no harder than it bears (`bear`): from an orbit's speed, minutes,
      // not hundreds of G; but clearing the land ahead as hard as it must; its way turned with its nose as tuned near the ground.)
      let asked = outOf(r, a);
      const strong = Math.hypot(...asked);
      if (rise === -Infinity && strong > f.bear * G0) asked = add([0, 0, 0], asked, (f.bear * G0) / strong);
      const push = add(add(asked, carry), fall, -1);
      force = add(force, push, m * drive);
      drove = add(drove, push, (drive * h) / dt);
      const turn: V3 = [-ask.pitch * lim.pitch, -ask.yaw * lim.yaw, ask.roll * lim.roll];
      const fast: V3 = [lim.pitch / f.turnReach, lim.yaw / f.turnReach, lim.roll / f.turnReach];
      spin = [0, 1, 2].map((j) => drive * Math.max(-fast[j]!, Math.min(fast[j]!, (turn[j]! - w[j]!) / FIRM))) as unknown as V3;
    } else pushAhead = 0;
    // (Its turning, about its own axes: the ground's push and its drive's; its own as it turns, a box's.)
    const t = into(r, torque);
    const iw: V3 = [inertia[0] * w[0], inertia[1] * w[1], inertia[2] * w[2]];
    const gyro = cross(w, iw);
    w = [0, 1, 2].map((j) => w[j]! + ((t[j]! - gyro[j]!) / inertia[j]! + spin[j]!) * h) as unknown as V3;
    felt = add(felt, add(force, fall, -m), h / dt / m);
    v = add(v, force, h / m);
    at = add(at, v, h);
    q = unit(add4(q, times(q, [0, w[0], w[1], w[2]]), h / 2));
  }
  // (At rest on the ground and asked nothing: asleep, its speed none.)
  const still = touching && Math.hypot(...v) < 0.05 && Math.hypot(...w) < 0.02 && !(drive > 0 && ask.lift > 0.02);
  return { at, v: still ? [0, 0, 0] : v, q, w: still ? [0, 0, 0] : w, on: b.on, drive, asleep: still && !b.on ? true : still && b.asleep, touching, felt, drove, flies: b.flies, pods, ahead: drive > 0 && !still ? pushAhead : 0 };
}
const add4 = (a: Q, b: Q, k: number): Q => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k, a[3] + b[3] * k];

/**
 * Newton's on the chart (docs/jumper-plan/12 phase 1; the owner: "put in basic newtonian mechanics, if the ship is powered off mid flight, it should become
 * ballistic or stay in orbit if its speed and vectors were good"): its planet's pull towards its middle, as the square of how far it is (`gravity` at its
 * `radius`, m/s², m); what the chart's curving takes from a way that goes straight, the chart being the planet's sphere laid out (up its radius, across its
 * arcs at `radius`: polar motion's, so that going round fast enough it keeps its height); and the planet turning under it, the chart with it (`spin`, its
 * turning on the chart there, radians a second: Coriolis's and the centrifugal's).
 */
export function chartField(gravity: number, radius: number, spin: V3 = [0, 0, 0]): Field {
  return (at, v) => {
    const r = radius + at[1];
    const k = r / radius;
    // (Its true speed: across, its arcs at its own height.)
    const own: V3 = [v[0] * k, v[1], v[2] * k];
    const turned = spun(spin, own, [0, r, 0]);
    return [(-2 * v[1] * v[0]) / r + turned[0] / k, (k * k * (v[0] * v[0] + v[2] * v[2])) / r - gravity / (k * k) + turned[1], (-2 * v[1] * v[2]) / r + turned[2] / k];
  };
}
/** A turning frame's own pull on what moves in it (`spin`, radians a second; `v` its speed in it, `p` where it is from its axis's point): Coriolis's and the centrifugal's. */
export const spun = (spin: V3, v: V3, p: V3): V3 => {
  const c = cross(spin, v);
  const cc = cross(spin, cross(spin, p));
  return [-2 * c[0] - cc[0], -2 * c[1] - cc[1], -2 * c[2] - cc[2]];
};

/**
 * Kept from the planet's middle instead of on the chart, high up (docs/jumper-plan/12 phase 1: from 100 km, mapLevels.ts ORBIT_FROM, where the chart no
 * longer holds a place true): where it is (m, in the land's frame, which turns with the planet), its speed in that frame, its turn (its own frame to the
 * land's), its turning about its own axes.
 */
export type Aloft = { p: V3; v: V3; q: Q; w: V3 };
/** A frame's turn as a quaternion, from its axes (its x, y and z, in the frame it is turned into). */
export function quatOf(x: V3, y: V3, z: V3): Q {
  const t = x[0] + y[1] + z[2];
  if (t > 0) {
    const s = 2 * Math.sqrt(1 + t);
    return unit([s / 4, (y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s]);
  }
  if (x[0] > y[1] && x[0] > z[2]) {
    const s = 2 * Math.sqrt(1 + x[0] - y[1] - z[2]);
    return unit([(y[2] - z[1]) / s, s / 4, (y[0] + x[1]) / s, (z[0] + x[2]) / s]);
  }
  if (y[1] > z[2]) {
    const s = 2 * Math.sqrt(1 + y[1] - x[0] - z[2]);
    return unit([(z[0] - x[2]) / s, (y[0] + x[1]) / s, s / 4, (z[1] + y[2]) / s]);
  }
  const s = 2 * Math.sqrt(1 + z[2] - x[0] - y[1]);
  return unit([(x[1] - y[0]) / s, (z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4]);
}
const conj = (q: Q): Q => [q[0], -q[1], -q[2], -q[3]];
/** From a frame's own ways to the land's (`f`: its right, up and back, land's ways). */
const landWay = (f: readonly V3[], v: V3): V3 => [0, 1, 2].map((i) => f[0]![i]! * v[0] + f[1]![i]! * v[1] + f[2]![i]! * v[2]) as unknown as V3;
const ownWay = (f: readonly V3[], v: V3): V3 => [dot(f[0]!, v), dot(f[1]!, v), dot(f[2]!, v)];
/**
 * It on the chart kept from the planet's middle from now on: where the chart has it (`up`, the way under it; `frame`, the chart's right, up and back there,
 * the land's ways: globe.ts wayTo and frameAt), over a sphere of `radius`.
 */
export function aloftOf(b: Body, up: V3, frame: readonly V3[], radius: number): Aloft {
  const r = radius + b.at[1];
  // (Its speed across the chart in arcs at the radius: as fast truly at its own height.)
  const k = r / radius;
  return { p: [up[0] * r, up[1] * r, up[2] * r], v: landWay(frame, [b.v[0] * k, b.v[1], b.v[2] * k]), q: unit(times(quatOf(frame[0]!, frame[1]!, frame[2]!), b.q)), w: b.w };
}
/** And back on the chart, at its place there (`x`, `z`: globe.ts flatAt; `frame`, the chart's ways there): the rest of it as it was. */
export function chartOf(b: Body, a: Aloft, x: number, z: number, frame: readonly V3[], radius: number): Body {
  const r = Math.hypot(...a.p);
  const k = r / radius;
  const v = ownWay(frame, a.v);
  return { ...b, at: [x, r - radius, z], v: [v[0] / k, v[1], v[2] / k], q: unit(times(conj(quatOf(frame[0]!, frame[1]!, frame[2]!)), a.q)), w: a.w };
}
/** Within so many of its radii of a body, how fast that body goes is counted by its guard (`flownAloft`); beyond, it is taken as still. */
export const MOVING_NEAR = 50;
/**
 * It kept from the planet's middle, `dt` s on (`flown`, in a frame of its own where it is, level as the land would lie under it: `frame`, globe.ts frameAt),
 * nothing under it: its planet's pull as the square of how far it is (`gravity` at `radius`), the land's frame's turning under it (`spin`, in the land's
 * frame), what the air there lets it go (`air`, so high over the sea, `sea`); its radio altimeter reading its height over the sea's sphere (it is
 * kept from coming down on it faster than it could stop: `closingAt`), and over each other body about it (`bodies`, where each is in the same frame,
 * its radius and how fast it goes there, m/s: docs/jumper-plan/12). Carried with a moon (jumperSpace.ts carryOf): its planet's pull so much (`own`, 0 to
 * 1) and the moon's (`pulls`: where each pulling body is, G times its mass). Over a small moon, its ground under it (`shape`: how far it is from its
 * middle along a way from there, rock.ts rockRadius; docs/real-sky-plan/11 phase 3): landed on, its radio altimeter reading its height over it; else none.
 */
export function flownAloft(
  b: Body,
  a: Aloft,
  ask: Readonly<Record<FlightAxis, number>>,
  world: { gravity: number; radius: number; spin: V3; sea?: number; air?: (altitude: number) => number; top?: number; fastest?: number; closes?: number; still?: V3; bodies?: readonly { at: V3; radius: number; v?: V3 }[]; drift?: V3; own?: number; pulls?: readonly { at: V3; mu: number }[]; shape?: (way: V3) => number },
  frame: (up: V3) => readonly V3[],
  dt: number,
  f: Flight = FLIGHT,
): { body: Body; aloft: Aloft } {
  const r = Math.hypot(...a.p);
  const L = frame([a.p[0] / r, a.p[1] / r, a.p[2] / r]);
  const qL = quatOf(L[0]!, L[1]!, L[2]!);
  const y0 = r - world.radius;
  const mu = world.gravity * world.radius * world.radius;
  const field: Field = (at, v) => {
    const p = add(a.p, landWay(L, [at[0], at[1] - y0, at[2]]));
    const d = Math.hypot(...p);
    // (Its world's pull, so much of it as is not a moon's that carries it (`own`), and that moon's: jumperSpace.ts carryOf.)
    let pull = add([0, 0, 0], p, (-mu * (world.own ?? 1)) / (d * d * d));
    for (const o of world.pulls ?? []) {
      const off = add(p, o.at, -1);
      const e = Math.hypot(...off);
      if (e > 0) pull = add(pull, off, -o.mu / (e * e * e));
    }
    return ownWay(L, add(pull, spun(world.spin, landWay(L, v), p)));
  };
  const local: Body = { ...b, at: [0, y0, 0], v: ownWay(L, a.v), q: unit(times(conj(qL), a.q)), w: a.w, asleep: false, touching: false };
  const sea = world.sea ?? 0;
  const bodies = (world.bodies ?? []).map((o) => {
    const off = add(a.p, o.at, -1);
    const d = Math.hypot(...off);
    const out: V3 = [off[0] / d, off[1] / d, off[2] / d];
    // (How fast it closes counted only near it: farther, every body going round with the game's sky (sixty times its world's own day) is swept by at
    // up to some light-speeds, and the guard would brake for it for ever.)
    return { way: ownWay(L, out), height: d - o.radius - STANDS, goes: o.v && d - o.radius < MOVING_NEAR * o.radius ? dot(o.v, out) : 0 };
  });
  // (Its ground so far aside, as high as it is in its own frame: over its radius, as it stands from its middle there.)
  const shape = world.shape;
  const ground = shape
    ? (x: number, z: number) => {
        const g = shape(landWay(L, [x, r, z]));
        return Math.sqrt(Math.max(0, g * g - x * x - z * z)) - world.radius;
      }
    : null;
  const next = flown(
    local,
    ask,
    { gravity: world.gravity, ground: ground ?? (() => -1e15), radio: ground ?? (() => sea), ...(world.sea !== undefined ? { sea: world.sea } : {}), ...(world.air ? { air: world.air } : {}), ...(world.top !== undefined ? { top: world.top } : {}), ...(world.fastest !== undefined ? { fastest: world.fastest } : {}), ...(world.closes !== undefined ? { closes: world.closes } : {}), ...(world.drift ? { drift: ownWay(L, world.drift) } : {}), ...(world.still ? { still: ownWay(L, world.still) } : {}), bodies, field },
    dt,
    f,
  );
  return { body: next, aloft: { p: add(a.p, landWay(L, [next.at[0], next.at[1] - y0, next.at[2]])), v: landWay(L, next.v), q: unit(times(qL, next.q)), w: next.w } };
}
/**
 * Its orbit as Kepler has it, round a planet of `gravity` at its `radius` (`p` from its middle, m; `v` as the stars see it, m/s): how high it goes and how
 * low over that radius, m (its apoapsis none, falling off for good), for its HUD.
 */
export function apsesOf(p: V3, v: V3, gravity: number, radius: number): { apo: number; peri: number } {
  const mu = gravity * radius * radius;
  const r = Math.hypot(...p);
  const energy = dot(v, v) / 2 - mu / r;
  const h = Math.hypot(...cross(p, v));
  const e = Math.sqrt(Math.max(0, 1 + (2 * energy * h * h) / (mu * mu)));
  if (energy >= 0) return { apo: Infinity, peri: (h * h) / mu / (1 + e) - radius };
  const axis = -mu / (2 * energy);
  return { apo: axis * (1 + e) - radius, peri: axis * (1 - e) - radius };
}

/** It where the chart has moved it (globe.ts `recentre`'s carry: its new place, a heading from x towards z turned by `turn`): nothing of it on the planet moves. */
export function carried(b: Body, x: number, z: number, turn: number): Body {
  const q = roundUp(-turn);
  const r = matrixOf(q);
  return { ...b, at: [x, b.at[1], z], q: unit(times(q, b.q)), v: outOf(r, b.v) };
}
/**
 * Inside it, its frame is one's own (the owner, 2026-12-14: "the character doesn't follow the seat properly depending on the jumper's orientation (when
 * inside a ship, it should become your new "inertial reference")"): what is posed in it as if it stood level, round as it is (`level`: its yaw alone), turned
 * with it as it is tilted, about its frame's foot (`at`, in the space it is posed in). The turn (column by column) and the place it is turned about.
 */
export function tiltOf(p: Parked): { turn: number[]; at: V3 } {
  const r = turnOf(p);
  const y = turnOf({ at: p.at, yaw: p.yaw });
  // (Its whole turn after its yaw's undoing: r times y's transpose.)
  const turn = Array.from({ length: 9 }, (_, k) => {
    const [col, row] = [Math.floor(k / 3), k % 3];
    return [0, 1, 2].reduce((s, j) => s + r[j * 3 + row]! * y[j * 3 + col]!, 0);
  });
  return { turn, at: p.at };
}
/** A place posed as if it stood level, where it is with its tilt (`by`: the shift from the chart to the space it is posed in). */
export function tilted(t: { turn: number[]; at: V3 }, q: V3, by: { x: number; z: number } = { x: 0, z: 0 }): V3 {
  const d: V3 = [q[0] - t.at[0] - by.x, q[1] - t.at[1], q[2] - t.at[2] - by.z];
  const o = outOf(t.turn, d);
  return [o[0] + t.at[0] + by.x, o[1] + t.at[1], o[2] + t.at[2] + by.z];
}
/** A way posed as if it stood level, turned with its tilt. */
export const tiltedWay = (t: { turn: number[] }, v: V3): V3 => outOf(t.turn, v);
/** An eye posed as if the jumper stood level, where it is with its tilt: its place, its way and its roll (jumperFly.ts tiltOf, eyeTurn). */
export function tiltedEye<E extends { x: number; y: number; z: number; yaw: number; pitch: number; roll?: number }>(t: ReturnType<typeof tiltOf>, e: E): E & { roll: number } {
  const [sy, cy, sp, cp, sr, cr] = [Math.sin(e.yaw), Math.cos(e.yaw), Math.sin(e.pitch), Math.cos(e.pitch), Math.sin(e.roll ?? 0), Math.cos(e.roll ?? 0)];
  const ahead: V3 = [-sy * cp, -sp, -cy * cp];
  const right0: V3 = [cy, 0, -sy];
  const up0: V3 = [-sy * sp, cp, -cy * sp];
  const right: V3 = [right0[0] * cr - up0[0] * sr, right0[1] * cr - up0[1] * sr, right0[2] * cr - up0[2] * sr];
  const [x, y, z] = tilted(t, [e.x, e.y, e.z]);
  return { ...e, x, y, z, ...eyeTurn(tiltedWay(t, ahead), tiltedWay(t, right)) };
}
/** `q` eased towards `to` by `k` (0 none, 1 all of the way), the short way round. */
export function slerped(q: Q, to: Q, k: number): Q {
  let d = q[0] * to[0] + q[1] * to[1] + q[2] * to[2] + q[3] * to[3];
  const b: Q = d < 0 ? [-to[0], -to[1], -to[2], -to[3]] : to;
  d = Math.abs(d);
  if (d > 0.9995) return unit([q[0] + (b[0] - q[0]) * k, q[1] + (b[1] - q[1]) * k, q[2] + (b[2] - q[2]) * k, q[3] + (b[3] - q[3]) * k]);
  const a = Math.acos(Math.min(1, d));
  const [s0, s1] = [Math.sin((1 - k) * a) / Math.sin(a), Math.sin(k * a) / Math.sin(a)];
  return unit([q[0] * s0 + b[0] * s1, q[1] * s0 + b[1] * s1, q[2] * s0 + b[2] * s1, q[3] * s0 + b[3] * s1]);
}
/**
 * A view that follows the jumper as it turns and is pushed (the owner, 2026-12-14: "Make the camera chase the jumper in external view, following its roll,
 * yaw, pitch etc, add in some dampening and inertia to the camera to it "lags" behind the jumper a tiny bit to make it cinematic"; "make first person
 * cockpit camera view have some inertia too, bey very faint to get feedback on what the jumper is doing"; then "add much more dampening and limit a bit
 * more the range the camera can lag behind", "For the internal camera, make it ease-in&out, it's too sharp right now and not subtle enough"): its turn
 * and its place each on a spring damped just enough not to overshoot, so that it eases in and out, settling in some `time` s; never more than `most`
 * degrees behind the jumper's turn; its place pushed against the jumper's speeding up (`shove`: m for each m/s², at most `reach` m). `chase`: from
 * outside; `cockpit`: from the seat. Both as much as the player's comfort allows (0 to 1: 0 rigid).
 */
export const FOLLOWS = {
  chase: { behind: [0.2, 0.2, 0.35], most: [6, 6, 10], time: 0.5, shove: [0.07, 0.04, 0.04], reach: [3, 1.5, 1.5] },
  cockpit: { behind: [0.03, 0.03, 0.03], most: [1.2, 1.2, 1.2], time: 0.35, shove: [0.0012, 0.0012, 0.0012], reach: [0.03, 0.03, 0.03] },
} as const;
/**
 * How a view follows, along the jumper's own axes (its pitch, its yaw, its roll; its sides, its up, its nose): so many s behind its turning (`behind`), never
 * more than `most` degrees; eased in some `time` s; its shove, m per m/s², at most `reach` m. Outside, its roll and its sideways shove more than the rest (the
 * owner: "Make the camera roll lag a bit more behind the jumper, and the left/right translation too (augment its max a bit)").
 */
export type FollowHow = { behind: readonly number[]; most: readonly number[]; time: number; shove: readonly number[]; reach: readonly number[] };
/** A following view: where it looks (`q`), how far it is turned back from the jumper and pushed (both in its own frame), each eased; its push on the chart (`shove`). */
export type Follow = { q: Q; lag: V3; lagV: V3; push: V3; pushV: V3; shove: V3 };
/** A turn of a way times its angle (radians). */
function turnOfWay(v: V3): Q {
  const a = Math.hypot(...v);
  if (a < 1e-12) return [1, 0, 0, 0];
  const s = Math.sin(a / 2) / a;
  return [Math.cos(a / 2), v[0] * s, v[1] * s, v[2] * s];
}
/** `x` eased towards `to` on a spring damped just enough (no overshoot), `wn` its pace, its speed `v`, `h` s on. */
const sprung = (x: V3, v: V3, to: V3, wn: number, h: number): [V3, V3] => {
  const nv: V3 = [v[0] + (wn * wn * (to[0] - x[0]) - 2 * wn * v[0]) * h, v[1] + (wn * wn * (to[1] - x[1]) - 2 * wn * v[1]) * h, v[2] + (wn * wn * (to[2] - x[2]) - 2 * wn * v[2]) * h];
  return [[x[0] + nv[0] * h, x[1] + nv[1] * h, x[2] + nv[2] * h], nv];
};
/**
 * The view's turn and its shove now, `dt` s on: the jumper's turn (and so much more: `by`, in its own frame), turned back as it was some moment ago as it
 * turns (its turning times `behind`, softly no more than `most`), pushed against its speeding up; both eased in and out.
 */
export function followed(was: Follow | null, b: Body, by: Q, gravity: number, dt: number, how: FollowHow, comfort: number): Follow {
  const c = Math.min(1, Math.max(0, comfort));
  const still: V3 = [0, 0, 0];
  if (!was || c <= 0 || how.time <= 0) return { q: times(b.q, by), lag: still, lagV: still, push: still, pushV: still, shove: still };
  const r = matrixOf(b.q);
  // (Turned back by its turning, in its own frame, each way softly no more than its most.)
  const soft = (v: number, most: number) => (most > 0 ? most * Math.tanh(v / most) : 0);
  const lagTo = [0, 1, 2].map((i) => soft(-b.w[i]! * how.behind[i]! * c, (how.most[i]! * c * Math.PI) / 180)) as unknown as V3;
  // (Its speeding up, in its own frame: what it feels, gravity met, less the 1 g of that; against it, each way so far at most.)
  const felt = into(r, b.felt ?? [0, gravity, 0]);
  const up = into(r, [0, gravity, 0]);
  const pushTo = [0, 1, 2].map((i) => {
    const most = how.reach[i]! * c;
    return Math.max(-most, Math.min(most, -(felt[i]! - up[i]!) * how.shove[i]! * c));
  }) as unknown as V3;
  const wn = 2 / (how.time * c);
  let { lag, lagV, push, pushV } = was;
  const steps = Math.min(8, Math.max(1, Math.ceil(dt / (1 / 120))));
  for (let i = 0; i < steps; i++) {
    [lag, lagV] = sprung(lag, lagV, lagTo, wn, dt / steps);
    [push, pushV] = sprung(push, pushV, pushTo, wn, dt / steps);
  }
  return { q: times(times(b.q, turnOfWay(lag)), by), lag, lagV, push, pushV, shove: outOf(r, push) };
}
/**
 * The view from outside back behind it by itself as it goes ahead (the owner, 2026-12-14: "Make the external camera auto-recenter when the jumper moves
 * forward"): once it has not been moved round for `after` s, its turn round the jumper eased back to none and its pitch to `pitch`, the faster it goes the
 * sooner (fully at `fast` m/s ahead: some half a second).
 */
export const ORBIT_BACK = { pitch: 0.06, after: 1, ease: 0.6, fast: 10, pace: 2 } as const;
export function orbitBack(o: { yaw: number; pitch: number }, ahead: number, idle: number, dt: number): { yaw: number; pitch: number } {
  if (ahead <= 0.5 || idle < ORBIT_BACK.after) return o;
  // (Setting off gently: its pace growing over `ease` s once it may.)
  const u = Math.min(1, (idle - ORBIT_BACK.after) / ORBIT_BACK.ease);
  const k = 1 - Math.exp(-dt * ORBIT_BACK.pace * Math.min(1, ahead / ORBIT_BACK.fast) * u * u * (3 - 2 * u));
  const yaw = Math.atan2(Math.sin(o.yaw), Math.cos(o.yaw));
  return { yaw: yaw * (1 - k), pitch: o.pitch + (ORBIT_BACK.pitch - o.pitch) * k };
}
/** Turned so far round its own up (`yaw`), then its nose down so far (`pitch`): where a view round the jumper looks, in its frame. */
export const roundAndDown = (yaw: number, pitch: number): Q => times(roundUp(yaw), [Math.cos(pitch / 2), Math.sin(pitch / 2), 0, 0]);
/** A turn's own ways on the chart: its port (+x), up, nose (+z). */
export function waysIn(q: Q): { port: V3; up: V3; nose: V3 } {
  const r = matrixOf(q);
  return { port: [r[0]!, r[1]!, r[2]!], up: [r[3]!, r[4]!, r[5]!], nose: [r[6]!, r[7]!, r[8]!] };
}
/** A character's bones (glPerson.ts SKIN_GLSL: three rows of an affine matrix each, in the space it is posed in) turned so with it. */
export function tiltedSkin(t: { turn: number[]; at: V3 }, skin: Float32Array, by: { x: number; z: number }): Float32Array {
  const out = new Float32Array(skin.length);
  const pivot: V3 = [t.at[0] + by.x, t.at[1], t.at[2] + by.z];
  for (let b = 0; b + 12 <= skin.length; b += 12) {
    for (let i = 0; i < 3; i++) {
      // (Row i of the turn times the bone's three rows; its place turned about the pivot.)
      const [a0, a1, a2] = [t.turn[i]!, t.turn[3 + i]!, t.turn[6 + i]!];
      for (let k = 0; k < 4; k++) out[b + i * 4 + k] = a0 * skin[b + k]! + a1 * skin[b + 4 + k]! + a2 * skin[b + 8 + k]!;
      out[b + i * 4 + 3]! += pivot[i]! - (a0 * pivot[0] + a1 * pivot[1] + a2 * pivot[2]);
    }
  }
  return out;
}
/** How high its belly is over the ground under its middle, m (0 resting). */
export function heightOver(b: Body, ground: World['ground']): number {
  const r = matrixOf(b.q);
  return Math.min(...FEET.map((foot) => {
    const p = add(b.at, outOf(r, foot));
    return p[1] - ground(p[0], p[2]);
  }));
}
/** Its nose's way and its up on the chart: as the view from its pilot's seat is turned. */
export function waysOf(b: Body): { ahead: V3; up: V3; right: V3 } {
  const r = turnOf(parkedOf(b));
  return { ahead: [r[6]!, r[7]!, r[8]!], up: [r[3]!, r[4]!, r[5]!], right: [-r[0]!, -r[1]!, -r[2]!] };
}
/** A view's turn (glTrial.ts's eye: its yaw, its pitch, positive looking down, its roll to its right) looking along `ahead`, `right` its right. */
export function eyeTurn(ahead: V3, right: V3): { yaw: number; pitch: number; roll: number } {
  const pitch = Math.asin(Math.max(-1, Math.min(1, -ahead[1])));
  const yaw = Math.atan2(-ahead[0], -ahead[2]);
  const [sa, ca, s, c] = [Math.sin(yaw), Math.cos(yaw), Math.sin(pitch), Math.cos(pitch)];
  const right0: V3 = [ca, 0, -sa];
  const up0: V3 = [-sa * s, c, -ca * s];
  return { yaw, pitch, roll: Math.atan2(-dot(right, up0), dot(right, right0)) };
}
