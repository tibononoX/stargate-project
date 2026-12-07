// A character's model (docs/CHARACTER_PLAN.md), from a glTF binary file: the game's own (sculpted by src/tuner/people), or
// one made elsewhere with a person's skeleton. Its bones are found by their names (VRM, Mixamo, Blender's and Unreal's
// usual ones), whatever pose it was made in; joints that are nobody's (a strap, a tail of hair) go with what carries
// them, or swing. Its colours are its corners', or its texture's there: everything is drawn flat (glPerson.ts).
// The game's own files add to each corner a second colour past a crisp edge (`_PAINT`), how dark its crease is and how it
// shines (`_LOOK`); others do without. Pure, but for reading textures.
import { unpacked } from '../pack.ts';
import { numbers, readGlb, type Glb } from './glb.ts';
import { NO_TURN, add, arc, blend, dot, length, scale, sub, times, turn, undo, unit, type Quat, type V3 } from './math.ts';
import { BONE, BONES, PARENTS, REFERENCE_JOINTS, type BoneName, type Joints } from './skeleton.ts';

/**
 * What a joint of its own does (a node's `extras` in the file): `half`: halfway round the joint of a bone, for what is bent
 * there; `twist`: its share of how far a bone is twisted along the limb; `spring`: swings (springs.ts).
 */
export type Extra = { half: BoneName } | { twist: BoneName; share: number } | { spring: SpringLook };
/** How something swings: how hard it is pulled back to its place, what slows it (shares a second), how far it goes (radians), how much of gravity it feels, and how far from its joint its weight is, m (`end`: the way to it, in the model). */
export type SpringLook = { stiff: number; slow: number; most: number; weight: number; end: [number, number, number] };

export type ModelNode = {
  name: string;
  parent: number;
  /** Where its joint is in the pose the model was made in. */
  at: V3;
  /** The bone that turns it; none: what carries it. */
  by: number;
  extra: Extra | null;
};
export type ModelPart = { name: string; from: number; count: number };
/** A ball that holds what a joint carries, m, in the pose the model was made in. */
export type Round = { node: number; at: V3; r: number };
export type Model = {
  name: string;
  /** Its skeleton: each joint's place from its parent's, standing straight, arms down; and the turn from that to the pose the model was made in. */
  offsets: Joints;
  made: readonly Quat[];
  /** How long its legs are, in the average man's: its steps and its pace are as much longer. */
  size: number;
  /** How tall it is, m. */
  tall: number;
  nodes: readonly ModelNode[];
  /** 36 bytes a corner: place (3 floats), way out, colour, second colour and edge, looks, joints, their shares (4 bytes each). */
  corners: ArrayBuffer;
  triangles: Uint16Array | Uint32Array;
  parts: readonly ModelPart[];
  rounds: readonly Round[];
};
export const STRIDE = 36;
/** The graphics card holds no more joints than this of one model (three rows each, of the 256 every card has). */
export const MOST_JOINTS = 72;

// ------------------------------------------------------------------------------------------ whose bone it is

const SAME: [RegExp, string][] = [
  [/^(hips?|pelvis)$/, 'hips'],
  [/^(spine|spine0?1?|spinelower|abdomen)$/, 'spine'],
  [/^(chest|spine0?2|spine1m|spinemid)$/, 'chest'],
  [/^(upperchest|spine0?3|spine0?4|spine2m|spineupper)$/, 'upperChest'],
  [/^neck(0?1|lower)?$/, 'neck'],
  [/^head$/, 'head'],
  [/^(shoulder|clavicle|collar)$/, 'Shoulder'],
  [/^(upperarm|arm|uparm|bicep)$/, 'UpperArm'],
  [/^(lowerarm|forearm|elbow)$/, 'LowerArm'],
  [/^(hand|wrist|palm)$/, 'Hand'],
  [/^(hand)?thumb(0?[12]|metacarpal|proximal)$/, 'Thumb'],
  [/^(hand)?(index|middle|ring|pinky|little|fingers?)(0?1|proximal)?$/, 'Fingers'],
  [/^(hand)?((index|middle|ring|pinky|little|fingers?)(0?2|intermediate)|fingertips)$/, 'Fingertips'],
  [/^(upperleg|upleg|thigh)$/, 'UpperLeg'],
  [/^(lowerleg|leg|calf|shin|knee)$/, 'LowerLeg'],
  [/^(foot|ankle)$/, 'Foot'],
  [/^(toes?|toebase|ball)$/, 'Toes'],
];
/** The skeleton's bone a joint is, by its name; null: none of them. */
export function boneNamed(name: string): BoneName | null {
  if (name in BONE) return name as BoneName;
  const mixamo = /^mixamorig\d*:?/i.test(name);
  let n = name.replace(/^(mixamorig\d*:?|j_bip_[clr]_|bip0*1[ _]?|def-|org-|bone_|rig[:_])/i, '');
  // (Mixamo counts its spine from none: Spine, Spine1, Spine2.)
  if (mixamo) n = n.replace(/^Spine([12])$/, 'Spine$1m');
  let side = /^j_bip_l_/i.test(name) ? 'left' : /^j_bip_r_/i.test(name) ? 'right' : '';
  const ended = /[._\- ](l|r|left|right)$/i.exec(n);
  const begun = /^(left|right)|^(l|r)[._\- ]/i.exec(n);
  if (!side && ended) {
    side = ended[1]!.toLowerCase().startsWith('l') ? 'left' : 'right';
    n = n.slice(0, ended.index);
  } else if (!side && begun) {
    side = begun[0].toLowerCase().startsWith('l') ? 'left' : 'right';
    n = n.slice(begun[0].length);
  }
  n = n.toLowerCase().replace(/[._\- ]/g, '');
  const found = SAME.find(([is]) => is.test(n))?.[1];
  if (!found) return null;
  const full = found[0] === found[0]!.toUpperCase() ? `${side}${found}` : found;
  return full in BONE && (side !== '') === (found[0] === found[0]!.toUpperCase()) ? (full as BoneName) : null;
}

/** The bone whose place says which way another goes, straight down from the shoulder or the hip. */
const TOWARD: Partial<Record<BoneName, BoneName>> = Object.fromEntries((['left', 'right'] as const).flatMap((s) => [['UpperArm', 'LowerArm'], ['LowerArm', 'Hand'], ['Hand', 'Fingers'], ['Fingers', 'Fingertips'], ['UpperLeg', 'LowerLeg'], ['LowerLeg', 'Foot']].map(([a, b]) => [`${s}${a}`, `${s}${b}`])));

type Place = { turn: Quat; at: V3; grow: number };
/** Where a node is, all its parents' moves counted (turns, moves, and one size for all its ways). */
function placesOf({ json }: Glb): Place[] {
  const nodes = json.nodes ?? [];
  const out: Place[] = nodes.map(() => ({ turn: NO_TURN, at: [0, 0, 0], grow: 1 }));
  const child = new Set(nodes.flatMap((n) => n.children ?? []));
  const go = (i: number, up: Place) => {
    const n = nodes[i]!;
    let own: Place = { turn: (n.rotation as unknown as Quat) ?? NO_TURN, at: (n.translation as unknown as V3) ?? [0, 0, 0], grow: n.scale?.[0] ?? 1 };
    if (n.matrix) {
      const m = n.matrix;
      const grow = Math.hypot(m[0]!, m[1]!, m[2]!);
      const [x, y, z] = [0, 4, 8].map((c) => scale([m[c]!, m[c + 1]!, m[c + 2]!], 1 / grow)) as [V3, V3, V3];
      const t = arc([0, 1, 0], y);
      const back = turn(undo(t), x);
      own = { turn: times(t, [0, Math.sin(Math.atan2(-back[2], back[0]) / 2), 0, Math.cos(Math.atan2(-back[2], back[0]) / 2)]), at: [m[12]!, m[13]!, m[14]!], grow };
      void z;
    }
    out[i] = { turn: times(up.turn, own.turn), at: add(up.at, turn(up.turn, scale(own.at, up.grow))), grow: up.grow * own.grow };
    for (const c of n.children ?? []) go(c, out[i]!);
  };
  nodes.forEach((_, i) => {
    if (!child.has(i)) go(i, { turn: NO_TURN, at: [0, 0, 0], grow: 1 });
  });
  return out;
}

/** The skeleton in a file: where each of its joints is, which is whose, and the pose it was made in. */
export function skeletonOf(glb: Glb, joints: readonly number[]): Pick<Model, 'offsets' | 'made' | 'size' | 'nodes'> {
  const places = placesOf(glb);
  const gl = glb.json.nodes!;
  const parentOf = (i: number) => {
    let p = gl.findIndex((n) => n.children?.includes(i));
    while (p >= 0 && !joints.includes(p)) p = gl.findIndex((n) => n.children?.includes(p));
    return p < 0 ? -1 : joints.indexOf(p);
  };
  const nodes = joints.map((j): ModelNode => {
    const name = gl[j]!.name ?? `joint ${j}`;
    const extras = gl[j]!.extras;
    const extra = extras && ('half' in extras || 'twist' in extras || 'spring' in extras) ? (extras as unknown as Extra) : null;
    const bone = extra ? null : boneNamed(name);
    return { name, parent: parentOf(j), at: places[j]!.at, by: bone ? BONE[bone] : -1, extra };
  });
  const found = BONES.map((_, b) => nodes.find((n) => n.by === b)?.at ?? null);
  const need: BoneName[] = ['hips', 'head', 'leftUpperArm', 'leftLowerArm', 'leftHand', 'leftUpperLeg', 'leftLowerLeg', 'leftFoot', 'rightUpperArm', 'rightLowerArm', 'rightHand', 'rightUpperLeg', 'rightLowerLeg', 'rightFoot'];
  const missing = need.filter((b) => !found[BONE[b]]);
  if (missing.length) throw new Error(`This model has no ${missing.join(', ')}`);
  const REF = REFERENCE_JOINTS;
  const leg = (p: readonly (V3 | null)[]) => length(sub(p[BONE.leftUpperLeg]!, p[BONE.leftLowerLeg]!)) + length(sub(p[BONE.leftLowerLeg]!, p[BONE.leftFoot]!));
  const size = leg(found) / leg(REF);
  // The pose it was made in: each limb's way there against straight down; the feet as they are, flat and ahead.
  const made: Quat[] = [];
  const at: V3[] = [];
  BONES.forEach((name, b) => {
    const up = PARENTS[b]!;
    const carried = up < 0 ? NO_TURN : made[up]!;
    // (One it hasn't: where the average man's is.)
    at[b] = found[b] ?? (up < 0 ? REF[b]! : add(at[up]!, turn(carried, scale(sub(REF[b]!, REF[up]!), size))));
    const toward = TOWARD[name];
    const end = toward && found[BONE[toward]];
    made[b] = end && found[b] ? times(arc(turn(carried, unit(sub(REF[BONE[toward]]!, REF[b]!))), unit(sub(end, at[b]!))), carried) : /Foot|Toes|Leg/.test(name) ? (/Foot|Toes/.test(name) ? NO_TURN : carried) : carried;
  });
  const offsets = BONES.map((_, b): V3 => (PARENTS[b]! < 0 ? at[b]! : turn(undo(made[PARENTS[b]!]!), sub(at[b]!, at[PARENTS[b]!]!))));
  return { offsets, made, size, nodes };
}

/** Reads a model; `pictures`: its textures' colours, by number (none: white). */
export function modelOf(file: ArrayBuffer, pictures: readonly (ImageData | null)[] = []): Model {
  const glb = readGlb(file);
  const { json } = glb;
  const skinned = (json.nodes ?? []).find((n) => n.mesh !== undefined && n.skin !== undefined);
  const skin = json.skins?.[skinned?.skin ?? -1];
  if (!skinned || !skin) throw new Error('This model has no skin: its mesh must be bound to its skeleton');
  if (skin.joints.length > MOST_JOINTS) throw new Error(`This model has ${skin.joints.length} joints: ${MOST_JOINTS} at most`);
  const skeleton = skeletonOf(glb, skin.joints);
  // Its corners where its joints are: what binds them undone, then each joint's own place.
  const places = placesOf(glb);
  const binds = skin.inverseBindMatrices === undefined ? null : numbers(glb, skin.inverseBindMatrices);
  const bound = (p: V3, joint: number, way: boolean): V3 => {
    if (!binds) return p;
    const m = joint * 16;
    const at = (r: number) => binds[m + r]! * p[0] + binds[m + 4 + r]! * p[1] + binds[m + 8 + r]! * p[2] + (way ? 0 : binds[m + 12 + r]!);
    const j = places[skin.joints[joint]!]!;
    const local: V3 = [at(0), at(1), at(2)];
    return way ? turn(j.turn, local) : add(j.at, turn(j.turn, scale(local, j.grow)));
  };
  const corners: number[][] = [];
  const triangles: number[] = [];
  const parts: ModelPart[] = [];
  const shared = new Map<string, number>();
  for (const node of json.nodes ?? []) {
    if (node.mesh === undefined || node.skin !== skinned.skin) continue;
    const m = json.meshes![node.mesh]!;
    m.primitives.forEach((p, i) => {
      if ((p.mode ?? 4) !== 4) return;
      const a = p.attributes;
      if (a.POSITION === undefined || a.JOINTS_0 === undefined || a.WEIGHTS_0 === undefined) return;
      const key = JSON.stringify([a, p.material]);
      let first = shared.get(key);
      const at = first === undefined ? numbers(glb, a.POSITION) : null;
      if (first === undefined && at) {
        first = corners.length;
        shared.set(key, first);
        const out = a.NORMAL === undefined ? null : numbers(glb, a.NORMAL);
        const color = a.COLOR_0 === undefined ? null : numbers(glb, a.COLOR_0);
        const wide = color ? color.length / (at.length / 3) : 0;
        const paint = a._PAINT === undefined ? null : numbers(glb, a._PAINT);
        const look = a._LOOK === undefined ? null : numbers(glb, a._LOOK);
        const uv = a.TEXCOORD_0 === undefined ? null : numbers(glb, a.TEXCOORD_0);
        const joints = numbers(glb, a.JOINTS_0);
        const shares = numbers(glb, a.WEIGHTS_0);
        const material = json.materials?.[p.material ?? -1]?.pbrMetallicRoughness;
        const factor = material?.baseColorFactor ?? [1, 1, 1];
        const picture = pictures[json.textures?.[material?.baseColorTexture?.index ?? -1]?.source ?? -1];
        // (glTF's plain colours are in linear light; the game's own files, with their paint, hold the screen's.)
        const screen = (v: number) => (paint ? v : v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055);
        for (let c = 0; c < at.length / 3; c++) {
          const j = [0, 1, 2, 3].map((k) => joints[c * 4 + k]!);
          const w = [0, 1, 2, 3].map((k) => shares[c * 4 + k]!);
          const most = j[w.indexOf(Math.max(...w))]!;
          const place = bound([at[c * 3]!, at[c * 3 + 1]!, at[c * 3 + 2]!], most, false);
          const way = unit(bound(out ? [out[c * 3]!, out[c * 3 + 1]!, out[c * 3 + 2]!] : [0, 0, 1], most, true));
          let rgb = [0, 1, 2].map((k) => screen((color ? color[c * wide + k]! : 1) * factor[k]!));
          if (uv && picture) {
            const px = Math.min(picture.width - 1, Math.floor((uv[c * 2]! - Math.floor(uv[c * 2]!)) * picture.width));
            const py = Math.min(picture.height - 1, Math.floor((uv[c * 2 + 1]! - Math.floor(uv[c * 2 + 1]!)) * picture.height));
            rgb = rgb.map((v, k) => (v * picture.data[(py * picture.width + px) * 4 + k]!) / 255);
          }
          corners.push([...place, ...way, ...rgb, ...(paint ? [0, 1, 2, 3].map((k) => paint[c * 4 + k]!) : [...rgb, 1]), look?.[c * 4] ?? 0, look?.[c * 4 + 1] ?? (material ? 0.2 * (1 - (material.roughnessFactor ?? 1)) : 0), ...j, ...w]);
        }
      }
      const order = p.indices === undefined ? Float32Array.from({ length: corners.length - first! }, (_, k) => k) : numbers(glb, p.indices);
      parts.push({ name: String(p.extras?.part ?? m.name ?? `part ${i}`), from: triangles.length, count: order.length });
      for (const t of order) triangles.push(t + first!);
    });
  }
  if (!corners.length) throw new Error('This model has no mesh bound to its skeleton');
  const buffer = new ArrayBuffer(corners.length * STRIDE);
  const v = new DataView(buffer);
  const byte = (x: number) => Math.round(Math.min(1, Math.max(0, x)) * 255);
  corners.forEach((c, i) => {
    const o = i * STRIDE;
    for (let k = 0; k < 3; k++) v.setFloat32(o + k * 4, c[k]!, true);
    for (let k = 0; k < 3; k++) v.setInt8(o + 12 + k, Math.round(Math.min(1, Math.max(-1, c[3 + k]!)) * 127));
    for (let k = 0; k < 3; k++) v.setUint8(o + 16 + k, byte(c[6 + k]!));
    for (let k = 0; k < 4; k++) v.setUint8(o + 20 + k, byte(c[9 + k]!));
    for (let k = 0; k < 2; k++) v.setUint8(o + 24 + k, byte(c[13 + k]!));
    for (let k = 0; k < 4; k++) v.setUint8(o + 28 + k, c[15 + k]!);
    for (let k = 0; k < 4; k++) v.setUint8(o + 32 + k, byte(c[19 + k]!));
  });
  const rounds = skeleton.nodes.flatMap((_, node): Round[] => {
    const held = corners.filter((c) => [0, 1, 2, 3].some((k) => c[15 + k] === node && c[19 + k]! > 0.25));
    if (!held.length) return [];
    const [lo, hi] = [Math.min, Math.max].map((f) => [0, 1, 2].map((k) => held.reduce((b, c) => f(b, c[k]!), held[0]![k]!))) as [number[], number[]];
    const at: V3 = [(lo[0]! + hi[0]!) / 2, (lo[1]! + hi[1]!) / 2, (lo[2]! + hi[2]!) / 2];
    return [{ node, at, r: held.reduce((r, c) => Math.max(r, Math.hypot(c[0]! - at[0], c[1]! - at[1], c[2]! - at[2])), 0) }];
  });
  const tall = corners.reduce((y, c) => Math.max(y, c[1]!), 0);
  return { name: String(json.asset?.extras?.name ?? skinned.name ?? ''), ...skeleton, tall, corners: buffer, triangles: corners.length > 65535 ? Uint32Array.from(triangles) : Uint16Array.from(triangles), parts, rounds };
}

/** A model's file read whole, packed (pack.ts) or not, its textures with it. */
export async function readModel(sent: ArrayBuffer): Promise<Model> {
  const file = await unpacked(sent);
  const { json, bytes } = readGlb(file);
  const pictures = await Promise.all(
    (json.images ?? []).map(async (image) => {
      if (image.bufferView === undefined) return null;
      const { byteOffset = 0, byteLength } = json.bufferViews![image.bufferView]!;
      const picture = await createImageBitmap(new Blob([new Uint8Array(bytes.buffer as ArrayBuffer, bytes.byteOffset + byteOffset, byteLength)], { type: image.mimeType ?? 'image/png' }));
      const ctx = new OffscreenCanvas(picture.width, picture.height).getContext('2d')!;
      ctx.drawImage(picture, 0, 0);
      return ctx.getImageData(0, 0, picture.width, picture.height);
    }),
  );
  return modelOf(file, pictures);
}

/** `read`: who reads it (reader.ts's worker). */
export async function loadModel(url: string, read: (file: ArrayBuffer) => Promise<Model> = readModel): Promise<Model> {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`A character's model did not load (${answer.status})`);
  return read(await answer.arrayBuffer());
}

// ------------------------------------------------------------------------------------------ the model in a pose

/** Where a bent joint is widened, as a bent tube is across the bend. */
const widened = (a: Quat, b: Quat) => {
  const d = Math.abs(dot(turn(a, [0, 1, 0]), turn(b, [0, 1, 0])) + 1) / 2;
  return Math.min(1.35, 1 / Math.max(0.5, Math.sqrt(d)));
};

/** Every joint of the model for the card, three rows each: from the pose it was made in to where `turns` (each bone's, in the world) and the hips take it. `swings`: how far each spring has swung. */
export function skinOf(model: Model, turns: readonly Quat[], hips: V3, swings: ReadonlyMap<number, Quat> | null = null, out = new Float32Array(model.nodes.length * 12)): Float32Array {
  const { nodes, made } = model;
  const t: Quat[] = [];
  const p: V3[] = [];
  nodes.forEach((n, i) => {
    const up = n.parent;
    const by = n.by >= 0 ? times(turns[n.by]!, undo(made[n.by]!)) : up >= 0 ? t[up]! : NO_TURN;
    let q = by;
    let wide = 1;
    if (n.extra && up >= 0) {
      if ('half' in n.extra) {
        const b = BONE[n.extra.half];
        const there = times(turns[b]!, undo(made[b]!));
        q = blend(t[up]!, there, 0.5);
        wide = widened(t[up]!, there);
      } else if ('twist' in n.extra) {
        const b = BONE[n.extra.twist];
        const there = times(turns[b]!, undo(made[b]!));
        const axis = unit(sub(nodes.find((m) => m.by === b)!.at, nodes[up]!.at));
        const own = times(undo(t[up]!), there);
        const d = own[0] * axis[0] + own[1] * axis[1] + own[2] * axis[2];
        const angle = 2 * Math.atan2(d, own[3]);
        const a = (Math.atan2(Math.sin(angle), Math.cos(angle)) * n.extra.share) / 2;
        q = times(t[up]!, [axis[0] * Math.sin(a), axis[1] * Math.sin(a), axis[2] * Math.sin(a), Math.cos(a)]);
      } else {
        const s = swings?.get(i);
        if (s) q = times(s, t[up]!);
      }
    }
    t[i] = q;
    p[i] = up < 0 ? (n.by === 0 ? hips : add(hips, turn(q, sub(n.at, nodes.find((m) => m.by === 0)!.at)))) : add(p[up]!, turn(t[up]!, sub(n.at, nodes[up]!.at)));
    const x = turn(q, [1, 0, 0]);
    const y = turn(q, [0, 1, 0]);
    const z = scale(turn(q, [0, 0, 1]), wide);
    const o = i * 12;
    const at = n.at;
    for (let r = 0; r < 3; r++) {
      out[o + r * 4] = x[r]!;
      out[o + r * 4 + 1] = y[r]!;
      out[o + r * 4 + 2] = z[r]!;
      out[o + r * 4 + 3] = p[i]![r]! - x[r]! * at[0] - y[r]! * at[1] - z[r]! * at[2];
    }
  });
  return out;
}

/** A point of the model, as it was made, where a joint of it takes it. */
export function carried(skin: Float32Array, node: number, p: V3): V3 {
  const o = node * 12;
  const row = (r: number) => skin[o + r * 4]! * p[0] + skin[o + r * 4 + 1]! * p[1] + skin[o + r * 4 + 2]! * p[2] + skin[o + r * 4 + 3]!;
  return [row(0), row(1), row(2)];
}
