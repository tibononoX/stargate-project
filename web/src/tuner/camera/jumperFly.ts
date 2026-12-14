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
import type { FlightAxis } from './binds.ts';

type V3 = readonly [number, number, number];
/** A turn as a quaternion (w, x, y, z). */
type Q = readonly [number, number, number, number];

/**
 * Its numbers (Options > Debug > The jumper's flight, "Save as new defaults": the owner, "I'll need to try and fine tune so you can build me a menu to edit
 * those and save them as new defaults"): its mass, kg; with its pods in, how fast it goes each way, m/s, and turns about each axis, degrees a second; how
 * soon it reaches a speed asked, and a turning, s; how long its power takes to come up, s. `high`: its speeds grow with its height over the land under it (the
 * owner: "The jumper is smart, so its speed adapts to how close it is to the ground (radioaltimeter measured), current speeds are good when close to the
 * ground but as soon as you get above 6/7 meters it needs to start scaling up progressively"): from so high, m, all of them once more every so many metres
 * higher, to so many times at most (`speedsAt`).
 */
export const FLIGHT_DEFAULTS = saved({ mass: 10000, closed: { up: 3, down: 2, forward: 12, back: 4, side: 3, yaw: 30, pitch: 20, roll: 40 }, high: { from: 6.5, per: 20, most: 6 }, reach: 1.5, turnReach: 0.8, powerUp: 1.5 }, kept);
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
  /**
   * What it felt over the last beat, on the chart, m/s²: all that pushed it but gravity (its drive, the ground), as one in it feels it (1 g up at rest);
   * of that its drive's alone. For its HUD (jumperHud.ts).
   */
  felt?: V3;
  drove?: V3;
};
/** Where it is in the world: its gravity, m/s²; the land's height on the chart; what its radio altimeter meets there (the sea's top over it; the land's unless given). */
export type World = { gravity: number; ground: (x: number, z: number) => number; radio?: (x: number, z: number) => number };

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
export const bodyAt = (p: Parked): Body => ({ at: [p.at[0], p.at[1] + STANDS, p.at[2]], v: [0, 0, 0], q: roundUp(p.yaw), w: [0, 0, 0], on: false, drive: 0, asleep: true, touching: true });
/** Where it stands, as the ship is drawn and met (glShip.ts Parked): its frame's foot so far under its middle along its own up; its nose's way round. */
export function parkedOf(b: Body): Parked {
  const m = matrixOf(b.q);
  const at = add(b.at, [m[3]!, m[4]!, m[5]!], -STANDS);
  return { at, yaw: Math.atan2(m[6]!, m[8]!), m };
}

/** How much a point of its belly is pressed into the ground for its weight on six, m: what the ground's springs are made by. */
const SINKS = 0.01;
const FRICTION = 0.8;
/** Its turns worked out so often, s. */
const STEP = 1 / 240;
/** How soon its flight computer goes for what is asked, before its limits, s. */
const FIRM = 0.25;

/** How many times its speeds near the ground it goes so high over the land under it (its radio altimeter's), m: 1 up to `high.from`, then growing. */
export const speedsAt = (height: number, f: Flight = FLIGHT): number => Math.min(Math.max(1, f.high.most), 1 + Math.max(0, height - f.high.from) / Math.max(0.1, f.high.per));
/** Its ways' and turns' limits now (its pods in: the only way yet), so high over the land, m/s and radians a second: its ways' grown with its height. */
function limits(f: Flight, height: number) {
  const c = f.closed;
  const rad = Math.PI / 180;
  const k = speedsAt(height, f);
  return { up: c.up * k, down: c.down * k, forward: c.forward * k, back: c.back * k, side: c.side * k, yaw: c.yaw * rad, pitch: c.pitch * rad, roll: c.roll * rad };
}

/**
 * Its power on or off (its key or button: binds.ts `power`): on, it comes up over `powerUp` s and takes hold where it is (at rest, it stays asleep till it is
 * asked up: nothing of it moves); off, at once, anywhere.
 */
export const powered = (b: Body, on: boolean): Body => ({ ...b, on, drive: on ? b.drive : 0 });

/** It, `dt` s on, asked so much of each way and turn (-1 to 1; binds.ts `flightOf`), where it is in the world. */
export function flown(b: Body, ask: Readonly<Record<FlightAxis, number>>, world: World, dt: number, f: Flight = FLIGHT): Body {
  const drive = b.on ? Math.min(1, b.drive + dt / Math.max(0.05, f.powerUp)) : 0;
  if (b.asleep && !(b.on && ask.lift > 0.02)) return drive === b.drive ? b : { ...b, drive };
  const lim = limits(f, Math.max(0, heightOver(b, world.radio ?? world.ground)));
  const m = Math.max(100, f.mass);
  const g = world.gravity;
  const k = (m * g) / FEET.length / SINKS;
  const c = 2 * 0.7 * Math.sqrt(k * (m / FEET.length));
  const inertia: V3 = [(m / 12) * (BOX[1] ** 2 + BOX[2] ** 2), (m / 12) * (BOX[0] ** 2 + BOX[2] ** 2), (m / 12) * (BOX[0] ** 2 + BOX[1] ** 2)];
  let { at, v, q, w } = b;
  let touching = false;
  let felt: V3 = [0, 0, 0];
  let drove: V3 = [0, 0, 0];
  const n = Math.min(40, Math.max(1, Math.ceil(dt / STEP)));
  const h = dt / n;
  for (let i = 0; i < n; i++) {
    const r = matrixOf(q);
    // (The ground under each of its belly's points: pressed into it, a spring and its damping; along it, friction, no more than so much of its weight.)
    let force: V3 = [0, -m * g, 0];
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
      const own = into(r, v);
      const want: V3 = [-ask.strafe * lim.side, ask.lift >= 0 ? ask.lift * lim.up : ask.lift * lim.down, ask.throttle >= 0 ? ask.throttle * lim.forward : ask.throttle * lim.back];
      // (As strong as the limit or the speed it has to undo: coming down from high, it brakes as fast as its limit falls near the ground.)
      const most: V3 = [Math.max(lim.side, Math.abs(own[0])) / f.reach, Math.max(ask.lift >= 0 ? lim.up : lim.down, Math.abs(own[1])) / f.reach, Math.max(ask.throttle >= 0 ? lim.forward : lim.back, Math.abs(own[2])) / f.reach];
      const a = [0, 1, 2].map((j) => Math.max(-most[j]!, Math.min(most[j]!, (want[j]! - own[j]!) / FIRM))) as unknown as V3;
      const push = add(outOf(r, a), [0, g, 0]);
      force = add(force, push, m * drive);
      drove = add(drove, push, (drive * h) / dt);
      const turn: V3 = [-ask.pitch * lim.pitch, -ask.yaw * lim.yaw, ask.roll * lim.roll];
      const fast: V3 = [lim.pitch / f.turnReach, lim.yaw / f.turnReach, lim.roll / f.turnReach];
      spin = [0, 1, 2].map((j) => drive * Math.max(-fast[j]!, Math.min(fast[j]!, (turn[j]! - w[j]!) / FIRM))) as unknown as V3;
    }
    // (Its turning, about its own axes: the ground's push and its drive's; its own as it turns, a box's.)
    const t = into(r, torque);
    const iw: V3 = [inertia[0] * w[0], inertia[1] * w[1], inertia[2] * w[2]];
    const gyro = cross(w, iw);
    w = [0, 1, 2].map((j) => w[j]! + ((t[j]! - gyro[j]!) / inertia[j]! + spin[j]!) * h) as unknown as V3;
    felt = add(felt, add(force, [0, m * g, 0]), h / dt / m);
    v = add(v, force, h / m);
    at = add(at, v, h);
    q = unit(add4(q, times(q, [0, w[0], w[1], w[2]]), h / 2));
  }
  // (At rest on the ground and asked nothing: asleep, its speed none.)
  const still = touching && Math.hypot(...v) < 0.05 && Math.hypot(...w) < 0.02 && !(drive > 0 && ask.lift > 0.02);
  return { at, v: still ? [0, 0, 0] : v, q, w: still ? [0, 0, 0] : w, on: b.on, drive, asleep: still && !b.on ? true : still && b.asleep, touching, felt, drove };
}
const add4 = (a: Q, b: Q, k: number): Q => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k, a[3] + b[3] * k];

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
