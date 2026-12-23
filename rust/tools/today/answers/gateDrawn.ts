// What today's Play in 3D tells the graphics card as it draws its gate (web/src/tuner/camera/gateWorld.ts `GateWorld.draw`, up to the DHD): which pieces, in
// which order, with which uniform numbers. `gateDrawn.jsonl`: a line a draw call, each uniform by its name as the card keeps it (the 32 bits of a float);
// `gateDrawnCases.jsonl`: what each of the sixty drawings was asked with, a seeded chance's, and what the pure rules it reads answer by themselves.
// How: `GateWorld` is not made whole (its making asks for the event horizon's renderer, pictures and a page). Its `draw` is called on a `GateWorld` made of
// nothing but what `draw` reads: its two programs, its four pieces (their counts the real meshes'), its lamps' levels (as `prepare` makes them: `Lamps.step`
// of `litSectors`), what the gate does now, its foot's numbers (made up). The card (`Card`) draws nothing and writes down what it is told.
// Its programs' uniforms: every one their sources name (read as the making asks for them, then stopped), but `u_waves`, which nothing in them reads (only
// `shimmer`, never called): a real card has none there, and `draw` tells it only where there is one.
// A program's uniforms are forgotten before each drawing: what is written is what that drawing told, not what an earlier one left behind.
import { OWN_ORIGIN, seededRandom, type GateSymbols } from '../../../../packages/shared/src/index.ts';
import type { Footing } from '../../../../web/src/lib/character/ground.ts';
import { LOCK } from '../../../../web/src/lib/gateMotion.ts';
import { gateMeshes, lightOn, slidOf, swungOf } from '../../../../web/src/lib/gate3d/glGate3d.ts';
import { Lamps, litSectors } from '../../../../web/src/lib/gate3d/look.ts';
import type { Mesh } from '../../../../web/src/lib/gate3d/mesh.ts';
import { textureNow } from '../../../../web/src/lib/gate3d/texture.ts';
import { lightingNow } from '../../../../web/src/lib/gateLighting.ts';
import type { Sources } from '../../../../web/src/lib/glProgram.ts';
import { backMesh, sideMesh } from '../../../../web/src/tuner/models/gateBack.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
type Made = { name: 'faces' | 'cuts'; table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Vao = { piece: string };
type Drawn = { program: 'faces' | 'cuts'; piece: string; count: number; told: [string, number[]][] };

/** The bits the card keeps of a number: a float's. */
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);

/** A card that draws nothing: what `GateWorld.draw` asks of a WebGL2 context before the DHD, no more. */
class Card {
  readonly drawn: Drawn[] = [];
  /** Uniforms told to a place that is not the program's in use: none. */
  lost = 0;
  readonly programs: Made[] = [{ name: 'faces', table: new Map() }, { name: 'cuts', table: new Map() }];
  private now: Made | null = null;
  private bound: Vao | null = null;

  forget() {
    for (const p of this.programs) p.table.clear();
    this.drawn.length = 0;
  }
  private tell(at: Where, values: ArrayLike<number>) {
    if (at.of !== this.now) return void this.lost++;
    at.of.table.set(at.name, Array.from(values, bitsOf));
  }
  private draw(count: number) {
    const p = this.now!;
    this.drawn.push({ program: p.name, piece: this.bound!.piece, count, told: [...p.table].map(([name, v]) => [name, [...v]]) });
  }

  // (Any numbers, each its own.)
  readonly TRIANGLES = 1;
  readonly TRIANGLE_STRIP = 2;
  readonly UNSIGNED_SHORT = 3;
  readonly BLEND = 4;
  readonly SRC_ALPHA = 5;
  readonly ONE_MINUS_SRC_ALPHA = 6;
  readonly ZERO = 7;
  readonly ONE = 8;
  useProgram = (p: Made) => void (this.now = p);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform2f = (at: Where, x: number, y: number) => this.tell(at, [x, y]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform4f = (at: Where, x: number, y: number, z: number, w: number) => this.tell(at, [x, y, z, w]);
  uniform1i = (at: Where, x: number) => this.tell(at, [x]);
  uniform3fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4x3fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  bindVertexArray = (v: Vao | null) => void (this.bound = v);
  drawElements = (_mode: number, count: number) => this.draw(count);
  /** (A strip of four corners a line: `count` is how many lines.) */
  drawArraysInstanced = (_mode: number, _first: number, _corners: number, lines: number) => this.draw(lines);
  enable = () => {};
  disable = () => {};
  blendFuncSeparate = () => {};
  depthMask = () => {};
}

/** Anything else asked of it is a fault: nothing is answered by chance. */
function strict<T extends object>(of: T, what: string): T {
  return new Proxy(of, {
    get(target, key, self) {
      if (typeof key === 'string' && !(key in target)) throw new Error(`${what} was asked for ${key}, which it has not`);
      return Reflect.get(target, key, self) as unknown;
    },
  });
}

/// Earth's; one whose point of origin every gate has; one with its own.
const GATES: readonly GateSymbols[] = [
  { address: 'bZEjKc', poo: 1 },
  { address: 'QRSTUV', poo: 7 },
  { address: 'abcdef', poo: OWN_ORIGIN },
];
const FOOTINGS: readonly (Footing | undefined)[] = [undefined, 'ramp', 'buried', 'sgc', 'floor'];
const CASES = 60;
/** The uniforms a program's sources name. */
const named = ([vs, fs]: Sources) => [...new Set([...`${vs}\n${fs}`.matchAll(/^\s*uniform\s+(?:highp\s+|mediump\s+|lowp\s+)?\w+\s+(\w+)/gm)].map((m) => m[1]!))];

export async function gateDrawn(out: Out): Promise<void> {
  const { GateWorld } = await import('../../../../web/src/tuner/camera/gateWorld.ts');
  // Its two programs' sources: the first two its making asks for; stopped there.
  const sources: Sources[] = [];
  try {
    new GateWorld({} as WebGL2RenderingContext, (s) => {
      if (sources.length === 2) throw new Error('enough');
      sources.push(s);
      return { p: {}, u: {} };
    }, {} as never);
  } catch (e) {
    if ((e as Error).message !== 'enough') throw e;
  }
  const card = new Card();
  const programs = Object.fromEntries(card.programs.map((p, i) => [p.name, { p, u: Object.fromEntries(named(sources[i]!).filter((n) => n !== 'u_waves').map((name) => [name, { of: p, name }])) }]));
  const piece = (name: string, m: Mesh) => ({ faces: { vao: { piece: name }, count: m.triangles.length }, lines: { vao: { piece: name }, count: m.count } });
  const [side, back] = [sideMesh(), backMesh()];
  const random = seededRandom(4202, 61);
  const pick = <T>(of: readonly T[]) => of[Math.floor(random() * of.length)]!;
  const v3 = (lo: number, hi: number): V3 => [lo + (hi - lo) * random(), lo + (hi - lo) * random(), lo + (hi - lo) * random()];
  const cases = out.lines('gateDrawnCases');
  const draws = out.lines('gateDrawn');
  const lamps = new Lamps();
  let beat = 5000;
  for (let k = 0; k < CASES; k++) {
    const gate = GATES[Math.floor((k * GATES.length) / CASES)]!;
    const { sector, ring } = gateMeshes(gate);
    const pieces = { sector: piece('sector', sector), ring: piece('ring', ring), side: piece('side', side), back: piece('back', back) };
    beat += pick([0, 16, 50, 200, 1000]);
    const now = {
      ring: 720 * random() - 360, lockTop: random() < 0.4 ? 0 : LOCK.top * random(), lockBottom: random() < 0.4 ? 0 : LOCK.bottom * random(),
      footing: pick(FOOTINGS), lit: Math.floor(9 * random()), lockLit: random() < 0.4,
    };
    const levels = [...lamps.step(litSectors(now.lit, now.lockLit), beat)];
    // The eye: before it, behind it, beside it (within half a metre of its plane), beyond where its lines are drawn, right at that edge.
    const where = k % 6;
    const far = where === 3 ? 90 + 400 * random() : where === 5 ? 89.5 + random() : 2 + 60 * random();
    const way = v3(-1, 1);
    const long = Math.hypot(...way);
    const eye: V3 = [(way[0] / long) * far, 2 + (way[1] / long) * far, where === 2 ? random() - 0.5 : where === 1 ? -Math.abs((way[2] / long) * far) - 0.5 : (way[2] / long) * far];
    const from = v3(-1, 1);
    const light = { from: from.map((c) => c / Math.hypot(...from)) as V3, direct: k % 7 === 3 ? ([0, 0, 0] as V3) : v3(0, 3), ambient: k % 11 === 5 ? ([0, 0, 0] as V3) : v3(0, 0.8), wash: { color: [0, 0, 0] as V3, amount: 0 } };
    const foot = { foot: v3(0, 1), footHigh: 2 * random() - 0.5, aged: v3(0, 1), moss: v3(0, 1) };
    const [px, w, h] = [300 + 2000 * random(), 640 + Math.floor(2000 * random()), 360 + Math.floor(1200 * random())];
    const iris = k % 10 === 0 ? 0 : k % 10 === 1 ? -60 : -60 * random();
    const see = Array.from({ length: 16 }, () => 2 * random() - 1);
    const world = Object.assign(Object.create(GateWorld.prototype) as object, { gl: strict(card, 'the card'), programs: strict(programs, 'its programs'), pieces, levels, now: strict(now, 'what the gate does now'), ...foot });
    card.forget();
    (GateWorld.prototype.draw as (...all: unknown[]) => void).call(strict(world, 'the gate'), see, eye, px, w, h, strict(light, 'the light'), false);
    if (card.drawn.length === 0) throw new Error(`drawing ${k} drew nothing`);
    cases({
      k, gate, beat, now: { ...now, footing: now.footing ?? null }, levels, eye, px, w, h, light: { from: light.from, direct: light.direct, ambient: light.ambient }, foot,
      counts: Object.fromEntries(Object.entries(pieces).map(([name, p]) => [name, [p.faces.count, p.lines.count]])),
      // (The pure rules by themselves.)
      slid: slidOf(now), iris, swung: swungOf(iris), on: [lightOn(light.from, 1), lightOn(light.from, -1)], draws: card.drawn.length,
    });
    card.drawn.forEach((d, n) => draws({ k, n, ...d }));
  }
  if (card.lost) throw new Error(`${card.lost} uniforms told to a program not in use`);
  const { texture, palette, front, back: behind } = textureNow();
  out.lines('gateDrawnStone')({ numbers: texture.numbers, palette, front, back: behind, glass: [lightingNow().glass, lightingNow().bloom], uniforms: Object.fromEntries(card.programs.map((p, i) => [p.name, named(sources[i]!)])) });
}
