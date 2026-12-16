// The puddle jumper's HUD's numbers (drawn by hudPicture.ts, on its dashboard by glHudPane.ts; the owner, 2026-12-14: "Add a very minimal HUD in cockpit and outside view to see speed in m/s,
// altitude, radioaltitude, and a 3D diagram showing forces and intertia similar to the picture I sent you": Star Citizen's): its speed, its height over
// the sea and over the land under it (its radio altimeter's), the G one feels in it; a small 3D diagram in its own frame, seen from behind and above, its
// axes faint, where it is going (its inertia: its speed, a share of its limit there) and what pushes it (all but gravity: its drive and the ground, a share
// of two g). Its artificial horizon ("Add an artificial horizon in the hud"): the horizon and its pitch's marks, turned and moved as the jumper is pitched
// and rolled, its own mark fixed in the middle; its mode (hover, its pods in; flight, out) and, in flight, its throttle's setting. Pure.
import { FLIGHT, limitsAt, matrixOf, type Body } from './jumperFly.ts';
import { airLimit, pressureAt, type AirSpeed } from './airSpeed.ts';

type V3 = readonly [number, number, number];
/** The diagram's view of its frame: turned so far round its up and down from behind it, radians. */
const VIEW = { round: 0.45, down: 0.4 } as const;
/** How many g fill the diagram's circle. */
const FULL_G = 2;
/** Earth's gravity, what a g is, m/s². */
const G = 9.81;

/** A way in its own frame (to its right, up, ahead) as the diagram draws it: across to the right, up, within its circle's radius 1. */
export function onDiagram([right, up, ahead]: V3): [number, number] {
  const [ca, sa, cd, sd] = [Math.cos(VIEW.round), Math.sin(VIEW.round), Math.cos(VIEW.down), Math.sin(VIEW.down)];
  const deep = ahead * ca - right * sa;
  return [right * ca + ahead * sa, up * cd + deep * sd];
}
/** A way no longer than 1. */
const kept = (v: V3): V3 => {
  const n = Math.hypot(...v);
  return n > 1 ? [v[0] / n, v[1] / n, v[2] / n] : v;
};

/** Below so fast (m/s), the ground's turning where it is, or what is left to match of it, is not told. */
export const MATCHING_LEAST = 150;
/** Told while its drive pushes it the ground's way at so much at least of what it may push (its `bear`). */
export const MATCHING_PUSH = 0.3;
/** Under so high, m, told from so fast alone, m/s: what one flies at and brakes from over the land is no arriving from space (the owner's video, 2026-12-16: told 100 m up). */
export const MATCHING_LOW = { under: 20_000, least: 1500 } as const;
/**
 * Whether it is matching the ground's turning (docs/jumper-plan/12; the owner, of coming down from space onto a planet whose short day turns its ground at
 * tens of km/s: "Make sure the HUD notifies you when that happens"): the ground under it going fast that way (`spin`, the land's turning, radians a
 * second; `r`, how far it is from the planet's middle along its frame's up; `high`, how high it is), it still going against it as the land sees it (`seen`), its drive pushing
 * it the ground's way hard (`drove`, m/s², against `bear`, the most it may push, m/s²); all in its chart's ways where it is. How fast the ground still goes
 * against it, m/s, and how long matching it takes at that push, s; none when it is not.
 */
export function matchingOf(seen: V3, drove: V3, spin: V3, r: number, bear: number, high = Infinity): { speed: number; seconds: number } | null {
  const ground: V3 = [spin[1] * 0 - spin[2] * r, spin[2] * 0 - spin[0] * 0, spin[0] * r - spin[1] * 0];
  const fast = Math.hypot(...ground);
  if (fast < MATCHING_LEAST) return null;
  const way: V3 = [ground[0] / fast, ground[1] / fast, ground[2] / fast];
  const left = -(seen[0] * way[0] + seen[1] * way[1] + seen[2] * way[2]);
  const push = drove[0] * way[0] + drove[1] * way[1] + drove[2] * way[2];
  if (left < (high < MATCHING_LOW.under ? MATCHING_LOW.least : MATCHING_LEAST) || push < MATCHING_PUSH * bear) return null;
  return { speed: left, seconds: left / push };
}

/** What it is matching (the ground's turning, `GROUND SPIN`; a moon, its name), how fast that still goes against it, m/s, how long till matched, s. */
export type Matching = { what: string; speed: number; seconds: number | null };

export type Hud = {
  /**
   * Hover (pods in) or flight (out), or space, in flight mode out of its world's air (docs/jumper-plan/12 phase 2, jumperSpace.ts); its throttle (the
   * owner: "Add a throttle bar to the HUD so I can know how much I'm inputing"): in flight and in space its setting (0 to 1), in hover what is asked
   * ahead or back (-1 to 1).
   */
  mode: 'HOVER' | 'FLIGHT' | 'SPACE';
  throttle: number;
  /** Its full-range throttle turned to back (binds.ts `reverse`). */
  reversed: boolean;
  /** Its pitch (nose up) and roll (its right side down), degrees, against the horizon. */
  pitch: number;
  roll: number;
  /** The air's pressure where it is, hPa (none without air). */
  pressure: number | null;
  /** m/s; m over the sea; m over the land under it; the g felt. */
  speed: number;
  altitude: number;
  radio: number;
  g: number;
  /**
   * Out of the air, its orbit as Kepler has it (docs/jumper-plan/12 phase 1): how high it goes and how low, m over the sea (its apoapsis none when it would
   * fly off for good; its periapsis under the ground when it would fall); none in the air.
   */
  orbit: { apo: number; peri: number } | null;
  /** In space mode, the most it may go there, m/s, and the body that holds it back (its name; none in open space). */
  space: { most: number; by: string | null } | null;
  /**
   * Matching what it is coming to (`what`): the ground's turning (`matchingOf`) or a moon's motion (jumperSpace.ts moonMatching); how fast that still goes
   * against it, m/s, and how long that takes, s (none: not closing on it).
   */
  matching: Matching | null;
  /** Its target (the jumper's nav, docs/jumper-plan/13-nav.md phase 3): its name; how far it is, and as one closes on it how long (navMark.ts markWords). */
  target?: readonly [string, string] | null;
  /** Its frame's axes, where it goes and what pushes it, as the diagram draws them (across, up). */
  axes: readonly [number, number][];
  going: [number, number];
  pushed: [number, number];
};

/**
 * Its HUD now: `radio` its height over the land under it, `sea` the sea's height on the chart, `gravity` its world's, m/s²; its throttle (in flight mode its
 * setting, else what is asked); its fastest, if any (the page gives none: its air alone holds it back, docs/jumper-plan/12 phase 1); its orbit's apses
 * from the planet's middle, m (jumperFly.ts apsesOf), shown out of the air; in space mode (flown, out of the air), what its drive adds to its own speed
 * along its nose, m/s, the most it may go there and what holds it back (jumperSpace.ts); its speed as it truly is, in the chart's ways (`seen`: its
 * speed on the chart is its arcs at the planet's radius, far less than its own far out; out in space as the stars see it), else its speed on the chart;
 * the top of its air, m over its sea, past which its limits grow no further (jumperFly.ts World `top`).
 */
export function hudOf(
  b: Body,
  radio: number,
  sea: number,
  gravity: number,
  more: { /** What its altitude is said from on a world without a sea, on the chart (none: its sea). */ datum?: number; throttle?: number | null; reversed?: boolean; fastest?: number; air?: AirSpeed; apses?: { apo: number; peri: number } | null; space?: { drive: number; most: number; by: string | null } | null; seen?: V3; top?: number; matching?: Matching | null; over?: number } = {},
): Hud {
  const r = matrixOf(b.q);
  // (Into its own frame, its right first: its own x is its port.)
  const own = (v: V3): V3 => {
    const x = r[0]! * v[0] + r[1]! * v[1] + r[2]! * v[2];
    return [-x, r[3]! * v[0] + r[4]! * v[1] + r[5]! * v[2], r[6]! * v[0] + r[7]! * v[1] + r[8]! * v[2]];
  };
  const inSpace = b.flies && !!more.space;
  // (Out there, its own speed and what its drive adds along its nose.)
  const drive = inSpace ? more.space!.drive : 0;
  const goes = more.seen ?? b.v;
  const speed = Math.hypot(goes[0] + r[6]! * drive, goes[1] + r[7]! * drive, goes[2] + r[8]! * drive);
  const high = Math.max(0, b.at[1] - sea);
  const most = Math.max(1, limitsAt(FLIGHT, Math.max(0, radio), Math.min(high, more.top ?? Infinity), b.pods.at, more.fastest, airLimit(more.air ?? null, high)).forward);
  // (Its nose and its sides against the horizon: its own z, y and x on the chart.)
  const deg = 180 / Math.PI;
  const pitch = Math.asin(Math.max(-1, Math.min(1, r[7]!))) * deg;
  const roll = Math.atan2(r[1]!, r[4]!) * deg;
  const felt = b.felt ?? [0, gravity, 0];
  const v = own(goes);
  const f = own(felt);
  return {
    mode: inSpace ? 'SPACE' : b.flies ? 'FLIGHT' : 'HOVER',
    throttle: Math.max(b.flies ? 0 : -1, Math.min(1, more.throttle ?? 0)),
    reversed: !!more.reversed,
    pressure: more.air ? pressureAt(more.air, high) : null,
    // (Out of the air: under a thousandth of an Earth's sea level's, or none.)
    orbit: more.apses && (!more.air || pressureAt(more.air, high) < 1) ? { apo: more.apses.apo - sea, peri: more.apses.peri - sea } : null,
    space: inSpace ? { most: more.space!.most, by: more.space!.by } : null,
    matching: b.on ? (more.matching ?? null) : null,
    pitch,
    roll,
    speed,
    // (Carried with a moon: its height over the moon's ground, `over`.)
    // (On a dry world, its deepest ground some 27 km under its others, from the height its land lies at about: the owner's video, 31.9 km said 4.5 km over the ground.)
    altitude: more.over ?? b.at[1] - (more.datum ?? sea),
    radio: Math.max(0, more.over ?? radio),
    g: Math.hypot(...felt) / G,
    axes: [onDiagram([1, 0, 0]), onDiagram([0, 1, 0]), onDiagram([0, 0, 1])],
    going: onDiagram(kept([v[0] / most, v[1] / most, v[2] / most])),
    pushed: onDiagram(kept([f[0] / (FULL_G * G), f[1] / (FULL_G * G), f[2] / (FULL_G * G)])),
  };
}
