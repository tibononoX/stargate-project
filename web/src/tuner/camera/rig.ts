// The trial's camera (the owner's requests, 2026-12-08: first one that rose as one walked away; then "more like a GTA would", nothing of its height left to the
// player): behind whoever walks, always centred on them, looked round with the mouse or the right stick; left alone, it comes round behind them as they run; what is
// behind it brings it closer; three distances, or through their eyes. And the map, from high up. In metres, y up, z towards the viewer from the gate's plane. Pure.
import kept from '../../defaults/camera.ts';
import { saved } from '../../lib/saved.ts';

export type RigSettings = {
  /** How far behind (m), at the middle distance; how high over the feet it looks at; over a shoulder: how far at most (m), from how far aside of the view they go and from where wholly (degrees), after how long of it, how long it takes (s); before that, how far they drift on the screen to the side they go to (m), in how long; how long it takes to come back towards the middle as they go forward, and how far from it it stays, on the side it came from (m); the slant it comes back to (degrees down). */
  far: number;
  high: number;
  side: number;
  sideFrom: number;
  sideAngle: number;
  sideWait: number;
  drift: number;
  slack: number;
  slackTime: number;
  centre: number;
  keep: number;
  rest: number;
  /** As far as it looks up and down, degrees. */
  up: number;
  down: number;
  /** It comes back behind whoever walks, and to its slant, left alone for so long (s), at so much; only faster than `followFrom` (m/s: walking, one looks where one likes), going within `followAngle` of where it looks (degrees; faded out over the next 30). */
  follows: boolean;
  wait: number;
  follow: number;
  followFrom: number;
  followAngle: number;
  /** Sprinting: how much farther back it goes (m), how much wider it sees (degrees), on top of how much wider it does jogging. */
  back: number;
  widerJog: number;
  wider: number;
  /** The mouse's speed, the stick's across and up (degrees a second), how softly it follows them (s; through their eyes not at all: the owner's, 2026-12-10). */
  mouse: number;
  turn: number;
  turnUp: number;
  /** The sticks: how much of their way counts for nothing (%); their curves, 1 straight, more: gentler near the middle. The right one's across and up, the left one's (how fast one walks). */
  dead: number;
  curveX: number;
  curveY: number;
  curveWalk: number;
  soft: number;
  invert: boolean;
  /** Their speed without sprinting, m/s: at least, at most; asked for so much they jog rather than walk, and then no slower than `jogLeast`. */
  slowest: number;
  fastest: number;
  jogs: number;
  jogLeast: number;
  /** And sprinting. */
  sprint: number;
  /** How much slower up, and down, a slope of one in three, %. */
  uphill: number;
  downhill: number;
  /** A slope up to this, up or down, slows nobody, degrees. */
  level: number;
  /** Nobody sprints up a slope from this, nor down one from that, degrees: they jog. */
  sprintUp: number;
  sprintDown: number;
  /** How long it takes to go from one speed to another, and the view from one width to another, s. */
  shift: number;
  widens: number;
  /** Through their eyes: how high, m. */
  eyes: number;
  /** The map: how high (m), how steep. */
  mapFar: number;
  mapTilt: number;
  /** Flying (flight.ts): it stays over the ground; it slows near it (or a moon), so much of its height a second; it keeps level with the land under
   * it (turning round its up, never rolling); how fast it rolls (degrees a second); how fast its view widens or narrows (times a second). */
  over: boolean;
  slows: boolean;
  horizon: boolean;
  roll: number;
  zoom: number;
};
export const RIG_DEFAULTS: RigSettings = saved({
  far: 6, high: 1.4, side: 1, sideFrom: 50, sideAngle: 80, sideWait: 0.8, drift: 2.5, slack: 0.6, slackTime: 1.5, centre: 3.5, keep: 0.2, rest: 9, up: 45, down: 60, follows: true, wait: 1.3, follow: 2, followFrom: 2.2, followAngle: 110, back: 0.5, widerJog: 0, wider: 4,
  mouse: 1, turn: 95, turnUp: 57, dead: 20, curveX: 2, curveY: 1.8, curveWalk: 1.4, slowest: 1, fastest: 3.8, jogs: 2.2, jogLeast: 3.2, sprint: 6, uphill: 40, downhill: 25, level: 5, sprintUp: 18, sprintDown: 24, shift: 0.9, widens: 1, soft: 0.1, invert: false, eyes: 1.66, mapFar: 900, mapTilt: 72,
  over: true, slows: true, horizon: false, roll: 90, zoom: 2,
}, kept);

/** How fast they go without sprinting, m/s: a stick by its tilt (0 to 1) and its curve, the keys as fast as the wheel has them (`keys`); `top`: told to walk, no faster; `jogging`: already, so that a stick held at the limit doesn't go from one to the other. */
export function speedFor(s: RigSettings, tilt: number, keys: number | null, top = Infinity, jogging = false): number {
  const most = Math.min(s.fastest, Math.max(s.slowest, top));
  const least = Math.min(s.slowest, most);
  const asked = keys !== null ? Math.min(most, Math.max(least, keys)) : least + (most - least) * Math.min(1, tilt) ** s.curveWalk;
  return asked >= s.jogs - (jogging && keys === null ? 0.2 : 0) ? Math.min(most, Math.max(asked, s.jogLeast)) : asked;
}
/** A speed asked for, on ground that rises so much the way they go (a grade; under 0: it falls): past `level`, the steeper, the slower; a jog stays one. */
export function onSlope(s: RigSettings, speed: number, grade: number): number {
  const level = Math.tan((s.level * Math.PI) / 180);
  const steep = Math.max(0, Math.min(0.8, Math.abs(grade)) - level) / (1 / 3 - level);
  const slowed = speed * (1 - (grade > 0 ? s.uphill : s.downhill) / 100) ** steep;
  return speed >= s.jogs ? Math.max(Math.min(speed, s.jogs + 0.2), slowed) : slowed;
}
/** Whether ground that rises so much (a grade; under 0: it falls) is too steep to sprint; `was`: it already was: until it is 3° less, so that a slope at the limit doesn't have them start and stop. */
export function tooSteep(s: RigSettings, grade: number, was: boolean): boolean {
  const most = grade > 0 ? s.sprintUp : s.sprintDown;
  return (Math.atan(Math.abs(grade)) * 180) / Math.PI >= most - (was ? Math.min(3, most / 2) : 0);
}
/** The keys' speed after so many notches of the wheel (`by`, m/s): from a jog's slowest straight down to the fastest walk. */
export function wheeled(s: RigSettings, keys: number, by: number): number {
  const next = speedFor(s, 1, keys) + by;
  const v = speedFor(s, 1, by < 0 && next >= s.jogs && next < s.jogLeast ? s.jogs - 0.05 : next);
  return v >= s.fastest ? Infinity : v;
}

/** A spring's stiffness is this over its seconds. */
const SPRING = 5.8;
/** What goes to a goal in so many seconds, setting off and arriving gently, never past it. */
export type Sprung = readonly [at: number, speed: number];
export function sprung([at, speed]: Sprung, goal: number, seconds: number, dt: number): Sprung {
  const k = SPRING / Math.max(0.05, seconds);
  const v = (speed + k * k * dt * (goal - at)) / (1 + k * dt) ** 2;
  return [at + v * dt, v];
}
/** The speed he is asked for, going to `goal`: at once up to a walk as he sets off, then gently. */
export function shifted(now: Sprung, goal: number, s: RigSettings, dt: number): Sprung {
  const first = Math.min(goal, s.jogs - 0.05);
  return sprung(now[0] < first && now[0] < s.slowest ? [first, 0] : now, goal, s.shift, dt);
}

/** The ways of seeing, in the order they come: how far back each is, of `far`. The last: through their eyes. */
export const VIEWS = ['near', 'middle', 'far', 'eyes'] as const;
export type View = (typeof VIEWS)[number];
const BACK: Record<View, number> = { near: 0.62, middle: 1, far: 1.8, eyes: 0 };

type Place = { x: number; y: number; z: number };
type Land = (x: number, z: number) => number;
/** `facing`: the way they are asked to go, as a Mover faces (moves.ts). */
export type Who = Place & { vx: number; vz: number; facing: number; sprints: boolean; crouches: boolean };
/** What it is asked since last time: `turn` and `way` the stick's (1 left, 1 up), `drag` the mouse's, in pixels. */
export type Ask = { turn: number; way: number; drag: { x: number; y: number }; view: View; map: boolean };
/** Where it looks and is asked to (radians, down and round); `far` how far back it is, `at` whom it is on, `alone` how long since it was moved by hand, `jog` how much of a jog or faster, `dash` of a sprint, `low` of a crouch, `side` how far over a shoulder (m, to the right), `slack` how far they have drifted on the screen (m, to the right), `aside` how far aside of the view they have been going lately (degrees), `long` for how long enough for a shoulder (s). */
export type Rig = { yaw: number; pitch: number; yawTo: number; pitchTo: number; far: number; eyes: number; at: Place; alone: number; jog: Sprung; dash: Sprung; low: number; side: Sprung; slack: Sprung; aside: number; long: number; map: number };
const rad = (degrees: number) => (degrees * Math.PI) / 180;
export const rigAt = (at: Place, yaw = 0, s = RIG_DEFAULTS): Rig => ({ yaw, yawTo: yaw, pitch: rad(s.rest), pitchTo: rad(s.rest), far: s.far, eyes: 0, at, alone: 9, jog: [0, 0], dash: [0, 0], low: 0, side: [0, 0], slack: [0, 0], aside: 0, long: 0, map: 0 });

export const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const mix = (a: number, b: number, t: number) => a + (b - a) * t;

/** The point it turns round: over the feet, a little to the side unless through their eyes. */
function middle(r: Rig, s: RigSettings): Place {
  const side = (r.side[0] - r.slack[0]) * (1 - r.eyes);
  return { x: r.at.x + Math.cos(r.yaw) * side, y: r.at.y + mix(s.high, s.eyes, r.eyes) - 0.6 * r.low, z: r.at.z - Math.sin(r.yaw) * side };
}
const behind = (yaw: number, pitch: number) => [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)] as const;

/** What else stops it going back from a place along a way (a unit long): how far it can go, at most `far` (the puddle jumper's hull and cabin: jumperHere.ts `shipRoom`). */
export type Stops = (from: Place, way: readonly [number, number, number], far: number) => number;
/** How far back it can go before the land is in its way, or what else stops it (`stops`: as near as that lets it, not kept off the land's 0.4 m). */
function room(m: Place, way: readonly [number, number, number], far: number, land: Land, stops?: Stops): number {
  const other = stops ? stops(m, way, far) : far;
  for (let d = 0.4; d < Math.min(far, other); d += 0.2) if (m.y + way[1] * d < land(m.x + way[0] * d, m.z + way[2] * d) + 0.3) return Math.max(0.4, d - 0.2);
  return Math.min(far, other);
}

/** Sideways: going forward and a little aside, they drift on the screen that way; further aside for a while, it comes over their shoulder, room ahead of them; straight on, all of it
    comes gently back almost to the middle; as they stop, it rests where it is. */
function sideways(r: Rig, s: RigSettings, aside: number, long: number, moving: boolean, dt: number): { side: Sprung; slack: Sprung } {
  // (`other`: what else has it aside; if further, this one leaves nothing, or the two would cancel out.)
  const go = (now: Sprung, aim: number, seconds: number, other: Sprung): Sprung => {
    const back = aim * now[0] >= 0 && Math.abs(aim) < Math.abs(now[0]);
    const left = Math.abs(now[0]) > Math.abs(other[0]) ? Math.min(Math.abs(now[0]), s.keep) : 0;
    const goal = back ? Math.sign(now[0]) * Math.max(Math.abs(aim), left) : aim;
    const t = moving ? (back ? s.centre : seconds) : Math.min(0.7, seconds);
    return sprung(now, moving ? goal : now[0] + (now[1] * t) / SPRING, t, dt);
  };
  const way = Math.sign(aside);
  const over = long > s.sideWait ? smooth(s.sideFrom, Math.max(s.sideFrom + 1, s.sideAngle), Math.abs(aside)) : 0;
  return { side: go(r.side, way * over * s.side, s.drift, r.slack), slack: go(r.slack, way * (1 - over) * s.slack * Math.min(1, Math.abs(aside) / 45), s.slackTime, r.side) };
}

export function rigged(r: Rig, s: RigSettings, who: Who, ask: Ask, land: Land, dt: number, stops?: Stops): Rig {
  const near = (from: number, goal: number, pace: number) => goal + (from - goal) * Math.exp(-dt * pace);
  const eyes = ask.view === 'eyes';
  const by = ask.turn !== 0 || ask.way !== 0 || ask.drag.x !== 0 || ask.drag.y !== 0;
  const alone = by ? 0 : r.alone + dt;
  let yawTo = r.yawTo + ask.turn * rad(s.turn) * dt - ask.drag.x * 0.0026 * s.mouse;
  const speed = Math.hypot(who.vx, who.vz);
  const off = Math.atan2(-who.vx, -who.vz) - yawTo;
  const turned = (Math.abs(Math.atan2(Math.sin(off), Math.cos(off))) * 180) / Math.PI;
  const pull = s.follows && !eyes && !ask.map && speed > 0.6 ? s.follow * smooth(s.wait, s.wait + 1, alone) * smooth(s.followFrom, s.followFrom + 1, speed) * (1 - smooth(s.followAngle, s.followAngle + 30, turned)) : 0;
  yawTo += pull * Math.sin(off) * dt;
  const asked = r.pitchTo + (ask.drag.y * 0.0026 * s.mouse - ask.way * rad(s.turnUp) * dt) * (s.invert ? -1 : 1);
  const pitchTo = near(Math.min(rad(eyes ? 86 : s.down), Math.max(rad(eyes ? -86 : -s.up), asked)), rad(s.rest), pull * 0.8);
  // (Lately: turning right round, they go past the side for a moment, which is nothing.)
  const aside = near(r.aside, speed > 0.3 ? (Math.asin(Math.sin(who.facing - r.yaw)) * 180) / Math.PI : 0, 4);
  const long = speed > 0.3 && Math.abs(aside) > s.sideFrom && aside * r.aside > 0 ? r.long + dt : 0;
  const quick = 1 / Math.max(0.01, s.soft);
  const next: Rig = {
    yawTo,
    pitchTo,
    // (Through their eyes, it looks where it is turned at once: no softness, the owner's request, 2026-12-10: "remove the smoothing on mouse view to
    // make it snappier".)
    yaw: eyes ? yawTo : near(r.yaw, yawTo, quick),
    pitch: eyes ? pitchTo : near(r.pitch, pitchTo, quick),
    alone,
    eyes: near(r.eyes, eyes ? 1 : 0, 10),
    jog: sprung(r.jog, speed > s.jogs ? 1 : 0, s.widens, dt),
    dash: sprung(r.dash, who.sprints ? 1 : 0, s.widens, dt),
    low: near(r.low, who.crouches ? 1 : 0, 9),
    ...sideways(r, s, aside, long, speed > 0.3, dt),
    aside,
    long,
    map: near(r.map, ask.map ? 1 : 0, 3.2),
    // Always on whoever walks (a bump smoothed).
    at: { x: who.x, y: near(r.at.y, who.y, 14), z: who.z },
    far: r.far,
  };
  const wanted = eyes ? 0 : s.far * BACK[ask.view] + s.back * next.dash[0];
  const free = eyes ? 0 : room(middle(next, s), behind(next.yaw, next.pitch), wanted, land, stops);
  // (The land in its way: it comes in quickly, and goes back out gently.)
  next.far = near(r.far, free, eyes ? 10 : free < r.far ? 22 : 4);
  return next;
}

/** How much wider it sees now, degrees. */
export const widened = (r: Rig, s: RigSettings) => s.widerJog * r.jog[0] + s.wider * r.dash[0];

/** The eye: where it is, how far it looks down (radians) and round. `turned`: looking back while asked to. */
export function eyeFor(r: Rig, s: RigSettings, land: Land, turned = false, stops?: Stops): { x: number; y: number; z: number; pitch: number; yaw: number; level: number } {
  const yaw = r.yaw + (turned ? Math.PI : 0);
  const pitch = mix(r.pitch, rad(s.mapTilt), smooth(0, 0.8, r.map));
  const m = middle(r, s);
  const out = turned ? Math.min(r.far, room(m, behind(yaw, r.pitch), r.far, land, stops)) : r.far;
  // (Up to the map: each step as much farther as the last.)
  const far = r.map < 0.004 ? out : Math.max(0.5, out) * (Math.max(60, s.mapFar) / Math.max(0.5, out)) ** r.map;
  const way = behind(yaw, pitch);
  const [x, z] = [m.x + way[0] * far, m.z + way[2] * far];
  return { x, y: Math.max(land(x, z) + 0.25, m.y + way[1] * far), z, pitch, yaw, level: 0.5 };
}
