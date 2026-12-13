// Play in 3D's map, from the planet down to the ground round the player and back (MapScreen.tsx, CameraTrial.tsx; the owner's request, 2026-12-13:
// "make the view from planet orbit to ground a bit more seamless"): the 3D view's camera put where it sees the planet as the star system map draws it
// (`handoff`: its middle where the map has it, as big, turned the same way), the map fading into it, then one movement down to the ground's view
// (`between`: its height by its logarithm, the way round the planet and the turn of the view eased); back up, the same the other way. Pure, tested
// (test/cameraDive.test.ts).
import type { Craft } from './flight.ts';
import type { V3 } from './globe.ts';

/**
 * How long the map fades out over the view going down, the movement down, the climb back up (slower: the planet comes out of the air, the owner's
 * request, "smoother"), and the map fading in at its top, ms.
 */
export const FADE_MS = 300;
export const DIVE_MS = 1700;
export const CLIMB_MS = 2400;
export const RISE_FADE_MS = 600;
/** When the view turns, as shares of the way: near the ground, going down at its end, climbing at its start; the rest a straight pull back or drop. */
export const DIVE_TURN: readonly [number, number] = [0.45, 1];
export const CLIMB_TURN: readonly [number, number] = [0, 0.55];

/** The planet as the star system map draws it: its middle and its radius (px, in the window), its axes as seen (prime meridian, east, north: right, up, back). */
export type PlanetShot = { x: number; y: number; r: number; X: V3; Y: V3; Z: V3 };
/** The planet's own axes in the gate's land's frame (heavens.ts `gateBasis`). */
export type Basis = { meridian: V3; east: V3; axis: V3 };

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const sum = (...terms: [V3, number][]): V3 => terms.reduce<V3>((s, [v, k]) => [s[0] + v[0] * k, s[1] + v[1] * k, s[2] + v[2] * k], [0, 0, 0]);
export const eased = (u: number) => {
  const k = Math.min(1, Math.max(0, u));
  return k * k * (3 - 2 * k);
};

/**
 * The camera (from the planet's middle, in the gate's land's frame) that sees the planet as the map's `shot` shows it in a view `width` by `height` px,
 * `fov` degrees high where the view is wider (as CameraTrial reckons its focal length): turned as the map's view is, as far off as its size there
 * says, its middle where the map has it.
 */
export function handoff(shot: PlanetShot, basis: Basis, fov: number, width: number, height: number, radius: number): Craft {
  const inLand = (k: number): V3 => sum([basis.meridian, shot.X[k]!], [basis.east, shot.Y[k]!], [basis.axis, shot.Z[k]!]);
  const [right, up, back] = [unit(inLand(0)), unit(inLand(1)), unit(inLand(2))];
  const focal = Math.min(height, width * 0.95) / 2 / Math.tan((fov * Math.PI) / 360);
  // As big: seen from so far, a ball of that radius fills so many pixels.
  const far = radius / Math.sin(Math.atan(Math.max(1, shot.r) / focal));
  // Its middle where the map has it, off the view's own.
  const toMiddle = unit(sum([right, (shot.x - width / 2) / focal], [up, -(shot.y - height / 2) / focal], [back, -1]));
  return { at: [-toMiddle[0] * far, -toMiddle[1] * far, -toMiddle[2] * far], ahead: [-back[0], -back[1], -back[2]], up };
}

/** Straight over `way` (from the planet's middle, a unit long), so high (m), looking down at it, its north up the view (when the map has given no picture). */
export function overhead(way: V3, axis: V3, high: number, radius: number): Craft {
  const n = sum([axis, 1], [way, -dot(way, axis)]);
  const north = Math.hypot(...n) < 1e-9 ? unit(cross(way, [1, 0, 0])) : unit(n);
  return { at: [way[0] * (radius + high), way[1] * (radius + high), way[2] * (radius + high)], ahead: [-way[0], -way[1], -way[2]], up: north };
}

type Quat = [number, number, number, number];
/** A camera's turn as a quaternion (its right, up and back the columns of its matrix), and back. */
function quatOf(c: Craft): Quat {
  const back: V3 = unit([-c.ahead[0], -c.ahead[1], -c.ahead[2]]);
  const up = unit(sum([c.up, 1], [back, -dot(c.up, back)]));
  const right = cross(up, back);
  const [m00, m01, m02, m10, m11, m12, m20, m21, m22] = [right[0], up[0], back[0], right[1], up[1], back[1], right[2], up[2], back[2]];
  const tr = m00 + m11 + m22;
  if (tr > 0) {
    const s = Math.sqrt(tr + 1) * 2;
    return [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, s / 4];
  }
  if (m00 > m11 && m00 > m22) {
    const s = Math.sqrt(1 + m00 - m11 - m22) * 2;
    return [s / 4, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s];
  }
  if (m11 > m22) {
    const s = Math.sqrt(1 + m11 - m00 - m22) * 2;
    return [(m01 + m10) / s, s / 4, (m12 + m21) / s, (m02 - m20) / s];
  }
  const s = Math.sqrt(1 + m22 - m00 - m11) * 2;
  return [(m02 + m20) / s, (m12 + m21) / s, s / 4, (m10 - m01) / s];
}
function turnOf(q: Quat): { ahead: V3; up: V3 } {
  const [x, y, z, w] = q;
  const up: V3 = [2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x)];
  const back: V3 = [2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)];
  return { ahead: [-back[0], -back[1], -back[2]], up };
}
function slerp(a: Quat, b: Quat, k: number): Quat {
  let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
  const c: Quat = d < 0 ? [-b[0], -b[1], -b[2], -b[3]] : b;
  d = Math.abs(d);
  if (d > 0.9995) {
    const q = a.map((v, i) => v + (c[i]! - v) * k) as Quat;
    const n = Math.hypot(...q);
    return q.map((v) => v / n) as Quat;
  }
  const t = Math.acos(d);
  const [sa, sb] = [Math.sin((1 - k) * t) / Math.sin(t), Math.sin(k * t) / Math.sin(t)];
  return a.map((v, i) => v * sa + c[i]! * sb) as Quat;
}
/** The way between two directions a unit long, `k` of the angle from the first. */
function towards(a: V3, b: V3, k: number): V3 {
  const d = Math.max(-1, Math.min(1, dot(a, b)));
  const t = Math.acos(d);
  if (t < 1e-9) return a;
  const [sa, sb] = [Math.sin((1 - k) * t) / Math.sin(t), Math.sin(k * t) / Math.sin(t)];
  return unit(sum([a, sa], [b, sb]));
}

/**
 * The camera `u` of the way (0 to 1) from `a` to `b`: its height over the planet's radius by its logarithm (as fast in what one sees at every height),
 * the way round the planet as far along, eased at both ends; its view turned within `turn` of the way (its share), eased too.
 */
export function between(a: Craft, b: Craft, u: number, radius: number, turn: readonly [number, number] = [0, 1]): Craft {
  const k = eased(u);
  const kTurn = eased((u - turn[0]) / Math.max(1e-6, turn[1] - turn[0]));
  const [ha, hb] = [Math.max(1, Math.hypot(...a.at) - radius), Math.max(1, Math.hypot(...b.at) - radius)];
  const high = Math.exp(Math.log(ha) + (Math.log(hb) - Math.log(ha)) * k);
  const way = towards(unit(a.at), unit(b.at), k);
  return { at: [way[0] * (radius + high), way[1] * (radius + high), way[2] * (radius + high)], ...turnOf(slerp(quatOf(a), quatOf(b), kTurn)) };
}
