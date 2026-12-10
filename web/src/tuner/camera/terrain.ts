// The planet terrain's patches (docs/PLANET_TERRAIN_PLAN.md phase 2): where each of the quadtree's nodes (quadtree.ts) lies and how its heights
// are kept, worked out the same by the processor (here, tested) and by the graphics card (terrainGlsl.ts: its height maker and the terrain's vertex
// shader). A CHANGE TO ONE IS A CHANGE TO THE OTHER.
//
// A patch is a node's grid of vertices, one more all round (for its slopes at its edges): SIDE by SIDE heights, kept in an atlas. Each holds two: its
// own, by the rule at its depth, and what it becomes as it turns into its parent (its "target"): the parent's own height where it has a vertex, and
// between two of the parent's, the height at which the parent's straight edge between them crosses this vertex's way from the planet's middle. So a
// vertex only ever moves up and down its own way as it turns into its parent, and lies on the parent's triangles once it has.
//
// Precision: nothing near the planet's radius on the graphics card. A patch is placed by its middle (on the cube: straight lines of the face stay
// straight on it, so a vertex is its middle plus whole steps along and across) and every vertex worked out from it by small numbers alone.
import { facePoint, type V3 } from './globeMap.ts';
import { GRID, LEAF, gridAt, nodeSide, type Node } from './quadtree.ts';

/** A patch's grid: a node's 33 by 33 vertices and one more all round. */
export const BORDER = 1;
export const SIDE = GRID + 1 + 2 * BORDER;
/** The map's level a node's heights are read from: never finer than it (depth 2l has one vertex a cell of level l), never finer than the map has. */
export const levelOf = (depth: number, levels: number) => Math.min(levels, depth >> 1);
/** How far apart a node's vertices are, m (at its face's middle), what its noises are faded by: none at the finest, which is the land walked on. */
export const spacingOf = (depth: number, radius: number) => (depth >= LEAF ? 0 : nodeSide(depth, radius) / GRID);

const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scaled = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const len = (a: V3) => Math.hypot(a[0], a[1], a[2]);

/** Where a patch lies: its middle on the cube, and one quad's step along and across its grid, in whatever frame `into` turns the map's into. */
export type PatchFrame = { middle: V3; along: V3; across: V3 };
export function patchFrame(n: Node, into: (q: V3) => V3 = (q) => q): PatchFrame {
  const h = GRID / 2;
  const middle = facePoint(n.face, ...gridAt(n, h, h));
  return { middle: into(middle), along: into(sub(facePoint(n.face, ...gridAt(n, h + 1, h)), middle)), across: into(sub(facePoint(n.face, ...gridAt(n, h, h + 1)), middle)) };
}

/** From a patch's middle to its vertex a, b on the cube (grid steps; -1 to 33 with its border). */
export const stepOf = (f: PatchFrame, a: number, b: number): V3 => add(scaled(f.along, a - GRID / 2), scaled(f.across, b - GRID / 2));

/** The way to a vertex (unit), and how far it is from the way to the patch's middle (`off`: d minus the middle's, from small numbers alone). */
export function wayOf(f: PatchFrame, a: number, b: number): { d: V3; off: V3 } {
  const step = stepOf(f, a, b);
  const q = add(f.middle, step);
  const [L, Lq] = [len(f.middle), len(q)];
  // (1 / Lq - 1 / L, as (L² - Lq²) / ((L + Lq) L Lq): no difference of two near numbers.)
  const c = -(2 * dot(f.middle, step) + dot(step, step)) / ((L + Lq) * L * Lq);
  const off = add(scaled(step, 1 / Lq), scaled(f.middle, c));
  return { d: add(scaled(f.middle, 1 / L), off), off };
}

/** The sine of the angle between the ways to two vertices of a patch (from their steps: no difference of near numbers), and its cosine. */
export function sineBetween(f: PatchFrame, x: V3, y: V3): [sin: number, cos: number] {
  const [qx, qy] = [add(f.middle, x), add(f.middle, y)];
  // (qx × qy = m × (y - x) + x × y.)
  const s = len(add(cross(f.middle, sub(y, x)), cross(x, y))) / (len(qx) * len(qy));
  return [s, Math.sqrt(Math.max(0, 1 - s * s))];
}

/**
 * The height (m over the sphere of `radius`) at which the straight line between two points (h1 over the way at step x1, h2 over x2) crosses the way at
 * step x, which lies between them in their plane: the target of a vertex between two of its parent's. Worked out from small numbers alone: at the
 * finest nodes the line's bulge under the sphere is under a micrometre, at the coarsest some kilometres.
 */
export function chordHeight(f: PatchFrame, radius: number, x: V3, x1: V3, h1: number, x2: V3, h2: number): number {
  const [s1, c1] = sineBetween(f, x1, x);
  const [s2, c2] = sineBetween(f, x, x2);
  const sin = s1 * c2 + c1 * s2;
  const [a1, a2] = [s1 / sin, s2 / sin];
  // (1 - a1 - a2 = (sin(θ1 + θ2) - sin θ1 - sin θ2) / sin = (s1 (c2 - 1) + s2 (c1 - 1)) / sin, with c - 1 = -s² / (1 + c).)
  const rest = -(s1 * ((s2 * s2) / (1 + c2)) + s2 * ((s1 * s1) / (1 + c1))) / sin;
  const [u1, u2] = [h1 / radius, h2 / radius];
  const D = a2 / (1 + u1) + a1 / (1 + u2);
  return (radius * rest + (a2 * h1) / (1 + u1) + (a1 * h2) / (1 + u2)) / D;
}

/** The two of its parent's vertices a vertex lies between (its own place if it is one of them): grid steps from it, along an edge or the main diagonal. */
export function bracketOf(a: number, b: number): [number, number] | null {
  const [odd_a, odd_b] = [(a & 1) === 1, (b & 1) === 1];
  if (!odd_a && !odd_b) return null;
  return odd_a && odd_b ? [1, 1] : odd_a ? [1, 0] : [0, 1];
}

/**
 * A patch's heights, the processor's way (the graphics card's maker, terrainGlsl.ts, does the same): its own and its target at each of its SIDE by
 * SIDE points, by `heightAt(depth, way)` (m over the sphere of `radius`).
 */
export function patchHeights(n: Node, f: PatchFrame, radius: number, heightAt: (depth: number, d: V3) => number): Float32Array {
  const out = new Float32Array(SIDE * SIDE * 2);
  for (let y = 0; y < SIDE; y++)
    for (let x = 0; x < SIDE; x++) {
      const [a, b] = [x - BORDER, y - BORDER];
      const { d } = wayOf(f, a, b);
      const own = heightAt(n.depth, d);
      let target = own;
      if (n.depth > 0) {
        const by = bracketOf(a, b);
        if (!by) target = heightAt(n.depth - 1, d);
        else {
          const [ea, eb] = by;
          const [h1, h2] = [heightAt(n.depth - 1, wayOf(f, a - ea, b - eb).d), heightAt(n.depth - 1, wayOf(f, a + ea, b + eb).d)];
          target = chordHeight(f, radius, stepOf(f, a, b), stepOf(f, a - ea, b - eb), h1, stepOf(f, a + ea, b + eb), h2);
        }
      }
      out[(y * SIDE + x) * 2] = own;
      out[(y * SIDE + x) * 2 + 1] = target;
    }
  return out;
}

/** A vertex where the terrain's vertex shader puts it: from the way to its patch's middle on the sphere of `radius`, so far turned into its parent. */
export function placedOf(f: PatchFrame, radius: number, a: number, b: number, own: number, target: number, k: number): V3 {
  const { d, off } = wayOf(f, a, b);
  return add(scaled(off, radius), scaled(d, own + (target - own) * k));
}
