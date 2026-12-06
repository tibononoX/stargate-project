// The clouds that rise, as sprites (drawn by lib/glDecks.ts; the owner's request, 2026-12-05: varied heaped shapes
// with a cloudy feel rather than solid 3D ones): every cell of an endless field on the low deck's plane may hold a
// cloud, its place in its cell, its size and its look its own (hashed from the cell, so nothing repeats); the weather
// lets a share of them form (lib/skyDecks.ts Convection), the first the tallest. Each one the gate sees becomes a
// sprite: where its base stands on the screen (the sky's projection, lib/skyProjection.ts), as wide as its distance
// makes it, as tall as its own proportions (the eye's, not the projection's: drawn upright, a tower never leans), seen
// from below when it is high overhead. Far to near, so that the near ones hide the far; none the far air hides
// whole. Pure.
import { airThrough, type Air, type Convection } from './skyDecks.ts';

/** The view the sprites are placed in: its width (px) and horizon's height, the scene's width, the projection's scales. */
export type HeapView = { vw: number; horizon: number; width: number; across: number; up: number };

/**
 * A sprite's numbers, as the shader takes them: its base's middle on the screen (px), its half width and height (px);
 * its look's seed, its height over its width, its distance (km), its bearing (radians, 0 ahead, right positive); how
 * thick it is (0 a thin wisp, white through; 1 a kilometre and a half or more, its base grey), how much it is seen
 * from below, its lean downwind (-1 to 1 across the screen), its anvil; its width (km), what falls from it (0 to 1),
 * how far down the ground is below its base (in its half widths, as drawn), one unused.
 */
export const HEAP_FLOATS = 16;

/** A cell's own number for `k` (0 to 1). */
export function cellHash(i: number, j: number, k: number): number {
  let h = Math.imul(i | 0, 0x27d4eb2d) ^ Math.imul(j | 0, 0x165667b1) ^ Math.imul(k | 0, 0x9e3779b1);
  h = Math.imul(h ^ (h >>> 15), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  h ^= h >>> 16;
  return (h >>> 0) / 4294967296;
}

/**
 * The sprites of the clouds that rise, far to near (`HEAP_FLOATS` numbers each), at most `max` (the nearest); none
 * that `air` hides whole (lib/skyDecks.ts airThrough: hardly any of its top's light comes through).
 */
export function heapSprites(cv: Convection, offset: readonly [number, number], view: HeapView, air?: Air, max = 1500): Float32Array {
  if (cv.share < 0.003) return new Float32Array(0);
  const cell = cv.cell;
  // As far as a cloud still shows as a few pixels (and no farther than the far air lets anything through).
  const reach = Math.min(110, 45 * cell);
  const scale = view.vw * view.across;
  const [ox, oz] = offset;
  const wind = Math.hypot(cv.wind[0], cv.wind[1]);
  const wx = wind > 0 ? cv.wind[0] / wind : 0;
  const wz = wind > 0 ? cv.wind[1] / wind : 0;
  const list: { d: number; v: number[] }[] = [];
  for (let j = Math.floor((oz - 0.35 * reach) / cell); j <= Math.ceil((oz + reach) / cell); j++)
    for (let i = Math.floor((ox - reach) / cell); i <= Math.ceil((ox + reach) / cell); i++) {
      const id = cellHash(i, j, 0);
      if (id >= cv.share) continue;
      const x = (i + 0.15 + 0.7 * cellHash(i, j, 1)) * cell - ox;
      const z = (j + 0.15 + 0.7 * cellHash(i, j, 2)) * cell - oz;
      const dist = Math.hypot(x, cv.base, z);
      if (dist > reach) continue;
      const dx = x / dist;
      const dy = cv.base / dist;
      const dz = z / dist;
      // Behind the view (the projection's far side).
      if (dz < -0.6) continue;
      const X = dx / (1 + dz);
      const Y = dy / (1 + dz);
      const px = view.vw / 2 + X * scale;
      // A radian there, in pixels (the projection grows away from its middle).
      const perRad = (scale * (1 + X * X + Y * Y)) / 2;
      const size = cellHash(i, j, 3);
      const width = (0.45 + 0.4 * size) * cell * 0.85;
      const half = (width / 2 / dist) * perRad;
      // (Its sprite reaches past its width: a leaning crown, an anvil.)
      if (half < 0.7 || px + 5 * half < 0 || px - 5 * half > view.width) continue;
      const rank = 1 - id / cv.share;
      // The first to form the tallest; a small one low too (a cloud grows as deep as it is wide, about).
      const whole = Math.min(cv.top * (0.5 + 0.5 * rank * rank), cv.cap - cv.base) * (0.55 + 0.45 * size);
      const tall = Math.min(3, Math.max(0.22, whole / width));
      // High overhead it is seen from below: its sides foreshortened, its flat base more of it.
      const elevation = Math.asin(dy);
      const below = Math.min(1, Math.max(0, (elevation - 0.35) / 0.8));
      const height = 2 * tall * half * (1 - 0.5 * below);
      const py = view.horizon - Y * view.horizon * view.up;
      const bearing = Math.atan2(x, z);
      // Downwind across the screen: the wind's share along the cloud's own right.
      const lean = wx * Math.cos(bearing) - wz * Math.sin(bearing);
      const anvil = cv.anvil * Math.min(1, Math.max(0, (cv.top * (0.5 + 0.5 * rank * rank)) / (cv.cap - cv.base) - 0.85) / 0.15);
      const thick = Math.min(1, whole / 1.5);
      // The deep ones rain, three in five of them; seen from the side only (overhead it rains on the gate).
      const deep = Math.min(1, Math.max(0, (whole - 2.2) / 2.5));
      const falls = cellHash(i, j, 5) < 0.6 ? cv.rain * deep * Math.max(0, 1 - 3 * below) : 0;
      // A far one's base drawn higher than the sky's drawing, which squeezes its height, would put it: else its rain is
      // a line on the horizon.
      const raised = 1 + 1.8 * falls * Math.min(1, Math.max(0, (0.3 - elevation) / 0.18));
      const base = view.horizon - (view.horizon - py) * raised;
      const ground = falls > 0 ? ((view.horizon - base) * 2 * tall) / Math.max(1, height) : 0;
      // (Drawn fading out below a third of its light through: lost in the air below a hundredth.)
      if (air && airThrough(air, dist, cv.base + whole) < 0.01) continue;
      list.push({ d: dist, v: [px, base, half, height, Math.floor(cellHash(i, j, 4) * 997), tall, dist, bearing, thick, below, lean, anvil, width, falls, ground, 0] });
    }
  list.sort((a, b) => a.d - b.d);
  const kept = list.slice(0, max).reverse();
  const out = new Float32Array(kept.length * HEAP_FLOATS);
  kept.forEach((s, n) => out.set(s.v, n * HEAP_FLOATS));
  return out;
}
