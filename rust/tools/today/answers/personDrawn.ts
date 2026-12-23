// Today's character, the person one plays in Play in 3D (web/src/lib/character/): his model as its file is read, his recorded motion, his body in motion,
// and what the card is told as glTrial.ts draws him.
// `personModel.jsonl`: a line a figure (web/src/lib/character/models.ts: the man, the woman), its file read by today's `unpacked` and `modelOf`: its
// skeleton, its joints, its parts, its rounds; its corners and triangles as the card is handed them in `personDrawn/<figure>.corners.u8` and
// `.triangles.u16`. `personPosed.jsonl`: holds, feet and places by a seeded chance, and what today's `posed` and `skinOf` make of each (the skin by the 32
// bits of its floats). `personDrawn.jsonl`: what today's `TrialRenderer.person` (glTrial.ts, called on one made of nothing but what it reads) and
// `drawModel` tell a card that draws nothing: the model's buffers as it is first handed over, then each use with its program's uniforms by name, in the
// order they are told, and its draw calls. Which uniforms each of the two programs has is said here, as their texts have them: no card compiled them.
// `personMotion.jsonl`, `personMoves.jsonl`: personMoved.ts.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { unpacked } from '../../../../web/src/lib/character/pack.ts';
import { drawModel } from '../../../../web/src/lib/character/glPerson.ts';
import { modelOf, skinOf, type Model } from '../../../../web/src/lib/character/rig/model.ts';
import { posed, type Arm, type FootAt, type Grip, type Hold } from '../../../../web/src/lib/character/rig/pose.ts';
import type { V3 } from '../../../../web/src/lib/character/rig/math.ts';
import type { Out } from './out.ts';

/** The figures there are, and their files (models.ts `FILES`, `MOTIONS`). */
export const FIGURES = [['man', 'man.pack', 'motion-man.pack'], ['woman', 'woman.pack', 'motion.pack']] as const;
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);
export const bits = (v: ArrayLike<number>) => Array.from(v, bitsOf);

/** A character's file as it was made. */
export async function fileOf(top: string, name: string): Promise<ArrayBuffer> {
  const b = readFileSync(join(top, 'web/src/assets/characters', name));
  return unpacked(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer);
}
export const modelsOf = async (top: string) => Promise.all(FIGURES.map(async ([, file]) => modelOf(await fileOf(top, file))));

function models(out: Out, all: readonly Model[]) {
  const line = out.lines('personModel');
  all.forEach((m, i) => {
    const name = FIGURES[i]![0];
    out.raw(`personDrawn/${name}.corners`, new Uint8Array(m.corners));
    out.raw(`personDrawn/${name}.triangles`, m.triangles);
    line({ figure: name, name: m.name, size: m.size, tall: m.tall, offsets: m.offsets, made: m.made, nodes: m.nodes, parts: m.parts, rounds: m.rounds, corners: m.corners.byteLength, triangles: m.triangles.length, wide: m.triangles.BYTES_PER_ELEMENT });
  });
}

function poses(out: Out, all: readonly Model[]) {
  const line = out.lines('personPosed');
  const r = seededRandom(20261220, 7);
  const s = (k: number) => (r() * 2 - 1) * k;
  const way = (): V3 => [s(1), s(1), s(1)];
  for (let n = 0; n < 240; n++) {
    const model = all[n % all.length]!;
    const wild = n % 3 === 0 ? 1.2 : 0.3;
    const arm = (): Arm => ({ flex: s(wild), out: s(wild), turn: s(wild), elbow: r() * 2 * wild, roll: s(wild), wrist: s(0.3), fist: r(), up: s(0.2), ahead: s(0.2) });
    const at = { x: s(30), y: s(5), z: s(30), facing: s(4) };
    const size = model.size;
    const grip = (side: 0 | 1): Grip | null => (n % 4 === side + 1 ? { at: [at.x + s(0.5), at.y + (0.8 + r() * 0.9) * size, at.z + s(0.5)], fingers: way(), palm: way(), elbow: way(), share: n % 8 < 4 ? r() : 1 } : null);
    const hold: Hold = { aside: s(0.05), up: 0.6 + r() * 0.4, ahead: s(0.1), hips: [s(0.3), s(0.3), s(0.2)], spine: [s(0.2), s(0.2), s(0.2)], chest: [s(0.2), s(0.2), s(0.2)], upper: [s(0.2), s(0.2), s(0.2)], neck: [s(0.3), s(0.3), s(0.2)], head: [s(0.3), s(0.5), s(0.2)], arms: [arm(), arm()], grips: [grip(0), grip(1)], breath: r() * 0.014 };
    const foot = (side: 0 | 1): FootAt => ({ x: at.x / size + s(0.3), y: at.y / size + r() * 0.3, z: at.z / size + s(0.4), heading: at.facing + s(0.6), slope: s(0.8), bend: r() * 0.5, grade: n % 5 ? [s(0.3), s(0.3)] : [0, 0], ...(n % 7 === 3 ? { knee: way() } : {}) });
    const feet: [FootAt, FootAt] = [foot(0), foot(1)];
    const pose = posed(model, at, hold, feet);
    const swings = n % 2 ? new Map(model.nodes.flatMap((node, i) => (node.extra && 'spring' in node.extra ? [[i, pose.turns[5 + (i % 3)]!] as const] : []))) : null;
    line({ figure: n % all.length, at, hold, feet, turns: pose.turns, joints: pose.at, swings: swings ? [...swings] : null, skin: bits(skinOf(model, pose.turns, pose.at[0]!, swings)) });
  }
}

type Told = { name: string; values: number[] };
/** A card that draws nothing and writes down what it is told: what `person`, `use` and `drawModel` ask of a WebGL2 context, no more. */
class Card {
  ARRAY_BUFFER = 'ARRAY_BUFFER';
  ELEMENT_ARRAY_BUFFER = 'ELEMENT_ARRAY_BUFFER';
  STATIC_DRAW = 'STATIC_DRAW';
  FLOAT = 'FLOAT';
  BYTE = 'BYTE';
  UNSIGNED_BYTE = 'UNSIGNED_BYTE';
  UNSIGNED_SHORT = 'UNSIGNED_SHORT';
  UNSIGNED_INT = 'UNSIGNED_INT';
  TRIANGLES = 'TRIANGLES';
  made: unknown[] = [];
  steps: unknown[] = [];
  program = '';
  /** What each program has been told, kept from one use to the next as a card keeps it. */
  private tables = new Map<string, Told[]>();
  told: Told[] = [];
  private vao: { n: number } | null = null;
  private n = 0;
  private tell(at: { name: string }, values: ArrayLike<number>) {
    const had = this.told.find((t) => t.name === at.name);
    if (had) had.values = bits(values);
    else this.told.push({ name: at.name, values: bits(values) });
  }
  createVertexArray = () => ({ n: ++this.n });
  createBuffer = () => ({ n: ++this.n });
  bindVertexArray(v: { n: number } | null) {
    this.vao = v;
  }
  bindBuffer(target: string, b: { n: number }) {
    this.made.push({ bind: target, buffer: b.n });
  }
  bufferData(target: string, data: ArrayBufferView | ArrayBuffer, usage: string) {
    this.made.push({ data: target, bytes: data.byteLength, usage });
  }
  vertexAttribPointer(location: number, count: number, kind: string, normalized: boolean, stride: number, offset: number) {
    this.made.push({ location, count, kind, normalized, whole: false, stride, offset });
  }
  vertexAttribIPointer(location: number, count: number, kind: string, stride: number, offset: number) {
    this.made.push({ location, count, kind, normalized: false, whole: true, stride, offset });
  }
  enableVertexAttribArray(location: number) {
    this.made.push({ enabled: location });
  }
  useProgram(p: { name: string }) {
    this.program = p.name;
    this.told = this.tables.get(p.name) ?? [];
    this.tables.set(p.name, this.told);
  }
  uniformMatrix4fv = (at: { name: string }, _t: boolean, v: ArrayLike<number>) => this.tell(at, v);
  uniform2f = (at: { name: string }, x: number, y: number) => this.tell(at, [x, y]);
  uniform3fv = (at: { name: string }, v: ArrayLike<number>) => this.tell(at, v);
  uniform4fv = (at: { name: string }, v: ArrayLike<number>) => this.tell(at, v);
  uniform1f = (at: { name: string }, x: number) => this.tell(at, [x]);
  drawElements(mode: string, count: number, type: string, offset: number) {
    this.steps.push({ program: this.program, vao: this.vao?.n, mode, count, type, offset, told: this.told.map((t) => ({ ...t, values: [...t.values] })) });
  }
}
/** The two programs he is drawn by, and the uniforms each has (glTrial.ts `person()` with `fs(KIND.person)`; `person(true)` with `FS_DEPTH`). */
const PROGRAMS = { person: ['u_see', 'u_from', 'u_eyeAt', 'u_bones', 'u_there'], depth: ['u_see', 'u_from', 'u_bones'] } as const;

async function draws(out: Out, all: readonly Model[]) {
  const line = out.lines('personDrawn');
  const { TrialRenderer } = await import('../../../../web/src/tuner/camera/glTrial.ts');
  const r = seededRandom(20261220, 11);
  const s = (k: number) => (r() * 2 - 1) * k;
  const card = new Card();
  const self = Object.create(TrialRenderer.prototype) as { gl: Card; person: (made: unknown, see: readonly number[], v: unknown) => void };
  self.gl = card;
  const made = Object.fromEntries(Object.entries(PROGRAMS).map(([name, u]) => [name, { p: { name }, u: Object.fromEntries(u.map((n) => [n, { name: n }])) }]));
  // (The model first handed to the card: its buffers.)
  all.forEach((m, i) => {
    drawModel(card as unknown as WebGL2RenderingContext, m);
    line({ made: FIGURES[i]![0], buffers: card.made, steps: card.steps });
    [card.made, card.steps] = [[], []];
  });
  for (let n = 0; n < 60; n++) {
    const model = all[n % all.length]!;
    const see = Array.from({ length: 16 }, () => s(3));
    const skin = Float32Array.from({ length: model.nodes.length * 12 }, () => s(2));
    const v = { model, skin, aside: s(40), from: s(40), eye: { x: s(1e5), y: s(300), z: s(1e5) }, ...(n % 3 === 1 ? { origin: [s(2e5), s(300), s(2e5)] } : n % 3 === 2 ? { origin: null } : {}), ...(n % 4 ? { there: n % 4 === 1 ? 1 : r() } : {}) };
    const use = n % 3 === 0 ? 'person' : 'depth';
    self.person(made[use], see, v);
    line({ figure: n % all.length, use, see, aside: v.aside, from: v.from, eye: v.eye, origin: v.origin ?? null, there: v.there ?? null, skin: bits(skin), steps: card.steps });
    card.steps = [];
  }
}

export async function personDrawn(out: Out, top: string): Promise<void> {
  const all = await modelsOf(top);
  models(out, all);
  poses(out, all);
  await draws(out, all);
  await (await import('./personMoved.ts')).personMoved(out, top, all);
}
