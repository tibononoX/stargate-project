// Writes a sculpted character as a glTF binary file (lib/character/rig/model.ts reads it back, as it would one made elsewhere).
import { BONES, PARENTS, type Joints } from '../../lib/character/rig/skeleton.ts';
import type { Table } from '../../lib/character/pack.ts';
import type { V3 } from '../../lib/character/rig/math.ts';

/** A joint of its own besides the skeleton's: carried by `parent` (a bone's name, or another extra's), or as `extras` says (rig/model.ts `Extra`). */
export type ExtraJoint = { name: string; parent: string; at: V3; extras?: Record<string, unknown> };
export type Vertex = { at: V3; out: V3; a: V3; b: V3; edge: number; dark: number; gloss: number; bones: [number, number][] };
export type Part = { name: string; vertices: Vertex[]; triangles: number[] };

const byte = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255);
const signed = (v: number) => Math.round(Math.min(1, Math.max(-1, v)) * 127) & 255;

/** Places are kept in tenths of a millimetre: 16 bits each. */
const PLACE = 1e-4;

/** The same triangles, each near the last ones drawn: their file shrinks more, and a card works out fewer corners twice. */
function inTurn(triangles: readonly number[]): number[] {
  const around = new Map<number, Set<number>>();
  for (let i = 0; i < triangles.length; i++) around.set(triangles[i]!, (around.get(triangles[i]!) ?? new Set()).add(Math.floor(i / 3)));
  const out: number[] = [];
  const left = new Set(Array.from({ length: triangles.length / 3 }, (_, i) => i));
  let recent: number[] = [];
  while (left.size) {
    // The one that shares most with the corners just used, those with the fewest triangles left first.
    let best = -1;
    let most = -1;
    for (const [age, c] of recent.entries())
      for (const t of around.get(c)!) {
        let score = -age * 0.001;
        for (let k = 0; k < 3; k++) {
          const o = triangles[t * 3 + k]!;
          const at = recent.indexOf(o);
          if (at >= 0) score += (at < 3 ? 0.75 : 1 - at / 40) + 2 / Math.sqrt(around.get(o)!.size);
        }
        if (score > most) [best, most] = [t, score];
      }
    if (best < 0) best = left.values().next().value!;
    left.delete(best);
    const three = triangles.slice(best * 3, best * 3 + 3);
    out.push(...three);
    for (const c of three) around.get(c)!.delete(best);
    recent = [...three, ...recent.filter((c) => !three.includes(c))].slice(0, 24);
  }
  return out;
}

/** `joints`: where the skeleton's are in the pose it was sculpted in. Its tables: for scripts/pack.ts. */
export function writeGlb(name: string, joints: Joints, extra: readonly ExtraJoint[], parts: readonly Part[], extras: Record<string, unknown> = {}): { file: Uint8Array; tables: Table[] } {
  const names = [...BONES, ...extra.map((e) => e.name)];
  const at: V3[] = [...joints, ...extra.map((e) => e.at)];
  const parents = [...PARENTS, ...extra.map((e) => names.indexOf(e.parent))];
  // What goes by one name is drawn as one; corners in the order they are first met.
  const all: Vertex[] = [];
  const triangles: number[] = [];
  const primitives = [...new Set(parts.map((p) => p.name))].map((part) => {
    const from = triangles.length;
    for (const p of parts) {
      if (p.name !== part) continue;
      const now = new Map<number, number>();
      for (const t of inTurn(p.triangles)) {
        if (!now.has(t)) now.set(t, all.push(p.vertices[t]!) - 1);
        triangles.push(now.get(t)!);
      }
    }
    return { name: part, from, count: triangles.length - from };
  });
  if (all.length > 65535) throw new Error(`${name}: ${all.length} corners, 65535 at most`);
  // 8 bytes of place; then 4 each of way out, colour, second colour and its edge, looks, bones, their shares.
  const [PLACES, STRIDE] = [8, 24];
  const looks = all.length * PLACES;
  const indices = looks + all.length * STRIDE;
  const indexEnd = Math.ceil((indices + triangles.length * 2) / 4) * 4;
  const binary = new ArrayBuffer(indexEnd + names.length * 64);
  const v = new DataView(binary);
  const placed = all.map((p) => p.at.map((c) => Math.round(c / PLACE)));
  all.forEach((p, i) => {
    placed[i]!.forEach((c, j) => v.setInt16(i * PLACES + j * 2, c, true));
    const o = looks + i * STRIDE;
    p.out.forEach((c, j) => v.setUint8(o + j, signed(c)));
    [...p.a, 1].forEach((c, j) => v.setUint8(o + 4 + j, byte(c)));
    [...p.b, 0.5 + p.edge / 2].forEach((c, j) => v.setUint8(o + 8 + j, byte(c)));
    [p.dark, p.gloss, 0, 0].forEach((c, j) => v.setUint8(o + 12 + j, byte(c)));
    const bones = [...p.bones].sort((a, b) => b[1] - a[1]).slice(0, 4).filter((b) => b[1] > 0.004);
    const sum = bones.reduce((s, b) => s + b[1], 0);
    let left = 255;
    bones.forEach(([bone, share], j) => {
      const w = j === bones.length - 1 ? left : Math.min(left, Math.round((share / sum) * 255));
      left -= w;
      v.setUint8(o + 16 + j, bone);
      v.setUint8(o + 20 + j, w);
    });
  });
  triangles.forEach((t, i) => v.setUint16(indices + i * 2, t, true));
  // (What binds a corner to its joints brings it back to metres.)
  at.forEach((p, i) => [PLACE, 0, 0, 0, 0, PLACE, 0, 0, 0, 0, PLACE, 0, -p[0], -p[1], -p[2], 1].forEach((c, j) => v.setFloat32(indexEnd + i * 64 + j * 4, c, true)));
  const [lo, hi] = [Math.min, Math.max].map((f) => [0, 1, 2].map((j) => placed.reduce((m, p) => f(m, p[j]!), placed[0]![j]!)));
  const attribute = (byteOffset: number, componentType: number, type: string, normalized: boolean) => ({ bufferView: 1, byteOffset, componentType, type, count: all.length, ...(normalized ? { normalized } : {}) });
  const json = {
    asset: { version: '2.0', generator: 'web/scripts/people.ts', extras },
    extensionsUsed: ['KHR_mesh_quantization'],
    extensionsRequired: ['KHR_mesh_quantization'],
    scene: 0,
    scenes: [{ nodes: [0, names.length] }],
    nodes: [
      ...names.map((n, i) => {
        const p = parents[i]!;
        const children = parents.flatMap((q, j) => (q === i ? [j] : []));
        return { name: n, translation: at[i]!.map((c, j) => c - (p < 0 ? 0 : at[p]![j]!)), ...(children.length ? { children } : {}), ...(i >= BONES.length && extra[i - BONES.length]!.extras ? { extras: extra[i - BONES.length]!.extras } : {}) };
      }),
      { name, mesh: 0, skin: 0 },
    ],
    skins: [{ joints: names.map((_, i) => i), inverseBindMatrices: 0, skeleton: 0 }],
    meshes: [{ name, primitives: primitives.map((p, i) => ({ attributes: { POSITION: 1, NORMAL: 2, COLOR_0: 3, _PAINT: 4, _LOOK: 5, JOINTS_0: 6, WEIGHTS_0: 7 }, indices: 8 + i, material: 0, extras: { part: p.name } })) }],
    materials: [{ name: 'flat', pbrMetallicRoughness: { metallicFactor: 0, roughnessFactor: 1 } }],
    accessors: [
      { bufferView: 3, componentType: 5126, type: 'MAT4', count: names.length },
      { bufferView: 0, componentType: 5122, type: 'VEC3', count: all.length, min: lo, max: hi },
      attribute(0, 5120, 'VEC3', true),
      attribute(4, 5121, 'VEC4', true),
      attribute(8, 5121, 'VEC4', true),
      attribute(12, 5121, 'VEC4', true),
      attribute(16, 5121, 'VEC4', false),
      attribute(20, 5121, 'VEC4', true),
      ...primitives.map((p) => ({ bufferView: 2, byteOffset: p.from * 2, componentType: 5123, type: 'SCALAR', count: p.count })),
    ],
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: looks, byteStride: PLACES, target: 34962 },
      { buffer: 0, byteOffset: looks, byteLength: all.length * STRIDE, byteStride: STRIDE, target: 34962 },
      { buffer: 0, byteOffset: indices, byteLength: triangles.length * 2, target: 34963 },
      { buffer: 0, byteOffset: indexEnd, byteLength: names.length * 64 },
    ],
    buffers: [{ byteLength: binary.byteLength }],
  };
  const text = new TextEncoder().encode(JSON.stringify(json));
  const textSize = Math.ceil(text.length / 4) * 4;
  const file = new Uint8Array(28 + textSize + binary.byteLength);
  const f = new DataView(file.buffer);
  [0x46546c67, 2, file.length, textSize, 0x4e4f534a].forEach((n, i) => f.setUint32(i * 4, n, true));
  file.fill(32, 20, 20 + textSize);
  file.set(text, 20);
  f.setUint32(20 + textSize, binary.byteLength, true);
  f.setUint32(24 + textSize, 0x004e4942, true);
  file.set(new Uint8Array(binary), 28 + textSize);
  const first = 28 + textSize;
  return {
    file,
    tables: [
      { at: first, rows: all.length, width: PLACES / 2, bytes: 2 },
      { at: first + looks, rows: all.length, width: STRIDE, bytes: 1 },
      { at: first + indices, rows: triangles.length / 3, width: 3, bytes: 2, corners: true },
    ],
  };
}
