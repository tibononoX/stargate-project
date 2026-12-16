// The tree maker's ground (the owner, 2026-12-16: "Can you add some slanted terrain in the viewer, so it's not all flat?"): flat, hills or a mountain side, one formula here and in the
// shaders; and how a tree meets it: a standing one upright, its roots bent to the slope; one that lies, or its fallen top, along it ("will those lay flat on a slanted terrain?"),
// tilted as a trunk is that rests on the ground at both its ends, or on a hump between. What phase 4 is to do with the game's own heights: three of them for each that lies. Pure.
type V3 = readonly [number, number, number];
export type Land = 'flat' | 'hills' | 'steep';
/** How high its hills are, and its mountain side, against the formula's own. */
export const LANDS: Record<Land, readonly [number, number]> = { flat: [0, 0], hills: [1, 0], steep: [0.7, 1] };

/** How high the ground is there, m; 0 at its middle. */
export function landAt(land: Land, x: number, z: number): number {
  const [hills, side] = LANDS[land];
  return hills * (4.4 * (Math.sin(0.052 * x + 0.021 * z + 0.6) - Math.sin(0.6)) + 2.6 * Math.sin(0.071 * z - 0.033 * x)) + side * 27 * Math.sin(0.0094 * x + 0.0126 * z);
}
/** The same for the shaders: `u_land` its two heights. */
export const LAND_GLSL = `uniform vec2 u_land;
float landAt(vec2 p) {
  return u_land.x * (4.4 * (sin(0.052 * p.x + 0.021 * p.y + 0.6) - sin(0.6)) + 2.6 * sin(0.071 * p.y - 0.033 * p.x)) + u_land.y * 27.0 * sin(0.0094 * p.x + 0.0126 * p.y);
}`;
/** How it slopes there, m a metre along x and along z. */
export function slopeAt(land: Land, x: number, z: number): [number, number] {
  return [(landAt(land, x + 0.5, z) - landAt(land, x - 0.5, z)), (landAt(land, x, z + 0.5) - landAt(land, x, z - 0.5))];
}
/** The slope a tree is laid by, whose wood lies as far as `end` from its foot (none: it stands): the ground's, but along its trunk from end to end, over any hump between. */
export const leanOf = (land: Land, x: number, z: number, end?: readonly [number, number]): [number, number] => leanOn((a, b) => landAt(land, a, b), slopeAt(land, x, z), x, z, end);
/** The same on any ground, by how high it is at a place and how it slopes there (Play in 3D's: camera/forest.ts). */
export function leanOn(highAt: (x: number, z: number) => number, g: [number, number], x: number, z: number, end?: readonly [number, number]): [number, number] {
  const far = end ? Math.hypot(...end) : 0;
  if (!end || far < 0.5) return g;
  const d = [end[0] / far, end[1] / far] as const, foot = highAt(x, z), up = (highAt(x + end[0], z + end[1]) - foot) / far;
  const hump = highAt(x + end[0] / 2, z + end[1] / 2) - foot - (up * far) / 2, along = up + (2 * Math.max(0, hump - 0.1)) / far - (g[0] * d[0] + g[1] * d[1]);
  return [g[0] + d[0] * along, g[1] + d[1] * along];
}
/** Where a line from the eye meets the ground, if it does within 500 m. */
export function metAt(land: Land, from: V3, way: V3): [number, number] | null {
  const over = (t: number) => from[1] + way[1] * t - landAt(land, from[0] + way[0] * t, from[2] + way[2] * t);
  for (let t = 1; t < 500; t += 1) {
    if (over(t) > 0) continue;
    let [a, b] = [t - 1, t];
    for (let k = 0; k < 12; k++) over((a + b) / 2) > 0 ? (a = (a + b) / 2) : (b = (a + b) / 2);
    return [from[0] + way[0] * b, from[2] + way[2] * b];
  }
  return null;
}
