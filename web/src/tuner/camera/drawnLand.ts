// The land as it is drawn, looked up (docs/land-up-close-plan/12-the-trees.md): far off its pieces have a point every hundred metres, so that a crest is drawn
// tens of metres lower than it is and a valley's floor higher; what stands there must stand on the land drawn, or it floats over the one and lies buried in the
// other. Each beat the terrain (glTerrain.ts) writes which of its pieces is drawn where, in a small map round the eye (a window of the face's finer squares);
// a vertex shader reads its piece there, and its height from that piece's own points, between them as its triangles are, turned into its parent's as it is.
// Finer pieces than these (points under FINER m) hold the land as it is: what stands on them keeps its own height. Pure; its GLSL's twin here for the tests.
import { facePoint, type V3 } from './globeMap.ts';
import { across, FINE, GRID, LEAF, nodeSide, type Node } from './quadtree.ts';
import { BORDER, SIDE } from './terrain.ts';
import { alongOf, BLOCK } from './treePlaces.ts';

/** The window's side, in squares; how many faces of the cube may have one (three meet at a corner). */
export const WINDOW = 256;
export const WINDOWS = 3;
/** Pieces whose points are nearer than this, m, hold the land as it is. */
const FINER = 10;
/** The window's squares are the nodes of this depth: a quarter of the finest piece looked up here, so many m a side at the face's middle. */
export function windowDepth(radius: number): number {
  for (let d = 1; d <= LEAF; d++) if (nodeSide(d, radius) / GRID < FINER) return d;
  return LEAF;
}
/** Where a face's window begins (its first square's place among the face's, i and j), the eye in its middle; none where the eye is too far from the face. */
export function windowAt(eye: V3, face: number, depth: number): [number, number] | null {
  const n = across(depth);
  // (The eye's way brought onto the face's plane, past its edge where the eye is over another face.)
  const [o, a, b] = [facePoint(face, 0.5, 0.5), facePoint(face, 1, 0.5), facePoint(face, 0.5, 1)];
  const dot = (p: V3, q: V3) => p[0] * q[0] + p[1] * q[1] + p[2] * q[2];
  const less = (p: V3, q: V3): V3 => [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
  const ahead = dot(eye, o);
  if (ahead <= 0.1 * Math.hypot(...eye)) return null;
  const at = [less(a, o), less(b, o)].map((v) => Math.floor(((dot(eye, v) / ahead + 1) / 2) * n) - WINDOW / 2) as [number, number];
  return at.every((c) => c + WINDOW > 0 && c < n) ? at : null;
}
/** What a square says: the slot its piece's heights are in (terrainGlsl.ts PATCHES), its depth, how far it has faded in from its parent's. */
export const pieceCode = (slot: number, depth: number, fade: number) => (slot + 1) | (depth << 12) | (Math.round(255 * Math.min(1, Math.max(0, fade))) << 17);
/** Writes a piece's quarters that are drawn (quadtree.ts Drawn) into its face's window (`map`, from `base`); whether any of it lies there. */
export function markPiece(map: Uint32Array, base: readonly [number, number], depth: number, node: Node, quarters: number, code: number): boolean {
  if (node.depth >= depth) return false;
  const half = 2 ** (depth - node.depth - 1);
  let any = false;
  for (let q = 0; q < 4; q++) {
    if (!(quarters & (1 << q))) continue;
    const [i0, j0] = [(2 * node.i + (q & 1)) * half - base[0], (2 * node.j + (q >> 1)) * half - base[1]];
    const [from, to] = [Math.max(0, i0), Math.min(WINDOW, i0 + half)];
    if (from >= to) continue;
    for (let j = Math.max(0, j0); j < Math.min(WINDOW, j0 + half); j++) {
      map.fill(code, j * WINDOW + from, j * WINDOW + to);
      any = true;
    }
  }
  return any;
}
/**
 * Where a block of the woods' cells (treePlaces.ts) lies in its face's window: its two places there as squares of how far across it one is (s, t from -1 to 1):
 * u's 1, s, s², the window's number; v's 1, t, t².
 */
export function blockOn(bi: number, bj: number, base: readonly [number, number], depth: number, layer: number, out: Float32Array = new Float32Array(8)): Float32Array {
  const n = across(depth);
  const at = (b: number, from: number) => {
    const u = (s: number) => ((alongOf((b + (s + 1) / 2) * BLOCK) + 1) / 2) * n - from;
    return [u(0), (u(1) - u(-1)) / 2, (u(1) + u(-1)) / 2 - u(0)];
  };
  out.set([...at(bi, base[0]), layer, ...at(bj, base[1]), 0]);
  return out;
}

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/**
 * GLSL, a vertex shader's: how high the land is drawn at a place of a block (p: how far across it, -1 to 1), so far (off, m) from the eye to it at the height of
 * the eye's own ground, as the terrain measures (TERRAIN_VS); `own`, its own height, where no piece is looked up. (`columns`: the atlas's.)
 */
export const drawnGlsl = (columns: number) => `
uniform highp usampler2DArray u_pieces;
uniform highp usampler2D u_atlas;
uniform ivec2 u_windows[${WINDOWS}];
uniform int u_windowDepth;
uniform float u_range[${FINE + 1}];
uniform float u_start[${FINE + 1}];
uniform vec4 u_on[2];
float drawnAt(vec2 p, float off, float own) {
  int layer = int(u_on[0].w);
  if (layer < 0) return own;
  vec2 at = vec2(u_on[0].x + p.x * (u_on[0].y + p.x * u_on[0].z), u_on[1].x + p.y * (u_on[1].y + p.y * u_on[1].z));
  ivec2 c = ivec2(floor(at));
  if (min(c.x, c.y) < 0 || max(c.x, c.y) >= ${WINDOW}) return own;
  uint code = texelFetch(u_pieces, ivec3(c, layer), 0).r;
  if (code == 0u) return own;
  int slot = int(code & 4095u) - 1;
  int depth = int((code >> 12) & 31u);
  // Where it is in its piece's grid.
  int more = u_windowDepth - depth;
  vec2 ab = (vec2((u_windows[layer] + c) & ((1 << more) - 1)) + (at - vec2(c))) * ${f(GRID)} / float(1 << more);
  ivec2 g = min(ivec2(ab), ivec2(${GRID - 1}));
  vec2 w = ab - vec2(g);
  ivec2 in_ = ivec2(slot % ${columns}, slot / ${columns}) * ${SIDE} + ${BORDER} + g;
  // How far it has turned into its parent there (terrainGlsl.ts TERRAIN_VS).
  float k = depth > 0 ? clamp((off - u_start[depth] * u_range[depth]) / (u_range[depth] * (1.0 - u_start[depth])), 0.0, 1.0) : 0.0;
  k = max(k, 1.0 - float(code >> 17) / 255.0);
  // Between its triangle's three corners: each square cut along its main diagonal.
  bool low = w.x >= w.y;
  uvec2 a = texelFetch(u_atlas, in_, 0).rg;
  uvec2 b = texelFetch(u_atlas, in_ + (low ? ivec2(1, 0) : ivec2(0, 1)), 0).rg;
  uvec2 d = texelFetch(u_atlas, in_ + 1, 0).rg;
  vec3 h = mix(uintBitsToFloat(uvec3(a.x, b.x, d.x)), uintBitsToFloat(uvec3(a.y, b.y, d.y)), k);
  return low ? h.x + (h.y - h.x) * w.x + (h.z - h.y) * w.y : h.x + (h.y - h.x) * w.y + (h.z - h.y) * w.x;
}`;
/** The same for the tests: which piece is looked up at a place of a window, and where in its grid (a, b: 0 to GRID); none: null. */
export function pieceAt(map: Uint32Array, base: readonly [number, number], depth: number, u: number, v: number): { slot: number; depth: number; a: number; b: number } | null {
  const c = [Math.floor(u), Math.floor(v)] as const;
  if (Math.min(...c) < 0 || Math.max(...c) >= WINDOW) return null;
  const code = map[c[1] * WINDOW + c[0]]!;
  if (!code) return null;
  const d = (code >> 12) & 31;
  const n = 2 ** (depth - d);
  const in_ = (k: 0 | 1, w: number) => (((((base[k] + c[k]) % n) + n) % n) + w - c[k]) * (GRID / n);
  return { slot: (code & 4095) - 1, depth: d, a: in_(0, u), b: in_(1, v) };
}
