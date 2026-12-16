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
import { aside, facePoint, faceWay, LEVELS, levelSize, noise3, offMap, onMap, WARP, wayFace, type TileKey, type V3 } from './globeMap.ts';
import { tilesUnder } from './lod.ts';
import { GRID, LEAF, gridAt, nodeSide, type Node } from './quadtree.ts';
import { ringAxis, ringOf } from './relief.ts';

/** A patch's grid: a node's 33 by 33 vertices and one more all round. */
export const BORDER = 1;
export const SIDE = GRID + 1 + 2 * BORDER;
/** The map's level a node's heights are read from: never finer than it (depth 2l has one vertex a cell of level l), never finer than the map has. */
export const levelOf = (depth: number, levels: number) => Math.min(levels, depth >> 1);
/** How far apart a node's vertices are, m (at its face's middle), what its noises are faded by: none at the finest, which is the land walked on. */
export const spacingOf = (depth: number, radius: number) => (depth >= LEAF ? 0 : nodeSide(depth, radius) / GRID);
/** Where a patch's footprint is sampled to know which of the map's tiles it reads (its border to its border, every quarter of a quarter). */
const EDGE = [-BORDER, 0, 4, 8, 12, 16, 20, 24, 28, GRID, GRID + BORDER];
/**
 * The map's tiles a node's patch is made from, `levels` of them finer than the first: its own level's and its parent's, which its targets are read at (round its
 * edge, its border too, and through its middle, read aside: the box they make on each face). It waits till all are there (glTerrain.ts), so that what it
 * is made from never changes. 4 nearly everywhere, 14 at most by the cube's edges and corners.
 */
export function tilesRead(n: Node, levels: number, radiusKm: number): TileKey[] {
  const read = [...new Set([levelOf(n.depth, levels), levelOf(Math.max(0, n.depth - 1), levels)])].filter((l) => l > 0);
  if (!read.length) return [];
  const ways = EDGE.flatMap((a) => EDGE.map((b) => aside(faceWay(n.face, ...gridAt(n, a, b)), radiusKm)));
  return read.flatMap((l) => tilesUnder(l, ways));
}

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

/**
 * How far past its edges a quarter of a patch is drawn, in its grid's steps: on the land beside it, so that they overlap by a hair. Two pieces' edges meet only
 * to the graphics card's rounding, and a finer one's every other point lies on a coarser one's longer edge, a 256th of a pixel off it: lines of dots a sample
 * wide ran along them, the sky seen through (2026-12-12). `most` of a step where the land runs straight on; less the more it bends there, for its points so
 * moved take the edge with them: by `bent` of a step at most. (Wider, or the same everywhere, two strips each bent its own way open slits of their own:
 * measured, docs/planet-terrain-plan/06-small-steps-alone.md.)
 */
export const OVERLAP = { most: 1 / 32, bent: 1 / 1024 } as const;
/**
 * Where a point of a quarter's edge is drawn so (terrainGlsl.ts TERRAIN_VS, the same): how far past it along the grid and across (steps), and its height there.
 * `out`: which way its edge is (-1, 1; 0 none), both ways; `h` its own height, `near` its neighbours' (one on and one back along, then across), `step` a step, m.
 */
export function overlapAt(out: readonly [number, number], h: number, near: readonly [number, number, number, number], step: number): { past: [number, number]; h: number } {
  const bend = Math.abs(near[0] + near[1] - 2 * h) + Math.abs(near[2] + near[3] - 2 * h);
  const far = Math.min(OVERLAP.most, (OVERLAP.bent * step) / Math.max(bend, 1e-6));
  return { past: [out[0] * far, out[1] * far], h: h + Math.abs(out[0]) * far * (near[out[0] > 0 ? 0 : 1] - h) + Math.abs(out[1]) * far * (near[out[1] > 0 ? 2 : 3] - h) };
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

/**
 * Where its finest map level reads the land at the patch's points, exactly (docs/PLANET_TERRAIN_PLAN.md phase 5): the graphics card's own way there,
 * the unit way turned into the map's frame and read aside, is some half a metre off in its 32-bit numbers (a component near 1 has no finer step on a
 * planet of thousands of km), some centimetres of height on the gate's flat ground and a few decimetres on steep land: the land walked on (land.ts
 * groundAt) would not be the land drawn. So the processor works out, in doubles, the map's place (its finest level's cells, read aside) at nine of
 * the patch's points (its corners, its edges' middles, its middle: `EXACT_AT` both ways), each from a whole cell `base` of the middle's,
 * and the card reads between them (terrainGlsl.ts localAt): a smooth warp, read so to a ten-thousandth of a cell or better over a patch of depth
 * `EXACT_FROM` and finer (tested). On its edges, so that two patches side by side read their shared points at the very same places. `ring`: how far from
 * there its six places round it lie (relief.ts ringOf: a valley's floor), in cells, at its four corners, as the card has them: a vec4 its two along the
 * first edge, one along the last, way after way. None where they are not all on one face of the map, or at its very edge: in steps (`mapSteps`).
 * `turn`: from the gate's land's frame (the six ways') to the map's (globe.ts Planet).
 */
export const EXACT_AT = [0, GRID / 2, GRID] as const;
export const EXACT_FROM = 13;
export type ExactRead = { face: number; base: [number, number]; local: Float32Array; ring: Float32Array };
export function exactRead(n: Node, radiusKm: number, turn: readonly number[]): ExactRead | null {
  if (n.depth < EXACT_FROM) return null;
  return exactOf(EXACT_AT.flatMap((b) => EXACT_AT.map((a) => faceWay(n.face, ...gridAt(n, a, b)))), radiusKm, turn);
}
/** Its four corners among the nine. */
const CORNERS = [0, 2, 6, 8] as const;
/** The same for any nine ways (the map's frame), three rows of three, so near one another (a tile of the woods': glWoods.ts). */
export function exactOf(ways: readonly V3[], radiusKm: number, turn: readonly number[]): ExactRead | null {
  const size = levelSize(LEVELS);
  const at = ways.map((q) => mapCellOf(q, radiusKm));
  const face = at[4]![0];
  const base: [number, number] = [Math.floor(at[4]![1]), Math.floor(at[4]![2])];
  const ring = new Float32Array(6 * 4 * 2);
  const corners = CORNERS.map((c) => offMap(turn, ways[c]!));
  // (None where its six ways turn at once across it: relief.ts ringAxis.)
  if (corners.some((d) => ringAxis(d) !== ringAxis(corners[0]!))) return null;
  corners.forEach((d, c) => {
    const here = at[CORNERS[c]!]!;
    ringOf(d, radiusKm * 1000).forEach((w, k) => {
      const there = mapCellOf(onMap(turn, w), radiusKm);
      at.push(there);
      ring.set([there[1] - here[1], there[2] - here[2]], k * 8 + c * 2);
    });
  });
  if (at.some(([f, x, y]) => f !== face || x < 1 || y < 1 || x > size - 2 || y > size - 2)) return null;
  return { face, base, local: new Float32Array(at.slice(0, 9).flatMap(([, x, y]) => [x - base[0], y - base[1]])), ring };
}
/** How far from its own place on the map its k-th place round it lies (GLSL ringAt), in cells, at a point of the patch: between its four corners'. */
export function ringFrom(e: ExactRead, k: number, a: number, b: number): [number, number] {
  const [s, t] = [a / GRID, b / GRID];
  const at = (c: number, i: number) => e.ring[k * 8 + c * 2 + i]!;
  return [0, 1].map((i) => (at(0, i) * (1 - s) + at(1, i) * s) * (1 - t) + (at(2, i) * (1 - s) + at(3, i) * s) * t) as [number, number];
}
/**
 * What the card reads the map by from a patch's middle, in small steps alone (terrainGlsl.ts placeBy; `steppedTo`, the same): the patches coarser than
 * `EXACT_FROM`, or by the map's faces' edges. `aside`: the middle's way read aside (globeMap.ts `aside`), not brought back to a unit one (nothing here
 * needs it); `warpCell`, `warpIn`, `warpAt`: the three noises of that, the whole cell of each the middle is in, its place in it, its value there; by the
 * axis of the cube (x, y, z) nearest the way, `base`: the face there and the whole cell of its finest level the middle is in, `inBase`: its place in it
 * (an axis the way is far from: nothing, never asked for).
 */
export type MapSteps = { aside: Float32Array; warpCell: Int32Array; warpIn: Float32Array; warpAt: Float32Array; base: Int32Array; inBase: Float32Array };
/** Where the three noises a map is read aside by are read, from one another (globeMap.ts `aside`), and their salts. */
export const WARPS = [[0, 72], [7, 73], [15, 74]] as const;
/** A vector's parts along a face's s, its t and out of it, the face that of an axis (x, y, z) on the side `s` (1 or -1) of it (globeMap.ts wayFace). GLSL onFace. */
const onFace = (axis: number, s: number, v: V3): V3 => (axis === 0 ? [-s * v[2], -v[1], s * v[0]] : axis === 1 ? [v[0], s * v[2], s * v[1]] : [s * v[0], -v[1], s * v[2]]);
export const mapSteps = (n: Node, radiusKm: number) => stepsFrom(faceWay(n.face, ...gridAt(n, GRID / 2, GRID / 2)), radiusKm);
/** The same from any middle, q the way there (unit, the map's frame): a tile of the woods' (glWoods.ts). */
export function stepsFrom(q: V3, radiusKm: number): MapSteps {
  const k = (radiusKm * 1000) / WARP.size;
  const out: MapSteps = { aside: new Float32Array(3), warpCell: new Int32Array(9), warpIn: new Float32Array(9), warpAt: new Float32Array(3), base: new Int32Array(9), inBase: new Float32Array(6) };
  const way = WARPS.map(([by, salt], j) => {
    const p = q.map((c) => c * k + by);
    p.forEach((c, i) => ((out.warpCell[3 * j + i] = Math.floor(c)), (out.warpIn[3 * j + i] = c - Math.floor(c))));
    const v = noise3(p[0]!, p[1]!, p[2]!, salt);
    out.warpAt[j] = v;
    return q[j]! + WARP.by * (v - 0.5);
  }) as unknown as V3;
  out.aside.set(way);
  const size = levelSize(LEVELS);
  for (let axis = 0; axis < 3; axis++) {
    const side = way[axis]! < 0 ? -1 : 1;
    const [sc, tc, ma] = onFace(axis, side, way);
    if (ma < 0.3) continue;
    const at = [((sc / ma + 1) / 2) * size - 0.5, ((tc / ma + 1) / 2) * size - 0.5];
    out.base.set([2 * axis + (side < 0 ? 1 : 0), Math.floor(at[0]!), Math.floor(at[1]!)], 3 * axis);
    out.inBase.set([at[0]! - Math.floor(at[0]!), at[1]! - Math.floor(at[1]!)], 2 * axis);
  }
  return out;
}
/**
 * The map's finest level's place (`mapCellOf`'s: its face, its cells along and across it) at a step x (m, the map's frame) from a patch's middle's point on
 * the sphere, as the card works it out (GLSL placeBy: the same), each number rounded as `to` has it: Math.fround, the card's 32 bits.
 */
export function steppedTo(s: MapSteps, x: V3, radiusKm: number, to: (v: number) => number = (v) => v): [face: number, x: number, y: number] {
  const R = to(radiusKm * 1000);
  const k = to((radiusKm * 1000) / WARP.size);
  const step = x.map((c) => to(to(c) / R)) as unknown as V3;
  const moved = WARPS.map(([, salt], j) => {
    const p = [0, 1, 2].map((i) => to(s.warpIn[3 * j + i]! + to(step[i]! * k)));
    const [cell, inside] = [p.map(Math.floor), p.map((c) => to(c - Math.floor(c)))];
    // (Its noise there, as the card's 32 bits leave it: globeGlsl.ts same3In.)
    const v = to(noise3(s.warpCell[3 * j]! + cell[0]! + inside[0]!, s.warpCell[3 * j + 1]! + cell[1]! + inside[1]!, s.warpCell[3 * j + 2]! + cell[2]! + inside[2]!, salt));
    return to(step[j]! + to(to(WARP.by) * to(v - s.warpAt[j]!)));
  }) as unknown as V3;
  const way = moved.map((c, i) => to(s.aside[i]! + c)) as unknown as V3;
  const [ax, ay, az] = way.map(Math.abs) as unknown as V3;
  const axis = ax >= ay && ax >= az ? 0 : ay >= az ? 1 : 2;
  const side = way[axis]! < 0 ? -1 : 1;
  const was = onFace(axis, side, [s.aside[0]!, s.aside[1]!, s.aside[2]!]);
  const by = onFace(axis, side, moved);
  const under = to(was[2] * to(was[2] + by[2]));
  const along = (i: 0 | 1) => to(to((levelSize(LEVELS) / 2) * to(to(to(by[i] * was[2]) - to(was[i] * by[2])) / under)) + s.inBase[2 * axis + i]!);
  return [s.base[3 * axis]!, s.base[3 * axis + 1]! + along(0), s.base[3 * axis + 2]! + along(1)];
}
/** The map's finest level's place the way q (the map's frame, before it is read aside): its face, and its cells along and across it. */
export function mapCellOf(q: V3, radiusKm: number): [face: number, x: number, y: number] {
  const [face, s, t] = wayFace(aside(q, radiusKm));
  const size = levelSize(LEVELS);
  return [face, s * size - 0.5, t * size - 0.5];
}
/** The map's place between the nine (as terrainGlsl.ts localAt has it), at a point of the patch: a, b grid steps. */
export function exactAt(e: ExactRead, a: number, b: number): [number, number] {
  const weights = (t: number) => [0.5 * t * (t - 1), 1 - t * t, 0.5 * t * (t + 1)];
  const weightsAt = (v: number) => weights((v - EXACT_AT[1]) / (EXACT_AT[2] - EXACT_AT[1]));
  const [wa, wb] = [weightsAt(a), weightsAt(b)];
  let [x, y] = [e.base[0], e.base[1]];
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < 3; i++) {
      x += wa[i]! * wb[j]! * e.local[(j * 3 + i) * 2]!;
      y += wa[i]! * wb[j]! * e.local[(j * 3 + i) * 2 + 1]!;
    }
  return [x, y];
}

/**
 * What a patch keeps at each point besides its heights, in two whole numbers of 32 bits (the atlas's third and fourth): its climate, its warmth at the
 * sea's level (°C) and its rain (m a year), 20 bits each; where it lies (relief.ts shapeFrom), a closed hollow's depth (m) and how much a valley's floor
 * it is or a ridge (never both: over or under 0), 12 bits each. As fine as the covers' borders need: a step of its warmth is 7 cm of height, of its rain
 * 0.015 mm. (In half floats its warmth went by 2.4 m of height from 16 °C up, its hollow by whole metres, some 10 m of height each: a tree line or a
 * bare rock's stepped aside by metres where one gave way to the next, 2026-12-12.)
 */
export const KEPT = { warmth: { from: -200, steps: 2048 }, rain: { steps: 65_536 }, hollow: { steps: 64 }, lie: { none: 2048, steps: 2047 } } as const;
const BITS = { fine: 2 ** 20 - 1, small: 2 ** 12 - 1 } as const;
/** GLSL: the same, packed (the height maker's) and taken apart (the terrain's vertex shader's). */
const num = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
export const KEPT_PACK_GLSL = `
// What a point keeps besides its heights (terrain.ts KEPT): its warmth at the sea's level and its rain; a valley's floor, a ridge, a hollow's depth.
uvec2 keptOf(float warmth, float rain, vec3 shape) {
  vec4 v = vec4((warmth - ${num(KEPT.warmth.from)}) * ${num(KEPT.warmth.steps)}, rain * ${num(KEPT.rain.steps)}, shape.z * ${num(KEPT.hollow.steps)}, (shape.x - shape.y) * ${num(KEPT.lie.steps)} + ${num(KEPT.lie.none)});
  uvec4 i = uvec4(clamp(v + 0.5, vec4(0.0), vec4(${num(BITS.fine)}, ${num(BITS.fine)}, ${num(BITS.small)}, ${num(BITS.small)})));
  return uvec2(i.x | (i.z << 20), i.y | (i.w << 20));
}`;
export const KEPT_READ_GLSL = `
vec2 climateKept(uvec2 k) { return vec2(float(k.x & ${BITS.fine}u) / ${num(KEPT.warmth.steps)} + ${num(KEPT.warmth.from)}, float(k.y & ${BITS.fine}u) / ${num(KEPT.rain.steps)}); }
vec3 shapeKept(uvec2 k) {
  float lie = (float(k.y >> 20) - ${num(KEPT.lie.none)}) / ${num(KEPT.lie.steps)};
  return vec3(max(lie, 0.0), max(-lie, 0.0), float(k.x >> 20) / ${num(KEPT.hollow.steps)});
}`;
/** And on the processor (the tests'): the same two numbers, and back. */
export function keptOf(warmth: number, rain: number, shape: readonly [number, number, number]): [number, number] {
  const whole = (v: number, most: number) => Math.floor(Math.min(most, Math.max(0, v + 0.5)));
  const [w, r] = [whole((warmth - KEPT.warmth.from) * KEPT.warmth.steps, BITS.fine), whole(rain * KEPT.rain.steps, BITS.fine)];
  const [h, l] = [whole(shape[2] * KEPT.hollow.steps, BITS.small), whole((shape[0] - shape[1]) * KEPT.lie.steps + KEPT.lie.none, BITS.small)];
  return [(w | (h << 20)) >>> 0, (r | (l << 20)) >>> 0];
}
export function keptFrom([x, y]: readonly [number, number]): { warmth: number; rain: number; shape: [number, number, number] } {
  const lie = ((y >>> 20) - KEPT.lie.none) / KEPT.lie.steps;
  return { warmth: (x & BITS.fine) / KEPT.warmth.steps + KEPT.warmth.from, rain: (y & BITS.fine) / KEPT.rain.steps, shape: [Math.max(lie, 0), Math.max(-lie, 0), (x >>> 20) / KEPT.hollow.steps] };
}

/**
 * What a dry world's pieces keep of their craters beside their slopes (docs/CRATER_PLAN.md; a third whole number of 32 bits, its slopes' atlas's: glTerrain.ts):
 * how high its widest craters lie there, m to a 256th (what parts its high ground from its plains is its ground without them: cover.ts craterUnder_), and how
 * fresh they are, 0 to 1 in 255 steps (relief.ts craterFresh: an airless world's alone, 0 elsewhere). Made once a piece (terrainGlsl.ts pass 1), at its slopes'
 * resolution, blended with its parent's as they are: worked out for every pixel of every beat, the two took 7.5 ms of the land's 13.8 on foot on world 3000's
 * planet 2 at 2560 by 1440 (docs/frame-rate-plan/05). From 3 km up still each pixel's own (glTrial.ts `once`). No other world keeps any.
 */
export const CRATERS_KEPT_GLSL = `
#ifndef CRATERS_KEPT_ONCE
#define CRATERS_KEPT_ONCE
bool cratersKept() { return kit_.x > 0.5 && craterRule_.x > 0.0; }
uint cratersPacked(float high, float fresh) { return (uint(clamp(high, -32000.0, 32000.0) * 256.0 + 8388608.5) << 8) | uint(clamp(fresh, 0.0, 1.0) * 255.0 + 0.5); }
vec2 cratersFrom(uint v) { return vec2((float(v >> 8) - 8388608.0) / 256.0, float(v & 255u) / 255.0); }
#endif`;
/** And on the processor (the tests'): the same number, and back. */
export const cratersPacked = (high: number, fresh: number) => Math.floor(Math.min(32_000, Math.max(-32_000, high)) * 256 + 8_388_608.5) * 256 + Math.floor(Math.min(1, Math.max(0, fresh)) * 255 + 0.5);
export const cratersFrom = (v: number): [number, number] => [(Math.floor(v / 256) - 8_388_608) / 256, (v % 256) / 255];
/**
 * What a world with water keeps in the same number (docs/biomes-plan/12; nearWater.ts): how deep its water is there (m; under 0, how high the ground stands over
 * it), as a root, finest by its shores (`WATER_KEPT.deep`: its steps from under 0); how much of it a river covers that its piece is too coarse to hold, its
 * salt (under 0: its loess), its gravel, each a share. Its gravel less 1, turned over, where its sea does not reach (`gravelOf`, `sealess`): a hollow lower
 * than the sea is land, with no beach. Made once a piece with its slopes.
 */
/** Where a piece says that a river is near enough for each pixel to draw it (riverPixels.ts): the highest of its river's bits, which it needs three of at most (`RIVER_TOLD`). */
export const RIVERS_BY_BIT = 18;
export const WATER_KEPT = { deep: { steps: 8191, from: -8, over: 24 }, river: 127, salt: 63, gravel: 15 } as const;
export const WATER_KEPT_GLSL = `
#ifndef WATER_KEPT_ONCE
#define WATER_KEPT_ONCE
bool waterKept() { return kit_.x < 0.5; }
uint waterPacked(float deep, float river, float salt, float gravel) {
  float root = sign(deep) * sqrt(abs(deep));
  uint d = uint(clamp((root - ${num(WATER_KEPT.deep.from)}) / ${num(WATER_KEPT.deep.over)}, 0.0, 1.0) * ${num(WATER_KEPT.deep.steps)} + 0.5);
  return (d << 19) | (uint(clamp(river, 0.0, 1.0) * ${num(WATER_KEPT.river)} + 0.5) << 12) | (uint(clamp(salt, -1.0, 1.0) * ${num(WATER_KEPT.salt)} + ${num(WATER_KEPT.salt + 0.5)}) << 5) | (gravel < -0.5 ? 16u : 0u) | uint(clamp(gravel < -0.5 ? -1.0 - gravel : gravel, 0.0, 1.0) * ${num(WATER_KEPT.gravel)} + 0.5);
}
// Its gravel, and whether its sea does not reach there, from the last of the four (mixed between its places).
float gravelOf(float w) { return max(0.0, w < -0.5 ? -1.0 - w : w); }
float sealess(float w) { return step(w, -0.5); }
vec4 waterFrom(uint v) {
  float root = float(v >> 19) * ${num(WATER_KEPT.deep.over / WATER_KEPT.deep.steps)} + ${num(WATER_KEPT.deep.from)};
  return vec4(root * abs(root), float((v >> 12) & 127u) / ${num(WATER_KEPT.river)}, (float((v >> 5) & 127u) - ${num(WATER_KEPT.salt)}) / ${num(WATER_KEPT.salt)}, (v & 16u) != 0u ? -1.0 - float(v & 15u) / ${num(WATER_KEPT.gravel)} : float(v & 15u) / ${num(WATER_KEPT.gravel)});
}
#endif`;
/** And on the processor (the tests'): the same number, and back. */
export function waterPacked(deep: number, river: number, salt: number, gravel: number): number {
  const root = Math.sign(deep) * Math.sqrt(Math.abs(deep));
  const share = (v: number, least: number) => Math.min(1, Math.max(least, v));
  const d = Math.floor(share((root - WATER_KEPT.deep.from) / WATER_KEPT.deep.over, 0) * WATER_KEPT.deep.steps + 0.5);
  return ((d << 19) | (Math.floor(share(river, 0) * WATER_KEPT.river + 0.5) << 12) | (Math.floor(share(salt, -1) * WATER_KEPT.salt + WATER_KEPT.salt + 0.5) << 5) | (gravel < -0.5 ? 16 : 0) | Math.floor(share(gravel < -0.5 ? -1 - gravel : gravel, 0) * WATER_KEPT.gravel + 0.5)) >>> 0;
}
export function waterFrom(v: number): [deep: number, river: number, salt: number, gravel: number] {
  const root = ((v >>> 19) * WATER_KEPT.deep.over) / WATER_KEPT.deep.steps + WATER_KEPT.deep.from;
  return [root * Math.abs(root), ((v >>> 12) & 127) / WATER_KEPT.river, (((v >>> 5) & 127) - WATER_KEPT.salt) / WATER_KEPT.salt, v & 16 ? -1 - (v & 15) / WATER_KEPT.gravel : (v & 15) / WATER_KEPT.gravel];
}
/**
 * A slope's two parts (of a unit way along the ground: -1 to 1) kept in a whole number of 32 bits, in even steps of a 32,767th, level exactly: in half floats
 * some eight times coarser where the land is steep, the covers' borders by it stepping aside. Each pixel reads sixteen: raw, blended, then brought back once
 * (SLOPE_READ_GLSL's slopesFrom), as quick as half floats (measured).
 */
export const SLOPE_PACK_GLSL = `uint slopeKept(vec2 s) { uvec2 u = uvec2(clamp(s, -1.0, 1.0) * 32767.0 + 32768.5); return u.x | (u.y << 16); }`;
export const SLOPE_READ_GLSL = `vec4 slopesRaw(uvec2 v) { return vec4(v.x & 65535u, v.x >> 16, v.y & 65535u, v.y >> 16); }
vec4 slopesFrom(vec4 raw) { return raw * ${1 / 32767} - ${32768 / 32767}; }`;
/** And on the processor (the tests'): the same number, and back. */
export const slopeKept = (a: number, b: number) => [a, b].reduce((sum, v, i) => sum + Math.floor(Math.min(1, Math.max(-1, v)) * 32767 + 32768.5) * 65536 ** i, 0);
export const slopeFrom = (kept: number): [number, number] => [kept % 65536, Math.floor(kept / 65536)].map((raw) => raw / 32767 - 32768 / 32767) as [number, number];

/**
 * Each patch's slopes (docs/PLANET_TERRAIN_PLAN.md phase 7, as Elite's normals): at twice its grid's resolution, so many a side, of the land as finely
 * as half its spacing has it (the next depth's); drawn blended with its parent's as it turns into it, so that the light never jumps between them.
 */
export const SLOPES = 2 * GRID + 1;
/**
 * The land's big forms, m: its slopes as a mesh so far apart holds them, kept beside its own slopes (terrainGlsl.ts pass 1's second height and
 * pass 2's second slope), the land lit in bands by them and its rock and snow by how steep they are, the same seen from any distance; what is
 * finer lights it softly (docs/land-up-close-plan/10-one-ground-at-every-distance.md R1, R2). The finer relief a pixel sees is added past it
 * (glTrial.ts finerGlsl): its pieces coarser than this hold no form finer.
 */
export const BIG_FORMS = 70;
/**
 * How much of a piece's spacing its noises are faded by (globeGlsl.ts lost: from 0.22 of a noise's size to 0.8): each kept whole down to some two
 * spacings, gone by about a half; a pixel's own fading (1) began at four and a half.
 */
export const GEOMETRY = 0.44;

/**
 * The frame a patch's slopes are kept in at a way d (unit): its grid's way along laid on the ground there, and across it (d × that); its parent's
 * the same (its way along is the same, twice as long), and its children's.
 */
export function slopeFrame(f: PatchFrame, d: V3): [V3, V3] {
  const t = sub(f.along, scaled(d, dot(d, f.along)));
  const e1 = scaled(t, 1 / len(t));
  return [e1, cross(d, e1)];
}

/** Where a node's slope point a2, b2 (its grid's steps doubled) lies in its parent's slopes: the same place on the planet. */
export const inParent = (n: Node, a2: number, b2: number): [number, number] => [(n.i & 1) * GRID + a2 / 2, (n.j & 1) * GRID + b2 / 2];

/**
 * A patch's slopes, the processor's way (the graphics card's maker, terrainGlsl.ts u_pass 1 and 2, does the same): at each of its SLOPES by SLOPES
 * points (half its grid's steps), its surface's way up from the points round it, by `heightAt(way)` (m over the sphere of `radius`: the land as
 * finely as half its spacing has it), kept as its parts along the slope frame's two axes (the third, up, from them: `slopeOf`).
 */
export function patchSlopes(f: PatchFrame, radius: number, heightAt: (d: V3) => number): Float32Array {
  const side = SLOPES + 2;
  const points: V3[] = [];
  for (let y = -1; y <= SLOPES; y++)
    for (let x = -1; x <= SLOPES; x++) {
      const { d, off } = wayOf(f, x / 2, y / 2);
      points.push(add(scaled(off, radius), scaled(d, heightAt(d))));
    }
  const at = (x: number, y: number) => points[(y + 1) * side + x + 1]!;
  const out = new Float32Array(SLOPES * SLOPES * 2);
  for (let y = 0; y < SLOPES; y++)
    for (let x = 0; x < SLOPES; x++) {
      const { d } = wayOf(f, x / 2, y / 2);
      const n = cross(sub(at(x, y + 1), at(x, y - 1)), sub(at(x + 1, y), at(x - 1, y)));
      const up = scaled(n, Math.sign(dot(n, d)) / len(n));
      const [e1, e2] = slopeFrame(f, d);
      out[(y * SLOPES + x) * 2] = dot(up, e1);
      out[(y * SLOPES + x) * 2 + 1] = dot(up, e2);
    }
  return out;
}

/** The way up kept as its two parts `s` at a way d (`slopeFrame`'s; the far land's fragment shader does the same, glTrial.ts). */
export function slopeOf(f: PatchFrame, d: V3, s: readonly [number, number]): V3 {
  const [e1, e2] = slopeFrame(f, d);
  return add(add(scaled(e1, s[0]), scaled(e2, s[1])), scaled(d, Math.sqrt(Math.max(0, 1 - s[0] * s[0] - s[1] * s[1]))));
}

/** A vertex where the terrain's vertex shader puts it: from the way to its patch's middle on the sphere of `radius`, so far turned into its parent. */
export function placedOf(f: PatchFrame, radius: number, a: number, b: number, own: number, target: number, k: number): V3 {
  const { d, off } = wayOf(f, a, b);
  return add(scaled(off, radius), scaled(d, own + (target - own) * k));
}
