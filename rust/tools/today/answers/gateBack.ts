// Today's gate from its side and from behind, as its two meshes are made (web/src/tuner/models/gateBack.ts): a ninth of each. `gateBack.jsonl`: what each
// mesh tells of itself, as `gate3d.jsonl` does (how many numbers, each column's sum, eight corners whole, its triangles' count; a number made of all the bytes
// of its corners, of its triangles, of its lines); each whole beside, in `gateBack/`, as the machine holds it, so that a last place can be told from a fault.
import { CORNER, type Mesh } from '../../../../web/src/lib/gate3d/mesh.ts';
import { backMesh, sideMesh } from '../../../../web/src/tuner/models/gateBack.ts';
import type { Out } from './out.ts';

const fnv = (v: Float32Array | Uint16Array) => {
  let h = 0x811c9dc5;
  for (const b of new Uint8Array(v.buffer, v.byteOffset, v.byteLength)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(out: Out, name: string, m: Mesh) {
  const a = m.corners;
  const sums = new Array<number>(CORNER).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % CORNER]! += a[i]!;
  const corners = a.length / CORNER;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * CORNER, (c + 1) * CORNER))) : [];
  out.raw(`gateBack/${name}.corners`, m.corners);
  out.raw(`gateBack/${name}.triangles`, m.triangles);
  out.raw(`gateBack/${name}.lines`, m.lines);
  return { name, n: a.length, sums, some, triangles: m.triangles.length, count: m.count, hash: fnv(a), order: fnv(m.triangles), lines: fnv(m.lines) };
}

export function gateBack(out: Out): void {
  const put = out.lines('gateBack');
  put(told(out, 'side', sideMesh()));
  put(told(out, 'back', backMesh()));
}
