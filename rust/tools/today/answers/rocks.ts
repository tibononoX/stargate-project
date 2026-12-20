// Today's rocks as they are made: `rocksOf` itself (rocks/make.ts), for some seeds in each bedrock. `rocks.jsonl`: what each mesh tells of itself, whole and in
// few faces (how many numbers, each column's sum, a number made of all its bytes, eight corners whole; its triangles' count and a number made of them all).
import { rocksOf, FORMS, CORNER, type Mesh } from '../../../../web/src/tuner/rocks/make.ts';
import { grainBlocks } from '../../../../web/src/tuner/rocks/grain.ts';
import type { Out } from './out.ts';

const ROCKS = ['granite', 'basalt', 'sandstone', 'limestone', 'slate', 'quartz'] as const;
const SEEDS = [3000, 107, 41, 7, 123456];

const fnv = (bytes: Uint8Array) => {
  let h = 0x811c9dc5;
  for (const b of bytes) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(m: Mesh | undefined) {
  if (!m) return null;
  const a = m.corners;
  const sums = new Array<number>(CORNER).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % CORNER]! += a[i]!;
  const corners = a.length / CORNER;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * CORNER, (c + 1) * CORNER))) : [];
  // (Its shape for whoever walks: its heights' bytes in a number, each piece's outline's and its peak's.)
  const bytes = (f: Float32Array) => fnv(new Uint8Array(f.buffer, f.byteOffset, f.byteLength));
  const shape = m.shape ? { half: m.shape.half, heights: bytes(m.shape.heights), pieces: m.shape.pieces.map((p) => [p.outline.length, bytes(p.outline), bytes(p.peak)]) } : null;
  return { n: a.length, sums, hash: fnv(new Uint8Array(a.buffer, a.byteOffset, a.byteLength)), some, triangles: m.triangles.length, order: fnv(new Uint8Array(m.triangles.buffer, m.triangles.byteOffset, m.triangles.byteLength)), shape };
}

export function rocks(out: Out): void {
  const put = out.lines('rocks');
  // (Their grain: the two blocks, a number made of all the bytes of each.)
  const g = grainBlocks();
  out.lines('grain')({ relief: fnv(g.relief), marks: fnv(g.marks), n: g.relief.length });
  for (const seed of SEEDS)
    for (const rock of ROCKS) {
      const tint = 3 + ROCKS.indexOf(rock);
      const made = rocksOf(rock, seed, tint);
      for (const form of FORMS) put({ seed, rock, form, tint, full: told(made.full[form]), rough: told(made.rough[form]) });
    }
}
