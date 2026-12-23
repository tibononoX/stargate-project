// What today's Play in 3D tells the graphics card as it draws its puddle jumper (web/src/tuner/ships/glShip.ts `ShipRenderer.inWorld`: `prepare`, `cast`,
// `drawIn`), for `rust/forms/src/jumper/told.rs` to be held to (`rust/forms/tests/jumper_told.rs`).
// `jumperTold.jsonl`: a line a frame: what was asked (`prepare`, then maybe `cast`, then `drawIn`), and every step the card was told in order: its picture
// from the sun begun and done, its pictures bound, each draw call with the card's state then, the mesh drawn (by its name in the ship) and the program's
// uniforms by name as the card keeps them (the 32 bits of a float; a whole number as the float that is the same). `jumperToldFacts.jsonl`: the meshes
// the renderer made of its own (the glows), the pictures it made, the sources' uniforms, its pure parts asked at a few places.
// How: today's real `ShipRenderer`, on a card (`Card`) that draws nothing and writes down what it is told. The glyphs' picture is not filled (no canvas
// here: the browser's own filling), only its size and how it is handed over.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { ShipRenderer, WORLD_FS, WORLD_VS, SUN_SHADOW, dialTurn, intoShip, outOfShip, parkedMatrix, steadyWay, turnOf, type Parked, type ShipLook, type WorldLight } from '../../../../web/src/tuner/ships/glShip.ts';
import type { Jumper } from '../../../../web/src/tuner/ships/jumper.ts';
import { levelFor, type Level } from '../../../../web/src/tuner/ships/detail.ts';
import { indexed } from '../../../../web/src/tuner/ships/mesh.ts';
import { rampDown } from '../../../../web/src/tuner/ships/ramp.ts';
import { JUMPER } from '../../../../web/src/tuner/ships/shape.ts';
import type { Out } from './out.ts';

type Made = { table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Mesh = { n: number; corners?: Float32Array; triangles?: Uint32Array; attributes: number[][] };
type V3 = [number, number, number];

const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);
const bits = (v: ArrayLike<number>) => Array.from(v, bitsOf);
const sumOf = (v: Float32Array | Uint32Array) => {
  const words = new Uint32Array(v.buffer, v.byteOffset, v.length);
  let h = 2166136261;
  // (Turned after each: a sign changed in an even number of them would else leave the sum the same, as it does from port to starboard.)
  for (let i = 0; i < words.length; i++) {
    h = Math.imul(h ^ words[i]!, 16777619);
    h = (h << 13) | (h >>> 19);
  }
  return h >>> 0;
};

/** A card that draws nothing: what the renderer asks of a WebGL2 context, no more. Its constants are their own names. */
class Card {
  steps: unknown[] = [];
  meshes: Mesh[] = [];
  pictures: unknown[] = [];
  names = new Map<string, string>();
  uniforms: string[] = [];
  private now: Made | null = null;
  private fbo: object | null = null;
  private vao: Mesh | null = null;
  private view: number[] | null = null;
  on = new Set<string>(['DEPTH_TEST']);
  private cull = 'BACK';
  private blend: [string, string] = ['ONE', 'ZERO'];
  private mask = true;
  private unit = 0;
  private bound = new Map<number, { name: string } | null>();
  private array: Mesh | null = null;
  TEXTURE0 = 0;

  taken(): unknown[] {
    const all = this.steps;
    this.steps = [];
    return all;
  }
  state = () => ({ on: ['DEPTH_TEST', 'CULL_FACE', 'STENCIL_TEST', 'BLEND'].filter((k) => this.on.has(k)), cull: this.cull, blend: [...this.blend], mask: this.mask, target: this.fbo ? 'sunward' : 'given' });
  private tell(at: Where | null | undefined, values: ArrayLike<number>) {
    if (!at) return;
    if (at.of !== this.now) throw new Error('told a program that is not in use');
    at.of.table.set(at.name, bits(values));
  }
  private whole(at: Where, x: number) {
    if (!Number.isInteger(x) || Math.fround(x) !== x) throw new Error(`${x} is no whole number a float holds`);
    this.tell(at, [x]);
  }
  getExtension = (name: string) => (name === 'KHR_parallel_shader_compile' ? { COMPLETION_STATUS_KHR: 'COMPLETION_STATUS_KHR' } : null);
  isContextLost = () => false;
  createProgram = (): Made => ({ table: new Map() });
  createShader = () => ({});
  shaderSource = (_s: object, src: string) => {
    for (const m of src.matchAll(/uniform\s+(?:highp\s+|mediump\s+|lowp\s+)?\w+\s+(u_\w+)/g)) if (!this.uniforms.includes(m[1]!)) this.uniforms.push(m[1]!);
  };
  compileShader = () => {};
  attachShader = () => {};
  linkProgram = () => {};
  getProgramParameter = (_p: Made, what: string) => (what === 'ACTIVE_UNIFORMS' ? this.uniforms.length : true);
  getUniformBlockIndex = () => 'INVALID_INDEX';
  INVALID_INDEX = 'INVALID_INDEX';
  getActiveUniform = (_p: Made, i: number) => ({ name: this.uniforms[i]! });
  getUniformLocation = (of: Made, name: string): Where => ({ of, name });
  useProgram = (p: Made) => void (this.now = p);
  uniform1i = (at: Where, x: number) => this.whole(at, x);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform2f = (at: Where, x: number, y: number) => this.tell(at, [x, y]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform4f = (at: Where, x: number, y: number, z: number, w: number) => this.tell(at, [x, y, z, w]);
  uniform3fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4fv = (at: Where, transpose: boolean, v: ArrayLike<number>) => {
    if (transpose || v.length !== 16) throw new Error('a matrix told another way');
    this.tell(at, v);
  };
  createTexture = () => ({ name: `picture${this.pictures.length}` });
  activeTexture = (unit: number) => void (this.unit = unit);
  bindTexture = (_at: string, t: { name: string } | null) => void this.bound.set(this.unit, t);
  private said: unknown[] = [];
  texStorage2D = (_at: string, levels: number, format: string, w: number, h: number) => void this.pictures.push({ levels, format, size: [w, h], set: (this.said = []) });
  texImage2D = (_at: string, level: number, format: string, w: number, h: number, _b: number, from: string, type: string, data: Uint8Array) =>
    void this.pictures.push({ level, format, size: [w, h], from, type, bytes: data.length, set: (this.said = []) });
  texParameteri = (_at: string, key: string, value: string) => void this.said.push([key, value]);
  pixelStorei = (key: string, value: number) => void this.said.push([key, value]);
  generateMipmap = () => void this.said.push(['generateMipmap']);
  createFramebuffer = () => ({});
  bindFramebuffer = (_at: string, fbo: object | null) => {
    this.fbo = fbo;
    if (this.listens) this.steps.push({ e: fbo ? 'sun' : 'sunDone', unbound: this.bound.get(28) === null });
  };
  listens = false;
  framebufferTexture2D = (_at: string, where: string, _kind: string, t: { name: string }) => void this.pictures.push({ sunward: where, of: t.name });
  drawBuffers = (b: string[]) => void this.pictures.push({ drawBuffers: b });
  readBuffer = (b: string) => void this.pictures.push({ readBuffer: b });
  viewport = (_x: number, _y: number, w: number, h: number) => void (this.view = [w, h]);
  clear = (what: string) => void this.steps.push({ e: 'emptied', what, view: this.view, ...this.state() });
  enable = (what: string) => void this.on.add(what);
  disable = (what: string) => void this.on.delete(what);
  isEnabled = (what: string) => this.on.has(what);
  getParameter = (what: string) => {
    if (what !== 'CULL_FACE_MODE') throw new Error(`asked ${what}`);
    return this.cull;
  };
  cullFace = (mode: string) => void (this.cull = mode);
  blendFunc = (from: string, to: string) => void (this.blend = [from, to]);
  depthMask = (on: boolean) => void (this.mask = on);
  createVertexArray = (): Mesh => {
    const m: Mesh = { n: this.meshes.length, attributes: [] };
    this.meshes.push(m);
    return m;
  };
  bindVertexArray = (v: Mesh | null) => void (this.vao = v);
  createBuffer = () => ({});
  bindBuffer = () => {};
  bufferData = (at: string, data: Float32Array | Uint32Array, how: string) => {
    if (how !== 'STATIC_DRAW') throw new Error(how);
    if (at === 'ARRAY_BUFFER') this.vao!.corners = data as Float32Array;
    else this.vao!.triangles = data as Uint32Array;
  };
  enableVertexAttribArray = () => {};
  vertexAttribPointer = (at: number, n: number, type: string, normalized: boolean, stride: number, from: number) => void this.vao!.attributes.push([at, n, type === 'FLOAT' && !normalized ? 1 : 0, stride, from]);
  nameOf(m: Mesh): string {
    const key = `${m.corners!.length},${m.triangles!.length},${sumOf(m.corners!)},${sumOf(m.triangles!)}`;
    const name = this.names.get(key);
    if (!name) throw new Error('a mesh drawn that is none of the ship\'s');
    return name;
  }
  drawElements = (mode: string, count: number, type: string, from: number) => {
    const m = this.vao!;
    if (mode !== 'TRIANGLES' || type !== 'UNSIGNED_INT' || from !== 0 || count !== m.triangles!.length) throw new Error('drawn another way');
    this.steps.push({ e: 'draw', ...this.state(), view: this.fbo ? this.view : null, lit: this.bound.get(28)?.name ?? null, glyphs: this.bound.get(29)?.name ?? null, mesh: this.nameOf(m), count, told: [...this.now!.table].map(([name, v]) => [name, [...v]]) });
  };
}

/** The ship's meshes by what the card is handed of each. */
function named(card: Card, j: Jumper) {
  const put = (name: string, data: Float32Array) => {
    const { corners, triangles } = indexed(data);
    const key = `${corners.length},${triangles.length},${sumOf(corners)},${sumOf(triangles)}`;
    // (Two parts handed over the same, as the door's leaves from far, where nothing is left of them: either's name.)
    const was = card.names.get(key)?.split('|') ?? [];
    if (was.length && !was.includes(name) && corners.length) throw new Error(`${name} is handed over as ${was.join()}`);
    card.names.set(key, was.includes(name) ? was.join('|') : [...was, name].join('|'));
  };
  for (const part of ['outside', 'fore', 'aft', 'ramp', 'glass'] as const) put(part, j[part]);
  j.pods.forEach((p, k) => put(`pod.${k}`, p.data));
  j.weapons.forEach((p, k) => put(`weapon.${k}`, p.data));
  j.leaves.forEach((p, k) => put(`leaf.${k}`, p.data));
}

export async function jumperTold(out: Out, ships: readonly Jumper[]): Promise<void> {
  const random = seededRandom(7723, 5);
  const between = (a: number, b: number) => a + (b - a) * random();
  const unit = (): V3 => {
    const [a, b] = [between(0, 2 * Math.PI), between(-1.2, 1.2)];
    return [Math.cos(a) * Math.cos(b), Math.sin(b), Math.sin(a) * Math.cos(b)];
  };
  (globalThis as { OffscreenCanvas?: unknown }).OffscreenCanvas = class {
    constructor(readonly width: number, readonly height: number) {}
    getContext = () => ({ fillRect() {}, beginPath() {}, moveTo() {}, lineTo() {}, fill() {}, getImageData: (_x: number, _y: number, w: number, h: number) => ({ data: new Uint8ClampedArray(w * h * 4) }) });
  };
  const card = new Card();
  const gl = new Proxy(card, { get: (c, k) => (k in c ? (c as unknown as Record<string | symbol, unknown>)[k] : typeof k === 'string' && /^[A-Z0-9_]+$/.test(k) ? k : undefined) }) as unknown as WebGL2RenderingContext;
  const renderer = ShipRenderer.inWorld(gl);
  delete (globalThis as { OffscreenCanvas?: unknown }).OffscreenCanvas;
  // (Its own meshes: the grass of its viewer, never drawn here, then its glows.)
  const own = card.meshes.map((m, k) => ({ name: k === 0 ? 'ground' : k < 5 ? `glow.${k - 1}` : 'headGlow', corners: m.corners!, triangles: m.triangles!, attributes: m.attributes }));
  for (const m of own) {
    const key = `${m.corners.length},${m.triangles.length},${sumOf(m.corners)},${sumOf(m.triangles)}`;
    if (card.names.has(key)) throw new Error(`${m.name} is handed over as ${card.names.get(key)}`);
    card.names.set(key, m.name);
    if (m.name !== 'ground') out.raw(`jumper/told.${m.name}.corners`, m.corners);
    if (m.name !== 'ground') out.raw(`jumper/told.${m.name}.triangles`, m.triangles);
  }
  ships.forEach((j) => named(card, j));
  card.listens = true;
  const stands = JUMPER.hang + 0.03;
  const down = rampDown(stands);
  const frames = out.lines('jumperTold');
  // The frames: parked and in flight, day and night, its ramp shut, on its way and down, its pods in, on their way and out, lit or not, its
  // door, its headlight and its weapon bays, seen from outside, far, and from its cockpit and its cabin; now and then the same again (its
  // picture from the sun kept), another level of detail, or the eye not yet open.
  let was: { level: number; parked: Parked; sun: V3; look: ShipLook } | null = null;
  for (let k = 0; k < 64; k++) {
    const level = k < 4 ? 0 : k % 7 === 0 ? 3 : k % 5 === 0 ? 2 : k % 3 === 0 ? 1 : 0;
    const yaw = between(-Math.PI, Math.PI);
    const flown = k % 4 === 3;
    const m = flown ? (() => {
      const [x, y] = [unit(), unit()];
      const z: V3 = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
      const l = Math.hypot(...z);
      const zz: V3 = [z[0] / l, z[1] / l, z[2] / l];
      const yy: V3 = [zz[1] * x[2] - zz[2] * x[1], zz[2] * x[0] - zz[0] * x[2], zz[0] * x[1] - zz[1] * x[0]];
      return [...x, ...yy, ...zz];
    })() : undefined;
    const parked: Parked = { at: [between(-4000, 4000), between(0, 900), between(-4000, 4000)], yaw, ...(m ? { m } : {}) };
    const step = [0, 0.001, 0.3, 1][k % 4]!;
    const look: ShipLook = {
      lift: flown ? 0 : stands, power: { cockpit: k % 3 ? between(0, 1) : 0, aft: k % 5 ? between(0, 1) : 0 },
      ...(k % 4 === 1 ? { panels: { sides: between(0, 1), dash: between(0, 1) } } : {}), ...(k % 6 === 2 ? { dials: [between(-0.2, 1.2), between(0, 1), between(0, 1)] as const } : {}),
      drive: k % 2 ? between(0, 1) : 0, turn: [0, 0, down * step, down, 0, between(0, down)][k % 6]!, pods: [0, 1, between(0, 1), 0.61, 0.6][k % 5]!,
      door: [1, 0, between(0, 1)][k % 3]!, head: k % 4 === 2 ? between(0, 1) : 0, weapons: k % 7 === 3 ? between(0, 1) : k % 7 === 5 ? 1 : 0,
    };
    const sun: V3 = k % 9 === 8 ? [0, 37, 0] : unit().map((v) => v * (k % 2 ? 1 : 149e9)) as V3;
    // (Every fourth as the frame before but its light and its eye: the sun's picture is kept.)
    const now = k % 8 === 5 && was ? { ...was, look: { ...was.look, power: look.power, drive: look.drive, head: look.head } } : { level, parked, sun, look };
    was = now;
    const ship = ships[now.level]!;
    const inside = k % 3 === 1;
    const from: V3 = inside ? [between(-0.7, 0.7), now.look.lift + between(0.3, 1.8), between(-3.5, 2.5)] : unit().map((v) => v * between(6, k % 10 === 9 ? 4000 : 40)) as V3;
    const eyeAt = outOfShip(now.parked, from);
    const [right, up] = [unit(), unit()];
    const see = Array.from({ length: 16 }, () => between(-2, 2));
    const map = Array.from({ length: 16 }, () => between(-0.01, 0.01));
    const lit: WorldLight = { direct: [between(0, 4), between(0, 4), between(0, 4)], ambient: [between(0, 1), between(0, 1), between(0, 1)], ...(k % 3 ? { ground: [between(0, 1), between(0, 1), between(0, 1)] as V3 } : {}), adapt: between(0.01, 1), cd: k % 11 === 10 ? 0 : between(1e-4, 3e-2) };
    const away: V3 | null = k % 10 === 9 ? [between(-4000, 4000), between(0, 900), between(-4000, 4000)] : null;
    const casts = k % 3 !== 2;
    const before = card.state();
    renderer.prepare(ship, now.parked, now.sun, now.look);
    const prepared = card.taken();
    if (casts) renderer.cast(map);
    const cast = card.taken();
    renderer.drawIn(see, { at: eyeAt, right, up }, lit, away);
    const drawn = card.taken();
    // (All but how it blends: left as its panes were laid.)
    if (JSON.stringify({ ...card.state(), blend: 0 }) !== JSON.stringify({ ...before, blend: 0 })) throw new Error('the scene\'s state was not put back');
    // (The scene's own state another now and then: what it has on is put back.)
    for (const key of ['CULL_FACE', 'BLEND']) if (random() < 0.3) (card.on.has(key) ? card.on.delete(key) : card.on.add(key));
    frames({ level: now.level, at: now.parked.at, turn: turnOf(now.parked), sun: now.sun, look: now.look, casts, map, see, eye: { at: eyeAt, right, up }, lit, away, before, prepared, cast, drawn });
  }
  const ways = Array.from({ length: 40 }, unit);
  const p: Parked = { at: [12.5, -3.25, 800.125], yaw: 0.7 };
  out.lines('jumperToldFacts')({
    uniforms: card.uniforms, pictures: card.pictures, attributes: own[1]!.attributes, sources: [WORLD_VS.length, WORLD_FS.length], step: SUN_SHADOW,
    ways, steady: ways.map(steadyWay), yaws: [0, 0.7, -2.2, Math.PI].map((yaw) => turnOf({ at: [0, 0, 0], yaw })), parked: parkedMatrix(p),
    levels: Array.from({ length: 400 }, (_, k) => [0.5 + k * 0.16, k % 4, levelFor(0.5 + k * 0.16, (k % 4) as Level)]),
    into: ways.map((w) => [intoShip(p, w), intoShip(p, w, true), outOfShip(p, w)]), dials: [-1, 0, 0.25, 0.5, 1, 2].map(dialTurn),
  });
}
