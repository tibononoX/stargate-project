// How the experimental character moves (docs/CHARACTER_PLAN.md): walking, running and sprinting over the ground in front of the
// gate (lib/character/ground.ts), up and down the platform's or the ramp's steps, off their edges, into the open gate;
// jumping (higher the longer it is held, and the lighter the planet) and crouching. Screen directions: right is right, up
// is away from the viewer. Pure: what the player asks and the time gone by make the next state.
import type { Pace } from '@stargate/shared';
import { OPENING, RADIUS, RING_BACK, RING_FRONT, RING_SIDE, STEP, THROUGH, atSteps, farAt, isBehind, onScreen, sidesAt, standAt, surfaceAt, topOf, type Ground, type Place } from './ground.ts';

/** What the player asks: a way to go (x to the right, z towards the viewer; 1 long at most, shorter for slower); how fast; what is held down. */
export type Input = { x: number; z: number; pace: Pace; jump: boolean; crouch: boolean };
export const STILL: Input = { x: 0, z: 0, pace: 'run', jump: false, crouch: false };

export type Mover = Place & {
  vx: number;
  vy: number;
  vz: number;
  /** Which way he faces, radians: 0 towards the viewer, a quarter turn to the screen's right. */
  facing: number;
  grounded: boolean;
  /** How hard he last came down, m/s (his knees take it). */
  landed: number;
  crouched: boolean;
  /** Going up from a jump still held; the jump held last time; how long a press still counts, and how long he has been off the ground, s. */
  leap: boolean;
  held: boolean;
  wish: number;
  off: number;
};

/**
 * How he moves, the player's feel of him: a slider each on the development page web/character.html (src/tuner/
 * CharacterTuner.tsx), which changes `MOVES` live; the game's are these.
 * `walk`, `run`, `sprint`, `crouch`: his speeds, m/s. `start`, `stop`, `back`: how fast he gets there, stops, and turns back, m/s²;
 * in the air he steers less, `air`. `stepsWalk`, `stepsRun`, `stepsSprint`: the share of his speed he takes steps at, up or down them.
 * `turn`: how fast he turns, radians a second. `jump`: he leaves the ground at this speed, m/s: 1.1 m up on Earth, just enough for a
 * platform; 2.75 m where he weighs 0.4 of it. `cut`: a jump let go on the way up is cut short, gravity pulling this many times as hard.
 */
export const MOVES_DEFAULTS = { walk: 1.7, run: 3.8, sprint: 6.2, crouch: 0.95, start: 11, stop: 17, back: 28, stepsWalk: 0.58, stepsRun: 0.5, stepsSprint: 0.4, turn: 11, jump: 4.65, cut: 2.4, air: 6.5 };
export type Moves = typeof MOVES_DEFAULTS;
export const MOVES: Moves = { ...MOVES_DEFAULTS };
export const { walk: WALK, run: RUN, sprint: SPRINT, jump: JUMP } = MOVES_DEFAULTS;
const ON_STEPS = { walk: 'stepsWalk', run: 'stepsRun', sprint: 'stepsSprint' } as const;
/** A jump pressed this long before he lands, or this long after he left an edge, still counts, s. */
const EARLY = 0.12;
const LATE = 0.09;
/** How soon he turns as fast as he does, a second. */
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
  return { ...at, vx: 0, vy: 0, vz: 0, facing, grounded: true, landed: 0, crouched: false, leap: false, held: false, wish: 0, off: 0 };
}

/** Him where he can stand once the ground has changed (another screen size, another world): he stays if he can, and goes on if he is in the gate. */
export function settled(m: Mover, g: Ground): Mover {
  if (m.z < RING_FRONT) {
    if (!isBehind(m)) return m;
    // Behind it: he stays there if this screen shows him there, and a way back.
    const [left, right] = sidesAt(g, m.z);
    if (g.round && m.x >= left && m.x <= right && m.z >= farAt(g, m.x, m.y) - 0.01) return m;
  }
  const at = standAt(g, m.x, m.z);
  return Math.abs(at.x - m.x) < 1e-6 && Math.abs(at.z - m.z) < 1e-6 && Math.abs(at.y - m.y) < 1e-6 ? m : { ...m, ...at, vx: 0, vy: 0, vz: 0, grounded: true };
}

/** Kept out of what is too high to step on: pushed back the shortest way; in the air (`from`: where he was), never further into it, and out of it gently, `most` m at a time. */
function clearOf(g: Ground, x: number, z: number, y: number, from: Place | null, most: number): { x: number; z: number } {
  for (const s of g.blocks) {
    const nx = Math.min(s.x1, Math.max(s.x0, x));
    const nz = Math.min(s.z1, Math.max(s.z0, z));
    if (topOf(s, nz) <= y + STEP) continue;
    const dx = x - nx;
    const dz = z - nz;
    const off = Math.hypot(dx, dz);
    // (Off its edge, he starts inside its reach.)
    const was = from ? Math.hypot(from.x - Math.min(s.x1, Math.max(s.x0, from.x)), from.z - Math.min(s.z1, Math.max(s.z0, from.z))) : RADIUS;
    const clear = Math.min(RADIUS, was + most);
    if (off >= clear) continue;
    if (off > 1e-6) {
      x += (dx / off) * (clear - off);
      z += (dz / off) * (clear - off);
      continue;
    }
    // Inside it: out by the nearest side (never behind the gate).
    const ways = [
      { d: x - s.x0 + RADIUS, x: -1, z: 0 },
      { d: s.x1 - x + RADIUS, x: 1, z: 0 },
      { d: s.z1 - z + RADIUS, x: 0, z: 1 },
    ].sort((a, b) => a.d - b.d)[0]!;
    const push = Math.min(from ? most : Infinity, ways.d);
    x += ways.x * push;
    z += ways.z * push;
  }
  return { x, z };
}

/** The gate as he meets it: open, he steps through the wormhole; 'empty', through the bare ring, to what is behind it; else shut. */
export type Way = boolean | 'empty';

/** Kept out of the ring: past it only between its sides, if the gate lets him, or round it; into an open one, no further than through it. False: nothing else holds him there. */
function atRing(g: Ground, m: Mover, at: { x: number; z: number }, way: Way, most: number): boolean {
  const inRing = at.z > RING_BACK && at.z < RING_FRONT;
  const within = Math.abs(m.x) <= OPENING + 1e-6 && m.z > RING_BACK + 1e-6 && m.z < RING_FRONT - 1e-6;
  const goes = way === true ? !isBehind(m) : way === 'empty' && g.round && g.drawn(at.x) < -2;
  if (goes && (within || Math.abs(at.x) <= OPENING)) {
    if (way === true) at.z = Math.max(at.z, THROUGH);
    if (at.z > RING_BACK && at.z < RING_FRONT) at.x = Math.min(OPENING, Math.max(-OPENING, at.x));
    return way !== true || at.z >= RING_FRONT;
  }
  if (!inRing || Math.abs(at.x) >= RING_SIDE) return true;
  if (m.z >= RING_FRONT - 1e-3) at.z = RING_FRONT;
  else if (m.z <= RING_BACK + 1e-3) at.z = RING_BACK;
  else if (Math.abs(m.x) >= RING_SIDE - 1e-3) at.x = Math.sign(m.x) * RING_SIDE;
  else {
    // In it as it shut, or as a wormhole forms: out of it, the way he came from.
    at.x = m.x;
    at.z = m.z >= THROUGH || !g.round ? Math.min(RING_FRONT, m.z + most) : Math.max(RING_BACK, m.z - most);
    return false;
  }
  return true;
}

function tick(m: Mover, input: Input, g: Ground, dt: number, gravity: number, gate: Way): Mover {
  const asked = Math.min(1, Math.hypot(input.x, input.z));
  const steep = asked > 0 && atSteps(g, m.x, m.z, input.z) ? Math.abs(input.z) / Math.hypot(input.x, input.z) : 0;
  const crouched = input.crouch && m.grounded;
  const top = crouched ? MOVES.crouch * (1 - 0.3 * steep) : MOVES[input.pace] * (1 - (1 - MOVES[ON_STEPS[input.pace]]) * steep);
  const way = asked > 0 ? { x: input.x / Math.hypot(input.x, input.z), z: input.z / Math.hypot(input.x, input.z) } : { x: 0, z: 0 };
  const want = { x: way.x * asked * top, z: way.z * asked * top };
  // Towards what is asked, as fast as his legs can.
  const ax = want.x - m.vx;
  const az = want.z - m.vz;
  const gap = Math.hypot(ax, az);
  const along = want.x * m.vx + want.z * m.vz;
  const legs = asked === 0 ? MOVES.stop : along < -0.01 ? MOVES.back : MOVES.start;
  const most = (m.grounded ? legs : asked > 0 ? MOVES.air : 0) * dt;
  const k = gap > most ? most / gap : 1;
  let vx = m.vx + ax * k;
  let vz = m.vz + az * k;

  const free = { x: m.x + vx * dt, z: m.z + vz * dt };
  // A wall stops him at once; one he drops beside pushes him clear of it as he falls.
  let at = clearOf(g, free.x, free.z, m.y, m.grounded ? null : m, PUSH * dt);
  if (atRing(g, m, at, gate, PUSH * dt)) at.z = Math.max(at.z, Math.min(farAt(g, at.x, m.y), m.z + PUSH * dt));
  const [left, right] = sidesAt(g, at.z);
  at.x = Math.min(right, Math.max(left, at.x));

  let { y, vy, grounded, landed, leap } = m;
  landed = Math.max(0, landed - 12 * dt);
  let wish = input.jump && !m.held ? EARLY : Math.max(0, m.wish - dt);
  let off = grounded ? 0 : m.off + dt;
  if (wish > 0 && off < LATE) {
    // Up: off the ground, or just after an edge.
    vy = MOVES.jump;
    grounded = false;
    leap = true;
    wish = 0;
    off = LATE;
  }
  if (!input.jump) leap = false;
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
    vy -= gravity * G * dt * (vy > 0 && !leap ? MOVES.cut : 1);
    y += vy * dt;
    // (At the top of a jump he steps up onto what his feet nearly reach, as he does from the ground.)
    const floor = surfaceAt(g, at.x, at.z, Math.max(m.y, y) + (vy < 1 ? STEP : 0.02));
    if (y <= floor && vy <= 1) {
      y = floor;
      landed = Math.max(0, -vy);
      vy = 0;
      grounded = true;
      leap = false;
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
    facing += Math.sign(turn) * Math.min(Math.abs(turn) * (1 - Math.exp(-TURN_EASE * dt)), (grounded ? MOVES.turn : MOVES.turn / 2) * dt);
    facing = turnTo(0, facing);
  }
  return { x: at.x, y, z: at.z, vx, vy, vz, facing, grounded, landed, crouched: input.crouch && grounded, leap, held: input.jump, wish, off };
}

/** Him `seconds` later, asked `input` meanwhile; `gravity`: the planet's, in Earth's; `gate`: whether it lets him through. */
export function moved(m: Mover, input: Input, g: Ground, seconds: number, gravity = 1, gate: Way = false): Mover {
  const n = Math.max(1, Math.ceil(seconds / TICK));
  for (let i = 0; i < n; i++) m = tick(m, input, g, seconds / n, gravity, gate);
  return m;
}
