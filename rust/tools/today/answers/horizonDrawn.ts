// What today's Play in 3D tells the graphics card as it draws its gate's event horizon: first into a square picture (web/src/lib/glHorizon.ts
// `HorizonRenderer.draw`: its phases' map when its size changes, its surface, the same again small for its light's meter, its foam as it opens and closes,
// and all of it laid blurred where it is smeared), then that picture on a sheet in the ring (web/src/tuner/camera/gateWorld.ts `GateWorld.disc`), with what
// `prepare` picks before (the picture's size, the sheet's `surface`) and `from` after (how see-through it is).
// `horizonDrawn.jsonl`: a line a drawing (a frame), what it was asked with and all it told, each uniform by its name as the card keeps it (the 32 bits of a
// float), each draw call with the card's state then; `horizonDrawnSets.jsonl`: the settings, the first the game's (the owner's saved ones over the code's
// own), the others each between its slider's ends by a seeded chance; `horizonDrawn/corners.f32`, `triangles.u16`: the sheet's mesh.
// How: neither is made whole. `GateWorld.prototype.prepare`, `from` and `disc` are called on a `GateWorld` made of nothing but what they read, its
// `horizon` a `HorizonRenderer` made the same way (`HorizonRenderer.prototype.draw` runs on it, with today's own `Blur` and `GlowMeter`; its light's meter is
// a stand-in that draws as today's does when it has a buffer free: always, here). The card (`Card`) draws nothing and writes down what it is told. A
// program's uniforms: every one its sources name. The frames of a run follow one another on the same two: the picture's clock, its fading in, its size and
// the uniforms a program was told before stay. The sheet's size is read from gateWorld.ts's text (it keeps `SHEET` to itself).
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { DhdLights } from '../../../../web/src/lib/dhd/glDhd.ts';
import * as H from '../../../../web/src/lib/eventHorizon.ts';
import { Lamps } from '../../../../web/src/lib/gate3d/look.ts';
import { BLUR_SOURCES, Blur } from '../../../../web/src/lib/glBlur.ts';
import { HORIZON_SOURCES, HorizonRenderer } from '../../../../web/src/lib/glHorizon.ts';
import type { Sources } from '../../../../web/src/lib/glProgram.ts';
import { skin } from '../../../../web/src/lib/glVortex.ts';
import { HORIZON_RADIUS } from '../../../../web/src/lib/gateShine.ts';
import { GlowMeter, publishFlash } from '../../../../web/src/lib/horizonGlow.ts';
import * as V from '../../../../web/src/lib/vortex.ts';
import type { Out } from './out.ts';

type V3 = [number, number, number];
type Made = { name: string; table: Map<string, number[]> };
type Where = { of: Made; name: string };
type Tex = { format: string | null; min: string | null };
type Fbo = { name: string | null; tex: Tex | null };
type Drawn = { program: string; target: string; size: number; cleared: boolean; blend: [string, string] | null; colour: boolean | 'kept'; depth: boolean; func: string; mode: string; count: number; told: [string, number[]][] };

/** The bits the card keeps of a number: a float's. */
const BITS = new Uint32Array(1);
const FLOAT = new Float32Array(BITS.buffer);
const bitsOf = (v: number) => ((FLOAT[0] = v), BITS[0]!);

/** A card that draws nothing: what the three ask of a WebGL2 context, no more. Its constants are their own names (`strict`). */
class Card {
  drawn: Drawn[] = [];
  /** Uniforms told to a place that is not the program's in use: none. */
  lost = 0;
  private now: Made | null = null;
  private fbo: Fbo | null = null;
  private tex: Tex | null = null;
  private wide = 0;
  private cleared = false;
  private blending = false;
  private blend: [string, string] = ['ONE', 'ZERO'];
  colour: boolean | 'kept' = 'kept';
  depth = true;
  func = 'LESS';

  taken(): Drawn[] {
    const all = this.drawn;
    this.drawn = [];
    return all;
  }
  private tell(at: Where | null | undefined, values: ArrayLike<number>) {
    // (A name its sources have not: the card has no place for it, and takes nothing.)
    if (!at) return;
    if (at.of !== this.now) return void this.lost++;
    at.of.table.set(at.name, Array.from(values, bitsOf));
  }
  private draw(mode: string, count: number) {
    const p = this.now!;
    const target = this.fbo ? (this.fbo.name ?? `${this.fbo.tex!.format}/${this.fbo.tex!.min}`) : 'none';
    this.drawn.push({ program: p.name, target, size: this.wide, cleared: this.cleared, blend: this.blending ? [...this.blend] : null, colour: this.colour, depth: this.depth, func: this.func, mode, count, told: [...p.table].map(([name, v]) => [name, [...v]]) });
    this.cleared = false;
  }

  isContextLost = () => false;
  useProgram = (p: Made) => void (this.now = p);
  uniform1f = (at: Where, x: number) => this.tell(at, [x]);
  uniform2f = (at: Where, x: number, y: number) => this.tell(at, [x, y]);
  uniform3f = (at: Where, x: number, y: number, z: number) => this.tell(at, [x, y, z]);
  uniform4f = (at: Where, x: number, y: number, z: number, w: number) => this.tell(at, [x, y, z, w]);
  uniform1i = (at: Where, x: number) => this.tell(at, [x]);
  uniform4fv = (at: Where, v: ArrayLike<number>) => this.tell(at, v);
  uniformMatrix4fv = (at: Where, _transpose: boolean, v: ArrayLike<number>) => this.tell(at, v);
  createTexture = (): Tex => ({ format: null, min: null });
  deleteTexture = () => {};
  activeTexture = () => {};
  bindTexture = (_at: string, tex: Tex | null) => void (this.tex = tex);
  texImage2D = (_at: string, _level: number, format: string) => void (this.tex!.format = format);
  texParameteri = (_at: string, what: string, to: string) => {
    if (what === 'TEXTURE_MIN_FILTER') this.tex!.min = to;
  };
  createFramebuffer = (): Fbo => ({ name: null, tex: null });
  deleteFramebuffer = () => {};
  bindFramebuffer = (_at: string, fbo: Fbo | null) => {
    this.fbo = fbo;
    this.cleared = false;
  };
  framebufferTexture2D = (_at: string, _to: string, _kind: string, tex: Tex) => void (this.fbo!.tex = tex);
  viewport = (_x: number, _y: number, w: number, h: number) => {
    if (w !== h) throw new Error('a picture that is not square');
    this.wide = w;
  };
  clearColor = (...c: number[]) => {
    if (c.some((v) => v !== 0)) throw new Error('cleared to a colour');
  };
  clear = (what: string) => {
    if (what !== 'COLOR_BUFFER_BIT') throw new Error(`cleared ${what}`);
    this.cleared = true;
  };
  enable = (what: string) => {
    if (what === 'BLEND') this.blending = true;
    else throw new Error(`${what} put on`);
  };
  disable = (what: string) => {
    if (what === 'BLEND') this.blending = false;
  };
  blendFunc = (from: string, to: string) => void (this.blend = [from, to]);
  colorMask = (r: boolean, g: boolean, b: boolean, a: boolean) => {
    if (r !== g || g !== b || b !== a) throw new Error('some colours only');
    this.colour = r;
  };
  depthMask = (on: boolean) => void (this.depth = on);
  depthFunc = (to: string) => void (this.func = to);
  getParameter = (what: string) => {
    if (what !== 'DEPTH_FUNC') throw new Error(`asked for ${what}`);
    return this.func;
  };
  createVertexArray = () => ({});
  bindVertexArray = () => {};
  drawArrays = (mode: string, _first: number, count: number) => this.draw(mode, count);
  drawElements = (mode: string, count: number) => this.draw(mode, count);
}

/** Anything else asked of it is a fault: nothing is answered by chance. A constant of the card's (all capitals) is its own name. */
function strict<T extends object>(of: T, what: string, constants = false): T {
  return new Proxy(of, {
    get(target, key, self) {
      if (typeof key === 'string' && !(key in target)) {
        if (constants && /^[A-Z][A-Z0-9_]+$/.test(key)) return key;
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
const HKEYS = Object.keys(H.HORIZON_DEFAULTS) as (keyof H.HorizonParams)[];
const VSLIDERS = new Map(Object.values(V.VORTEX_SLIDERS).flatMap((g) => [...g.looks, ...g.behaves]).map((s) => [s.key, s]));

type Frame = { kind: 'opening' | 'closing'; since: number; step?: number };
type Run = { /** Seen as big from this frame on: its picture's size stays. */ steady?: number; set: number; still: boolean; measure: boolean; sea: boolean; footing: 'ramp' | 'buried' | 'sgc' | 'floor' | undefined; iris: 'clear' | 'shut' | 'none'; frames: Frame[] };

export async function horizonDrawn(out: Out, top: string): Promise<void> {
  const { GateWorld } = await import('../../../../web/src/tuner/camera/gateWorld.ts');
  // Its fifth program's sources (the sheet's): the fifth its making asks for; stopped there.
  const sources: Sources[] = [];
  try {
    new GateWorld({} as WebGL2RenderingContext, (s) => {
      if (sources.length === 5) throw new Error('enough');
      sources.push(s);
      return { p: {}, u: {} };
    }, {} as never);
  } catch (e) {
    if ((e as Error).message !== 'enough') throw e;
  }
  const sheet = /const SHEET = \[(\d+), (\d+)\] as const;/.exec(readFileSync(join(top, 'web/src/tuner/camera/gateWorld.ts'), 'utf8'));
  const sizes = /const SIZES = \[([\d, ]+)\] as const;/.exec(readFileSync(join(top, 'web/src/tuner/camera/gateWorld.ts'), 'utf8'));
  if (!sheet || !sizes) throw new Error('gateWorld.ts no longer says how big its sheet and its pictures are');
  const mesh = skin([Number(sheet[1]), Number(sheet[2])]);
  out.raw('horizonDrawn/corners', mesh.corners);
  out.raw('horizonDrawn/triangles', mesh.triangles);

  const random = seededRandom(5210, 73);
  // The settings: the game's, then three by chance (each between its slider's ends; the surface's colours any).
  const sets = [{ h: { ...H.HORIZON_DEFAULTS }, v: { ...V.VORTEX_DEFAULTS } }];
  for (let n = 1; n <= 3; n++) {
    const [h, v] = [{ ...H.HORIZON_DEFAULTS }, { ...V.VORTEX_DEFAULTS }];
    for (const c of H.HORIZON_COLORS) h[c.key] = [random(), random(), random()];
    for (const s of H.HORIZON_SLIDERS) h[s.key] = s.min + (s.max - s.min) * random();
    for (const k of VKEYS) {
      const s = VSLIDERS.get(k);
      if (s) v[k] = s.min + (s.max - s.min) * random();
    }
    sets.push({ h, v });
  }
  const put = out.lines('horizonDrawnSets');
  sets.forEach(({ h, v }, n) => put({ n, hKeys: HKEYS, h: HKEYS.flatMap((k) => h[k]), vKeys: VKEYS, v: VKEYS.map((k) => v[k]) }));

  const W = V.WHEN;
  const S = V.SHUTS;
  const opening = (...at: number[]): Frame[] => at.map((since) => ({ kind: 'opening', since }));
  const closing = (...at: number[]): Frame[] => at.map((since) => ({ kind: 'closing', since }));
  const chance = (n: number, to: number) => Array.from({ length: n }, () => Math.round(to * random())).sort((a, b) => a - b);
  const runs: Run[] = [
    // An opening by the game's settings, every stage of it and between them (a frame 180 ms late among them: its clock goes on by 100 at the most).
    { set: 0, still: false, measure: true, sea: false, footing: undefined, iris: 'clear', frames: opening(-40, 0, 100, W.flecks, 300, W.sound, 600, W.flare, 1000, W.white, 1500, W.burst, 2000, W.full, 2600, W.back, 3000, W.flat + sets[0]!.v.waveStart, 3330, W.flat, 3700, 4500, W.clear - 1, W.clear, 6500, W.calm, 7200, 9000) },
    // Found open, under the sea, on its platform: it fades in, ripples on it; then it closes, to its end and past it.
    { set: 0, still: false, measure: true, sea: true, footing: 'ramp', iris: 'clear', frames: [...opening(20000, 20100, 20250, 20400, 21000, 22500), ...closing(0, S.pale, 500, 1000, S.white, S.tear, 2400, S.torn, 2800, S.gone - 1, S.gone)] },
    // Other settings (a whirlpool, a blur): an opening, a closing.
    { set: 1, still: false, measure: true, sea: false, footing: 'sgc', iris: 'clear', frames: [...opening(...[...chance(8, 7400), W.back - 30, W.back + 200, 3300, 3900, 4400].sort((a, b) => a - b), W.calm + 500), ...closing(...chance(5, S.gone - 1))] },
    // Others, an iris in the way, then no vortex known.
    { set: 2, still: false, measure: true, sea: true, footing: 'buried', iris: 'shut', frames: [...opening(...chance(7, 7400)), ...closing(...chance(3, S.gone - 1))] },
    { set: 2, still: false, measure: true, sea: false, footing: 'floor', iris: 'none', frames: opening(...chance(4, 7400)) },
    // For one who asked for less motion: it fades in and stands still (nothing is drawn then), and fades out.
    { steady: 3, set: 3, still: true, measure: true, sea: false, footing: undefined, iris: 'clear', frames: [...opening(1200, 1400, 1700, 3000, W.calm, 7300, 7600, 9000), ...closing(100, 2500, 2700, 2900)] },
    // One whose light is not measured.
    { set: 1, still: false, measure: false, sea: false, footing: 'ramp', iris: 'clear', frames: [...opening(3600, 8000, 8016), ...closing(1200)] },
  ];

  const card = new Card();
  const gl = strict(card, 'the card', true);
  const cases = out.lines('horizonDrawn');
  let k = 0;
  for (const [r, run] of runs.entries()) {
    const { h, v } = sets[run.set]!;
    const made = { surface: program('surface', HORIZON_SOURCES.surface), phase: program('phase', HORIZON_SOURCES.phase), foam: program('foam', HORIZON_SOURCES.foam), blur: program('blur', BLUR_SOURCES), disc: program('disc', sources[4]!) };
    // The picture (today's `DiscPicture`): bound, its size the card's view.
    const fbo: Fbo = { name: 'picture', tex: null };
    const picture = {
      gl, px: 0, tex: {}, shrunk: 0,
      place(w: number) { this.px = w; },
      bind() { gl.bindFramebuffer('FRAMEBUFFER' as never, fbo as never); gl.viewport(0, 0, this.px, this.px); },
      shrink() { this.shrunk++; },
    };
    // Its light's meter: a small copy drawn, as today's `lightMeter` does when a buffer of its three is free.
    const meterFbo: Fbo = { name: 'meter', tex: null };
    const meter = {
      collect() {},
      sample(draw: () => void) {
        gl.bindFramebuffer('FRAMEBUFFER' as never, meterFbo as never);
        gl.viewport(0, 0, 48, 48);
        gl.clearColor(0, 0, 0, 0);
        gl.clear('COLOR_BUFFER_BIT' as never);
        draw();
      },
    };
    const blur = Object.assign(Object.create(Blur.prototype) as object, { gl, ref: { get: () => ({ program: made.blur.made, u: made.blur.u }) }, empty: null, made: null });
    const clock = 1000 * random();
    let gone = 0;
    const horizon = Object.assign(Object.create(HorizonRenderer.prototype) as object, {
      gl, surface: picture, refs: {}, programs: Object.fromEntries((['surface', 'phase', 'foam'] as const).map((n) => [n, { program: made[n].made, u: made[n].u }])), vao: {}, phaseMap: null, px: 0,
      meter: run.measure ? meter : null, blur, measured: false, glow: new GlowMeter(), measuredAt: -Infinity, alpha: 0, drawnAt: -Infinity, clock, calm: 1, shown: null, still: run.still, done: false, quiet: true,
      dispose() { gone++; },
    }) as { calm: number; time: number; alpha: number; done: boolean };
    const world = Object.assign(Object.create(GateWorld.prototype) as object, {
      gl, programs: { disc: { p: made.disc.made, u: made.disc.u } }, lamps: new Lamps(), levels: [], keys: new DhdLights(), warm: null, warmed: 240, horizon, picture, size: 0,
      surface: null, plume: { free() {} }, own: null, lit: null, waves: { now: () => null }, quad: {}, now: null, sheet: { vao: {}, count: mesh.triangles.length }, clear: 0, eye: [0, 0, 0],
    }) as { size: number; surface: Record<string, unknown>; clear: number; centre: number; horizon: unknown };
    const at = 1765000000000 + Math.floor(1e9 * random());
    let beat = 40000 + 1000 * random();
    let [was, since0] = [run.frames[0]!.kind, run.frames[0]!.since];
    let begun = at;
    const ripples: H.Wave[] = [];
    for (const [f, frame] of run.frames.entries()) {
      // The beat goes on with the server's time, but for one frame of the first run, 180 ms late; a closing begins where the opening was left.
      if (frame.kind !== was) [was, begun, since0] = [frame.kind, begun + since0 + 16, frame.since - 16];
      const late = r === 0 && f === 9 ? 180 : 0;
      beat += frame.since - since0 + late;
      since0 = frame.since;
      const ms = begun + frame.since;
      // What touched it: some frames, a step or a click, strong or not; they stay (the old ones are let go by the rules).
      if (frame.kind === 'opening' && frame.since > W.flat && random() < 0.7) for (let n = 1 + Math.floor(3 * random()); n > 0; n--) ripples.push({ x: 1.6 * random() - 0.8, y: 1.6 * random() - 0.8, at: beat - Math.floor(2500 * random()), ...(random() < 0.5 ? { strong: 0.2 + 2 * random() } : {}) });
      const across = run.steady !== undefined && f >= run.steady ? 200 : k % 9 === 8 ? 0 : k % 7 === 3 ? 700 + 400 * random() : 40 + [60, 160, 420, 90, 260][k % 5]! * (0.6 + random());
      const flash = k % 6 === 2 ? { brightness: random(), side: 2 * random() - 1 } : { brightness: 0, side: 0 };
      publishFlash(flash);
      const now = {
        ring: 0, lockTop: 0, lockBottom: 0, footing: run.footing, sea: run.sea, ms, horizon: h, look: v, lit: 7, lockLit: true, passage: { kind: frame.kind, at: begun },
        vortex: run.iris === 'none' ? null : { at: frame.kind === 'opening' ? begun : begun - 9000, clear: run.iris === 'clear' }, ripples: [...ripples], dhd: { keys: [], dome: 'lit' }, exposure: 1,
      };
      card.taken();
      card.colour = 'kept';
      const before = world.size;
      (GateWorld.prototype.prepare as (...all: unknown[]) => void).call(world, now, beat, across);
      const pictured = card.taken();
      const shown = gone === 0;
      if (!shown) world.horizon = null;
      // The eye: before it, behind it, far behind, right at it.
      const where = k % 4;
      const far = where === 3 ? 0.5 * random() : where === 2 ? 30 + 300 * random() : 2 + 20 * random();
      const way: V3 = [2 * random() - 1, 2 * random() - 1, 2 * random() - 1];
      const long = Math.hypot(...way);
      const eye: V3 = [(way[0] / long) * far, world.centre + (way[1] / long) * far, (where === 0 ? 1 : where === 3 ? Math.sign(way[2]) : -1) * Math.abs((way[2] / long) * far)];
      (GateWorld.prototype.from as (...all: unknown[]) => void).call(world, eye);
      const see = Array.from({ length: 16 }, () => 2 * random() - 1);
      // The sheet, each way it is drawn: over what is behind it, its place alone (before the kawoosh), its light alone (for the bloom).
      const discs = ([[1, false], [1, true], [0.3, false]] as const).map(([gain, depth]) => {
        card.colour = 'kept';
        (GateWorld.prototype.disc as (...all: unknown[]) => void).call(world, see, gain, depth);
        if (!card.depth || card.func !== 'LESS') throw new Error('the card was not left as it was found');
        return { gain, depth, draws: card.taken() };
      });
      const s = world.surface as { bent: number[]; swell: number[]; backwash: number; waves: Float32Array; ripple: number[]; whirl: number[]; whirled: number[]; calm: number[] } | null;
      cases({
        k, run: r, first: f === 0, set: run.set, still: run.still, measure: run.measure, sea: run.sea, footing: run.footing ?? null, clock,
        now: { ms, kind: frame.kind, at: begun, vortex: now.vortex && [now.vortex.at, now.vortex.clear], ripples: now.ripples.map((w) => [w.x, w.y, w.at, w.strong ?? null]) },
        beat, across, flash: [flash.brightness, flash.side], eye, radius: HORIZON_RADIUS,
        shown, before, size: world.size, pictured,
        kept: shown ? { calm: horizon.calm, time: horizon.time, alpha: horizon.alpha, done: horizon.done } : null,
        surface: shown && s ? { bent: s.bent, swell: s.swell, backwash: s.backwash, waves: Array.from(s.waves, bitsOf), ripple: s.ripple, whirl: s.whirl, whirled: s.whirled, calm: s.calm } : null,
        centre: world.centre, clear: world.clear, discs,
      });
      k++;
      if (!shown) break;
    }
  }
  if (card.lost) throw new Error(`${card.lost} uniforms told to a program not in use`);
  const first = { surface: program('surface', HORIZON_SOURCES.surface), phase: program('phase', HORIZON_SOURCES.phase), foam: program('foam', HORIZON_SOURCES.foam), blur: program('blur', BLUR_SOURCES), disc: program('disc', sources[4]!) };
  out.lines('horizonDrawnFacts')({
    sheet: [Number(sheet[1]), Number(sheet[2])], corners: mesh.corners.length, triangles: mesh.triangles.length, sizes: sizes[1]!.split(',').map(Number), radius: HORIZON_RADIUS,
    uniforms: Object.fromEntries(Object.entries(first).map(([name, p]) => [name, p.names])), when: Object.values(W), shuts: Object.values(S),
  });
}
