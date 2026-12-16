// Where a dead tree's thick wood is broken (ageing.ts; the owner, 2026-12-16: "make the dead trunk cut/split/fallen instead" of a whisker on a stump): what a break takes off its
// surface (wood.ts cuts it away), torn along the grain, its inside showing. No
// separate splinters stood on it: they looked like spikes (the owner, the same day: "Don't add those spikes"). Pure.
import { cross, dot, sub, unit, type V3 } from './growth.ts';

/** A break: where, which way is gone, how thick its wood is there, its own number; `rough`, how long its splinters are against that; `open`: split along in place of across, a cleft so
 * much wider each metre up, its two faces `across` one another. */
export type Cut = { p: V3; way: V3; r: number; seed: number; rough: number; across?: V3; open?: number };

const hash = (a: number, b: number, c: number) => {
  let h = (Math.imul(a, 374761393) ^ Math.imul(b, 668265263) ^ Math.imul(c, 2147483647 - 58)) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177) >>> 0;
  return ((h ^ (h >>> 16)) >>> 0) / 2 ** 32;
};
const sidesOf = (way: V3): [V3, V3] => {
  const u = unit(cross(way, Math.abs(way[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
  return [u, cross(way, u)];
};
/** How high its splinters stand there, in its own radius: points each a cone, taller on the side it tore from. */
function splinters(x: number, y: number, seed: number): number {
  const s = 0.5, [i, j] = [Math.floor(x / s), Math.floor(y / s)];
  let top = -0.3;
  for (let a = -1; a <= 1; a++)
    for (let b = -1; b <= 1; b++) {
      const [u, v, h] = [hash(i + a, j + b, seed), hash(i + a, j + b, seed + 17), hash(i + a, j + b, seed + 41)];
      top = Math.max(top, 0.95 * h * h - 1.7 * Math.hypot(x - (i + a + u) * s, y - (j + b + v) * s));
    }
  const a = 6.28 * hash(seed, 3, 5);
  return top + 0.4 * (x * Math.cos(a) + y * Math.sin(a));
}

/** A break ready to ask: at a place, more than 0 where the wood is gone, m; how far round it it counts. */
export function cutter(c: Cut): { at: (p: V3) => number; far: number } {
  const [u, v] = sidesOf(c.way);
  if (c.across && c.open) {
    const { across, open } = c, along = cross(c.way, across);
    return {
      far: 30,
      at: (p) => {
        const d = sub(p, c.p), y = dot(d, c.way), x = dot(d, across), z = dot(d, along);
        if (Math.abs(z) > 3 * c.r) return -Infinity;
        // (Torn along its grain: its faces wave a little, the same on both.)
        return open * y - Math.abs(x + 0.1 * c.r * Math.sin(5 * y + c.seed) + 0.14 * c.r * (hash(Math.floor((z / c.r) * 3), 0, c.seed) - 0.5));
      },
    };
  }
  // (By the ground it takes its roots' flare with it; higher up, not the boughs that rise beside it.)
  const wide = c.p[1] < 3 * c.r ? 2.6 : 1.45;
  return {
    far: (wide + 1) * c.r,
    at: (p) => {
      const d = sub(p, c.p), y = dot(d, c.way), [x, z] = [dot(d, u) / c.r, dot(d, v) / c.r], out = Math.hypot(x, z), k = Math.min(1, 1 / (out || 1));
      return out > wide || y > 2.4 * c.r ? -Infinity : y - c.r * c.rough * splinters(x * k, z * k, c.seed);
    },
  };
}
