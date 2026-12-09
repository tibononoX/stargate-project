// The free camera's flight (CameraTrial.tsx; the owner's request, 2026-12-09: "not tied to the planet but able to move freely", to test the
// planet's rendering): where it is in space, from the planet's middle (m), which way it looks and which way is its own up; it turns about its own
// axes (round, up and down, rolling), goes straight wherever it looks, never carried round the planet nor levelled with the land under it unless
// asked (`levelled`). The renderer still takes it as the land lies under it (globe.ts Flyer: the way to it, its height, its yaw and pitch there),
// with its roll. Pure.
import { RADIUS, frameAt, type Flyer, type V3 } from './globe.ts';

/** A flying eye: where it is from the planet's middle (m), the way ahead, its own up (both of length 1, square to each other). */
export type Craft = { at: V3; ahead: V3; up: V3 };

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
/** v turned about the axis k (length 1) by so many radians, right-handed. */
export function about(v: V3, k: V3, angle: number): V3 {
  const [c, s] = [Math.cos(angle), Math.sin(angle)];
  const kv = cross(k, v);
  const along = dot(k, v) * (1 - c);
  return [v[0] * c + kv[0] * s + k[0] * along, v[1] * c + kv[1] * s + k[1] * along, v[2] * c + kv[2] * s + k[2] * along];
}
/** Its way ahead and up made of length 1 and square again (turning adds up small errors). */
const squared = (c: Craft): Craft => {
  const ahead = unit(c.ahead);
  return { at: c.at, ahead, up: unit(add(c.up, ahead, -dot(c.up, ahead))) };
};
/** Its right. */
export const rightOf = (c: Craft): V3 => cross(c.ahead, c.up);

/** The land's frame over there, but never quite at the gate's far side, where it has none. */
const landFrame = (up: V3) => frameAt(up[1] < -1 + 1e-9 ? unit([1e-4, up[1], 0]) : up);
const into = (f: readonly V3[], v: V3): V3 => [0, 1, 2].map((i) => f[0]![i]! * v[0] + f[1]![i]! * v[1] + f[2]![i]! * v[2]) as unknown as V3;
const outOf = (f: readonly V3[], v: V3): V3 => [dot(f[0]!, v), dot(f[1]!, v), dot(f[2]!, v)];

/** A flyer as the land lies under it (and its roll, radians: its up turned to its right) made a craft. */
export function craftOf(f: Flyer, roll = 0): Craft {
  const frame = landFrame(f.up);
  const [sy, cy, sp, cp] = [Math.sin(f.yaw), Math.cos(f.yaw), Math.sin(f.pitch), Math.cos(f.pitch)];
  const ahead: V3 = [-sy * cp, -sp, -cy * cp];
  const right: V3 = [cy, 0, -sy];
  const up: V3 = [-sy * sp, cp, -cy * sp];
  const rolled = add(up.map((v) => v * Math.cos(roll)) as unknown as V3, right, Math.sin(roll));
  return squared({ at: f.up.map((v) => v * (RADIUS + f.y)) as unknown as V3, ahead: into(frame, ahead), up: into(frame, rolled) });
}

/** A craft as the renderer takes it: the way to it, how high it is (m, over the planet's radius), its yaw and pitch as the land lies there, its roll. */
export function flyerOf(c: Craft): Flyer & { roll: number } {
  const far = Math.hypot(...c.at);
  const up = unit(c.at);
  const frame = landFrame(up);
  const ahead = outOf(frame, c.ahead);
  const own = outOf(frame, c.up);
  // (Never quite straight up or down: there its yaw is its roll.)
  const pitch = Math.max(-Math.PI / 2 + 1e-6, Math.min(Math.PI / 2 - 1e-6, -Math.asin(Math.max(-1, Math.min(1, ahead[1])))));
  const yaw = Math.atan2(-ahead[0], -ahead[2]);
  const [sy, cy, sp, cp] = [Math.sin(yaw), Math.cos(yaw), Math.sin(pitch), Math.cos(pitch)];
  const roll = Math.atan2(dot(own, [cy, 0, -sy]), dot(own, [-sy * sp, cp, -cy * sp]));
  return { up, y: far - RADIUS, yaw, pitch, roll };
}

/**
 * Turned: round (radians, left), up and down (down), rolled (to its right), about its own axes; `level`: the land's up under it, to turn round it
 * instead and keep its horizon level (no roll, never over straight up or down).
 */
export function turned(c: Craft, yaw: number, pitch: number, roll: number, level: V3 | null = null): Craft {
  let { ahead, up } = c;
  if (level) {
    ahead = about(ahead, level, yaw);
    const right = unit(cross(ahead, level));
    const tilted = about(ahead, right, -pitch);
    // (Kept a degree off straight up or down.)
    if (Math.abs(dot(tilted, level)) < Math.cos((1 * Math.PI) / 180)) ahead = tilted;
    const side = unit(cross(ahead, level));
    return squared({ at: c.at, ahead, up: cross(side, ahead) });
  }
  ahead = about(ahead, up, yaw);
  const right = cross(ahead, up);
  [ahead, up] = [about(ahead, right, -pitch), about(up, right, -pitch)];
  up = about(up, ahead, roll);
  return squared({ at: c.at, ahead, up });
}

/** Rolled back towards level with the land under it by so much of the way (0 to 1). */
export function levelled(c: Craft, k: number): Craft {
  const ground = unit(c.at);
  if (Math.abs(dot(c.ahead, ground)) > 0.9999) return c;
  const side = unit(cross(c.ahead, ground));
  const flat = cross(side, c.ahead);
  return squared({ at: c.at, ahead: c.ahead, up: unit(add(c.up.map((v) => v * (1 - k)) as unknown as V3, flat, k)) });
}

/** Gone so far straight (m: to its right, its own up, ahead). */
export function moved(c: Craft, by: V3): Craft {
  const right = rightOf(c);
  return { ...c, at: add(add(add(c.at, right, by[0]), c.up, by[1]), c.ahead, by[2]) };
}

/** Put at so many m over the planet's radius, the same way from its middle. */
export function atHeight(c: Craft, y: number): Craft {
  const up = unit(c.at);
  return { ...c, at: up.map((v) => v * (RADIUS + y)) as unknown as V3 };
}
