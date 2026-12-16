// How the rivers near one wind, and how a braided one parts (the owner, 2026-12-16: "the rivers need improvements"; docs/biomes-plan/12). The map keeps a river as how far
// off its middle each cell is (nearWater.ts), its cells some 300 to 600 m wide: a river narrower than a hundred metres or so had no bend of its own there
// (valleys.ts WAVES_SEEN), and ran as straight as a canal. So its numbers are read a little aside of the place itself, by the planet's own noise there: the same for every
// river, so that they still meet where they did. One rule for the card (RIVER_BENDS_GLSL, terrainGlsl.ts landAt) and the land walked on (globe.ts): A CHANGE TO ONE
// IS A CHANGE TO THE OTHER. Pure.
import { LATTICES, SPREAD, softAt } from './relief.ts';
import { THREADS_AT, WIDE_AT, YET, type WaterHere } from './nearWater.ts';

/**
 * Its bends, the widest first: each a lattice of relief.ts LATTICES (some half a bend's wavelength: TERRAIN_RULES 3.10, 7 to 12 of its widths), and how far aside it takes a
 * river at most, of its size: gentle enough together that a river bends and seldom doubles back on itself. `salt`: its noises', two each. `edge`: none at the edge of the map's
 * faces, whose ways turn there, all of it so many of its finest cells in.
 */
export const BENDS = { of: [[11, 0.1], [12, 0.2], [13, 0.22], [0, 0.14], [1, 0.1], [2, 0.06]], salt: 2090, edge: 6 } as const;
/** The farthest they ever take one, m: well within what the land's pieces hold round them (relief.ts SHAPE.ring). */
export const BENDS_MOST = BENDS.of.reduce((sum, [i, by]) => sum + by * LATTICES[i]! * SPREAD, 0);
/** How far aside of the planet's point q its rivers are read, m along its map's face's two ways. GLSL bendsAt: the same. */
export function bendsAt(q: readonly [number, number, number]): [number, number] {
  let [s, t] = [0, 0];
  BENDS.of.forEach(([i, by], k) => {
    s += 2 * by * LATTICES[i]! * (softAt(q, i, BENDS.salt + 2 * k) - 0.5);
    t += 2 * by * LATTICES[i]! * (softAt(q, i, BENDS.salt + 2 * k + 1) - 0.5);
  });
  return [s, t];
}
/** How much of it at a place of a face `size` of its finest cells wide: none at its edge. GLSL bendsAt: the same. */
export const bendsIn = (x: number, y: number, size: number) => {
  const t = Math.min(1, Math.max(0, Math.min(x, y, size - x, size - y) / BENDS.edge));
  return t * t * (3 - 2 * t);
};
/** Its rivers read aside (`aside`), in place of its own: their offs, widths and beds, their threads, how much of a river each is yet; its lakes, its salt and its calm its own. */
export function bent(own: WaterHere, aside: WaterHere): WaterHere {
  const out = Float32Array.from(own);
  for (const k of [4, 5, 6, 8, 9, 10, THREADS_AT, YET, YET + 1]) out[k] = aside[k]!;
  return out;
}

/**
 * A braided river's threads of water, winding between its bars: where a noise some `size` of its half width across (between the two `lattices` next to that)
 * crosses its middle, so that each runs on and meets the others.
 */
export const THREADING = { size: 1.7, lattices: [2, 1, 0, 13, 12], salt: 2110 } as const;
const SIZES = THREADING.lattices.map((i) => LATTICES[i]!);
/** How far off a thread's middle a place in a braided river's bed is, 0 to 1 (0.5 where it has none to ask for). GLSL threadOf: the same. */
export function threadAt(q: readonly [number, number, number], w: WaterHere): number {
  if (!(w[THREADS_AT]! > 0)) return 0.5;
  const size = Math.max(SIZES[0]! * 1.0001, Math.min(SIZES.at(-1)! * 0.9999, THREADING.size * Math.max(...WIDE_AT.map((k, i) => w[k]! * w[YET + i]!))));
  let k = 0;
  while (k < SIZES.length - 2 && SIZES[k + 1]! < size) k++;
  const by = Math.log(size / SIZES[k]!) / Math.log(SIZES[k + 1]! / SIZES[k]!);
  const n = (j: number) => softAt(q, THREADING.lattices[j]!, THREADING.salt + j);
  return Math.min(1, Math.abs(2 * ((1 - by) * n(k) + by * n(k + 1)) - 1));
}

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const n = BENDS.of.length;
/** GLSL: the same (after relief.ts RELIEF_GLSL, nearWater.ts NEAR_WATER_GLSL and terrainGlsl.ts's place being read), q the step from the middle's point; `bendsAt` in the map's finest cells. */
export const RIVER_BENDS_GLSL = (faceCells: number) => `
const int BEND_LAT_[${n}] = int[${n}](${BENDS.of.map(([i]) => i).join(', ')});
const float BEND_BY_[${n}] = float[${n}](${BENDS.of.map(([, by]) => f(by)).join(', ')});
vec2 bendsAt(vec3 q) {
  vec2 by = vec2(0.0);
  for (int k = 0; k < ${n} + u_zero; k++) {
    int i = BEND_LAT_[k];
    by += 2.0 * BEND_BY_[k] * SIZE_ALL_[i] * (vec2(lattice_(i, R_ALL_[i], q, ${BENDS.salt} + 2 * k), lattice_(i, R_ALL_[i], q, ${BENDS.salt + 1} + 2 * k)) - 0.5);
  }
  vec2 at = vec2(u_base[axis_].yz) + local_ + 0.5;
  vec2 in_ = min(at, ${f(faceCells)} - at);
  return by * smoothstep(0.0, ${f(BENDS.edge)}, min(in_.x, in_.y)) / (${f(Math.PI / 2)} * R_ / ${f(faceCells)});
}
const int THREAD_LAT_[${SIZES.length}] = int[${SIZES.length}](${THREADING.lattices.join(', ')});
float threadOf(vec3 q, Water_ w) {
  if (w.c.w <= 0.0) return 0.5;
  float size = clamp(${f(THREADING.size)} * max(w.b.y * w.full.x, w.c.y * w.full.y), ${f(SIZES[0]! * 1.0001)}, ${f(SIZES.at(-1)! * 0.9999)});
  int k = 0;
  for (int j = 1; j < ${SIZES.length - 1} + u_zero; j++) if (SIZE_ALL_[THREAD_LAT_[j]] < size) k = j;
  float a = SIZE_ALL_[THREAD_LAT_[k]];
  float by = log(size / a) / log(SIZE_ALL_[THREAD_LAT_[k + 1]] / a);
  float v = 0.0;
  for (int j = 0; j < 2 + u_zero; j++) {
    int i = THREAD_LAT_[k + j];
    v += (j == 0 ? 1.0 - by : by) * lattice_(i, R_ALL_[i], q, ${THREADING.salt} + k + j);
  }
  return min(1.0, abs(2.0 * v - 1.0));
}`;
