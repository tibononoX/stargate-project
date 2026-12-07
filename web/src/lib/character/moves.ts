// How the experimental character moves (docs/CHARACTER_PLAN.md): walking, running and sprinting over the ground in front of the
// gate (lib/character/ground.ts), up and down the platform's or the ramp's steps, off their edges, into the open gate;
// jumping (higher the longer it is held, and the lighter the planet), crouching, and getting up on things (acts.ts). Screen directions: right is right, up
// is away from the viewer. Pure: what the player asks and the time gone by make the next state.
import type { Pace } from '@stargate/shared';
import { ACTS, ALONG, actAhead, edgeAhead, edgeAlong, endOf, type Act } from './acts.ts';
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
  /** Getting up on something, over a railing (acts.ts). */
  act: Act | null;
};

/**
 * How he moves, the player's feel of him: a slider each on the development page web/character.html (src/tuner/
 * CharacterTuner.tsx), which changes `MOVES` live; the game's are these.
 * `walk`, `run`, `sprint`, `crouch`: his speeds, m/s. `start`, `stop`, `back`: how fast he gets there, stops, and turns back, m/s²;
 * in the air he steers less, `air`. `stepsWalk`, `stepsRun`, `stepsSprint`: the share of his speed he takes steps at, up or down them.
 * `turn`: how fast he turns, radians a second. `jump`: he leaves the ground at this speed, m/s: 1.1 m up on Earth, just enough for a
 * platform; 2.75 m where he weighs 0.4 of it. `cut`: a jump let go on the way up is cut short, gravity pulling this many times as hard.
 */
export const MOVES_DEFAULTS = { walk: 1.7, run: 3.8, sprint: 6.2, crouch: 0.95, start: 10, stop: 13, back: 22, stepsWalk: 0.58, stepsRun: 0.5, stepsSprint: 0.4, turn: 10, jump: 4.65, cut: 2.4, air: 6.5 };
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
  return { ...at, vx: 0, vy: 0, vz: 0, facing, grounded: true, landed: 0, crouched: false, leap: false, held: false, wish: 0, off: 0, act: null };
}

/** Him where he can stand once the ground has changed (another screen size, another world): he stays if he can, and goes on if he is in the gate. */
export function settled(m: Mover, g: Ground): Mover {
  if (m.act) return standing(standAt(g, m.x, m.z), m.facing);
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

/** Where he is, `s` of the way through an act: from where he began to past the edge, up on the way. */
function during(a: Act, s: number): Place {
  const to = endOf(a);
  const n = { x: Math.sin(a.way), z: Math.cos(a.way) };
  const [over, up] = a.kind === 'vault' ? [ease(s), ease(s)] : [ease((s - 0.42) / 0.5), ease((s - 0.28) / 0.45)];
  const from = { x: a.x - n.x * a.from, z: a.z - n.z * a.from };
  return { x: from.x + (to.x - from.x) * over, y: a.base + (to.y - a.base) * up, z: from.z + (to.z - from.z) * over };
}
const ease = (t: number) => {
  const c = Math.min(1, Math.max(0, t));
  return c * c * (3 - 2 * c);
};
/** Waiting on an edge, he lets go when asked this far away from it, and goes on when asked this far towards it. */
const AWAY = -0.5;
const ON = 0.3;

/** Him going on with an act; done, on his feet past the edge (or over the railing, in the air). */
function acting(m: Mover, input: Input, g: Ground, dt: number): Mover {
  let a = m.act!;
  const n = { x: Math.sin(a.way), z: Math.cos(a.way) };
  const towards = input.x * n.x + input.z * n.z;
  const pressed = input.jump && !m.held;
  const facing = m.facing + turnTo(m.facing, a.way) * (1 - Math.exp(-14 * dt));
  const same = { ...m, vx: 0, vy: 0, vz: 0, facing: turnTo(0, facing), grounded: false, landed: 0, crouched: false, leap: false, held: input.jump, wish: 0, off: 1 };
  const waits = ACTS[a.kind].clings(a);
  const t = a.clings ? a.t : a.t + dt;
  if (waits !== null && (a.clings || (a.t < waits * a.long && t >= waits * a.long))) {
    if (input.crouch || towards < AWAY) {
      // Lets go, with a push off it.
      const at = during(a, waits);
      return { ...same, x: at.x - n.x * 0.1, z: at.z - n.z * 0.1, y: Math.max(m.y, a.base), vx: -n.x * 1.3, vz: -n.z * 1.3, act: null };
    }
    if (!pressed && towards < ON) {
      const aside = input.x * n.z - input.z * n.x;
      const moved2 = Math.abs(aside) > 0.3 ? edgeAlong(g, a, Math.sign(aside) * ALONG * dt) : null;
      a = { ...(moved2 ?? a), t: waits * a.long, clings: true };
      return { ...same, ...during(a, waits), act: a };
    }
  }
  if (t < a.long) {
    a = { ...a, t, clings: false };
    return { ...same, ...during(a, t / a.long), act: a };
  }
  const to = endOf(a);
  if (a.kind === 'vault') return { ...same, ...to, vx: n.x * 2.1, vz: n.z * 2.1, vy: -0.6, act: null };
  // (On his way already, if he is asked to go on.)
  const going = Math.max(0, towards) * MOVES.walk * 0.8;
  return { ...same, ...to, y: surfaceAt(g, to.x, to.z, a.top + STEP), vx: n.x * going, vz: n.z * going, grounded: true, off: 0, act: null };
}

/** In the air he catches an edge this near, m, and this high over his feet at least. */
const CATCH = 0.52;
const CATCH_UP = 0.4;

function tick(m: Mover, input: Input, g: Ground, dt: number, gravity: number, gate: Way): Mover {
  if (m.act) return acting(m, input, g, dt);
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
  if (!isBehind(m) || g.footing !== 'floor') {
    // Space before something he can get up on, or a jump at it: his hands do the rest.
    const going = asked > 0 ? way : { x: Math.sin(m.facing), z: Math.cos(m.facing) };
    const found = wish > 0 && off < LATE ? actAhead(g, m, going, asked > 0 ? undefined : 0.5) : null;
    const caught = !found && !grounded && asked > 0 && m.off > 0.1 && m.vy < 2.2 && m.vy > -7 ? edgeAhead(g, m, way, CATCH) : null;
    const act = found ?? (caught && caught.top - m.y > CATCH_UP ? actAhead(g, m, way, CATCH) : null);
    if (act && act.kind !== (caught ? 'vault' : '')) return { ...m, vx: 0, vy: 0, vz: 0, grounded: false, landed: 0, crouched: false, leap: false, held: input.jump, wish: 0, off: 1, act };
  }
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
  return { x: at.x, y, z: at.z, vx, vy, vz, facing, grounded, landed, crouched: input.crouch && grounded, leap, held: input.jump, wish, off, act: null };
}

/** Him `seconds` later, asked `input` meanwhile; `gravity`: the planet's, in Earth's; `gate`: whether it lets him through. */
export function moved(m: Mover, input: Input, g: Ground, seconds: number, gravity = 1, gate: Way = false): Mover {
  const n = Math.max(1, Math.ceil(seconds / TICK));
  for (let i = 0; i < n; i++) m = tick(m, input, g, seconds / n, gravity, gate);
  return m;
}
