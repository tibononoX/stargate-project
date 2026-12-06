// The lenses' field (lib/glDecks.ts): a square of GRID × GRID cells that tiles, made once, a lens a cell, a smooth
// disc round a point of its cell, within it (two that overlapped cut each other off along a line where the one not
// shown was the thicker). Red: how far from the lens's middle (0 there, 1 / LENS_PAST at its rim): the shader makes its
// thickness from it (lensThickness). The thickness itself, kept here, ended in steps a texel long: between a texel with
// some and one with none, the card found some all the way. Green: its number, its place in the order they form (0 to
// 1: a weather with a share s of the cells holding a lens shows those under s; 1 where there is none), kept past its
// rim. Pure.
import { seededRandom } from '@stargate/shared';

/** Cells across the field (a lens each). */
export const GRID = 8;
/** Its side, texels. */
export const LENS_SIZE = 256;
/** How far a lens spreads round its middle, cells: within its cell (a texel to spare), its middle never nearer its edge. */
const REACH = 0.335;
/** How far past its rim the field goes on (its reach's share): some texels. */
export const LENS_PAST = 1.25;

let made: { seed: number; texels: Uint8Array } | null = null;

/** The field's texels (RGBA, LENS_SIZE square, rows from the top): seeded, so every page makes the same; made once. */
export function lensCells(seed = 7): Uint8Array {
  if (made && made.seed === seed) return made.texels;
  const random = seededRandom(seed, 1);
  const middles = Array.from({ length: GRID * GRID }, () => ({ x: 0.35 + 0.3 * random(), y: 0.35 + 0.3 * random(), id: random() }));
  const size = LENS_SIZE;
  const per = size / GRID;
  const texels = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const u = (x + 0.5) / per;
      const v = (y + 0.5) / per;
      let nearest = LENS_PAST;
      let id = 1;
      for (let oy = -1; oy <= 1; oy++)
        for (let ox = -1; ox <= 1; ox++) {
          const gx = Math.floor(u) + ox;
          const gy = Math.floor(v) + oy;
          const m = middles[(((gy % GRID) + GRID) % GRID) * GRID + (((gx % GRID) + GRID) % GRID)]!;
          const d = Math.hypot(u - (gx + m.x), v - (gy + m.y)) / REACH;
          if (d < nearest) {
            nearest = d;
            id = m.id;
          }
        }
      const i = (y * size + x) * 4;
      texels[i] = Math.round((nearest / LENS_PAST) * 255);
      texels[i + 1] = Math.round(id * 255);
      texels[i + 3] = 255;
    }
  made = { seed, texels };
  return texels;
}

/** How thick a lens is where the field's red reads `red` (0 to 1): 1 at its middle, thinning to 0 at its rim. As the shader has it. */
export function lensThickness(red: number): number {
  const off = red * LENS_PAST;
  return Math.pow(Math.max(0, 1 - off * off), 0.6);
}
