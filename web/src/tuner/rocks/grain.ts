// The rocks' grain (docs/land-up-close-plan/14-the-rocks.md), worked out once for every rock of every world and kept in two small blocks the graphics card
// reads: its noises, each a read in place of some forty sums a pixel, and made smaller as it is farther, so that nothing of them glitters. Each goes on
// seamlessly past its sides. Pure (`grainBlocks`), but for handing them to the card (`grainTextures`).

/** How many numbers a side of a block has, how many of its noise's cells. */
export const SIDE = 64;
export const CELLS = 16;
/** How much of a byte a climb of 1 a cell takes (the steepest is some 1.5). */
export const CLIMBS = 1 / 3.2;

/** A whole number's own chance, 0 to 1. */
function chance(x: number, y: number, z: number, n: number): number {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  h = Math.imul(h ^ (h >>> 15), 2246822507);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
}
const byte = (v: number) => Math.max(0, Math.min(255, Math.round(v * 255)));

/** A soft noise over a block, 0 to 1, into every fourth of `out` from `first` on; `climbs`: then how it climbs along x, y and z, a cell, into the three after it. */
function noiseOver(n: number, out: Uint8Array, first: number, climbs: boolean) {
  const each = SIDE / CELLS;
  const c = new Float32Array(CELLS ** 3);
  for (let z = 0; z < CELLS; z++) for (let y = 0; y < CELLS; y++) for (let x = 0; x < CELLS; x++) c[(z * CELLS + y) * CELLS + x] = chance(x, y, z, n);
  // (Where each of a side's places is: its cell, the next; how far into it, eased; how fast that goes.)
  const cell = Int32Array.from({ length: SIDE }, (_, i) => Math.floor(i / each));
  const next = cell.map((i) => (i + 1) % CELLS);
  const into = Float32Array.from({ length: SIDE }, (_, i) => ((t) => t * t * (3 - 2 * t))(((i % each) + 0.5) / each));
  const fast = Float32Array.from({ length: SIDE }, (_, i) => ((t) => 6 * t * (1 - t))(((i % each) + 0.5) / each));
  let at = first;
  for (let z = 0; z < SIDE; z++)
    for (let y = 0; y < SIDE; y++) {
      const [p, q, r, s] = [(cell[z]! * CELLS + cell[y]!) * CELLS, (cell[z]! * CELLS + next[y]!) * CELLS, (next[z]! * CELLS + cell[y]!) * CELLS, (next[z]! * CELLS + next[y]!) * CELLS];
      const [v, w, dv, dw] = [into[y]!, into[z]!, fast[y]!, fast[z]!];
      for (let x = 0; x < SIDE; x++, at += 4) {
        const i = cell[x]!;
        const j = next[x]!;
        const u = into[x]!;
        const a = c[p + i]! + (c[p + j]! - c[p + i]!) * u;
        const b = c[q + i]! + (c[q + j]! - c[q + i]!) * u;
        const d = c[r + i]! + (c[r + j]! - c[r + i]!) * u;
        const e = c[s + i]! + (c[s + j]! - c[s + i]!) * u;
        const low = a + (b - a) * v;
        const high = d + (e - d) * v;
        out[at] = byte(low + (high - low) * w);
        if (!climbs) continue;
        const l = c[p + j]! - c[p + i]! + (c[q + j]! - c[q + i]! - c[p + j]! + c[p + i]!) * v;
        const h = c[r + j]! - c[r + i]! + (c[s + j]! - c[s + i]! - c[r + j]! + c[r + i]!) * v;
        out[at + 1] = byte(0.5 + CLIMBS * fast[x]! * (l + (h - l) * w));
        out[at + 2] = byte(0.5 + CLIMBS * dv * (b - a + (e - d - b + a) * w));
        out[at + 3] = byte(0.5 + CLIMBS * dw * (high - low));
      }
    }
}
/**
 * The two blocks, four bytes a place: `relief`, a soft noise and how it climbs along each axis (its way out bent by it, without asking the pixels beside);
 * `marks`, round spots strewn in space, the more of them over a number the lower it is; a fleck's own number, each place's alone; two more soft noises.
 */
export function grainBlocks(): { relief: Uint8Array; marks: Uint8Array } {
  const [relief, marks] = [new Uint8Array(4 * SIDE ** 3), new Uint8Array(4 * SIDE ** 3)];
  noiseOver(1, relief, 0, true);
  noiseOver(2, marks, 2, false);
  noiseOver(3, marks, 3, false);
  for (let i = 0; i < SIDE ** 3; i++) marks[4 * i + 1] = byte(chance(i, 5, 7, 4));
  const each = SIDE / CELLS;
  const on = (v: number) => ((v % SIDE) + SIDE) % SIDE;
  for (let n = 0; n < CELLS ** 3 * 0.8; n++) {
    const [x, y, z] = [0, 1, 2].map((k) => chance(n, k, 3, 5) * SIDE) as [number, number, number];
    const wide = each * (0.3 + 0.75 * chance(n, 4, 3, 5) ** 2);
    const most = 0.25 + 0.75 * chance(n, 5, 3, 5);
    const far = Math.ceil(1.4 * wide);
    for (let k = -far; k <= far; k++)
      for (let j = -far; j <= far; j++)
        for (let i = -far; i <= far; i++) {
          const [a, b, c] = [Math.floor(x) + i, Math.floor(y) + j, Math.floor(z) + k];
          const off = Math.hypot(a + 0.5 - x, b + 0.5 - y, c + 0.5 - z) / wide;
          const at = 4 * ((on(c) * SIDE + on(b)) * SIDE + on(a));
          marks[at] = Math.max(marks[at]!, byte(most * Math.max(0, Math.min(1, (1.35 - off) / 0.7))));
        }
  }
  return { relief, marks };
}

/** The two blocks as the card has them, each with its smaller ones. */
export function grainTextures(gl: WebGL2RenderingContext, { relief, marks }: { relief: Uint8Array; marks: Uint8Array }): readonly [WebGLTexture, WebGLTexture] {
  const made = (data: Uint8Array) => {
    const t = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_3D, t);
    gl.texStorage3D(gl.TEXTURE_3D, Math.log2(SIDE) + 1, gl.RGBA8, SIDE, SIDE, SIDE);
    gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, SIDE, SIDE, SIDE, gl.RGBA, gl.UNSIGNED_BYTE, data);
    gl.generateMipmap(gl.TEXTURE_3D);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.REPEAT], [gl.TEXTURE_WRAP_R, gl.REPEAT]] as const) gl.texParameteri(gl.TEXTURE_3D, k, v);
    return t;
  };
  const both = [made(relief), made(marks)] as const;
  gl.bindTexture(gl.TEXTURE_3D, null);
  return both;
}
