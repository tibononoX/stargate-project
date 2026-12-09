// The rising camera's trial land: rough, only to walk about in (the real one is docs/GROUND_PLAN.md's, not started). Rolling woods with glades and
// rocks, made piece by piece from a seed as one walks, endless. In metres, the gate at its middle. Pure.
import { seededRandom } from '@stargate/shared';
import { KINDS, type Kind } from './things.ts';

export const PIECE = 40;
const CELLS = 20;
/** Each thing: where it is, how big, which way it is turned, how light it is. */
export const THING = 6;
export type Piece = { x: number; z: number; heights: Float32Array; things: Record<Kind, Float32Array> };

const hash = (x: number, y: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Soft noise, 0 to 1. */
export function noise(x: number, y: number, n: number): number {
  const [ix, iy] = [Math.floor(x), Math.floor(y)];
  const [fx, fy] = [x - ix, y - iy];
  const [u, v] = [fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)];
  const a = hash(ix, iy, n) + (hash(ix + 1, iy, n) - hash(ix, iy, n)) * u;
  const b = hash(ix, iy + 1, n) + (hash(ix + 1, iy + 1, n) - hash(ix, iy + 1, n)) * u;
  return a + (b - a) * v;
}
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** How far from the gate's clearing a place is, 0 to 1. */
const wild = (x: number, z: number, from: number, to: number) => smooth(from, to, Math.hypot(x, z - 4));

/** Ridges: sharp crests, 0 to 1. */
const ridge = (x: number, z: number, n: number) => 1 - Math.abs(2 * noise(x, z, n) - 1);
/**
 * The planet's land at a place (globe.ts tells it, from its map): how high over the gate's ground its map has it there, m, how mountainous it is, in
 * shares of a range's 2,500 m, and how much it is cut into hills and valleys, 0 to 1; its sea, m (under the gate's ground), and how high over the gate trees grow.
 */
let planetAt: ((x: number, z: number) => { over: number; belts: number; rugged: number }) | null = null;
export const limits = { sea: -Infinity, trees: Infinity };
export const planetLand = (at: typeof planetAt, sea: number, trees: number) => {
  planetAt = at;
  [limits.sea, limits.trees] = [sea, trees];
};
/** The land, m over the gate's ground: the planet's (globe.ts), its hills and its ranges, the gate on a little rise over it (globeGlsl.ts highAt and overAt: the same). */
export function farHeight(x: number, z: number): number {
  const off = Math.hypot(x, z - 4);
  // (The gate stands on a rise over the valley: one sees far from it.)
  const drop = -92 * smooth(22, 270, off);
  if (off < 180) return drop;
  const { over, belts, rugged } = planetAt ? planetAt(x, z) : { over: 0, belts: 0, rugged: 0 };
  // (Its plains smoother than its uplands: as much relief as its ranges give it.)
  const relief = 0.45 + 0.55 * smooth(0, 0.6, belts);
  const hills = drop + smooth(180, 2400, off) * (over + relief * (400 * (noise(x / 1900, z / 1900, 11) - 0.34) + 120 * (noise(x / 620, z / 620, 12) - 0.5) + 34 * (noise(x / 210, z / 210, 13) - 0.5)));
  const up = belts * smooth(2300, 6800, off);
  const cut = rugged * smooth(1200, 6000, off);
  if (up === 0 && cut === 0) return hills;
  const [a, b] = [x + 2600 * (noise(x / 3900, z / 3900, 18) - 0.5), z + 2600 * (noise(x / 3900, z / 3900, 19) - 0.5)];
  // Uplands cut by their valleys: hill country, dissected plateaus.
  const upland = cut * 420 * (0.6 * ridge(a / 9000, b / 9000, 23) + 0.4 * ridge(a / 3700, b / 3700, 24) - 0.64);
  if (up === 0) return hills + upland;
  // (A massif, its crests branching over it: seen from above, they were thin walls in loops.)
  const r = ridge(a / 5200, b / 5200, 14);
  const s = ridge(a / 2100, b / 2100, 15);
  const peaks = 0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * ridge(a / 860, b / 860, 16) + 0.06 * ridge(x / 340, z / 340, 17);
  return hills + upland + up * 2500 * peaks;
}

export function heightAt(x: number, z: number): number {
  const far = wild(x, z, 16, 110);
  return farHeight(x, z) + far * (26 * (noise(x / 130, z / 130, 1) - 0.42) + 9 * (noise(x / 47, z / 47, 2) - 0.5)) + wild(x, z, 6, 30) * 1.3 * (noise(x / 13, z / 13, 3) - 0.5) + 0.12 * (noise(x / 3, z / 3, 4) - 0.5) * wild(x, z, 4, 9);
}
/** How thick the wood is, 0 to 1: glades in it. */
export const wood = (x: number, z: number) => wild(x, z, 24, 62) * smooth(0.3, 0.52, noise(x / 38, z / 38, 5) * 0.75 + noise(x / 15, z / 15, 6) * 0.25);

export function pieceAt(px: number, pz: number): Piece {
  const [x0, z0] = [px * PIECE, pz * PIECE];
  // (One more all round, for how it slopes at its edges.)
  const side = CELLS + 3;
  const step = PIECE / CELLS;
  const heights = new Float32Array(side * side);
  for (let j = 0; j < side; j++) for (let i = 0; i < side; i++) heights[j * side + i] = heightAt(x0 + (i - 1) * step, z0 + (j - 1) * step);
  const random = seededRandom(Math.floor(hash(px, pz, 9) * 2 ** 31), 1);
  const lists = Object.fromEntries(KINDS.map((k) => [k, [] as number[]])) as Record<Kind, number[]>;
  const taken: [number, number, number][] = [];
  const put = (kind: Kind, x: number, z: number, size: number, room: number) => {
    if (room > 0 && taken.some(([a, b, r]) => Math.hypot(a - x, b - z) < r + room)) return;
    const y = groundAt(x, z);
    // (Nothing under its sea; no trees over the tree line.)
    if (y < limits.sea + 0.5 || (room >= 1.5 && y > limits.trees)) return;
    if (room > 0) taken.push([x, z, room]);
    lists[kind].push(x, y, z, size, random() * Math.PI * 2, 0.82 + 0.34 * random());
  };
  const spot = (): [number, number] => [x0 + random() * PIECE, z0 + random() * PIECE];
  for (let i = 0; i < 96; i++) {
    const [x, z] = spot();
    const thick = wood(x, z);
    if (random() > thick * 0.9) continue;
    const fir = noise(x / 60, z / 60, 7) + 0.3 * (random() - 0.5) > 0.48;
    const other = random() < 0.45;
    put(fir ? (other ? 'fir2' : 'fir') : other ? 'tree2' : 'tree', x, z, (fir ? 8 : 6.5) * (0.55 + 0.8 * random()), 1.5);
  }
  for (let i = 0; i < 22; i++) {
    const [x, z] = spot();
    if (wild(x, z, 10, 16) > random() && random() < 0.35 + 0.5 * wood(x, z)) put('bush', x, z, 0.5 + 0.8 * random(), 0.7);
  }
  for (let i = 0; i < 14; i++) {
    const [x, z] = spot();
    const stony = noise(x / 26, z / 26, 8);
    if (wild(x, z, 7, 14) > random() && stony * stony > random() * 0.9) put(random() < 0.5 ? 'rock' : 'rock2', x, z, 0.25 + 1.9 * random() ** 3, 0.8);
  }
  for (let i = 0; i < 5; i++) {
    const [x, z] = spot();
    if (random() < wood(x, z) * 0.9) put(random() < 0.7 ? 'log' : 'stump', x, z, random() < 0.5 ? 1.2 + 1.8 * random() : 0.8 + 0.7 * random(), 1.2);
  }
  // Small things, each where it would be: ferns and mushrooms under the trees, flowers in drifts in the open, stones where it is stony.
  const clear = (x: number, z: number) => Math.hypot(x, z) > 4 && Math.hypot(x + 4.1, z - 4.6) > 1.5 && (Math.abs(x) > 1.8 || z < 0 || z > 15);
  const small = (n: number, kind: Kind, size: number, more: number, odds: (x: number, z: number) => number) => {
    for (let i = 0; i < n; i++) {
      const [x, z] = spot();
      if (random() < odds(x, z) && clear(x, z)) put(kind, x, z, size + more * random(), 0);
    }
  };
  small(150, 'fern', 0.35, 0.4, (x, z) => wood(x, z) * smooth(0.42, 0.62, noise(x / 9, z / 9, 41)));
  small(40, 'mushroom', 0.08, 0.09, (x, z) => 0.12 + 0.6 * wood(x, z) * smooth(0.5, 0.7, noise(x / 5, z / 5, 42)));
  small(120, 'stone', 0.1, 0.4, (x, z) => 0.16 + 0.8 * smooth(0.5, 0.75, noise(x / 26, z / 26, 8)));
  small(260, 'tuft', 0.24, 0.24, (x, z) => (1 - 0.6 * wood(x, z)) * smooth(0.42, 0.66, noise(x / 7, z / 7, 10)));
  const drift = (n: number) => (x: number, z: number) => (1 - 0.85 * wood(x, z)) * (0.04 + smooth(0.52, 0.74, noise(x / 11, z / 11, n) * 0.7 + noise(x / 3, z / 3, n + 9) * 0.3));
  small(420, 'yellow', 0.2, 0.14, drift(43));
  small(220, 'orange', 0.2, 0.14, drift(44));
  small(260, 'white', 0.18, 0.12, drift(45));
  return { x: x0, z: z0, heights, things: Object.fromEntries(KINDS.map((k) => [k, new Float32Array(lists[k])])) as Record<Kind, Float32Array> };
}

/** The ground as it is drawn (`groundOfPiece`: triangles of 2 m), which `heightAt` is up to 5 cm off: what one stands on. */
const kept = new Map<string, number>();
export function groundAt(x: number, z: number): number {
  const step = PIECE / CELLS;
  const [i, j] = [Math.floor(x / step), Math.floor(z / step)];
  const [u, v] = [x / step - i, z / step - j];
  const at = (a: number, b: number) => {
    const key = `${a},${b}`;
    let h = kept.get(key);
    if (h === undefined) {
      if (kept.size > 12000) kept.clear();
      kept.set(key, (h = heightAt(a * step, b * step)));
    }
    return h;
  };
  const [right, down] = [at(i + 1, j), at(i, j + 1)];
  if (u + v < 1) {
    const here = at(i, j);
    return here + (right - here) * u + (down - here) * v;
  }
  const far = at(i + 1, j + 1);
  return far + (down - far) * (1 - u) + (right - far) * (1 - v);
}

/** A piece's ground as triangles: place, way up. */
export function groundOfPiece(p: Piece): { corners: Float32Array; triangles: Uint16Array } {
  const side = CELLS + 1;
  const step = PIECE / CELLS;
  const h = (i: number, j: number) => p.heights[(j + 1) * (CELLS + 3) + i + 1]!;
  const corners = new Float32Array(side * side * 6);
  for (let j = 0; j < side; j++)
    for (let i = 0; i < side; i++) {
      const n = [(h(i - 1, j) - h(i + 1, j)) / (2 * step), 1, (h(i, j - 1) - h(i, j + 1)) / (2 * step)];
      const long = Math.hypot(...n);
      corners.set([p.x + i * step, h(i, j), p.z + j * step, n[0]! / long, n[1]! / long, n[2]! / long], (j * side + i) * 6);
    }
  const triangles = new Uint16Array(CELLS * CELLS * 6);
  for (let j = 0, t = 0; j < CELLS; j++)
    for (let i = 0; i < CELLS; i++, t += 6) {
      const a = j * side + i;
      triangles.set([a, a + side, a + 1, a + 1, a + side, a + side + 1], t);
    }
  return { corners, triangles };
}
