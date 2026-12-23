// What today's Play in 3D tells the graphics card as it draws its gate's kawoosh (web/src/tuner/camera/gateWorld.ts `GateWorld.vortex`, `drawVortex`, `lay`,
// and the part of `prepare` that says whether there is any of it; web/src/lib/glVortex.ts `VortexBody`, `drawBubbles`, `nearestFirst`; web/src/lib/gl3d.ts
// `Samples`; web/src/lib/glBlur.ts `Blur`).
// `vortexDrawn.jsonl`: a line a frame, what it was asked with and every step in order: a target emptied, what the caller draws (`hide`, `place`), the puffs'
// places handed over (where they are in `vortexDrawn/places.f32`), each draw call with the card's state then and its program's uniforms by name as the card
// keeps them (the 32 bits of a float), each picture made one sample a pixel; then the same picture laid for the bloom. `vortexDrawnSets.jsonl`: the settings,
// the first the game's, the others each between its slider's ends by a seeded chance. `vortexDrawn/<body|puff|tufts>.<corners.f32|triangles.u16>`: the meshes
// today's `VortexBody` hands the card as it is made. `vortexDrawnFacts.jsonl`: the programs' uniforms' names and the numbers kept to themselves.
// How: `GateWorld` is not made whole: its `prepare`, `vortex` and `lay` are called on one made of nothing but what they read, with today's own `VortexBody`
// (made on the card here), `Samples` and `Blur`; the plume's picture is a stand-in that binds as today's `DiscPicture` does; `hide` and the sheet's `disc`
// only say they were called. The card (`Card`) draws nothing and writes down what it is told. No wormhole is given to `prepare` (its event horizon is
// horizonDrawn.ts's); how the sheet is bent is worked out as it does.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { DhdLights } from '../../../../web/src/lib/dhd/glDhd.ts';
import { HORIZON_DEFAULTS } from '../../../../web/src/lib/eventHorizon.ts';
import { Lamps } from '../../../../web/src/lib/gate3d/look.ts';
import { Samples } from '../../../../web/src/lib/gl3d.ts';
import { BLUR_SOURCES, Blur } from '../../../../web/src/lib/glBlur.ts';
import type { Sources } from '../../../../web/src/lib/glProgram.ts';
import { EDGE, VortexBody } from '../../../../web/src/lib/glVortex.ts';
import { HORIZON_RADIUS } from '../../../../web/src/lib/gateShine.ts';
import * as V from '../../../../web/src/lib/vortex.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
type Made = { name: string; table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Named = { name: string };
type Fbo = { name: string; stores: string[] };

/** The bits the card keeps of a number: a float's. */
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);

/** A card that draws nothing: what they ask of a WebGL2 context, no more. Its constants are their own names (`strict`), but the two that are added. */
class Card {
  COLOR_BUFFER_BIT = 0x4000;
  DEPTH_BUFFER_BIT = 0x100;
  steps: unknown[] = [];
  /** Every place handed over, one after the other. */
  places: number[] = [];
  /** The meshes handed over whole, in order. */
  meshes: (Float32Array | Uint16Array)[] = [];
  lost = 0;
  private now: Made | null = null;
  fbo: Fbo | null = null;
  private vao: Named | null = null;
  private view = [0, 0];
  private on = new Set<string>();
  private blend: [string, string] = ['ONE', 'ZERO'];
  private colour = true;
  private depth = true;
  private func = 'LESS';
  private offset = [0, 0];
  private made = 0;

  taken(): unknown[] {
    const all = this.steps;
    this.steps = [];
    return all;
  }
  private tell(at: Where | null | undefined, values: ArrayLike<number>) {
    if (!at) return;
    if (at.of !== this.now) return void this.lost++;
    at.of.table.set(at.name, Array.from(values, bitsOf));
  }
  private state() {
    return { target: this.fbo?.name ?? 'view', size: [...this.view], blend: this.on.has('BLEND') ? [...this.blend] : null, colour: this.colour, test: this.on.has('DEPTH_TEST'), depth: this.depth, func: this.func, coverage: this.on.has('SAMPLE_ALPHA_TO_COVERAGE'), others: ['CULL_FACE', 'STENCIL_TEST', 'SCISSOR_TEST'].filter((k) => this.on.has(k)), offset: this.on.has('POLYGON_OFFSET_FILL') ? [...this.offset] : null };
  }
  private draw(mode: string, count: number, instances: number) {
    const p = this.now!;
    this.steps.push({ e: 'draw', program: p.name, ...this.state(), mesh: this.vao?.name ?? 'none', mode, count, instances, told: [...p.table].map(([name, v]) => [name, [...v]]) });
  }
  /** What the caller draws: said, with the card's state then. */
  said(e: string) {
    this.steps.push({ e, ...this.state() });
  }

  useProgram = (p: Made) => void (this.now = p);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform2f = (at: Where, x: number, y: number) => this.tell(at, [x, y]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform4f = (at: Where, x: number, y: number, z: number, w: number) => this.tell(at, [x, y, z, w]);
  uniform1i = (at: Where, x: number) => this.tell(at, [x]);
  uniformMatrix4fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  createTexture = () => ({});
  deleteTexture = () => {};
  activeTexture = () => {};
  bindTexture = () => {};
  texImage2D = () => {};
  texParameteri = () => {};
  createFramebuffer = (): Fbo => ({ name: '', stores: [] });
  deleteFramebuffer = () => {};
  createRenderbuffer = () => ({});
  deleteRenderbuffer = () => {};
  bindRenderbuffer = () => {};
  renderbufferStorageMultisample = (_at: string, samples: number, format: string) => {
    this.fbo!.name = 'samples';
    this.fbo!.stores.push(`${format}x${samples}`);
  };
  framebufferRenderbuffer = (_at: string, to: string) => void this.fbo!.stores.push(to);
  framebufferTexture2D = () => void (this.fbo!.name = 'aside');
  drawBuffers = (all: string[]) => void this.fbo!.stores.push(...all);
  readBuffer = (which: string) => {
    if (which !== 'COLOR_ATTACHMENT1') throw new Error(`read from ${which}`);
  };
  bindFramebuffer = (at: string, fbo: Fbo | null) => {
    if (at === 'FRAMEBUFFER') this.fbo = fbo;
    else if (at === 'READ_FRAMEBUFFER') this.read = fbo;
    else this.write = fbo;
  };
  private read: Fbo | null = null;
  private write: Fbo | null = null;
  blitFramebuffer = (...a: (number | string)[]) => {
    const [x0, y0, w, h, x1, y1, w1, h1, what, how] = a;
    if (x0 !== 0 || y0 !== 0 || x1 !== 0 || y1 !== 0 || w !== w1 || h !== h1 || what !== this.COLOR_BUFFER_BIT || how !== 'NEAREST') throw new Error('made one sample another way');
    this.steps.push({ e: 'resolve', from: this.read!.name, to: this.write!.name, size: [w, h] });
  };
  viewport = (_x: number, _y: number, w: number, h: number) => void (this.view = [w, h]);
  clearColor = (...c: number[]) => {
    if (c.some((v) => v !== 0)) throw new Error('cleared to a colour');
  };
  clearDepth = (d: number) => {
    if (d !== 1) throw new Error('cleared to a depth');
  };
  clear = (what: number) => {
    if (what !== (this.COLOR_BUFFER_BIT | this.DEPTH_BUFFER_BIT)) throw new Error(`cleared ${what}`);
    this.steps.push({ e: 'begin', stores: this.fbo!.stores, ...this.state() });
  };
  enable = (what: string) => void this.on.add(what);
  disable = (what: string) => void this.on.delete(what);
  blendFunc = (from: string, to: string) => void (this.blend = [from, to]);
  polygonOffset = (a: number, b: number) => void (this.offset = [a, b]);
  colorMask = (r: boolean, g: boolean, b: boolean, a: boolean) => {
    if (r !== g || g !== b || b !== a) throw new Error('some colours only');
    this.colour = r;
  };
  depthMask = (on: boolean) => void (this.depth = on);
  depthFunc = (to: string) => void (this.func = to);
  createVertexArray = (): Named => ({ name: `made${this.made++}` });
  bindVertexArray = (v: Named | null) => void (this.vao = v);
  createBuffer = () => ({});
  bindBuffer = () => {};
  bufferData = (_at: string, data: Float32Array | Uint16Array | number) => {
    if (typeof data !== 'number') this.meshes.push(data);
  };
  bufferSubData = (_at: string, to: number, data: Float32Array, from: number, length: number) => {
    if (to !== 0 || from !== 0) throw new Error('places not written from the start');
    this.steps.push({ e: 'places', from: this.places.length, floats: length });
    for (let i = 0; i < length; i++) this.places.push(data[i]!);
  };
  enableVertexAttribArray = () => {};
  vertexAttribPointer = () => {};
  vertexAttribDivisor = () => {};
  drawArrays = (mode: string, _first: number, count: number) => this.draw(mode, count, 0);
  drawElements = (mode: string, count: number) => this.draw(mode, count, 0);
  drawElementsInstanced = (mode: string, count: number, _type: string, _from: number, instances: number) => this.draw(mode, count, -1 - instances);
  drawArraysInstanced = (mode: string, _first: number, count: number, instances: number) => this.draw(mode, count, -1 - instances);
}

/** Anything else asked of it is a fault: nothing is answered by chance. A constant of the card's (all capitals) is its own name. */
function strict<T extends object>(of: T, what: string): T {
  return new Proxy(of, {
    get(target, key, self) {
      if (typeof key === 'string' && !(key in target)) {
        if (/^[A-Z][A-Z0-9_]+$/.test(key)) return key;
        throw new Error(`${what} was asked for ${key}, which it has not`);
      }
      return Reflect.get(target, key, self) as unknown;
    },
  });
}

/** The uniforms a program's sources name. */
const named = ([vs, fs]: Sources) => [...new Set([...`${vs}\n${fs}`.matchAll(/^\s*uniform\s+(?:highp\s+|mediump\s+|lowp\s+)?\w+\s+(\w+)/gm)].map((m) => m[1]!))];
const program = (name: string, sources: Sources) => {
  const made: Made = { name, table: new Map() };
  return { made, names: named(sources), u: Object.fromEntries(named(sources).map((n) => [n, { of: made, name: n }])) };
};

const VKEYS = Object.keys(V.VORTEX_DEFAULTS) as (keyof V.VortexParams)[];
const VSLIDERS = new Map(Object.values(V.VORTEX_SLIDERS).flatMap((g) => [...g.looks, ...g.behaves]).map((s) => [s.key, s]));

type Run = { set: number; sea: boolean; footing: 'ramp' | 'buried' | 'sgc' | 'floor' | undefined; /** Where the eye is: before it, aside, behind. */ eye: 'front' | 'aside' | 'behind'; view: [number, number]; /** Its first frames are the gate's first. */ warm?: boolean; /** An iris in the way. */ shut?: boolean; /** ms from the opening. */ frames: number[] };

export async function vortexDrawn(out: Out, top: string): Promise<void> {
  const { GateWorld } = await import('../../../../web/src/tuner/camera/gateWorld.ts');
  // Its programs' sources: the seven its making asks for; it is stopped at the first thing it asks of the card.
  const sources: Sources[] = [];
  const none = new Proxy({}, { get: () => { throw new Error('enough'); } });
  try {
    new GateWorld(none as WebGL2RenderingContext, (s) => (sources.push(s), { p: {}, u: {} }), {} as never);
  } catch (e) {
    if ((e as Error).message !== 'enough' || sources.length !== 7) throw e;
  }
  const text = readFileSync(join(top, 'web/src/tuner/camera/gateWorld.ts'), 'utf8');
  const most = /const MOST_PIXELS = ([\d_]+);/.exec(text);
  const blooms = /horizon: ([\d.]+)/.exec(/const BLOOMS = \{[^}]+\}/.exec(text)?.[0] ?? '');
  if (!most || !blooms) throw new Error('gateWorld.ts no longer says how many pixels of it are drawn, or how much of it blooms');
  const BLOOM = Number(blooms[1]);

  const random = seededRandom(6120, 41);
  const sets = [{ ...V.VORTEX_DEFAULTS }];
  for (let n = 1; n <= 2; n++) {
    const v = { ...V.VORTEX_DEFAULTS };
    for (const k of VKEYS) {
      const s = VSLIDERS.get(k);
      if (s) v[k] = s.min + (s.max - s.min) * random();
    }
    sets.push(v);
  }
  // (And the game's with no spray: its tufts are not drawn.)
  sets.push({ ...V.VORTEX_DEFAULTS, spray: 0 });
  const put = out.lines('vortexDrawnSets');
  sets.forEach((v, n) => put({ n, vKeys: VKEYS, v: VKEYS.map((k) => v[k]) }));

  const W = V.WHEN;
  const every = (from: number, to: number, step: number) => Array.from({ length: Math.floor((to - from) / step) + 1 }, (_, i) => from + i * step);
  const whole = [...every(W.burst - 100, W.flat + 100, 50), W.burst, W.burst + 1, W.full, W.back, W.flat - 1, W.flat].sort((a, b) => a - b);
  const sea = [...whole, ...every(W.flat + 350, V.lastOf(true) + 250, 250), V.lastOf(true) - 1, V.lastOf(true)].sort((a, b) => a - b);
  const runs: Run[] = [
    // An opening by the game's settings, seen from before it, from its burst to when it is drawn back.
    { set: 0, sea: false, footing: undefined, eye: 'front', view: [1920, 1080], frames: whole },
    // Under the sea, on its platform, seen from aside: its bubbles after it.
    { set: 0, sea: true, footing: 'ramp', eye: 'aside', view: [1920, 1080], frames: sea },
    // Other settings, from behind; on a big window (fewer pixels of it than of the window).
    { set: 1, sea: false, footing: 'sgc', eye: 'behind', view: [3840, 2160], frames: whole },
    // Others, from aside, a small window, the gate's first frames among them (drawn unseen before it bursts, then small as it does).
    { set: 2, sea: false, footing: 'floor', eye: 'aside', view: [1280, 720], warm: true, frames: [200, 900, ...every(W.burst + 20, W.flat + 60, 70)] },
    { set: 2, sea: false, footing: 'buried', eye: 'front', view: [1280, 720], warm: true, frames: [W.burst + 300, W.burst + 316, W.burst + 333, W.burst + 350, W.back + 100] },
    // Under the sea by other settings, from before it.
    { set: 1, sea: true, footing: 'buried', eye: 'front', view: [2560, 1440], frames: sea.filter((_, i) => i % 2 === 0) },
    // By the game's, from behind and near; then an iris in the way: none of it.
    { set: 0, sea: false, footing: 'ramp', eye: 'behind', view: [1600, 900], frames: every(W.burst + 25, W.flat, 100) },
    // With no spray.
    { set: 3, sea: false, footing: 'sgc', eye: 'aside', view: [1920, 1080], frames: every(W.burst + 40, W.flat, 200) },
    { set: 0, sea: true, footing: 'ramp', eye: 'front', view: [1600, 900], shut: true, frames: [W.burst + 200, W.full, W.flat + 500] },
  ];

  const card = new Card();
  const gl = strict(card, 'the card');
  // Today's body, made on the card: its three meshes as they are handed over.
  const made = new VortexBody(gl as unknown as WebGL2RenderingContext, true) as unknown as Record<'body' | 'puff' | 'tufts', { vao: Named; count: number }>;
  (['body', 'puff', 'tufts'] as const).forEach((n, i) => {
    made[n].vao.name = n;
    out.raw(`vortexDrawn/${n}.corners`, card.meshes[i * 2] as Float32Array);
    out.raw(`vortexDrawn/${n}.triangles`, card.meshes[i * 2 + 1] as Uint16Array);
  });
  const cases = out.lines('vortexDrawn');
  let k = 0;
  for (const [r, run] of runs.entries()) {
    const look = sets[run.set]!;
    const programs = { vortex: program('vortex', sources[3]!), lay: program('lay', sources[5]!), bubbles: program('bubbles', sources[6]!), blur: program('blur', BLUR_SOURCES) };
    const body = new VortexBody(gl as unknown as WebGL2RenderingContext, true) as unknown as Record<'body' | 'puff' | 'tufts', { vao: Named }>;
    for (const n of ['body', 'puff', 'tufts'] as const) body[n].vao.name = n;
    const plumeFbo: Fbo = { name: 'plume', stores: [] };
    const plume = {
      tex: {}, fbo: plumeFbo, width: 0, height: 0, box: null as unknown,
      place(w: number, h: number, box: unknown) { [this.width, this.height, this.box] = [w, h, box]; },
      bind() {
        gl.bindFramebuffer('FRAMEBUFFER' as never, plumeFbo as never);
        gl.viewport(0, 0, this.width, this.height);
        for (const test of ['DEPTH_TEST', 'CULL_FACE', 'SCISSOR_TEST']) gl.disable(test as never);
      },
      free() {},
    };
    const blur = Object.assign(Object.create(Blur.prototype) as object, { gl, ref: { get: () => ({ program: programs.blur.made, u: programs.blur.u }) }, empty: null, made: null });
    const samples = Object.assign(Object.create(Samples.prototype) as object, { gl, samples: 4, split: true, made: null });
    const world = Object.assign(Object.create(GateWorld.prototype) as object, {
      gl, programs: Object.fromEntries((['vortex', 'lay', 'bubbles'] as const).map((n) => [n, { p: programs[n].made, u: programs[n].u }])), lamps: new Lamps(), levels: [], keys: new DhdLights(), warm: null, warmed: 240,
      horizon: null, picture: { tex: {} }, size: 0, surface: { bent: [0, 0, 1] }, plume, own: null, lit: null, waves: { now: () => null }, quad: { name: 'quad' }, empty: { name: 'empty' }, now: null, clear: 0, eye: [0, 0, 0],
      scale: [1, 1], body, samples, blur,
      disc(_see: unknown, gain: number, depth: boolean) {
        if (gain !== 1 || !depth) throw new Error('the sheet not drawn as its place alone');
        card.said('place');
      },
    }) as { warmed: number; surface: { bent: number[] }; own: { vortex: V.Vortex; ms: number; reach: number } | null; eye: V3; centre: number };
    const at = 1765000000000 + Math.floor(1e9 * random());
    const [w, h] = run.view;
    for (const [f, since] of run.frames.entries()) {
      const ms = at + since;
      const now = {
        ring: 0, lockTop: 0, lockBottom: 0, footing: run.footing, sea: run.sea, ms, horizon: HORIZON_DEFAULTS, look, lit: 7, lockLit: true, passage: null,
        vortex: { at, clear: !run.shut }, ripples: [], dhd: { keys: [], dome: 'lit' }, exposure: 1,
      };
      const across = k % 5 === 4 ? h * (0.6 + 1.6 * random()) : 60 + 500 * random();
      world.warmed = run.warm && f < 3 ? f : 240;
      card.taken();
      (GateWorld.prototype.prepare as (...all: unknown[]) => void).call(world, now, 50000 + since, across);
      if (card.taken().length) throw new Error('something drawn as it is prepared');
      // How its sheet is bent, as `prepare` works it out where there is an event horizon.
      const own = V.inSea(V.ownOf(at, look), run.sea);
      const [far, base, curve] = V.bendAt(since, own.shape, HORIZON_RADIUS, look);
      const bent = k % 6 === 5 ? [0, 0, 1] : [far / HORIZON_RADIUS, base, curve];
      world.surface = { bent };
      // The eye: a few metres off, before it, aside or behind; now and then right in it.
      const far0 = k % 11 === 7 ? 0.4 + random() : 4 + 14 * random();
      const turn = (run.eye === 'front' ? 0 : run.eye === 'aside' ? 1.4 : 2.7) + 0.5 * (random() - 0.5);
      const eye: V3 = [far0 * Math.sin(turn), world.centre + 2 * random() - 0.6, far0 * Math.cos(turn)];
      world.eye = eye;
      const see = Array.from({ length: 16 }, () => 2 * random() - 1);
      const px = 400 + 900 * random();
      gl.disable('BLEND' as never);
      (GateWorld.prototype.vortex as (...all: unknown[]) => void).call(world, see, w, h, px, across, () => card.said('hide'));
      const steps = card.taken();
      const left = { test: (card as unknown as { on: Set<string> }).on.has('DEPTH_TEST'), blend: (card as unknown as { on: Set<string> }).on.has('BLEND'), target: card.fbo?.name ?? 'view' };
      // Later, over the bloom: its light alone.
      if (world.own) (GateWorld.prototype as unknown as { lay(gain: number): void }).lay.call(world, BLOOM);
      cases({
        k, run: r, first: f === 0, set: run.set, sea: run.sea, footing: run.footing ?? null, at, since, ms, clear: !run.shut, warm: world.warmed < 3, view: [w, h], px, across, eye, see, bent,
        centre: world.centre, own: world.own && { ms: world.own.ms, reach: world.own.reach }, steps, left, bloom: card.taken(),
      });
      k++;
    }
  }
  if (card.lost) throw new Error(`${card.lost} uniforms told to a program not in use`);
  out.raw('vortexDrawn/places', Float32Array.from(card.places));
  const first = { vortex: program('vortex', sources[3]!), lay: program('lay', sources[5]!), bubbles: program('bubbles', sources[6]!), blur: program('blur', BLUR_SOURCES) };
  out.lines('vortexDrawnFacts')({ most: Number(most[1]!.replaceAll('_', '')), bloom: BLOOM, edge: EDGE, radius: HORIZON_RADIUS, uniforms: Object.fromEntries(Object.entries(first).map(([name, p]) => [name, p.names])) });
}
