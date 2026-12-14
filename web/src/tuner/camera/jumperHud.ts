// The puddle jumper's HUD while it is flown (JumperHud.tsx; the owner, 2026-12-14: "Add a very minimal HUD in cockpit and outside view to see speed in m/s,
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

export type Hud = {
  /**
   * Hover (pods in) or flight (out); its throttle (the owner: "Add a throttle bar to the HUD so I can know how much I'm inputing"): in flight its setting
   * (0 to 1), in hover what is asked ahead or back (-1 to 1).
   */
  mode: 'HOVER' | 'FLIGHT';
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
  /** Its frame's axes, where it goes and what pushes it, as the diagram draws them (across, up). */
  axes: readonly [number, number][];
  going: [number, number];
  pushed: [number, number];
};

/**
 * Its HUD now: `radio` its height over the land under it, `sea` the sea's height on the chart, `gravity` its world's, m/s²; its throttle (in flight mode its
 * setting, else what is asked); its fastest, if any (the page gives none: its air alone holds it back, docs/jumper-plan/12 phase 1); its orbit's apses
 * from the planet's middle, m (jumperFly.ts apsesOf), shown out of the air.
 */
export function hudOf(b: Body, radio: number, sea: number, gravity: number, more: { throttle?: number | null; reversed?: boolean; orbit?: number; air?: AirSpeed; apses?: { apo: number; peri: number } | null } = {}): Hud {
  const r = matrixOf(b.q);
  // (Into its own frame, its right first: its own x is its port.)
  const own = (v: V3): V3 => {
    const x = r[0]! * v[0] + r[1]! * v[1] + r[2]! * v[2];
    return [-x, r[3]! * v[0] + r[4]! * v[1] + r[5]! * v[2], r[6]! * v[0] + r[7]! * v[1] + r[8]! * v[2]];
  };
  const speed = Math.hypot(...b.v);
  const high = Math.max(0, b.at[1] - sea);
  const most = Math.max(1, limitsAt(FLIGHT, Math.max(0, radio), high, b.pods.at, more.orbit, airLimit(more.air ?? null, high)).forward);
  // (Its nose and its sides against the horizon: its own z, y and x on the chart.)
  const deg = 180 / Math.PI;
  const pitch = Math.asin(Math.max(-1, Math.min(1, r[7]!))) * deg;
  const roll = Math.atan2(r[1]!, r[4]!) * deg;
  const felt = b.felt ?? [0, gravity, 0];
  const v = own(b.v);
  const f = own(felt);
  return {
    mode: b.flies ? 'FLIGHT' : 'HOVER',
    throttle: Math.max(b.flies ? 0 : -1, Math.min(1, more.throttle ?? 0)),
    reversed: !!more.reversed,
    pressure: more.air ? pressureAt(more.air, high) : null,
    // (Out of the air: under a thousandth of an Earth's sea level's, or none.)
    orbit: more.apses && (!more.air || pressureAt(more.air, high) < 1) ? { apo: more.apses.apo - sea, peri: more.apses.peri - sea } : null,
    pitch,
    roll,
    speed,
    altitude: b.at[1] - sea,
    radio: Math.max(0, radio),
    g: Math.hypot(...felt) / G,
    axes: [onDiagram([1, 0, 0]), onDiagram([0, 1, 0]), onDiagram([0, 0, 1])],
    going: onDiagram(kept([v[0] / most, v[1] / most, v[2] / most])),
    pushed: onDiagram(kept([f[0] / (FULL_G * G), f[1] / (FULL_G * G), f[2] / (FULL_G * G)])),
  };
}
