// The rising camera's far land: one mesh round whoever walks, finer near them, out to the mountains; and the far woods' trees, tile by tile. Made
// a little at a time as one walks. In metres. Pure.
import { seededRandom } from '@stargate/shared';
import type { Plane } from './cull.ts';
import { carried, flatAt, frameAt, globeHeight, horizonAt, planet, wayTo, type V3 } from './globe.ts';
import { climates, heightAt, limits, noiseAt, points, TREE, wood, woodedAt } from './land.ts';
import { middleOf } from './cells.ts';
import { cubeSeed, spotIn, type Cube } from './cells.ts';

export const FROM = 7;
export const TO = 46_000;
export const ROUND = 640;
export const RINGS = 210;
/** Under the near land where they overlap, m. */
const UNDER = 2.2;
/** A corner: where it is from the mesh's middle (its height over the gate's ground), its way up, its place on the flat land (globe.ts). */
export const FAR_CORNER = 8;
/** Where the mesh begins and ends, m: from high up it is coarser in its middle and goes on to the horizon. */
export type Span = readonly [from: number, to: number];
const MOST = 800_000;
/** The span near the ground, always the same (one compared by what it is: a new one each beat had the mesh made again each beat, 2026-12-10). */
export const GROUND_SPAN: Span = [FROM, TO];
/**
 * From so high over the ground; nearly the one there is (`was`): that one. `bare`: no near land under it (glTrial.ts `BARE`, or far from the gate):
 * from right under the eye, or a hole was left there, the sky's flat land showing through.
 */
export function spanFor(high: number, was: Span = GROUND_SPAN, bare = false): Span {
  const span: Span = [bare ? FROM : Math.max(FROM, 0.05 * high), Math.min(MOST, Math.max(TO, 1.2 * horizonAt(high)))];
  if (span[0] === FROM && span[1] === TO) return GROUND_SPAN;
  return span.every((v, i) => v / was[i]! < 1.3 && was[i]! / v < 1.3) ? was : span;
}
export const ringAt = (i: number, [from, to]: Span = [FROM, TO]) => from * (to / from) ** (i / (RINGS - 1));

/** So far from the gate (m) the flat land is as the planet has it, to a few metres. */
const STRETCHED = 250_000;
/** Its first rings, all under the near land once that is there, out to so far (m; detail.ts nearOf `hidden`): how many. */
export const hiddenRings = (to: number) => (to <= FROM ? 0 : Math.floor((Math.log(to / FROM) / Math.log(TO / FROM)) * (RINGS - 1)));
export const HIDDEN = hiddenRings(150);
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
export function sectorSees(s: number, x0: number, z0: number, planes: readonly Plane[], to = TO): boolean {
  const ends = [s - 0.1, s + 1.1].map((k) => (k / SECTORS) * 2 * Math.PI);
  const corners = [[x0, z0] as const, ...ends.map((e) => [x0 + 1.05 * to * Math.cos(e), z0 + 1.05 * to * Math.sin(e)] as const)];
  const low = -900 - (to > TO ? to * 0.12 : 0);
  return planes.every((p) => corners.some(([x, z]) => [low, 3400].some((y) => p[0] * x + p[1] * y + p[2] * z + p[3] > 0)));
}

/** The mesh round (x0, z0), a ring at each step: places and ways up, done once `step` says so. */
export class FarLand {
  readonly corners = new Float32Array(RINGS * ROUND * FAR_CORNER);
  private ring = 0;
  readonly x0: number;
  readonly z0: number;
  readonly span: Span;
  /** Far round the planet, the flat land is stretched: each corner is put where it really is. */
  private frame: readonly V3[] | null;
  private up: V3;

  /** How far it is sunk under the near land, and reads that land's own bumps, from its middle, m (detail.ts nearOf `under` and `fine`). */
  private readonly near: { under: number; fine: number };

  constructor(x0: number, z0: number, span: Span = [FROM, TO], near = { under: 320, fine: 700 }) {
    this.near = near;
    this.x0 = x0;
    this.z0 = z0;
    this.span = span;
    this.up = wayTo(x0, z0);
    this.frame = Math.hypot(x0, z0) + span[1] < STRETCHED ? null : frameAt(this.up);
  }

  /** The flat land's place so far from its middle. */
  private flat(dx: number, dz: number): [number, number] {
    if (!this.frame) return [this.x0 + dx, this.z0 + dz];
    const { x, z } = flatAt(carried(wayTo(dx, dz), [0, 1, 0], this.up));
    return [x, z];
  }

  step(rings: number): boolean {
    for (let n = 0; n < rings && this.ring < RINGS; n++, this.ring++) {
      const r = ringAt(this.ring, this.span);
      const height = r < this.near.fine ? (x: number, z: number) => Math.max(limits.sea, heightAt(x, z)) : globeHeight;
      for (let j = 0; j < ROUND; j++) {
        // (Each ring half a step round from the last: no spokes.)
        const a = ((j + (this.ring % 2) / 2) / ROUND) * 2 * Math.PI;
        const [dx, dz] = [r * Math.cos(a), r * Math.sin(a)];
        const [x, z] = this.flat(dx, dz);
        const e = Math.max(4, r * 0.006);
        const y = height(x, z);
        const [nx, nz] = [(y - height(x + e, z)) / e, (y - height(x, z + e)) / e];
        const long = Math.hypot(nx, 1, nz);
        this.corners.set([dx, y - (r < this.near.under && y > planet().sea ? UNDER : 0), dz, nx / long, 1 / long, nz / long, x, z], (this.ring * ROUND + j) * FAR_CORNER);
      }
    }
    return this.ring >= RINGS;
  }
}

export const TILE = 300;
/** How far the trees stand one by one, m. */
export const TREES_TO = 2100;
/** A tile's far trees: where, how big, their turn (a fir's 100 more), how light (as land.ts THING); fewer, bigger clumps the farther they begin. */
export function treesOf(tx: number, tz: number): Float32Array {
  const random = seededRandom(Math.abs(Math.imul(tx, 73856093) ^ Math.imul(tz, 19349663)) % 2147483647, 2);
  const out: number[] = [];
  for (let i = 0; i < 520; i++) {
    const [x, z] = [(tx + random()) * TILE, (tz + random()) * TILE];
    const size = random();
    if (random() > wood(x, z) * 0.95) continue;
    const y = heightAt(x, z);
    // (None where its cover is no woods: as the near land has them, land.ts woodedAt; their kind their cover's, their size how far within it.)
    if (y < limits.sea + 1 || random() > woodedAt(x, z, y)) continue;
    const fir = TREE.firs === 1 || (TREE.firs === -1 && noiseAt(x, z, 60, 7) > 0.48);
    // (A fir's turn 100 more: the forest's trees tell them so, forest.ts farPlantedOf.)
    out.push(x, y, z, (fir ? 8.5 : 7) * (0.6 + 0.8 * size) * TREE.size, random() * 6.28 + (fir ? 100 : 0), 0.8 + 0.36 * random());
  }
  return new Float32Array(out);
}

/** A far tile's trees in a cube of the planet's lattice (cells.ts: the planet terrain's, keyed by the planet), where they are on the chart now. */
export function treesIn(c: Cube): Float32Array {
  const random = seededRandom(cubeSeed(c, 2), 2);
  const out: number[] = [];
  // (They grow by the climate of their own place: the same whatever the chart.)
  const middle = points.chart(middleOf(c, TILE, points.radius));
  const climate = climates.at(middle.x, middle.z, heightAt(middle.x, middle.z));
  for (let i = 0; i < 520; i++) {
    const d = spotIn(c, TILE, points.radius, random);
    const size = random();
    if (!d) continue;
    const { x, z } = points.chart(d);
    if (random() > wood(x, z) * 0.95) continue;
    const y = heightAt(x, z);
    if (y < limits.sea + 1 || random() > woodedAt(x, z, y, climate)) continue;
    const fir = TREE.firs === 1 || (TREE.firs === -1 && noiseAt(x, z, 60, 7) > 0.48);
    out.push(x, y, z, (fir ? 8.5 : 7) * (0.6 + 0.8 * size) * TREE.size, random() * 6.28 + (fir ? 100 : 0), 0.8 + 0.36 * random());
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
