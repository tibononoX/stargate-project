// Reading a glTF binary file (.glb: the format Blender and the like export), what the characters need of it: nodes, skins,
// meshes, animations, and the numbers they point to. No package: the format is a JSON text and one block of bytes. Pure.
export type Gltf = {
  nodes?: { name?: string; children?: number[]; mesh?: number; skin?: number; translation?: number[]; rotation?: number[]; scale?: number[]; matrix?: number[]; extras?: Record<string, unknown> }[];
  skins?: { joints: number[]; inverseBindMatrices?: number }[];
  meshes?: { name?: string; primitives: Primitive[] }[];
  materials?: { name?: string; pbrMetallicRoughness?: { baseColorFactor?: number[]; baseColorTexture?: { index: number }; metallicFactor?: number; roughnessFactor?: number } }[];
  textures?: { source?: number }[];
  images?: { bufferView?: number; mimeType?: string; uri?: string }[];
  animations?: { name?: string; channels: { sampler: number; target: { node?: number; path: string } }[]; samplers: { input: number; output: number; interpolation?: string }[] }[];
  accessors?: { bufferView?: number; byteOffset?: number; componentType: number; normalized?: boolean; count: number; type: string; sparse?: unknown }[];
  bufferViews?: { byteOffset?: number; byteLength: number; byteStride?: number }[];
  extensionsRequired?: string[];
  asset?: { version: string; extras?: Record<string, unknown> };
};
export type Primitive = { attributes: Record<string, number>; indices?: number; material?: number; mode?: number; extras?: Record<string, unknown> };
export type Glb = { json: Gltf; bytes: DataView };

const MAGIC = 0x46546c67;
export const SIZE: Record<string, number> = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
/** What this reads of what a file may say it can't be read without. */
const KNOWN = ['KHR_mesh_quantization'];

export function readGlb(file: ArrayBuffer): Glb {
  const view = new DataView(file);
  if (file.byteLength < 20 || view.getUint32(0, true) !== MAGIC || view.getUint32(4, true) !== 2) throw new Error('Not a glTF 2 binary file');
  let json: Gltf | null = null;
  let bytes = new DataView(new ArrayBuffer(0));
  for (let at = 12; at + 8 <= view.byteLength; ) {
    const size = view.getUint32(at, true);
    const kind = view.getUint32(at + 4, true);
    if (kind === 0x4e4f534a) json = JSON.parse(new TextDecoder().decode(new Uint8Array(file, at + 8, size))) as Gltf;
    else if (kind === 0x004e4942) bytes = new DataView(file, at + 8, size);
    at += 8 + size;
  }
  if (!json) throw new Error('A glTF file without its description');
  const unknown = (json.extensionsRequired ?? []).filter((e) => !KNOWN.includes(e));
  if (unknown.length) throw new Error(`This glTF file needs ${unknown.join(', ')}: export it without compression`);
  return { json, bytes };
}

/** An accessor's numbers, one after another; whole ones said to be shares (`normalized`) as shares. */
export function numbers({ json, bytes }: Glb, accessor: number): Float32Array {
  const a = json.accessors?.[accessor];
  if (!a) throw new Error(`glTF: no accessor ${accessor}`);
  if (a.sparse) throw new Error('glTF: sparse accessors are not read');
  const n = SIZE[a.type]!;
  const out = new Float32Array(a.count * n);
  if (a.bufferView === undefined) return out;
  const v = json.bufferViews![a.bufferView]!;
  const [size, read, whole] = (
    {
      5120: [1, (o: number) => bytes.getInt8(o), 127],
      5121: [1, (o: number) => bytes.getUint8(o), 255],
      5122: [2, (o: number) => bytes.getInt16(o, true), 32767],
      5123: [2, (o: number) => bytes.getUint16(o, true), 65535],
      5125: [4, (o: number) => bytes.getUint32(o, true), 1],
      5126: [4, (o: number) => bytes.getFloat32(o, true), 1],
    } as Record<number, [number, (o: number) => number, number]>
  )[a.componentType]!;
  const stride = v.byteStride ?? size * n;
  const from = (v.byteOffset ?? 0) + (a.byteOffset ?? 0);
  for (let i = 0; i < a.count; i++) for (let j = 0; j < n; j++) out[i * n + j] = a.normalized ? Math.max(-1, read(from + i * stride + j * size) / whole) : read(from + i * stride + j * size);
  return out;
}
