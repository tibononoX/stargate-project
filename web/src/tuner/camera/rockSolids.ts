// What whoever walks meets of the rocks round them in Play in 3D (docs/land-up-close-plan/14-the-rocks.md): each piece of each rock where it lies, turned and
// laid as it is drawn, its outline seen from above and its top there (lib/character/ground.ts Solid's `poly` and `surface`); the ground they make where one
// stands on them; round posts for what is round (a stump, a trunk). Before, each was a square post as wide as its ball, along the chart's axes. Pure.
import type { Solid } from '../../lib/character/ground.ts';
import { SHAPE_SIDE, type RockShape } from '../rocks/make.ts';

/**
 * What one gets up onto in Play in 3D without a jump, m (lib/character/ground.ts `Ground.step`; the owner, 2026-12-14: "anything close to the ground ...
 * shouldn't stop the player and let him "bump" up smoothly (like if he's walking up stairs)"): as high as his knee, risen onto smoothly where it is more
 * than a step (lib/character/moves.ts `RISE`). The 2D game keeps its step, 0.22.
 */
export const BUMP = 0.3;
/** A rock where it lies: its foot on the chart, m; how big; from its own frame to the world's, nine numbers by columns (thingsGlsl.ts laidOf); its shape. */
export type RockHere = { x: number; y: number; z: number; size: number; to: readonly number[]; shape: RockShape };
type At = { x: number; z: number };

/** How high a shape's top is over a place of its own frame, of its model; under 0: none of it there. Between its grid's cells, as their heights go. */
export function heightIn(shape: RockShape, x: number, z: number): number {
  const { heights, half } = shape;
  const cell = (2 * half) / SHAPE_SIDE;
  const [u, v] = [(x + half) / cell - 0.5, (z + half) / cell - 0.5];
  const [i, j] = [Math.round(u), Math.round(v)];
  if (i < 0 || j < 0 || i >= SHAPE_SIDE || j >= SHAPE_SIDE || heights[j * SHAPE_SIDE + i]! < 0) return -1;
  const [i0, j0] = [Math.floor(u), Math.floor(v)];
  let [sum, weight] = [0, 0];
  for (const [a, b] of [[0, 0], [1, 0], [0, 1], [1, 1]] as const) {
    const [ci, cj] = [i0 + a, j0 + b];
    if (ci < 0 || cj < 0 || ci >= SHAPE_SIDE || cj >= SHAPE_SIDE) continue;
    const h = heights[cj * SHAPE_SIDE + ci]!;
    const w = (a ? u - i0 : 1 - (u - i0)) * (b ? v - j0 : 1 - (v - j0));
    if (h < 0 || w <= 0) continue;
    sum += h * w;
    weight += w;
  }
  return weight > 0 ? sum / weight : heights[j * SHAPE_SIDE + i]!;
}

/**
 * How high a rock's top is over a place of the chart, m; -Infinity: none of it there. The way straight down there, taken into its own frame and met with its top:
 * a few steps, for it leans a little at most.
 */
export function rockTopAt(r: RockHere, x: number, z: number): number {
  const { to: m, size, shape } = r;
  const [dx, dz] = [x - r.x, z - r.z];
  let t = 0;
  for (let k = 0; k < 3; k++) {
    const h = heightIn(shape, (m[0]! * dx + m[1]! * t + m[2]! * dz) / size, (m[6]! * dx + m[7]! * t + m[8]! * dz) / size);
    if (h < 0) return -Infinity;
    t = (h * size - m[3]! * dx - m[5]! * dz) / m[4]!;
  }
  return r.y + t;
}
/** The highest of the rocks' tops over a place of the chart, m; -Infinity: no rock there. */
export const rocksTopAt = (rocks: readonly RockHere[], x: number, z: number) => rocks.reduce((top, r) => Math.max(top, rockTopAt(r, x, z)), -Infinity);
/** Whether a foot at a place of the chart is on a rock, the land there `land` m high: a step there sounds of rock (hearing.ts tellSteps). */
export const onRockAt = (rocks: readonly RockHere[], x: number, z: number, land: number) => rocksTopAt(rocks, x, z) > land + 0.02;

/** A point of a rock's own frame where it is in the world (on the chart). */
const placed = (r: RockHere, p: ArrayLike<number>, k: number) => {
  const [m, s] = [r.to, r.size];
  const [x, y, z] = [p[k]!, p[k + 1]!, p[k + 2]!];
  return { x: r.x + s * (m[0]! * x + m[3]! * y + m[6]! * z), y: r.y + s * (m[1]! * x + m[4]! * y + m[7]! * z), z: r.z + s * (m[2]! * x + m[5]! * y + m[8]! * z) };
};
/** A set of points' outline seen from above (Andrew's monotone chain), going one way round. */
function hullOf(points: At[]): At[] {
  const sorted = [...points].sort((a, b) => a.x - b.x || a.z - b.z);
  const turn = (o: At, a: At, b: At) => (a.x - o.x) * (b.z - o.z) - (a.z - o.z) * (b.x - o.x);
  const chain = (list: At[]) => {
    const out: At[] = [];
    for (const p of list) {
      while (out.length >= 2 && turn(out[out.length - 2]!, out[out.length - 1]!, p) <= 0) out.pop();
      out.push(p);
    }
    return out.slice(0, -1);
  };
  return [...chain(sorted), ...chain([...sorted].reverse())];
}
/**
 * Each piece of the rocks as whoever walks meets it, in their space (`shift`: theirs from the chart's): its outline where it lies, its top over each place of it.
 * Each rock's made once where it is in that space (a dozen made each frame took some 0.15 ms).
 */
export function rockSolids(rocks: readonly RockHere[], shift: At): Solid[] {
  if (MADE.size > 400) MADE.clear();
  return rocks.flatMap((r) => {
    const key = `${r.x},${r.z},${r.size},${shift.x},${shift.z}`;
    const had = MADE.get(key);
    if (had?.shape === r.shape) return had.solids;
    const solids = piecesOf(r, shift);
    MADE.set(key, { shape: r.shape, solids });
    return solids;
  });
}
const MADE = new Map<string, { shape: RockShape; solids: Solid[] }>();
function piecesOf(r: RockHere, shift: At): Solid[] {
  return r.shape.pieces.map(({ outline, peak }): Solid => {
    const hull = hullOf(Array.from({ length: outline.length / 3 }, (_, i) => placed(r, outline, 3 * i))).map((p) => ({ x: p.x + shift.x, z: p.z + shift.z }));
    const top = placed(r, peak, 0).y;
    return {
      x0: Math.min(...hull.map((p) => p.x)),
      x1: Math.max(...hull.map((p) => p.x)),
      z0: Math.min(...hull.map((p) => p.z)),
      z1: Math.max(...hull.map((p) => p.z)),
      top0: top,
      top1: top,
      poly: hull.flatMap((p) => [p.x, p.z]),
      surface: (x, z) => rockTopAt(r, x - shift.x, z - shift.z),
    };
  });
}
/** Something round (a stump, a trunk) as whoever walks meets it, in their space: a post of eight sides round its middle, so tall none climbs it. */
export function roundSolid(x: number, z: number, r: number, shift: At): Solid {
  const poly = Array.from({ length: 16 }, (_, k) => ((a) => (k % 2 ? z + shift.z + r * Math.sin(a) : x + shift.x + r * Math.cos(a)))(((k >> 1) * Math.PI) / 4));
  return { x0: x + shift.x - r, x1: x + shift.x + r, z0: z + shift.z - r, z1: z + shift.z + r, top0: 99, top1: 99, poly };
}
