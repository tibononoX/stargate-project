// Today's trees as they are meshed: `makeGrown` itself (species.ts), from the species written whole (`species.jsonl`). `meshed.jsonl`: what each mesh tells of
// itself at both its levels (how many numbers, each column's sum, a number made of all its bytes, eight corners whole), its bounds, its crown, its leaf's and
// its bark's numbers; too many corners to write each.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { packed, type PackedLevel } from '../../../../web/src/tuner/trees/packed.ts';
import { makeGrown, type Species } from '../../../../web/src/tuner/trees/species.ts';
import type { Out } from './out.ts';

const AGE_NAMES = ['Young', 'Half', 'Grown', 'Old', 'Ancient', 'Dead', 'Relic'];
const STRIDE = 12;

function told(a: Float32Array) {
  const sums = new Array<number>(STRIDE).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % STRIDE]! += a[i]!;
  // (FNV-1a over its bytes: the same number only where every corner is the same to the bit.)
  let h = 0x811c9dc5;
  for (const b of new Uint8Array(a.buffer, a.byteOffset, a.byteLength)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  const corners = a.length / STRIDE;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * STRIDE, (c + 1) * STRIDE))) : [];
  return { n: a.length, sums, hash: h, some };
}

const fnv = (bytes: Uint8Array) => {
  let h = 0x811c9dc5;
  for (const b of bytes) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
/** A level as the game keeps it (packed.ts): how many corners, how many in its index, where its twigs begin, a number of all its corners' bytes and one of its index (as 32 bits each). */
const kept = (l: PackedLevel) => ({ corners: l.corners.byteLength / 20, index: l.index.length, twigs: l.twigs, hash: fnv(new Uint8Array(l.corners)), order: fnv(new Uint8Array(Uint32Array.from(l.index).buffer)) });

export function meshed(out: Out, folder: string): void {
  const put = out.lines('meshed');
  const all = readFileSync(join(folder, 'species.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l) as { world: number; kind: string; species: Species });
  all.forEach(({ world, kind, species }, nth) => {
    // (One species in four as it is described, grown; one in sixteen at every age, another tree of it.)
    const which: [number, number][] = nth % 4 === 0 ? [[2, 0]] : [];
    if (nth % 16 === 0) for (let age = 0; age < 7; age++) which.push([age, 1]);
    for (const [age, tree] of which) {
      const { tree: t, facts } = makeGrown(species, tree, age);
      const p = packed(t);
      put({ world, kind, age: AGE_NAMES[age], tree, packed: { full: kept(p.full), mid: kept(p.mid), fit: p.fit, top: p.top, squash: p.squash }, tries: facts.tries, tall: facts.tall, perch: facts.perch ?? null, end: facts.end ?? null, full: told(t.full), mid: told(t.mid), bark: t.bark, crown: t.crown, crownSize: t.crownSize, centre: t.centre, radius: t.radius, leaf: t.leaf, barks: t.barks });
    }
  });
}
