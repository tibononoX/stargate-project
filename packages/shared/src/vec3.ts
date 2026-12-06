// Directions and places in three dimensions, for the star systems' bodies (bodies.ts, ephemeris.ts). Pure.
export type Vec3 = [number, number, number];

export const add3 = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub3 = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const dot3 = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross3 = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const scale3 = (a: Vec3, k: number): Vec3 => [a[0] * k, a[1] * k, a[2] * k];
export const length3 = (a: Vec3) => Math.hypot(a[0], a[1], a[2]);
export const unit3 = (a: Vec3): Vec3 => scale3(a, 1 / (length3(a) || 1));

/** Where a body is round what it goes round, `angle` from its orbit's nearest point (AU). */
export function orbitAt(orbit: { distance: number; e: number; p: Vec3; q: Vec3 }, angle: number): Vec3 {
  const r = (orbit.distance * (1 - orbit.e ** 2)) / (1 + orbit.e * Math.cos(angle));
  const c = r * Math.cos(angle);
  const s = r * Math.sin(angle);
  return [orbit.p[0] * c + orbit.q[0] * s, orbit.p[1] * c + orbit.q[1] * s, orbit.p[2] * c + orbit.q[2] * s];
}
