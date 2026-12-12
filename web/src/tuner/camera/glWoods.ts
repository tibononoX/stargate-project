// The woods round the eye (docs/land-up-close-plan/12-the-trees.md): their trees, every one, worked out by the graphics card a
// block at a time (treePlacesGlsl.ts; treePlaces.ts tells the rule), read back a beat or two later without waiting for it, and kept: on the card for what is
// drawn, here for what asks where they are (the near trees' models, the shadows, the trunks one bumps into, what lies round them). A block is made once the
// map's finest levels under it are there (or as fine as they will be so far off: made again once finer ones come), the nearest first.
import { facePoint, aside, LEVELS, onMap, type V3 } from './globeMap.ts';
import { planetMade, RADIUS, UP, wayTo } from './globe.ts';
import { FINE_AT_GATE, points } from './land.ts';
import { lookCells, LOOK_COUNT, lookPoint } from './look.ts';
import { cellsOf, LATTICES, pointOf, SHAPE } from './relief.ts';
import { Skyline } from './skyline.ts';
import { exactOf } from './terrain.ts';
import { MAKER_VS } from './terrainGlsl.ts';
import { acrossOf, alongOf, BLOCK, BLOCKS, CELL, CLIMB, latticeOf, chartFit, footOf, gateClear, gathered, onChart, PATCH, patchCorner, PATCHES, RAW, ROUND, TILE, tileFrame, TILES, treesIn, wayOfCell, WORDS, type Trees } from './treePlaces.ts';
import { GROWN_FS, GROWN_SIDE, READ_AT, STANDS_FS } from './treePlacesGlsl.ts';

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
/** A block of the planet's lattice (treePlaces.ts): its face, its place among its face's blocks. */
export type BlockAt = { face: number; i: number; j: number };
const keyOf = (b: BlockAt) => `${b.face},${b.i},${b.j}`;
/**
 * A block kept: its trees; where it lies on the chart as it is now (chartFit), each of its patches' middles there; each tile's ball and its own (x, y, z, how
 * far round it its trees reach, m); how far its patches reach round their middles; how near its tiles' middles their sides come, how high over its lowest foot each
 * tile hides what is behind it (`solidOf`); its buffer; since when it is there (ms); whether the map's finest levels
 * were all there when it was made, else the version of the map's levels then.
 */
export type Block = BlockAt & { key: string; trees: Trees; many: number; fit: Float32Array; middles: Float32Array; balls: Float32Array; ball: readonly [number, number, number, number]; patch: number; half: number; solid: Float32Array; buffer: WebGLBuffer; since: number; coarse: number | null };
/** A tile's patches. */
const EACH = PATCHES / TILES;
/** What draws some of a block's trees: from which one, how many; how near the eye they come, how far from it they go, m. */
export type Run = { block: Block; first: number; count: number; from: number; to: number };

/** How far a place falls away under the level as the planet rounds, m, so far off. */
const fallen = (off: number) => (off * off) / (2 * RADIUS);
/**
 * How high over its lowest foot each tile of a block hides what is behind it, m: `wood` where it is a thick wood all over, its ground alone where trees stand all
 * over it (so many a patch, 108 in a full wood: its lowest foot is near its lowest ground), nothing else (-1).
 */
const SOLID = { wood: 8, thick: 70, some: 6 } as const;
function solidOf(trees: Trees): Float32Array {
  return Float32Array.from({ length: TILES }, (_, t) => {
    let least = Infinity;
    for (let k = t * EACH; k < (t + 1) * EACH; k++) least = Math.min(least, trees.ends[k + 1]! - trees.ends[k]!);
    return least >= SOLID.thick ? SOLID.wood : least >= SOLID.some ? 0 : -1;
  });
}
/** How much higher or lower than it is the land may be drawn, a metre from the eye: a crest between its points (one every hundredth of the way, or so). */
const LOOSE = 0.006;
/** Tiles nearer than this, m, hide what is behind them wherever the eye looks. */
const HIDES = 1500;
/** The tallest tree, m, over its foot (trees/make.ts's, at their biggest), and the widest crown round it. */
const TALL = 16;
const WIDE = 9;
/** Tiles farther than this, m, are drawn together where they lie side by side: past their impostors (forest.ts DOTS). */
const TOGETHER = 1200;
/** Trees farther than this from the eye throw no shadow there is a map of, m (glTrial.ts FAR_REACH and more). */
const SHADED = 700;
/** A block new or made again comes over so long, ms. */
export const COMES = 600;
/** How many blocks may be on their way back at once; how many are kept past those wanted; how many are looked at a beat to find one to ask for. */
const WAYS = 3;
const SPARE = 24;
const LOOKED = 12;

export class Woods {
  private readonly blocks = new Map<string, Block>();
  private wanted: (BlockAt & { key: string; near: number })[] = [];
  private from: { x: number; z: number; reach: number; chart: number } | null = null;
  private readonly going: { block: BlockAt & { key: string }; coarse: number | null; buffer: WebGLBuffer; fence: WebGLSync }[] = [];
  private readonly spare: WebGLBuffer[] = [];
  /** Each block waiting, the places its land is read round it (`readyAt`), kept while it waits. */
  private readonly footprints = new Map<string, V3[]>();
  private readonly grows: Made;
  private readonly stands: Made;
  private grown: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private stood: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private readonly empty: WebGLVertexArrayObject;
  private readonly raw = new Uint32Array(BLOCK * BLOCK * RAW);
  private readonly cells = { look: new Int32Array(3 * LOOK_COUNT), lookIn: new Float32Array(3 * LOOK_COUNT), own: new Int32Array(3 * LATTICES.length), ownIn: new Float32Array(3 * LATTICES.length) };
  /** Goes up as the chart moves; as the trees near enough to throw a shadow round the eye change. */
  private chart = 0;
  changedNear = 0;
  /** This beat's figures (the debug view's): blocks held, their trees, those still to come, how many tiles are in view and, of those, hidden, what the last made took the processor, ms. */
  counts = { blocks: 0, trees: 0, waiting: 0, inView: 0, hidden: 0, ms: 0 };
  /** This beat's tiles round the eye (`look`), those seen among them, what hides what. */
  private readonly tiles: { block: Block; t: number; off: number; r: number; dx: number; dz: number; over: number; shown: boolean }[] = [];
  private readonly seen: (typeof this.tiles)[number][] = [];
  private readonly skyline = new Skyline();

  /** The one made last (compareTrees). */
  static last: Woods | null = null;
  constructor(private readonly gl: WebGL2RenderingContext, compile: (vs: string, fs: string) => Made) {
    Woods.last = this;
    this.grows = compile(MAKER_VS, GROWN_FS);
    this.stands = compile(MAKER_VS, STANDS_FS);
    this.empty = gl.createVertexArray()!;
  }

  private target(side: number) {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32UI, side, side);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.bindTexture(gl.TEXTURE_2D, null);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { tex, fbo };
  }

  /**
   * This beat: what has come back from the card kept, the next block asked for, the nearest first, as far as `reach` (m) round (x, z); what is far behind let
   * go. `setLand`: gives a program the planet's map (glSky360.ts).
   */
  prepare(x: number, z: number, reach: number, now: number, setLand: (made: Made) => void) {
    const planet = planetMade();
    if (!planet || !this.grows.p || !this.stands.p) return;
    this.collect(now);
    const from = this.from;
    if (!from || from.chart !== this.chart || from.reach !== reach || Math.hypot(x - from.x, z - from.z) > Math.min(60, 0.03 * reach)) {
      this.from = { x, z, reach, chart: this.chart };
      this.wanted = blocksRound(x, z, reach);
    }
    const version = planet.lod.version;
    let waiting = 0;
    let looked = 0;
    let asked = false;
    for (const w of this.wanted) {
      const held = this.blocks.get(w.key);
      if (held && (held.coarse === null || held.coarse === version)) continue;
      waiting++;
      if (asked || looked >= LOOKED || this.going.length >= WAYS || this.going.some((g) => g.block.key === w.key)) continue;
      looked++;
      const ready = this.readyAt(w);
      if (!ready) continue;
      // (Finer tiles came elsewhere alone: what it was made of is as it was.)
      if (held && ready === 'coarse') {
        held.coarse = version;
        waiting--;
        continue;
      }
      const t = performance.now();
      this.ask(w, ready === 'whole' ? null : version, setLand);
      this.counts.ms = performance.now() - t;
      asked = true;
    }
    this.counts.waiting = waiting;
    if (this.blocks.size > this.wanted.length + SPARE) {
      const keep = new Set(this.wanted.map((w) => w.key));
      for (const [key, b] of this.blocks)
        if (!keep.has(key)) {
          this.gl.deleteBuffer(b.buffer);
          this.blocks.delete(key);
        }
    }
    this.counts.blocks = this.blocks.size;
  }
  /** Whether all the trees within `reach` of a place are there: its blocks asked for and come. */
  thereRound(x: number, z: number, reach: number): boolean {
    const turn = planetMade()?.turn;
    return !turn || [[0, 0], [-1, -1], [1, -1], [-1, 1], [1, 1]].every(([a, c]) => this.blocks.has(keyOf(blockAt(onMap(turn, wayTo(x + a! * reach, z + c! * reach))))));
  }

  /** The map's numbers under a block: all at their finest, or as fine as they will be there for now; else not yet. */
  private readyAt(b: BlockAt & { key: string }): 'whole' | 'coarse' | null {
    const { lod, map } = planetMade()!;
    if (!lod.levels) return 'whole';
    let ways = this.footprints.get(b.key);
    if (!ways) {
      // (As far round it as its land is read: relief.ts ringOf, in cells at their narrowest.)
      const round = SHAPE.ring / (0.69 * CELL);
      const at = (i: number, k: number) => (alongOf(i * BLOCK - round + (k / 4) * (BLOCK + 2 * round)) + 1) / 2;
      ways = [];
      for (let a = 0; a <= 4; a++)
        for (let c = 0; c <= 4; c++) {
          const q = facePoint(b.face, at(b.i, a), at(b.j, c));
          const n = Math.hypot(...q);
          ways.push(aside([q[0] / n, q[1] / n, q[2] / n], map.radiusKm));
        }
      if (this.footprints.size > 400) this.footprints.clear();
      this.footprints.set(b.key, ways);
    }
    if (lod.holdsAll(LEVELS, ways)) return 'whole';
    return ways.every((q) => lod.ready(q)) ? 'coarse' : null;
  }
  /** What the card's numbers come back in: one not in use, or a new one. */
  private back(): WebGLBuffer {
    const gl = this.gl;
    const had = this.spare.pop();
    const buffer = had ?? gl.createBuffer()!;
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, buffer);
    if (!had) gl.bufferData(gl.PIXEL_PACK_BUFFER, this.raw.byteLength, gl.STREAM_READ);
    return buffer;
  }

  /** A block worked out by the card, its numbers on their way back. */
  private ask(b: BlockAt & { key: string }, coarse: number | null, setLand: (made: Made) => void) {
    const gl = this.gl;
    const { lod, map } = planetMade()!;
    const was = { fbo: gl.getParameter(gl.FRAMEBUFFER_BINDING) as WebGLFramebuffer | null, view: gl.getParameter(gl.VIEWPORT) as Int32Array, depth: gl.isEnabled(gl.DEPTH_TEST), blend: gl.isEnabled(gl.BLEND), cull: gl.isEnabled(gl.CULL_FACE) };
    for (const cap of [gl.DEPTH_TEST, gl.BLEND, gl.CULL_FACE]) gl.disable(cap);
    gl.bindVertexArray(this.empty);
    gl.activeTexture(gl.TEXTURE0);
    this.grown ??= this.target(GROWN_SIDE);
    this.stood ??= this.target(BLOCK);
    const each = (f: (ti: number, tj: number, a: number, c: number) => void) => {
      for (let c = 0; c < BLOCK / TILE; c++) for (let a = 0; a < BLOCK / TILE; a++) f((b.i * BLOCK) / TILE + a, (b.j * BLOCK) / TILE + c, a, c);
    };
    gl.useProgram(this.grows.p);
    setLand(this.grows);
    const g = this.grows.u;
    gl.uniform1i(g.u_face!, b.face);
    gl.uniform2i(g.u_first!, b.i * BLOCK - ROUND, b.j * BLOCK - ROUND);
    gl.uniform1f(g.u_fine!, FINE_AT_GATE);
    gl.uniform1i(g.u_level!, lod.levels ? LEVELS : 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.grown.fbo);
    const last = BLOCK / TILE - 1;
    const metrics: (readonly [number, number, number])[] = [];
    each((ti, tj, a, c) => {
      const f = tileFrame(b.face, ti, tj);
      metrics.push(f.metric);
      // (Its border round the block with the tiles along it.)
      const [x0, y0] = [a ? ROUND + a * TILE : 0, c ? ROUND + c * TILE : 0];
      gl.viewport(x0, y0, TILE + (a ? 0 : ROUND) + (a === last ? ROUND : 0), TILE + (c ? 0 : ROUND) + (c === last ? ROUND : 0));
      gl.uniform2i(g.u_tile!, (ti + 0.5) * TILE, (tj + 0.5) * TILE);
      gl.uniform3f(g.u_middle!, ...f.middle);
      gl.uniform3f(g.u_a!, ...f.a);
      gl.uniform3f(g.u_b!, ...f.b);
      gl.uniform2f(g.u_at!, ...f.at);
      // (Its noises' cells at its middle, worked out in doubles: look.ts, relief.ts.)
      const n = Math.hypot(...f.middle);
      const d: V3 = [f.middle[0] / n, f.middle[1] / n, f.middle[2] / n];
      const kept = this.cells;
      lookCells(lookPoint(d, points.radius), kept.look, kept.lookIn);
      cellsOf(pointOf(d, points.radius), kept.own, kept.ownIn);
      gl.uniform3iv(g.u_lookCell!, kept.look);
      gl.uniform3fv(g.u_lookIn!, kept.lookIn);
      gl.uniform3iv(g.u_cell!, kept.own);
      gl.uniform3fv(g.u_in!, kept.ownIn);
      const [mi, mj] = [(ti + 0.5) * TILE, (tj + 0.5) * TILE];
      const exact = lod.levels ? exactOf([-1, 0, 1].flatMap((v) => [-1, 0, 1].map((u) => wayOfCell(b.face, mi + u * READ_AT, mj + v * READ_AT))), map.radiusKm) : null;
      gl.uniform1i(g.u_exact!, exact ? 1 : 0);
      if (exact) {
        gl.uniform3i(g.u_base!, exact.face, ...exact.base);
        gl.uniform2fv(g.u_local!, exact.local);
      }
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    });
    gl.useProgram(this.stands.p);
    const s = this.stands.u;
    gl.uniform1i(s.u_face!, b.face);
    gl.uniform2i(s.u_first!, b.i * BLOCK - ROUND, b.j * BLOCK - ROUND);
    gl.uniform1i(s.u_grown!, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.stood.fbo);
    const bound = gl.getParameter(gl.TEXTURE_BINDING_2D) as WebGLTexture | null;
    gl.bindTexture(gl.TEXTURE_2D, this.grown.tex);
    each((_, __, a, c) => {
      gl.viewport(a * TILE, c * TILE, TILE, TILE);
      gl.uniform3f(s.u_metric!, ...metrics[c * (last + 1) + a]!);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    });
    gl.bindTexture(gl.TEXTURE_2D, bound);
    const buffer = this.back();
    gl.readPixels(0, 0, BLOCK, BLOCK, gl.RGBA_INTEGER, gl.UNSIGNED_INT, 0);
    gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
    const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (fence) this.going.push({ block: { face: b.face, i: b.i, j: b.j, key: b.key }, coarse, buffer, fence });
    else this.spare.push(buffer);
    gl.bindVertexArray(null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, was.fbo);
    gl.viewport(was.view[0]!, was.view[1]!, was.view[2]!, was.view[3]!);
    if (was.depth) gl.enable(gl.DEPTH_TEST);
    if (was.blend) gl.enable(gl.BLEND);
    if (was.cull) gl.enable(gl.CULL_FACE);
  }

  /** The first block that has come back, if one has: its trees kept, what stood for it before let go. */
  private collect(now: number) {
    const gl = this.gl;
    const g = this.going[0];
    if (!g) return;
    const done = gl.clientWaitSync(g.fence, 0, 0);
    if (done === gl.TIMEOUT_EXPIRED) return;
    this.going.shift();
    gl.deleteSync(g.fence);
    if (done !== gl.WAIT_FAILED) {
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, g.buffer);
      gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, this.raw);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      this.keep(g.block, gathered(this.raw, atGate(g.block)), g.coarse, now);
    }
    this.spare.push(g.buffer);
  }
  private keep(b: BlockAt & { key: string }, trees: Trees, coarse: number | null, now: number) {
    const gl = this.gl;
    const old = this.blocks.get(b.key);
    const buffer = old?.buffer ?? gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, trees.words, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    const block = { ...b, trees, many: trees.words.length / WORDS, fit: new Float32Array(12), middles: new Float32Array(2 * PATCHES), balls: new Float32Array(4 * TILES), ball: [0, 0, 0, 0] as const, patch: 0, half: 0, solid: solidOf(trees), buffer, since: old ? old.since : now, coarse };
    this.place(block);
    this.blocks.set(b.key, block);
    if (this.from && Math.hypot(block.ball[0] - this.from.x, block.ball[2] - this.from.z) - block.ball[3] < SHADED) this.changedNear++;
    this.counts.trees = [...this.blocks.values()].reduce((n, b) => n + b.many, 0);
  }
  /** Where a block lies on the chart as it is now. */
  private place(b: Block) {
    chartFit(b.face, b.i, b.j, b.fit);
    const p = { x: 0, z: 0 };
    for (let k = 0; k < PATCHES; k++) {
      const [ci, cj] = patchCorner(k);
      onChart(b.fit, ((ci + PATCH / 2) / BLOCK) * 2 - 1, ((cj + PATCH / 2) / BLOCK) * 2 - 1, p);
      b.middles.set([p.x, p.z], 2 * k);
    }
    /** How far a square's corners are from its middle, so big a share of the block's half side. */
    const corner = (share: number) => share * Math.max(Math.hypot(b.fit[2]! + b.fit[4]!, b.fit[3]! + b.fit[5]!), Math.hypot(b.fit[2]! - b.fit[4]!, b.fit[3]! - b.fit[5]!)) + 1;
    const n = BLOCK / TILE;
    for (let t = 0; t < TILES; t++) {
      const [low, high] = [b.trees.tiles[2 * t]!, b.trees.tiles[2 * t + 1]!];
      onChart(b.fit, (((t % n) + 0.5) / n) * 2 - 1, ((Math.floor(t / n) + 0.5) / n) * 2 - 1, p);
      if (low <= high) b.balls.set([p.x, (low + high + TALL) / 2, p.z, Math.hypot(corner(1 / n), (high - low + TALL) / 2) + WIDE], 4 * t);
      else b.balls.set([p.x, 0, p.z, -1], 4 * t);
    }
    const { low, range } = b.trees;
    b.ball = [b.fit[0]!, low + (range + TALL) / 2, b.fit[1]!, Math.hypot(corner(1), (range + TALL) / 2) + WIDE];
    b.patch = corner(PATCH / BLOCK);
    const [sx, sz, tx, tz] = [b.fit[2]!, b.fit[3]!, b.fit[4]!, b.fit[5]!];
    b.half = Math.abs(sx * tz - sz * tx) / Math.max(Math.hypot(sx, sz), Math.hypot(tx, tz)) / n;
  }
  /** The chart moved (globe.ts recentre): what it holds is keyed by the planet; only where it lies on the chart changes. */
  moved() {
    this.chart++;
    this.changedNear++;
    for (const b of this.blocks.values()) this.place(b);
  }

  /**
   * This beat: which of their tiles the eye sees, the nearest first (`isSeen`: a ball in the view), but those wholly behind nearer hills and woods (skyline.ts).
   * Their balls fall away with the planet's round, as their trees do (treePlacesGlsl.ts treeAt).
   */
  look(eye: { x: number; y: number; z: number }, isSeen: (x: number, y: number, z: number, r: number) => boolean) {
    const { tiles, seen, skyline } = this;
    let n = 0;
    for (const b of this.blocks.values()) {
      if (!b.many) continue;
      const far = Math.hypot(b.ball[0] - eye.x, b.ball[2] - eye.z);
      if (far - b.ball[3] > HIDES && !isSeen(b.ball[0], b.ball[1] - fallen(far), b.ball[2], b.ball[3])) continue;
      for (let t = 0; t < TILES; t++) {
        const [x, y, z, r] = [b.balls[4 * t]!, b.balls[4 * t + 1]!, b.balls[4 * t + 2]!, b.balls[4 * t + 3]!];
        if (r < 0) continue;
        const [dx, dz] = [x - eye.x, z - eye.z];
        const along = Math.hypot(dx, dz);
        const fall = fallen(along);
        const shown = isSeen(x, y - fall, z, r);
        // (Those near but out of the view, under its edge, hide what is behind them too.)
        if (!shown && along > HIDES) continue;
        const s = (tiles[n++] ??= { block: b, t: 0, off: 0, r: 0, dx: 0, dz: 0, over: 0, shown: false });
        s.block = b;
        s.t = t;
        s.off = Math.hypot(dx, y - fall - eye.y, dz);
        s.r = r;
        s.dx = dx;
        s.dz = dz;
        s.over = -fall - eye.y;
        s.shown = shown;
      }
    }
    tiles.length = n;
    tiles.sort((a, b) => a.off - b.off);
    skyline.clear();
    seen.length = 0;
    let inView = 0;
    for (const s of tiles) {
      const { block: b, t } = s;
      if (s.shown) inView++;
      // (The land drawn far off is not as high nor as low as it is: drawnLand.ts.)
      const loose = LOOSE * s.off;
      if (s.shown && !skyline.hides(s.dx, s.dz, s.r, b.trees.tiles[2 * t + 1]! + TALL + s.over + loose)) seen.push(s);
      if (b.solid[t]! >= 0) skyline.stands(s.dx, s.dz, b.half, b.trees.tiles[2 * t]! + b.solid[t]! + s.over - loose);
    }
    this.counts.inView = inView;
    this.counts.hidden = inView - seen.length;
  }
  /** What is drawn of those seen (`look`) from `beyond` to `within` m of the eye, the nearest first: far off, where their order hardly matters, those side by side in a block together. */
  inView(within: number, beyond: number): Run[] {
    const out: Run[] = [];
    const last = new Map<Block, Run>();
    for (const { block, t, off, r } of this.seen) {
      if (off - r >= within || off + r <= beyond) continue;
      const [first, end] = [block.trees.ends[t * EACH]!, block.trees.ends[(t + 1) * EACH]!];
      if (end === first) continue;
      const was = off > TOGETHER ? last.get(block) : undefined;
      if (was && was.first + was.count === first) Object.assign(was, { count: end - was.first, from: Math.min(was.from, off - r), to: Math.max(was.to, off + r) });
      else if (was && end === was.first) Object.assign(was, { first, count: was.count + end - first, from: Math.min(was.from, off - r), to: Math.max(was.to, off + r) });
      else {
        const run = { block, first, count: end - first, from: off - r, to: off + r };
        out.push(run);
        if (off > TOGETHER) last.set(block, run);
      }
    }
    return out;
  }
  /** Their patches whose ball is in (`isIn`: a shadow's map's), side by side together. */
  patches(isIn: (x: number, y: number, z: number, r: number) => boolean): Run[] {
    const out: Run[] = [];
    for (const b of this.blocks.values()) {
      if (!b.many || !isIn(...b.ball)) continue;
      for (let t = 0; t < TILES; t++) {
        const [x, y, z, r] = [b.balls[4 * t]!, b.balls[4 * t + 1]!, b.balls[4 * t + 2]!, b.balls[4 * t + 3]!];
        if (r < 0 || !isIn(x, y, z, r)) continue;
        for (let k = t * EACH; k < (t + 1) * EACH; k++) {
          const [first, end] = [b.trees.ends[k]!, b.trees.ends[k + 1]!];
          if (end === first || !isIn(b.middles[2 * k]!, y, b.middles[2 * k + 1]!, Math.hypot(b.patch, (b.trees.tiles[2 * t + 1]! - b.trees.tiles[2 * t]! + TALL) / 2) + WIDE)) continue;
          const was = out[out.length - 1];
          if (was && was.block === b && was.first + was.count === first) was.count = end - was.first;
          else out.push({ block: b, first, count: end - first, from: 0, to: Infinity });
        }
      }
    }
    return out;
  }
  /** Each tree within `reach` (m, along the chart) of a place: where its foot is, its numbers. */
  near(x: number, z: number, reach: number, visit: (x: number, y: number, z: number, place: number, kept: number, block: Block, lies: number) => void) {
    const p = { x: 0, z: 0 };
    for (const b of this.blocks.values()) {
      if (Math.hypot(b.ball[0] - x, b.ball[2] - z) - b.ball[3] > reach) continue;
      for (let k = 0; k < PATCHES; k++) {
        const [first, end] = [b.trees.ends[k]!, b.trees.ends[k + 1]!];
        if (first === end || Math.hypot(b.middles[2 * k]! - x, b.middles[2 * k + 1]! - z) - b.patch > reach) continue;
        for (let i = first; i < end; i++) {
          const word = b.trees.words[WORDS * i]!;
          onChart(b.fit, ...acrossOf(word), p);
          if (Math.hypot(p.x - x, p.z - z) > reach) continue;
          const kept = b.trees.words[WORDS * i + 1]!;
          visit(p.x, footOf(b.trees, kept), p.z, word, kept, b, b.trees.words[WORDS * i + 2]!);
        }
      }
    }
  }

  /** The blocks held that have trees, the nearest first. */
  nearest(most: number): Block[] {
    return this.wanted.map((w) => this.blocks.get(w.key)).filter((b): b is Block => !!b?.many).slice(0, most);
  }

  dispose() {
    const gl = this.gl;
    for (const b of this.blocks.values()) gl.deleteBuffer(b.buffer);
    for (const g of this.going) [gl.deleteBuffer(g.buffer), gl.deleteSync(g.fence)];
    for (const b of this.spare) gl.deleteBuffer(b);
    for (const t of [this.grown, this.stood]) if (t) [gl.deleteTexture(t.tex), gl.deleteFramebuffer(t.fbo)];
  }
}

/**
 * How far the card's trees are from the processor's (treePlaces.ts treesIn): of the `most` nearest blocks held with trees, how many trees each has, how many only
 * one of the two has, how many are another tree or of another size, how far their feet's heights are, m, how far apart at most their grounds' climbs are. From a script (`Woods.last`): some seconds a block. The
 * two never agree to the last bit (32 bits against 64): a tree in some thousands on its chance's very edge; a rule changed in one alone shows as hundreds.
 */
export function compareTrees(most = 1): { block: string; card: number; processor: number; cardAlone: number; processorAlone: number; other: number; worst: number; mean: number; climb: number }[] {
  const held = Woods.last?.nearest(most) ?? [];
  return held.map((b) => {
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    const n = BLOCK / TILE;
    for (let t = 0; t < TILES; t++) treesIn(b.face, b.i * n + (t % n), b.j * n + Math.floor(t / n), raw);
    const own = gathered(raw, atGate(b));
    const read = (t: Trees) => new Map(Array.from({ length: t.words.length / WORDS }, (_, i) => [t.words[WORDS * i]!, [t.words[WORDS * i + 1]!, t.words[WORDS * i + 2]!]] as const));
    const [card, processor] = [read(b.trees), read(own)];
    let [cardAlone, other, worst, sum, both, steepest] = [0, 0, 0, 0, 0, 0];
    for (const [place, [kept, lies]] of card) {
      const [mine, myLies] = processor.get(place) ?? [];
      if (mine === undefined || myLies === undefined) cardAlone++;
      else {
        both++;
        // (A step of size either way: rounded; of how its ground lies, too: the processor has its slope over 10 m, the card over two cells.)
        if (mine >>> 24 !== kept >>> 24 || Math.abs(((mine >>> 16) & 255) - ((kept >>> 16) & 255)) > 1) other++;
        steepest = Math.max(steepest, Math.abs((lies & 255) - (myLies & 255)), Math.abs(((lies >>> 8) & 255) - ((myLies >>> 8) & 255)));
        const d = Math.abs(footOf(own, mine) - footOf(b.trees, kept));
        worst = Math.max(worst, d);
        sum += d;
      }
    }
    return { block: b.key, card: card.size, processor: processor.size, cardAlone, processorAlone: processor.size - both, other, worst, mean: sum / Math.max(1, both), climb: steepest / CLIMB.steps };
  });
}
/** What says which of a block's trees the gate keeps off (treePlaces.ts gateClear), asked only of those near it; none where it is far. */
export function atGate(b: BlockAt): ((place: number, tree: number, size: number) => boolean) | null {
  const planet = planetMade();
  if (!planet) return null;
  const gate = onMap(planet.turn, UP);
  const middle = wayOfCell(b.face, (b.i + 0.5) * BLOCK, (b.j + 0.5) * BLOCK);
  if (Math.hypot(gate[0] - middle[0], gate[1] - middle[1], gate[2] - middle[2]) * RADIUS > 1.5 * BLOCK * CELL) return null;
  const [face, gi, gj] = latticeOf(gate);
  return (place, tree, size) => {
    const [i, j] = [b.i * BLOCK + ((place & 65535) + 0.5) / 256, b.j * BLOCK + ((place >>> 16) + 0.5) / 256];
    // (Sixteen cells are 60 m at their narrowest: farther than it keeps any off.)
    if (face === b.face && (Math.abs(i - gi) > 16 || Math.abs(j - gj) > 16)) return true;
    return gateClear(points.fromMap(wayOfCell(b.face, i, j)), tree, size);
  };
}
/** The block a way of the map is in. */
function blockAt(q: V3): BlockAt {
  const [face, i, j] = latticeOf(q);
  const of = (c: number) => Math.max(0, Math.min(BLOCKS - 1, Math.floor(c / BLOCK)));
  return { face, i: of(i), j: of(j) };
}
/** A block's middle on the chart, and how far its corners are from it, m. */
function middleOf(b: BlockAt): { x: number; z: number; r: number } {
  const at = (u: number, v: number) => points.chart(points.fromMap(wayOfCell(b.face, (b.i + u) * BLOCK, (b.j + v) * BLOCK)));
  const c = at(0.5, 0.5);
  return { ...c, r: Math.max(...[[0, 0], [1, 0], [0, 1], [1, 1]].map(([u, v]) => ((p) => Math.hypot(p.x - c.x, p.z - c.z))(at(u!, v!)))) };
}
/** The blocks that have some of the land within `reach` (m) of a place of the chart, the nearest first: from the one there out, side by side, over the cube's edges too. */
export function blocksRound(x: number, z: number, reach: number): (BlockAt & { key: string; near: number })[] {
  const first = blockAt(onMap(planetMade()?.turn ?? [1, 0, 0, 0, 1, 0, 0, 0, 1], wayTo(x, z)));
  const seen = new Set([keyOf(first)]);
  const out: (BlockAt & { key: string; near: number })[] = [];
  const next: BlockAt[] = [first];
  for (let b = next.pop(); b; b = next.pop()) {
    const m = middleOf(b);
    const near = Math.hypot(m.x - x, m.z - z) - m.r;
    if (near > reach && b !== first) continue;
    out.push({ ...b, key: keyOf(b), near: near + m.r });
    for (const [di, dj] of [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, 1], [-1, 1], [1, -1]] as const) {
      const [a, c] = [b.i + di, b.j + dj];
      // (Over an edge: the block its middle lies in, on the next face.)
      const over = a < 0 || c < 0 || a >= BLOCKS || c >= BLOCKS;
      const to = over ? blockAt(wayOfCell(b.face, (a + 0.5) * BLOCK, (c + 0.5) * BLOCK)) : { face: b.face, i: a, j: c };
      if (seen.has(keyOf(to))) continue;
      seen.add(keyOf(to));
      next.push(to);
    }
  }
  return out.sort((a, b) => a.near - b.near);
}
