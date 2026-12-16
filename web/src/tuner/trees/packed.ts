// A tree as Play in 3D keeps it (docs/seeded-trees-plan/09-into-the-game.md): each corner once, in 20 bytes in place of 48, and which three make each triangle: a world's trees in seven ages take
// less room than its three by hand did. Its place 16 bits each way over the tree's own ball, its own number with it (a leaf's: make.ts `ownLeaf`); its normal 8 bits each way, what it is made of with
// them; its colour 10 bits each (a piece of bark's is the way its wood runs: -1 to 1); its place on its card two half floats. Made in the workers (treeWorker.ts). Pure.
import { MAT, STRIDE, type Tree } from './make.ts';
import { squashOf } from './squash.ts';

type V3 = readonly [number, number, number];
export type PackedLevel = { corners: ArrayBuffer; index: Uint16Array | Uint32Array; /** Where its twigs begin among its index: laid last (grownMesh.ts). */ twigs: number };
export type PackedTree = Pick<Tree, 'bark' | 'crown' | 'crownSize' | 'centre' | 'radius' | 'leaf' | 'barks'> & {
  full: PackedLevel;
  mid: PackedLevel;
  /** What its corners' places are over: its middle, half its longest side, m. */
  fit: readonly [number, number, number, number];
  /** How high it goes, m; how it is stretched to fill its pictures (squash.ts). */
  top: number;
  squash: V3;
  /** A dead one's: where the far end of what lies of it is, if it lies; where a young tree may grow on it (growth.ts). */
  end?: V3;
  perch?: V3;
};
/** A corner's bytes. */
export const CORNER = 20;

const floats = new Float32Array(1), bits = new Uint32Array(floats.buffer);
/** A number as a half float: the small and the plain ones a place on a card takes (-8 to 8). */
export function half(v: number): number {
  floats[0] = v;
  const b = bits[0]!, sign = (b >>> 16) & 0x8000, e = ((b >>> 23) & 255) - 112, m = b & 0x7fffff;
  if (e <= 0) return sign;
  return e > 30 ? sign | 0x7bff : sign | (e << 10) | (m >>> 13);
}
const short = (v: number) => Math.round(Math.min(1, Math.max(-1, v)) * 32767);

function level(data: Float32Array, fit: PackedTree['fit']): PackedLevel {
  const n = data.length / STRIDE, out = new ArrayBuffer(n * CORNER), [i16, i8, u32, u16] = [new Int16Array(out), new Int8Array(out), new Uint32Array(out), new Uint16Array(out)];
  const index = new Uint32Array(n), seen = new Map<string, number>();
  let [many, twigs] = [0, n];
  for (let c = 0; c < n; c++) {
    const o = c * STRIDE, at = many * CORNER, of = data[o + 9]!, mat = Math.round(of);
    if (mat !== MAT.twig) twigs = c + 1;
    for (let k = 0; k < 3; k++) {
      i16[at / 2 + k] = short((data[o + k]! - fit[k]!) / fit[3]);
      i8[at + 8 + k] = Math.round(Math.min(1, Math.max(-1, data[o + 3 + k]!)) * 127);
    }
    i16[at / 2 + 3] = short((of - mat) / 0.449);
    i8[at + 11] = mat;
    const colour = (k: number) => Math.round((Math.min(1, Math.max(-1, data[o + 6 + k]!)) * 0.5 + 0.5) * 1023);
    u32[(at + 12) / 4] = colour(0) | (colour(1) << 10) | (colour(2) << 20);
    u16[(at + 16) / 2] = half(data[o + 10]!);
    u16[(at + 18) / 2] = half(data[o + 11]!);
    const w = at / 4, key = `${u32[w]},${u32[w + 1]},${u32[w + 2]},${u32[w + 3]},${u32[w + 4]}`, had = seen.get(key);
    if (had === undefined) seen.set(key, many);
    index[c] = had ?? many++;
  }
  return { corners: out.slice(0, many * CORNER), index: many < 65536 ? Uint16Array.from(index) : index, twigs };
}

export function packed(tree: Tree): PackedTree {
  const { full, mid, bark, crown, crownSize, centre, radius, leaf, barks } = tree, lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (const data of [full, mid])
    for (let o = 0; o < data.length; o += STRIDE)
      for (let k = 0; k < 3; k++) {
        lo[k] = Math.min(lo[k]!, data[o + k]!);
        hi[k] = Math.max(hi[k]!, data[o + k]!);
      }
  const fit = [(lo[0]! + hi[0]!) / 2, (lo[1]! + hi[1]!) / 2, (lo[2]! + hi[2]!) / 2, Math.max(1e-3, ...[0, 1, 2].map((k) => (hi[k]! - lo[k]!) / 2))] as const;
  return { full: level(full, fit), mid: level(mid, fit), bark, crown, crownSize, centre, radius, ...(leaf ? { leaf } : {}), ...(barks ? { barks } : {}), fit, top: hi[1]!, squash: squashOf(full, centre, radius, STRIDE) };
}
/** Its buffers, for a worker to hand over. */
export const buffersOf = (t: PackedTree): ArrayBuffer[] => [t.full, t.mid].flatMap((l) => [l.corners, l.index.buffer as ArrayBuffer]);

/** Its corners' attributes in the vertex array bound, its buffers bound: to be read by a vertex shader made `unpacked`. */
export function packedAttributes(gl: WebGL2RenderingContext) {
  const each = [[4, gl.SHORT, true, 0], [4, gl.BYTE, true, 8], [4, gl.UNSIGNED_INT_2_10_10_10_REV, true, 12], [2, gl.HALF_FLOAT, false, 16]] as const;
  each.forEach(([size, type, norm, at], k) => {
    gl.enableVertexAttribArray(k);
    gl.vertexAttribPointer(k, size, type, norm, CORNER, at);
  });
}
/** A vertex shader that reads a tree's corners as make.ts lays them out, made to read them packed: `u_fit` its tree's. */
export function unpacked(vs: string): string {
  const out = vs
    .replace(/layout\(location = 0\) in vec3 a_at;/, 'layout(location = 0) in vec4 p_at;\nuniform vec4 u_fit;\n#define a_at (p_at.xyz * u_fit.w + u_fit.xyz)')
    .replace(/layout\(location = 1\) in vec3 a_normal;/, 'layout(location = 1) in vec4 p_normal;\n#define a_normal p_normal.xyz')
    .replace(/layout\(location = 2\) in vec3 a_colour;/, 'layout(location = 2) in vec4 p_colour;\n#define a_colour (p_colour.rgb * 2.0 - 1.0)')
    .replace(/layout\(location = 3\) in vec3 a_mat;/, 'layout(location = 3) in vec2 p_uv;\n#define a_mat vec3(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv)');
  if (out.match(/p_(at|normal|colour|uv);/g)?.length !== 4) throw new Error('A vertex shader without the corners of make.ts');
  return out;
}
