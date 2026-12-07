// Vectors and turns (unit quaternions, x y z w as glTF has them) for the characters' bones. Pure.
export type V3 = readonly [number, number, number];
export type Quat = readonly [number, number, number, number];

export const RAD = Math.PI / 180;
export const TAU = Math.PI * 2;
export const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
export const mix = (a: number, b: number, t: number) => a + (b - a) * t;
/** 0 to 1, starting and ending gently. */
export const ease = (t: number) => {
  const c = clamp(t, 0, 1);
  return c * c * (3 - 2 * c);
};
/** 0 at `lo`, 1 at `hi`, gently. */
export const between = (lo: number, hi: number, v: number) => ease((v - lo) / (hi - lo));
/** How much of the way to a target something gets in `dt` s, catching up `rate` times a second. */
export const toward = (rate: number, dt: number) => 1 - Math.exp(-rate * dt);
/** Something on its way to a target, with a speed of its own: it starts and stops gently, and never swings past. */
export type Eased = { v: number; d: number };
export const eased = (v = 0): Eased => ({ v, d: 0 });
/** It `dt` s later, going to `to`, `rate` times a second or so. */
export function chase(s: Eased, to: number, rate: number, dt: number): Eased {
  const off = s.v - to;
  const k = s.d + rate * off;
  const e = Math.exp(-rate * dt);
  const v = to + (off + k * dt) * e;
  const d = (s.d - k * rate * dt) * e;
  return Math.abs(v - to) < 1e-5 && Math.abs(d) < 1e-4 ? { v: to, d: 0 } : { v, d };
}

export const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const scale = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const length = (a: V3) => Math.hypot(a[0], a[1], a[2]);
export const unit = (a: V3): V3 => {
  const n = length(a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};
export const mix3 = (a: V3, b: V3, t: number): V3 => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
/** `a` less what of it goes along the unit `n`. */
export const across = (a: V3, n: V3): V3 => add(a, n, -dot(a, n));

export const NO_TURN: Quat = [0, 0, 0, 1];
/** `a` after `b`: b's turn first, in a's frame (a parent's turn times its child's). */
export const times = (a: Quat, b: Quat): Quat => [
  a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
  a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
  a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
  a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
];
export const undo = (q: Quat): Quat => [-q[0], -q[1], -q[2], q[3]];
export const turn = (q: Quat, v: V3): V3 => {
  const [x, y, z, w] = q;
  const tx = 2 * (y * v[2] - z * v[1]);
  const ty = 2 * (z * v[0] - x * v[2]);
  const tz = 2 * (x * v[1] - y * v[0]);
  return [v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx];
};
export const about = (axis: V3, angle: number): Quat => {
  const s = Math.sin(angle / 2);
  return [axis[0] * s, axis[1] * s, axis[2] * s, Math.cos(angle / 2)];
};
export const turnX = (a: number): Quat => [Math.sin(a / 2), 0, 0, Math.cos(a / 2)];
export const turnY = (a: number): Quat => [0, Math.sin(a / 2), 0, Math.cos(a / 2)];
export const turnZ = (a: number): Quat => [0, 0, Math.sin(a / 2), Math.cos(a / 2)];
export const normal = (q: Quat): Quat => {
  const n = Math.hypot(q[0], q[1], q[2], q[3]) || 1;
  return [q[0] / n, q[1] / n, q[2] / n, q[3] / n];
};
/** From one turn to another, the short way round, as fast all the way. */
export function blend(a: Quat, b: Quat, t: number): Quat {
  if (t <= 0) return a;
  if (t >= 1) return b;
  const d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
  let [p, q] = [1 - t, t];
  const angle = Math.acos(Math.min(1, Math.abs(d)));
  if (angle > 0.05) [p, q] = [Math.sin(p * angle) / Math.sin(angle), Math.sin(q * angle) / Math.sin(angle)];
  if (d < 0) q = -q;
  return normal([a[0] * p + b[0] * q, a[1] * p + b[1] * q, a[2] * p + b[2] * q, a[3] * p + b[3] * q]);
}
/** The shortest turn that takes one way to another. */
export function arc(from: V3, to: V3): Quat {
  const d = dot(from, to);
  if (d < -0.99999) return about(unit(cross(Math.abs(from[0]) < 0.9 ? [1, 0, 0] : [0, 1, 0], from)), Math.PI);
  const c = cross(from, to);
  return normal([c[0], c[1], c[2], 1 + d]);
}
/** The turn whose x, y and z go these ways (at right angles). */
export function facing(x: V3, y: V3, z: V3): Quat {
  const t = x[0] + y[1] + z[2];
  if (t > 0) {
    const s = Math.sqrt(t + 1) * 2;
    return normal([(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, s / 4]);
  }
  if (x[0] > y[1] && x[0] > z[2]) {
    const s = Math.sqrt(1 + x[0] - y[1] - z[2]) * 2;
    return normal([s / 4, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]);
  }
  if (y[1] > z[2]) {
    const s = Math.sqrt(1 + y[1] - x[0] - z[2]) * 2;
    return normal([(y[0] + x[1]) / s, s / 4, (z[1] + y[2]) / s, (z[0] - x[2]) / s]);
  }
  const s = Math.sqrt(1 + z[2] - x[0] - y[1]) * 2;
  return normal([(z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4, (x[1] - y[0]) / s]);
}
/** The part of a turn that is about the unit `axis` (a forearm's twist). */
export function twistOf(q: Quat, axis: V3): Quat {
  const d = q[0] * axis[0] + q[1] * axis[1] + q[2] * axis[2];
  const n = Math.hypot(d, q[3]);
  return n < 1e-6 ? NO_TURN : [(axis[0] * d) / n, (axis[1] * d) / n, (axis[2] * d) / n, q[3] / n];
}
/** Seen in a mirror: left for right. */
export const mirrored = (q: Quat): Quat => [q[0], -q[1], -q[2], q[3]];
/** The shortest way from one angle to another. */
export const turnTo = (from: number, to: number) => Math.atan2(Math.sin(to - from), Math.cos(to - from));
