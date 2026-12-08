// The rising camera's far land: one mesh round whoever walks, finer near them, out to the mountains; and the far woods' trees, tile by tile. Made
// a little at a time as one walks. In metres. Pure.
import { seededRandom } from '@stargate/shared';
import type { Plane } from './cull.ts';
import { farHeight, heightAt, noise, wood } from './land.ts';

export const FROM = 7;
export const TO = 46_000;
export const ROUND = 640;
export const RINGS = 210;
/** Under the near land where they overlap, m. */
const UNDER = 2.2;
export const ringAt = (i: number) => FROM * (TO / FROM) ** (i / (RINGS - 1));

/** Its first rings, all under the near land (which goes 240 m at least) once that is there. */
export const HIDDEN = Math.floor((Math.log(150 / FROM) / Math.log(TO / FROM)) * (RINGS - 1));
/** Drawn slice by slice, as one looks round. */
export const SECTORS = 20;
/** The mesh's triangles, always the same: slice by slice, each from its middle out. */
export function farTriangles(): Uint32Array {
  const out = new Uint32Array((RINGS - 1) * ROUND * 6);
  const each = ROUND / SECTORS;
  let t = 0;
  for (let s = 0; s < SECTORS; s++)
    for (let i = 0; i < RINGS - 1; i++)
      for (let j = s * each; j < (s + 1) * each; j++, t += 6) {
        const k = (j + 1) % ROUND;
        out.set([i * ROUND + j, i * ROUND + k, (i + 1) * ROUND + j, (i + 1) * ROUND + j, i * ROUND + k, (i + 1) * ROUND + k], t);
      }
  return out;
}
/** Whether a slice of the mesh made round (x0, z0) may show: not all of it past one of the eye's sides. */
export function sectorSees(s: number, x0: number, z0: number, planes: readonly Plane[]): boolean {
  const ends = [s - 0.1, s + 1.1].map((k) => (k / SECTORS) * 2 * Math.PI);
  const corners = [[x0, z0] as const, ...ends.map((e) => [x0 + 1.05 * TO * Math.cos(e), z0 + 1.05 * TO * Math.sin(e)] as const)];
  return planes.every((p) => corners.some(([x, z]) => [-900, 3400].some((y) => p[0] * x + p[1] * y + p[2] * z + p[3] > 0)));
}

/** The mesh round (x0, z0), a ring at each step: places and ways up, done once `step` says so. */
export class FarLand {
  readonly corners = new Float32Array(RINGS * ROUND * 6);
  private ring = 0;
  readonly x0: number;
  readonly z0: number;

  constructor(x0: number, z0: number) {
    this.x0 = x0;
    this.z0 = z0;
  }

  step(rings: number): boolean {
    for (let n = 0; n < rings && this.ring < RINGS; n++, this.ring++) {
      const r = ringAt(this.ring);
      const height = r < 700 ? heightAt : farHeight;
      for (let j = 0; j < ROUND; j++) {
        // (Each ring half a step round from the last: no spokes.)
        const a = ((j + (this.ring % 2) / 2) / ROUND) * 2 * Math.PI;
        const [x, z] = [this.x0 + r * Math.cos(a), this.z0 + r * Math.sin(a)];
        const e = Math.max(4, r * 0.006);
        const y = height(x, z);
        const [nx, nz] = [(y - height(x + e, z)) / e, (y - height(x, z + e)) / e];
        const long = Math.hypot(nx, 1, nz);
        this.corners.set([x, y - (r < 320 ? UNDER : 0), z, nx / long, 1 / long, nz / long], (this.ring * ROUND + j) * 6);
      }
    }
    return this.ring >= RINGS;
  }
}

export const TILE = 300;
/** How far the trees stand one by one, m. */
export const TREES_TO = 2100;
/** A tile's far trees: where, how big, their turn, how light (as land.ts THING); fewer, bigger clumps the farther they begin. */
export function treesOf(tx: number, tz: number): Float32Array {
  const random = seededRandom(Math.abs(Math.imul(tx, 73856093) ^ Math.imul(tz, 19349663)) % 2147483647, 2);
  const out: number[] = [];
  for (let i = 0; i < 520; i++) {
    const [x, z] = [(tx + random()) * TILE, (tz + random()) * TILE];
    const size = random();
    if (random() > wood(x, z) * 0.95) continue;
    const fir = noise(x / 60, z / 60, 7) > 0.48;
    out.push(x, heightAt(x, z), z, (fir ? 8.5 : 7) * (0.6 + 0.8 * size), random() * 6.28, 0.8 + 0.36 * random());
  }
  return new Float32Array(out);
}

/** The tiles round a place, the nearest first. */
export function tilesRound(x: number, z: number): [number, number][] {
  const out: [number, number, number][] = [];
  for (let tx = Math.floor((x - TREES_TO) / TILE); tx <= (x + TREES_TO) / TILE; tx++)
    for (let tz = Math.floor((z - TREES_TO) / TILE); tz <= (z + TREES_TO) / TILE; tz++) {
      const off = Math.hypot((tx + 0.5) * TILE - x, (tz + 0.5) * TILE - z);
      if (off < TREES_TO) out.push([tx, tz, off]);
    }
  return out.sort((a, b) => a[2] - b[2]).map(([tx, tz]) => [tx, tz]);
}
