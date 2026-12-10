// What stands on the land, keyed by the planet (docs/PLANET_TERRAIN_PLAN.md phase 6): cubes of a lattice in space round it, of the planet's points
// P = R (d - UP) (look.ts lookPoint, m), those its sphere passes through, each holding what stands on its part of it. A place's things are drawn at
// random in its cube and kept where they fall within half a cube of the sphere, laid on it there: as many to the square metre everywhere, no face
// or seam of any grid on the land, the same wherever the chart is centred and whoever looks (TERRAIN_RULES section 8). Pure.
import type { V3 } from './globeMap.ts';

export type Cube = { i: number; j: number; k: number };
export const cubeKey = (c: Cube) => `${c.i},${c.j},${c.k}`;

/**
 * The cubes of that side (m) that hold some of the sphere of that radius within `reach` (m) of the planet's point `at` on it, each with how far its
 * middle is from it: the nearest first.
 */
export function cubesRound(at: V3, radius: number, side: number, reach: number): (Cube & { near: number })[] {
  const out: (Cube & { near: number })[] = [];
  const n = Math.ceil(reach / side) + 1;
  const [ci, cj, ck] = at.map((v) => Math.floor(v / side));
  // (Kept are those within half a side of the sphere; a cube's own points are within 0.87 of a side of its middle.)
  const shell = side * (0.5 + Math.sqrt(3) / 2);
  for (let i = ci! - n; i <= ci! + n; i++)
    for (let j = cj! - n; j <= cj! + n; j++)
      for (let k = ck! - n; k <= ck! + n; k++) {
        const m = [(i + 0.5) * side, (j + 0.5) * side, (k + 0.5) * side];
        if (Math.abs(Math.hypot(m[0]!, m[1]! + radius, m[2]!) - radius) > shell) continue;
        const near = Math.hypot(m[0]! - at[0], m[1]! - at[1], m[2]! - at[2]);
        if (near <= reach + side) out.push({ i, j, k, near });
      }
  return out.sort((a, b) => a.near - b.near);
}

/** A place drawn at random in the cube, kept within half its side of the sphere: the way to it from the planet's middle (the gate's frame); none outside. */
export function spotIn(c: Cube, side: number, radius: number, random: () => number): V3 | null {
  const v: V3 = [(c.i + random()) * side, (c.j + random()) * side + radius, (c.k + random()) * side];
  const r = Math.hypot(...v);
  return Math.abs(r - radius) > side / 2 ? null : [v[0] / r, v[1] / r, v[2] / r];
}

/** The way to a cube's middle, laid on the sphere. */
export function middleOf(c: Cube, side: number, radius: number): V3 {
  const v: V3 = [(c.i + 0.5) * side, (c.j + 0.5) * side + radius, (c.k + 0.5) * side];
  const r = Math.hypot(...v);
  return [v[0] / r, v[1] / r, v[2] / r];
}
/** A seed of the cube's own, for a stream of draws `n`. */
export function cubeSeed(c: Cube, n: number): number {
  let h = Math.imul(c.i, 374761393) ^ Math.imul(c.j, 668265263) ^ Math.imul(c.k, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) % 2147483647 || 1;
}
