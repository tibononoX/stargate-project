// How the experimental character moves (docs/CHARACTER_PLAN.md): walking and running over the ground in front of the
// gate (lib/character/ground.ts), up and down the platform's or the ramp's steps, off their edges, into the open gate. Screen directions: right is right, up
// is away from the viewer. Pure: what the player asks and the time gone by make the next state.
import { OPENING, RADIUS, RING_FRONT, STEP, THROUGH, atSteps, backAt, onScreen, sidesAt, standAt, surfaceAt, topOf, type Ground, type Place } from './ground.ts';

/** What the player asks: a way to go (x to the right, z towards the viewer; 1 long at most, shorter for slower). */
export type Input = { x: number; z: number; run: boolean };
export const STILL: Input = { x: 0, z: 0, run: false };

export type Mover = Place & {
  vx: number;
  vy: number;
  vz: number;
  /** Which way he faces, radians: 0 towards the viewer, a quarter turn to the screen's right. */
  facing: number;
  grounded: boolean;
  /** How hard he last came down, m/s (his knees take it). */
  landed: number;
};

/** His speeds, m/s: a brisk walk, a run. */
export const WALK = 1.7;
export const RUN = 5;
/** How fast he gets there, stops, and turns back, m/s²; in the air he hardly steers. */
const START = 11;
const STOP = 17;
const BACK = 28;
const AIR = 3;
/** How much slower he takes steps, going up or down them, walking and running. */
const ON_STEPS = { walk: 0.58, run: 0.42 };
/** How fast he turns, radians a second, and how soon he gets to it, a second. */
const TURN = 11;
const TURN_EASE = 13;
/** How fast a wall he drops beside pushes him clear of it, and a gate that shuts pushes him out of it, m/s. */
const PUSH = 2;
/** Earth's gravity, m/s². */
export const G = 9.81;
/** The longest step of time worked out at once, s. */
const TICK = 1 / 90;

export const turnTo = (from: number, to: number) => Math.atan2(Math.sin(to - from), Math.cos(to - from));

/** Him standing at a place, facing the way said. */
export function standing(at: Place, facing = 0): Mover {
  return { ...at, vx: 0, vy: 0, vz: 0, facing, grounded: true, landed: 0 };
}

/** Him where he can stand once the ground has changed (another screen size, another world): he stays if he can, and goes on if he is in the gate. */
export function settled(m: Mover, g: Ground): Mover {
  if (m.z < RING_FRONT) return m;
  const at = standAt(g, m.x, m.z);
  return Math.abs(at.x - m.x) < 1e-6 && Math.abs(at.z - m.z) < 1e-6 && Math.abs(at.y - m.y) < 1e-6 ? m : { ...m, ...at, vx: 0, vy: 0, vz: 0, grounded: true };
}

/** Kept out of what is too high to step on: pushed back the shortest way, `most` m at most. */
function clearOf(g: Ground, x: number, z: number, y: number, most: number): { x: number; z: number } {
  for (const s of g.blocks) {
    const nx = Math.min(s.x1, Math.max(s.x0, x));
    const nz = Math.min(s.z1, Math.max(s.z0, z));
    if (topOf(s, nz) <= y + STEP) continue;
    const dx = x - nx;
    const dz = z - nz;
    const off = Math.hypot(dx, dz);
    if (off >= RADIUS) continue;
    if (off > 1e-6) {
      const push = Math.min(most, RADIUS - off);
      x += (dx / off) * push;
      z += (dz / off) * push;
      continue;
    }
    // Inside it: out by the nearest side (never behind the gate).
    const ways = [
      { d: x - s.x0 + RADIUS, x: -1, z: 0 },
      { d: s.x1 - x + RADIUS, x: 1, z: 0 },
      { d: s.z1 - z + RADIUS, x: 0, z: 1 },
    ].sort((a, b) => a.d - b.d)[0]!;
    const push = Math.min(most, ways.d);
    x += ways.x * push;
    z += ways.z * push;
  }
  return { x, z };
}

function tick(m: Mover, input: Input, g: Ground, dt: number, gravity: number, open: boolean): Mover {
  const asked = Math.min(1, Math.hypot(input.x, input.z));
  const steep = asked > 0 && atSteps(g, m.x, m.z, input.z) ? Math.abs(input.z) / Math.hypot(input.x, input.z) : 0;
  const top = (input.run ? RUN : WALK) * (1 - (1 - (input.run ? ON_STEPS.run : ON_STEPS.walk)) * steep);
  const way = asked > 0 ? { x: input.x / Math.hypot(input.x, input.z), z: input.z / Math.hypot(input.x, input.z) } : { x: 0, z: 0 };
  const want = { x: way.x * asked * top, z: way.z * asked * top };
  // Towards what is asked, as fast as his legs can.
  const ax = want.x - m.vx;
  const az = want.z - m.vz;
  const gap = Math.hypot(ax, az);
  const along = want.x * m.vx + want.z * m.vz;
  const legs = asked === 0 ? STOP : along < -0.01 ? BACK : START;
  const most = (m.grounded ? legs : asked > 0 ? AIR : 0) * dt;
  const k = gap > most ? most / gap : 1;
  let vx = m.vx + ax * k;
  let vz = m.vz + az * k;

  const free = { x: m.x + vx * dt, z: m.z + vz * dt };
  // A wall stops him at once as he walks; one he drops beside pushes him clear of it as he falls.
  let at = clearOf(g, free.x, free.z, m.y, m.grounded ? Infinity : PUSH * dt);
  if (open && (m.z < RING_FRONT - 0.01 || Math.abs(at.x) <= OPENING)) {
    // Into the event horizon, between the ring's sides.
    at.z = Math.max(at.z, THROUGH);
    if (at.z < RING_FRONT) at.x = Math.min(OPENING, Math.max(-OPENING, at.x));
  } else at.z = Math.max(at.z, Math.min(backAt(g, at.x, m.y), m.z + PUSH * dt));
  const [left, right] = sidesAt(g, at.z);
  at.x = Math.min(right, Math.max(left, at.x));

  let { y, vy, grounded, landed } = m;
  landed = Math.max(0, landed - 12 * dt);
  let under = surfaceAt(g, at.x, at.z, y + STEP);
  // He doesn't step off an edge down to where the screen no longer shows (a low window): he could not get back up.
  if (grounded && under < y - STEP && !onScreen(g, { ...at, y: under })) {
    at = { x: m.x, z: m.z };
    under = surfaceAt(g, at.x, at.z, y + STEP);
  }
  if (grounded) {
    if (under >= y - STEP) y = under;
    else grounded = false;
  }
  if (!grounded) {
    vy -= gravity * G * dt;
    y += vy * dt;
    const floor = surfaceAt(g, at.x, at.z, m.y + 0.02);
    if (y <= floor) {
      y = floor;
      landed = -vy;
      vy = 0;
      grounded = true;
    }
  }
  // The bottom of the screen stops him, as a wall would (in the air he is held where he was).
  if (!onScreen(g, { ...at, y }) && at.z > m.z) {
    const x = at.x;
    at = { x, z: m.z };
    if (grounded) y = surfaceAt(g, at.x, at.z, y + STEP);
    if (!onScreen(g, { ...at, y }) && grounded) ({ x: at.x, y, z: at.z } = standAt(g, at.x, at.z));
  }

  // What stopped him takes his speed that way: he doesn't walk on the spot.
  if (Math.abs(at.x - m.x) < Math.abs(vx * dt) * 0.98) vx = (at.x - m.x) / dt;
  if (Math.abs(at.z - m.z) < Math.abs(vz * dt) * 0.98) vz = (at.z - m.z) / dt;
  const speed = Math.hypot(vx, vz);
  if (asked === 0 && speed < 0.02) vx = vz = 0;

  // He faces the way he is asked to go.
  let facing = m.facing;
  if (asked > 0) {
    const turn = turnTo(facing, Math.atan2(way.x, way.z));
    facing += Math.sign(turn) * Math.min(Math.abs(turn) * (1 - Math.exp(-TURN_EASE * dt)), (grounded ? TURN : TURN / 2) * dt);
    facing = turnTo(0, facing);
  }
  return { x: at.x, y, z: at.z, vx, vy, vz, facing, grounded, landed };
}

/** Him `seconds` later, asked `input` meanwhile; `gravity`: the planet's, in Earth's; `open`: the gate lets him through. */
export function moved(m: Mover, input: Input, g: Ground, seconds: number, gravity = 1, open = false): Mover {
  const n = Math.max(1, Math.ceil(seconds / TICK));
  for (let i = 0; i < n; i++) m = tick(m, input, g, seconds / n, gravity, open);
  return m;
}
