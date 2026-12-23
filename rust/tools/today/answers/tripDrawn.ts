// A trip through the wormhole as today's game makes it and tells the graphics card (web/src/lib/wormhole/trip.ts, tunnel.ts, slit.ts, clouds.ts, glWormhole.ts
// `WormholeRenderer`), for `rust/sim/src/trip` to be held to (`rust/sim/tests/trip_told.rs`).
// `tripDrawnRuns.jsonl`: a line a trip: its way (`tripDrawn/way<n>.f64`), its seed, what it was made with, its tube's numbers (`tripDrawn/tunnel<n>.f32`: where, which
// way, its side, its over, where on the way, one after the other). `tripDrawn.jsonl`: a line a frame: what was asked of the trip before it (`ops`, in order), the
// trip's own numbers after, what it gives to see (its lists as the 32 bits they are kept in; its rings by a sum of theirs, and whole now and then in
// `tripDrawn/rings.f32`), and every step the card was told in order: a picture made, the rings handed over, a target emptied, each draw call with the card's state then
// and its program's uniforms by name as the card keeps them (the 32 bits of a float). `tripDrawnFacts.jsonl`: the numbers kept by the code, the programs' uniforms'
// names, and its pure parts asked at a few places. `tripDrawn/tube.*`: the tube's mesh as handed over; `tripDrawn/clouds.u8`: the cube of clouds.
// How: today's `Trip` is driven as voyageRun.ts drives it (steps of a sixtieth of a second at most, then `view`). `WormholeRenderer` is not made whole (its making asks
// the card for its programs): one made of nothing but what `draw`, `white`, `setPicture` and `tube` read, on a card (`Card`) that draws nothing and writes down what it
// is told.
import { LORE_SEEDS, LORE_WORLDS, loreAddress, seededRandom } from '../../../../packages/shared/src/index.ts';
import { chart } from '../../../../web/src/lib/galaxy/atlas.ts';
import { addressPlace } from '../../../../web/src/lib/galaxy/places.ts';
import { fromLetters, placeOf, wormholeWay, type Vec3 } from '../../../../web/src/lib/galaxy/system.ts';
import { CLOUDS, cloudsOf } from '../../../../web/src/lib/wormhole/clouds.ts';
import { WORMHOLE_SOURCES, WormholeRenderer } from '../../../../web/src/lib/wormhole/glWormhole.ts';
import * as S from '../../../../web/src/lib/wormhole/slit.ts';
import * as T from '../../../../web/src/lib/wormhole/trip.ts';
import * as U from '../../../../web/src/lib/wormhole/tunnel.ts';
import type { Out } from './out.ts';

type Made = { name: string; table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Named = { name: string };

/** The bits the card keeps of a number: a float's. */
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);
const bits = (v: ArrayLike<number>) => Array.from(v, bitsOf);
/** A sum of a list's bits, 32 at a time. */
const sumOf = (v: Float32Array) => {
  const words = new Uint32Array(v.buffer, v.byteOffset, v.length);
  let h = 2166136261;
  for (let i = 0; i < words.length; i++) h = Math.imul(h ^ words[i]!, 16777619);
  return h >>> 0;
};

/** A card that draws nothing: what the renderer asks of a WebGL2 context, no more. Its constants are their own names (`strict`), but those added. */
class Card {
  COLOR_BUFFER_BIT = 0x4000;
  TEXTURE0 = 0;
  canvas = { width: 0, height: 0 };
  steps: unknown[] = [];
  /** The rings kept whole, one after the other; the meshes handed over whole, in order. */
  rings: number[] = [];
  keeps = false;
  meshes: (Float32Array | Uint16Array)[] = [];
  lost = 0;
  halves = true;
  private now: Made | null = null;
  private fbo: Named | null = null;
  private vao: Named | null = null;
  private view = [0, 0];
  private on = new Set<string>();
  private blend: [string, string] = ['ONE', 'ZERO'];
  private colour = [0, 0, 0, 0];
  private unit = 0;
  private bound: (object | null)[] = [null, null, null, null];

  taken(): unknown[] {
    const all = this.steps;
    this.steps = [];
    return all;
  }
  private tell(at: Where | null | undefined, values: ArrayLike<number>) {
    if (!at) return;
    if (at.of !== this.now) return void this.lost++;
    at.of.table.set(at.name, bits(values));
  }
  private draw(mode: string, count: number, instances: number) {
    const p = this.now!;
    this.steps.push({
      e: 'draw', program: p.name, target: this.fbo?.name ?? 'view', size: [...this.view], blend: this.on.has('BLEND') ? [...this.blend] : null,
      others: ['DEPTH_TEST', 'CULL_FACE', 'STENCIL_TEST', 'SCISSOR_TEST'].filter((k) => this.on.has(k)), mesh: this.vao?.name ?? 'null', mode, count, instances,
      wall: this.bound[2] !== null, was: this.bound[3] !== null, told: [...p.table].map(([name, v]) => [name, [...v]]),
    });
  }

  getExtension = (name: string) => (this.halves && name === 'EXT_color_buffer_float' ? {} : null);
  isContextLost = () => false;
  useProgram = (p: Made) => void (this.now = p);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform2f = (at: Where, x: number, y: number) => this.tell(at, [x, y]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform3fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix3fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  /** (A whole number: written as the float that is the same, which it must have.) */
  uniform1ui = (at: Where, x: number) => {
    if (!Number.isInteger(x) || x < 0 || Math.fround(x) !== x) throw new Error(`${x} is no whole number a float holds`);
    this.tell(at, [x]);
  };
  createTexture = () => ({});
  deleteTexture = () => {};
  activeTexture = (unit: number) => void (this.unit = unit);
  bindTexture = (_at: string, t: object | null) => void (this.bound[this.unit] = t);
  texImage2D = () => {};
  texParameteri = () => {};
  texStorage2D = (_at: string, levels: number, format: string, w: number, h: number) => {
    if (this.unit !== 2) throw new Error('a picture made that is not the wall\'s');
    this.steps.push({ e: 'wall', size: [w, h], levels, halves: format === 'RGBA16F', format });
  };
  texSubImage2D = (_at: string, _level: number, x: number, y: number, w: number, h: number, format: string, type: string, data: Float32Array) => {
    if (this.unit !== 0 || x !== 0 || y !== 0 || format !== 'RGBA' || type !== 'FLOAT' || data.length !== 4 * w * h) throw new Error('the rings handed over another way');
    this.steps.push({ e: 'rings', size: [w, h], sum: sumOf(data), from: this.keeps ? this.rings.length : -1 });
    if (this.keeps) for (let i = 0; i < data.length; i++) this.rings.push(data[i]!);
  };
  generateMipmap = () => {
    if (this.unit === 2) this.steps.push({ e: 'copies', bound: this.bound[2] !== null });
  };
  framebufferTexture2D = () => {};
  checkFramebufferStatus = () => 'FRAMEBUFFER_COMPLETE';
  bindFramebuffer = (_at: string, fbo: Named | null) => void (this.fbo = fbo);
  viewport = (_x: number, _y: number, w: number, h: number) => void (this.view = [w, h]);
  clearColor = (...c: number[]) => void (this.colour = c);
  clear = (what: number) => {
    if (what !== this.COLOR_BUFFER_BIT) throw new Error(`cleared ${what}`);
    this.steps.push({ e: 'emptied', target: this.fbo?.name ?? 'view', size: this.fbo ? [...this.view] : [this.canvas.width, this.canvas.height], colour: bits(this.colour) });
  };
  enable = (what: string) => void this.on.add(what);
  disable = (what: string) => void this.on.delete(what);
  blendFunc = (from: string, to: string) => void (this.blend = [from, to]);
  createVertexArray = (): Named => ({ name: 'made' });
  bindVertexArray = (v: Named | null) => void (this.vao = v);
  createBuffer = () => ({});
  bindBuffer = () => {};
  bufferData = (_at: string, data: Float32Array | Uint16Array) => void this.meshes.push(data);
  enableVertexAttribArray = () => {};
  vertexAttribPointer = () => {};
  drawArrays = (mode: string, _first: number, count: number) => this.draw(mode, count, 0);
  drawElements = (mode: string, count: number) => this.draw(mode, count, 0);
  drawArraysInstanced = (mode: string, _first: number, count: number, instances: number) => this.draw(mode, count, -1 - instances);
}

/** Anything else asked of it is a fault: nothing is answered by chance. A constant of the card's (all capitals) is its own name. */
function strict<C extends object>(of: C, what: string): C {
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

const NAMES = ['tube', 'streak', 'slit', 'star', 'light', 'shown', 'picture'] as const;
/** The uniforms a program's sources name. */
const named = ([vs, fs]: readonly [string, string]) => [...new Set([...`${vs}\n${fs}`.matchAll(/^\s*uniform\s+(?:highp\s+|mediump\s+|lowp\s+)?\w+\s+(\w+)/gm)].map((m) => m[1]!))];

/** Today's renderer on that card: what its methods read, its tube's mesh made by its own `tube`. */
function rendererOn(gl: Card, halves: boolean) {
  const programs = Object.fromEntries(
    NAMES.map((name, i) => {
      const made: Made = { name, table: new Map() };
      return [name, { program: made, u: Object.fromEntries(named(WORMHOLE_SOURCES[i]!).map((n) => [n, { of: made, name: n }])) }];
    }),
  );
  const r = Object.assign(Object.create(WormholeRenderer.prototype) as object, {
    gl, refs: {}, programs, none: { name: 'none' }, rings: {}, clouds: {}, wall: { texture: {}, frame: { name: 'wall' }, float: halves, w: 0, h: 0 }, was: null,
  }) as unknown as WormholeRenderer & { mesh: { vao: Named; count: number }; tube(): { vao: Named; count: number } };
  r.mesh = r.tube();
  r.mesh.vao.name = 'tube';
  return r;
}

type Run = {
  /** The way: between two worlds the show names, or made here (`bends` turns of a line). */
  from?: string; to?: string; bends?: number;
  seed?: number; expected: number; calm?: boolean; set: number; halves: boolean;
  /** The window, and another from a frame on. */
  size: [number, number, number]; resized?: [number, [number, number, number]];
  /** When the world says it is there, s (none: never); what it says meanwhile of how long it will still take, each second (none: nothing). */
  ready: number | null; expects?: (time: number) => number;
  /** A frame's time, s. */
  dt: (random: () => number, frame: number) => number;
  /** One's last view handed over at that frame (none: never). */
  picture?: number;
  /** No longer than that, s. */
  most: number;
};

const STEP = 1 / 60;

export function tripDrawn(out: Out): void {
  const system = chart().system;
  const worlds = LORE_WORLDS.flatMap((w) => {
    const seed = LORE_SEEDS[w.name]?.[0];
    const address = seed === undefined ? null : loreAddress(w, seed).address;
    return address && addressPlace(address) ? [{ name: w.name, address }] : [];
  });
  const world = (name: string) => worlds.find((w) => w.name === name) ?? worlds[(name.length * 7) % worlds.length]!;
  const sets = [{ ...T.WORMHOLE }, { ...T.WORMHOLE, speed: 31, least: 7, most: 11, tightest: 12, straights: 60, swayFar: 2, swayLong: 45, turns: 0.3, leans: 35, trembles: 0.6, wide: 85, apartLeast: 0.3, apartMost: 0.9, bright: 1.4, long: 3, comes: 30, overtakes: 12, glow: 0.5, thick: 0.8, ribs: 2, exposure: 0.03, stars: 1.3, specks: 1, slitAt: 3, slitPace: 0.9, slitBright: 1.5, slitThick: 2.5, stream: 0.5, bandsLast: 3, bandsBends: 2.2, bandsWide: 1.4, bandsGlow: 0.7, bandsPale: 0.3, slitAgain: 6 }, { ...T.WORMHOLE, slitAt: 0, exposure: 0.004 }];
  const sixtieth = () => STEP;
  const uneven = (lo: number, hi: number) => (random: () => number, frame: number) => (frame % 97 === 96 ? 0.25 : lo + (hi - lo) * random());
  const runs: Run[] = [
    // The game's own, a world there early: steps of a sixtieth, one's last view there from the first.
    { from: 'Abydos', to: 'Chulak', expected: 4, set: 0, halves: true, size: [1920, 1080, 1], ready: 3, dt: sixtieth, picture: 0, most: 60 },
    // A world there late, the tunnel going on round one again: uneven frames, a window resized on the way, a card that keeps bytes.
    { from: 'Chulak', to: 'Dakara', expected: 12, set: 0, halves: false, size: [2560, 1440, 1.5], resized: [300, [1707, 960, 1.5]], ready: 27.5, expects: (t) => Math.max(0.5, 20 - 0.7 * t), dt: uneven(0.005, 0.045), most: 70 },
    // A world that never says: the stars again and again.
    { from: 'Dakara', to: 'Abydos', expected: 8, set: 0, halves: true, size: [1280, 720, 1], ready: null, expects: () => 6, dt: uneven(0.02, 0.06), most: 52 },
    // Less motion.
    { from: 'Abydos', to: 'Tollana', expected: 2, calm: true, set: 0, halves: true, size: [800, 600, 1], ready: 1.2, dt: sixtieth, most: 60 },
    // Other numbers, a way that winds more than its tube bears (eased), a big window, two steps a frame, one's last view late.
    { bends: 40, seed: 123456789, expected: 5, set: 1, halves: true, size: [3840, 2160, 2], ready: 6.4, dt: () => 1 / 30, picture: 5, most: 60 },
    // A straight way, a world there as one steps in, no stars to close in; an odd window.
    { bends: 0, seed: 4000000007, expected: 0, set: 2, halves: false, size: [1001, 333, 1.25], ready: 0, dt: uneven(0.008, 0.03), most: 60 },
    // A world there as the stars close in.
    { from: 'Tollana', to: 'Chulak', expected: 9, set: 0, halves: true, size: [1600, 900, 1], ready: 7.3, expects: (t) => 9 - t, dt: uneven(0.012, 0.022), most: 60 },
    // Other numbers, a world there late.
    { bends: 6, seed: 77, expected: 15, set: 1, halves: true, size: [640, 360, 1], ready: 19, dt: uneven(0.015, 0.05), most: 60 },
  ];

  const card = new Card();
  const gl = strict(card, 'the card');
  const first = rendererOn(gl, true);
  out.raw('tripDrawn/tube.corners', card.meshes[0] as Float32Array);
  out.raw('tripDrawn/tube.triangles', card.meshes[1] as Uint16Array);
  out.raw('tripDrawn/clouds', cloudsOf(1));
  const told = out.lines('tripDrawnRuns');
  const cases = out.lines('tripDrawn');
  let k = 0;
  for (const [r, run] of runs.entries()) {
    const random = seededRandom(7310, r);
    const [from, to] = [run.from && world(run.from), run.to && world(run.to)];
    let way: Vec3[];
    if (from && to) way = wormholeWay(system, placeOf(system, fromLetters(from.address)), fromLetters(to.address)).way;
    else {
      // (A line across the disc with so many turns aside and up and down.)
      const n = run.bends!;
      way = Array.from({ length: 2 + 6 * n }, (_, i) => {
        const t = i / (1 + 6 * n);
        const wave = n ? Math.sin(Math.PI * t) : 0;
        return [-9000 + 21000 * t + 900 * wave * Math.sin(2.1 * n * t + 1), 4000 - 9000 * t + 2200 * wave * Math.sin(Math.PI * n * t), 120 * wave * Math.cos(1.3 * n * t)] as Vec3;
      });
    }
    const seed = run.seed ?? T.seedOf(from!.address, to!.address);
    const p = sets[run.set]!;
    const trip = new T.Trip(way, seed, run.expected, p, !!run.calm);
    const tunnel = trip.tunnel;
    out.raw(`tripDrawn/way${r}`, Float64Array.from(way.flat()));
    out.raw(`tripDrawn/tunnel${r}`, Float32Array.from([tunnel.at, tunnel.goes, tunnel.side, tunnel.over, tunnel.on].flatMap((v) => [...v])));
    console.log(`trip ${r}: ${from?.name ?? run.bends} > ${to?.name ?? ''}, ${way.length} points, ${tunnel.long.toFixed(1)} radii, ${((tunnel.turns * 180) / Math.PI).toFixed(0)} degrees`);
    card.halves = run.halves;
    const renderer = rendererOn(gl, run.halves) as unknown as { white(w: number, h: number): void; setPicture(p: unknown): void; draw(...a: unknown[]): void };
    card.taken();
    // All white before anything of it.
    renderer.white(run.size[0], run.size[1]);
    told({ run: r, from: from?.address ?? null, to: to?.address ?? null, points: way.length, seed, expected: run.expected, calm: !!run.calm, set: run.set, halves: run.halves, long: tunnel.long, sharpest: tunnel.sharpest, turns: tunnel.turns, white: card.taken() });
    let [said, asked] = [false, -1];
    let size = run.size;
    let after = 0;
    for (let f = 0; trip.time < run.most && after < 3; f++) {
      const ops: (string | number)[][] = [];
      if (run.resized && f === run.resized[0]) size = run.resized[1];
      if (run.picture === f) {
        renderer.setPicture({});
        ops.push(['picture']);
      }
      if (run.ready !== null && !said && trip.time >= run.ready) {
        trip.ready();
        said = true;
        ops.push(['ready']);
      } else if (run.expects && Math.floor(trip.time) > asked) {
        asked = Math.floor(trip.time);
        const seconds = run.expects(trip.time);
        trip.expect(seconds);
        ops.push(['expect', seconds]);
      }
      const dt = f === 0 ? 0 : Math.min(0.25, run.dt(random, f));
      for (let left = dt; left > 1e-6; left -= STEP) {
        trip.step(Math.min(STEP, left));
        ops.push(['step', Math.min(STEP, left)]);
      }
      const frame = Math.min(0.05, dt);
      const view = f % 50 === 49 ? trip.view() : trip.view(frame);
      card.keeps = f < 6 || k % 16 === 0;
      card.taken();
      renderer.draw(view, p, size[0], size[1], size[2]);
      const { rings, eye, level, travelled, goes, bands, ...rest } = view;
      cases({
        k, run: r, first: f === 0, ops, frame: f % 50 === 49 ? 1 / 60 : frame, size,
        trip: { time: trip.time, along: trip.along, left: trip.left, gone: trip.gone, readyAt: trip.readyAt, whiteAt: trip.whiteAt, state: trip.state, over: trip.over, arrivesIn: trip.arrivesIn, whiteFrom: trip.whiteFrom, heard: trip.slitHeard, leans: trip.leans, endsAt: trip.endsAt, starsAt: trip.starsAt },
        view: { ...rest, rings: sumOf(rings), eye: bits(eye), level: bits(level), travelled: bits(travelled), goes: bits(goes), bands: bits(bands) },
        steps: card.taken(),
      });
      k++;
      if (trip.over) after++;
    }
  }
  if (card.lost) throw new Error(`${card.lost} uniforms told to a program not in use`);
  out.raw('tripDrawn/rings', Float32Array.from(card.rings));
  void first;

  // The numbers kept by the code, and its pure parts at a few places.
  const random = seededRandom(7311, 1);
  const some = (n: number, lo: number, hi: number) => Array.from({ length: n }, () => lo + (hi - lo) * random());
  const seeds = [1, 77, 2166136261, 4000000007];
  const texts = [['abcdef', 'ghijkl'], ['', ''], ['Ωψ', 'é𝄞x'], [worlds[0]!.address, worlds[1]!.address]] as const;
  const lits = some(40, -0.2, 4.5).map((lit) => [lit, 7 * random(), lit + 3 * random() - 0.3] as const);
  const sway = { far: 1.2, long: 60 };
  out.lines('tripDrawnFacts')({
    keys: Object.keys(T.WORMHOLE), sets: sets.map((s) => Object.values(s)),
    entry: Object.values(T.ENTRY), arrival: Object.values(T.ARRIVAL), mouth: Object.values(T.MOUTH), bands: T.BANDS, flashes: T.FLASHES,
    slit: Object.values(S.SLIT), star: Object.values(S.STAR), stream: Object.values(S.STREAM), starsLit: S.STARS_LIT,
    rings: Object.values(U.RINGS), rows: U.ROWS, places: U.PLACES, heights: U.HEIGHTS, clouds: CLOUDS,
    uniforms: Object.fromEntries(NAMES.map((n, i) => [n, named(WORMHOLE_SOURCES[i]!)])),
    seedOf: texts.map(([a, b]) => [a, b, T.seedOf(a, b)]),
    bandsOf: seeds.map((seed, i) => ({ seed, set: i % 2, until: 40 + 60 * i, all: T.bandsOf(sets[i % 2]!, seed, 40 + 60 * i).flatMap((b) => [b.at, b.goes, b.long, b.bright]) })),
    holeAt: some(60, -0.5, 7).map((t) => [t, ...Object.values(S.holeAt(t))]),
    litAt: [0, 1, ...some(60, 0, 1)].map((s) => [s, S.litAt(s)]),
    starAt: lits.map(([lit, turn, t]) => { const at = S.starAt(lit, turn, t); return [lit, turn, t, at ? [at.x, at.y, at.deep] : null]; }),
    ringFar: [0, 1, 150, 299, 12.5].map((i) => [i, U.ringFar(i)]),
    ringAt: [-3, 0, 1.4, 30, 200, 1e4, ...some(20, -3, 240)].map((far) => [far, U.ringAt(far)]),
    swayAt: some(30, 0, 900).map((along, i) => [along, seeds[i % 4]!, ...U.swayAt(sway, along, seeds[i % 4]!)]),
  });
}
