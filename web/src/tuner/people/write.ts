// Writes a sculpted character as a glTF binary file (lib/character/rig/model.ts reads it back, as it would one made elsewhere).
import { BONES, PARENTS, type Joints } from '../../lib/character/rig/skeleton.ts';
import type { V3 } from '../../lib/character/rig/math.ts';

/** A joint of its own besides the skeleton's: carried by `parent` (a bone's name, or another extra's), or as `extras` says (rig/model.ts `Extra`). */
export type ExtraJoint = { name: string; parent: string; at: V3; extras?: Record<string, unknown> };
export type Vertex = { at: V3; out: V3; a: V3; b: V3; edge: number; dark: number; gloss: number; bones: [number, number][] };
export type Part = { name: string; vertices: Vertex[]; triangles: number[] };

const byte = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255);
const signed = (v: number) => Math.round(Math.min(1, Math.max(-1, v)) * 127) & 255;

/** `joints`: where the skeleton's are in the pose it was sculpted in. */
export function writeGlb(name: string, joints: Joints, extra: readonly ExtraJoint[], parts: readonly Part[], extras: Record<string, unknown> = {}): Uint8Array {
  const names = [...BONES, ...extra.map((e) => e.name)];
  const at: V3[] = [...joints, ...extra.map((e) => e.at)];
  const parents = [...PARENTS, ...extra.map((e) => names.indexOf(e.parent))];
  const all = parts.flatMap((p) => p.vertices);
  const triangles: number[] = [];
  const primitives: { name: string; from: number; count: number }[] = [];
  let first = 0;
  for (const p of parts) {
    primitives.push({ name: p.name, from: triangles.length, count: p.triangles.length });
    for (const t of p.triangles) triangles.push(t + first);
    first += p.vertices.length;
  }
  // 12 bytes of place, 4 each of way out, colour, second colour and its edge, looks, bones, their shares.
  const STRIDE = 36;
  const wide = all.length > 65535;
  const indexBytes = triangles.length * (wide ? 4 : 2);
  const indexEnd = Math.ceil((all.length * STRIDE + indexBytes) / 4) * 4;
  const binary = new ArrayBuffer(indexEnd + names.length * 64);
  const v = new DataView(binary);
  all.forEach((p, i) => {
    const o = i * STRIDE;
    p.at.forEach((c, j) => v.setFloat32(o + j * 4, c, true));
    p.out.forEach((c, j) => v.setUint8(o + 12 + j, signed(c)));
    [...p.a, 1].forEach((c, j) => v.setUint8(o + 16 + j, byte(c)));
    [...p.b, 0.5 + p.edge / 2].forEach((c, j) => v.setUint8(o + 20 + j, byte(c)));
    [p.dark, p.gloss, 0, 0].forEach((c, j) => v.setUint8(o + 24 + j, byte(c)));
    const bones = [...p.bones].sort((a, b) => b[1] - a[1]).slice(0, 4).filter((b) => b[1] > 0.004);
    const sum = bones.reduce((s, b) => s + b[1], 0);
    let left = 255;
    bones.forEach(([bone, share], j) => {
      const w = j === bones.length - 1 ? left : Math.min(left, Math.round((share / sum) * 255));
      left -= w;
      v.setUint8(o + 28 + j, bone);
      v.setUint8(o + 32 + j, w);
    });
  });
  triangles.forEach((t, i) => (wide ? v.setUint32(all.length * STRIDE + i * 4, t, true) : v.setUint16(all.length * STRIDE + i * 2, t, true)));
  at.forEach((p, i) => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -p[0], -p[1], -p[2], 1].forEach((c, j) => v.setFloat32(indexEnd + i * 64 + j * 4, c, true)));
  const lo = [0, 1, 2].map((j) => Math.min(...all.map((p) => Math.fround(p.at[j]!))));
  const hi = [0, 1, 2].map((j) => Math.max(...all.map((p) => Math.fround(p.at[j]!))));
  const attribute = (byteOffset: number, componentType: number, type: string, normalized: boolean, more = {}) => ({ bufferView: 0, byteOffset, componentType, type, count: all.length, ...(normalized ? { normalized } : {}), ...more });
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
      { bufferView: 2, componentType: 5126, type: 'MAT4', count: names.length },
      attribute(0, 5126, 'VEC3', false, { min: lo, max: hi }),
      attribute(12, 5120, 'VEC3', true),
      attribute(16, 5121, 'VEC4', true),
      attribute(20, 5121, 'VEC4', true),
      attribute(24, 5121, 'VEC4', true),
      attribute(28, 5121, 'VEC4', false),
      attribute(32, 5121, 'VEC4', true),
      ...primitives.map((p) => ({ bufferView: 1, byteOffset: p.from * (wide ? 4 : 2), componentType: wide ? 5125 : 5123, type: 'SCALAR', count: p.count })),
    ],
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: all.length * STRIDE, byteStride: STRIDE, target: 34962 },
      { buffer: 0, byteOffset: all.length * STRIDE, byteLength: indexBytes, target: 34963 },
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
  return file;
}
