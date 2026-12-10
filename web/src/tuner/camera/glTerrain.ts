// The planet terrain (docs/PLANET_TERRAIN_PLAN.md phase 2): each beat, the quadtree's nodes the eye needs (quadtree.ts), their patches' heights made
// by the graphics card into an atlas a few a beat, the coarsest first, then the nearest (terrainGlsl.ts MAKER_FS), kept while they are used, and
// drawn as quarters of a patch, each placed from the eye (terrainGlsl.ts TERRAIN_VS, with the far land's fragment shader: glTrial.ts).
// The processor only chooses and places: it never works out a height for the drawing.
import { aside, CHANNELS, facePoint, LEVELS, onMap, TILE, TILE_SIDE, tileId, type TileKey, type V3 } from './globeMap.ts';
import { flatAt, frameAt, globeHeight, planetMade, RADIUS, wayTo } from './globe.ts';
import { FINE_AT_GATE, heightAt } from './land.ts';
import { GRID, MapBounds, nodeAt, nodeSide, TERRAIN_DEFAULTS, gridAt, rangesOf, selected, type Culling, type Node, type TerrainLod } from './quadtree.ts';
import { BORDER, SIDE, levelOf, patchFrame, spacingOf, wayOf, type PatchFrame } from './terrain.ts';
import { COLS, MAKER_FS, MAKER_VS, PATCHES } from './terrainGlsl.ts';
import type { Sky360 } from './glSky360.ts';

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
/** Its atlas's texture unit (glSky360.ts has 7 to 14, the shadows 3 to 5, the gate's waves 6). */
export const ATLAS_UNIT = 15;
/** How long a patch new or made again takes to fade in from its parent's, ms. */
export const FADE = 600;
/** What the relief may add over the map's first level, m, for the culling (its finer levels, rolling land, hills, ranges, bumps). */
const LIFT = [-1500, 4000] as const;
/** How many tiles the nodes waiting for theirs ask for at once, besides the levels' own (lod.ts `also`; its slots are 128). */
const WAITED = 24;
/** Where a patch's footprint is sampled to know which tiles it reads (its border to its border, every quarter of a quarter). */
const EDGE = [-BORDER, 0, 4, 8, 12, 16, 20, 24, 28, GRID, GRID + BORDER];
/** The most the land rises or falls from a patch's middle on the sphere, m, for how near it may come (LIFT and the map's own: generous). */
const REACHES = 12_000;
/** Each quarter drawn: its patch's middle, depth; along, quarter; across, fade; from the eye, slot. */
const INSTANCE = 16;

type Patch = { node: Node; frame: PatchFrame; slot: number; made: number; used: number };
const keyOf = (n: Node) => ((n.depth * 6 + n.face) * 196_608 + n.i) * 196_608 + n.j;

export class Terrain {
  private readonly gl: WebGL2RenderingContext;
  private readonly maker: Made;
  private readonly atlas: WebGLTexture;
  private readonly fbo: WebGLFramebuffer;
  private readonly empty: WebGLVertexArrayObject;
  private readonly vao: WebGLVertexArrayObject;
  private readonly instances: WebGLBuffer;
  private readonly indices: number;
  private data = new Float32Array(INSTANCE * 2048);
  private count = 0;
  private patches = new Map<number, Patch>();
  /** Each node waiting, its footprint read aside (its tiles' check), kept while it waits. */
  private footprints = new Map<number, V3[]>();
  private free: number[] = Array.from({ length: PATCHES }, (_, i) => PATCHES - 1 - i);
  private beat = 0;
  /** How near each quarter drawn may come, m, in their order. */
  private nears: number[] = [];
  private sent = -1;
  private bounds: { of: unknown; bounds: MapBounds } | null = null;
  private ranges: { key: string; range: number[]; start: number[] } = { key: '', range: [], start: [] };
  /** What the eye had this beat, for the drawing. */
  private seen: { frame: V3[]; ground: number; sea: number } | null = null;
  /** This beat's figures (the debug view's). */
  counts = { nodes: 0, quarters: 0, patches: 0, made: 0, missing: 0 };

  /** The one made last (the console's checks: compareTerrain). */
  static last: Terrain | null = null;
  /** What this beat cost the processor, ms: choosing, making, placing. */
  ms = { chosen: 0, made: 0, placed: 0 };

  constructor(gl: WebGL2RenderingContext, compile: (vs: string, fs: string) => Made) {
    this.gl = gl;
    Terrain.last = this;
    // (The console reaches it there: a module imported from it is another copy, Vite's.)
    (globalThis as { terrainNow?: Terrain }).terrainNow = this;
    this.maker = compile(MAKER_VS, MAKER_FS);
    this.atlas = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RG32UI, COLS * SIDE, COLS * SIDE);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.activeTexture(gl.TEXTURE0);
    this.fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.atlas, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.empty = gl.createVertexArray()!;
    // A quarter of a patch: 17 by 17 vertices, each quad cut along its main diagonal (as its parent's are: quadtree.ts vertexAt).
    const H = GRID / 2;
    const grid = new Float32Array((H + 1) * (H + 1) * 2);
    for (let j = 0; j <= H; j++) for (let i = 0; i <= H; i++) grid.set([i, j], (j * (H + 1) + i) * 2);
    const index: number[] = [];
    const at = (i: number, j: number) => j * (H + 1) + i;
    for (let j = 0; j < H; j++) for (let i = 0; i < H; i++) index.push(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1));
    this.indices = index.length;
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, grid, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(index), gl.STATIC_DRAW);
    this.instances = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    for (let k = 0; k < 4; k++) {
      gl.enableVertexAttribArray(1 + k);
      gl.vertexAttribPointer(1 + k, 4, gl.FLOAT, false, INSTANCE * 4, k * 16);
      gl.vertexAttribDivisor(1 + k, 1);
    }
    gl.bindVertexArray(null);
  }

  /** How far the map's finer levels must reach, times their own (lod.ts setReach), for every node to have its tiles: some K times its side. */
  static reachFor(lod: TerrainLod = TERRAIN_DEFAULTS): number {
    return ((lod.K + 0.5) * GRID) / (40 * 0.85);
  }

  /**
   * This beat: the nodes the eye sees chosen (from `eye` in the gate's land, its view `see`: the far pass's lens and turn), the patches it lacks made,
   * at most `budget`, the coarsest first, then the nearest, each once its map's tiles are there.
   */
  prepare(eye: { x: number; y: number; z: number }, see: readonly number[], now: number, sky: Sky360, lod: TerrainLod = TERRAIN_DEFAULTS, budget = 16) {
    const p = planetMade();
    if (!p) return void (this.count = 0);
    this.beat++;
    if (this.bounds?.of !== p.map) {
      this.bounds = { of: p.map, bounds: new MapBounds(p.map) };
      this.patches.clear();
      this.footprints.clear();
      this.free = Array.from({ length: PATCHES }, (_, i) => PATCHES - 1 - i);
    }
    const bounds = this.bounds.bounds;
    const turn = p.turn;
    const toMap = (v: V3) => onMap(turn, v);
    const fromMap = (q: V3): V3 => [0, 1, 2].map((k) => turn[3 * k]! * q[0] + turn[3 * k + 1]! * q[1] + turn[3 * k + 2]! * q[2]) as unknown as V3;
    const radius = RADIUS + p.sea;
    const up = wayTo(eye.x, eye.z);
    const E: V3 = [up[0] * (RADIUS + eye.y), up[1] * (RADIUS + eye.y), up[2] * (RADIUS + eye.y)];
    const frame = frameAt(up);
    const ground = globeHeight(eye.x, eye.z);
    this.seen = { frame, ground, sea: p.sea };
    const key = `${radius},${lod.K},${lod.finest},${lod.morph}`;
    if (this.ranges.key !== key) this.ranges = { key, ...rangesOf(radius, lod) };
    // The view's sides (from its matrix, as the eye has it), in the map's frame.
    const row = (r: number) => [see[r]!, see[4 + r]!, see[8 + r]!, see[12 + r]!];
    const planes = [[0, 1], [0, -1], [1, 1], [1, -1]].map(([axis, sign]) => {
      const [w, a] = [row(3), row(axis!)];
      const n = [0, 1, 2].map((i) => w[i]! + sign! * a[i]!);
      const inTrial: V3 = [0, 1, 2].map((i) => frame[0]![i]! * n[0]! + frame[1]![i]! * n[1]! + frame[2]![i]! * n[2]!) as unknown as V3;
      const long = Math.hypot(...inTrial);
      const m = toMap(inTrial);
      const d = w[3]! + sign! * a[3]! - (inTrial[0] * E[0] + inTrial[1] * E[1] + inTrial[2] * E[2]);
      return [m[0] / long, m[1] / long, m[2] / long, d / long] as const;
    });
    const cull: Culling = { heights: (n) => [bounds.of(n).low + LIFT[0], bounds.of(n).high + LIFT[1]], lowest: bounds.lowest + LIFT[0], planes };
    const t0 = performance.now();
    const missing: { node: Node; near: number }[] = [];
    const drawn = selected(toMap(E), radius, ground - p.sea, this.ranges, cull, {
      ready: (n) => this.patches.has(keyOf(n)),
      used: (n) => void (this.patches.get(keyOf(n))!.used = this.beat),
      missing: (node, near) => missing.push({ node, near }),
    });
    const t1 = performance.now();
    // The patches it lacks, as many as it may a beat.
    missing.sort((a, b) => a.node.depth - b.node.depth || a.near - b.near);
    let made = 0;
    const lacking: TileKey[] = [];
    if (missing.length) {
      const gl = this.gl;
      const was = { fbo: gl.getParameter(gl.FRAMEBUFFER_BINDING), view: gl.getParameter(gl.VIEWPORT) as Int32Array, depth: gl.isEnabled(gl.DEPTH_TEST), blend: gl.isEnabled(gl.BLEND), cull: gl.isEnabled(gl.CULL_FACE) };
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      for (const cap of [gl.DEPTH_TEST, gl.BLEND, gl.CULL_FACE]) gl.disable(cap);
      const { u } = this.maker;
      gl.useProgram(this.maker.p);
      sky.setLand(this.maker);
      gl.uniform1f(u.u_fine!, FINE_AT_GATE);
      gl.bindVertexArray(this.empty);
      const levels = p.lod.levels ? LEVELS : 0;
      for (const { node } of missing) {
        if (made >= budget) break;
        if (!this.tilesOf(node, levels, p, lacking.length < WAITED ? lacking : null)) continue;
        const slot = this.free.pop() ?? this.evict();
        if (slot === undefined) break;
        const f = patchFrame(node, fromMap);
        const [x0, y0] = [(slot % COLS) * SIDE, Math.floor(slot / COLS) * SIDE];
        gl.viewport(x0, y0, SIDE, SIDE);
        gl.uniform3f(u.u_middle!, ...f.middle);
        gl.uniform3f(u.u_along!, ...f.along);
        gl.uniform3f(u.u_across!, ...f.across);
        gl.uniform2i(u.u_origin!, x0, y0);
        gl.uniform4i(u.u_depth!, node.depth, levelOf(node.depth, levels), levelOf(Math.max(0, node.depth - 1), levels), 0);
        gl.uniform2f(u.u_spacing!, spacingOf(node.depth, RADIUS), spacingOf(Math.max(0, node.depth - 1), RADIUS));
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        this.patches.set(keyOf(node), { node, frame: f, slot, made: now, used: this.beat });
        made++;
      }
      gl.bindVertexArray(null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, was.fbo);
      gl.viewport(was.view[0]!, was.view[1]!, was.view[2]!, was.view[3]!);
      if (was.depth) gl.enable(gl.DEPTH_TEST);
      if (was.blend) gl.enable(gl.BLEND);
      if (was.cull) gl.enable(gl.CULL_FACE);
    }
    // (The tiles the nodes still waiting read, asked for besides the levels' own: the coarsest and nearest nodes' first; none once none waits.)
    p.lod.also(lacking.slice(0, WAITED), now);
    const t2 = performance.now();
    // Each quarter drawn, placed from the eye; the nearest first, by how near it may come (its middle less its half and the most the land rises
    // or falls), so that a range of the depth that ends short draws those alone (`draw`'s `upTo`).
    const quarters: { near: number; values: number[] }[] = [];
    for (const { node, quarters: q } of drawn) {
      const patch = this.patches.get(keyOf(node));
      if (!patch) continue;
      const { middle, along, across } = patch.frame;
      const L = Math.hypot(...middle);
      const from = [0, 1, 2].map((i) => (middle[i]! / L) * RADIUS - E[i]!);
      const fade = Math.min(1, (now - patch.made) / FADE);
      const near = Math.hypot(...from) - nodeSide(node.depth, RADIUS) * 0.8 - REACHES;
      for (let k = 0; k < 4; k++) if (q & (1 << k)) quarters.push({ near, values: [...middle, node.depth, ...along, k, ...across, fade, ...from, patch.slot] });
    }
    quarters.sort((a, b) => a.near - b.near);
    if (quarters.length * INSTANCE > this.data.length) this.data = new Float32Array(2 ** Math.ceil(Math.log2(quarters.length * INSTANCE)));
    quarters.forEach((x, i) => this.data.set(x.values, i * INSTANCE));
    this.nears = quarters.map((x) => x.near);
    const count = quarters.length;
    this.count = count;
    this.ms = { chosen: t1 - t0, made: t2 - t1, placed: performance.now() - t2 };
    this.counts = { nodes: drawn.length, quarters: count, patches: this.patches.size, made, missing: missing.length - made };
  }

  /** Whether the map's tiles a node's heights are read from are there (its level's, round it, read aside): what it is made from will not change. */
  private tilesOf(n: Node, levels: number, p: NonNullable<ReturnType<typeof planetMade>>, lacking: TileKey[] | null = null): boolean {
    // (Its own level's and its parent's, which its targets are read at.)
    const wanted = [...new Set([levelOf(n.depth, levels), levelOf(Math.max(0, n.depth - 1), levels)])].filter((l) => l > 0);
    if (!wanted.length) return true;
    // (Round its edge, its border too, and through its middle, read aside: the box they make on each face.)
    const key = keyOf(n);
    let ways = this.footprints.get(key);
    if (!ways) {
      ways = [];
      for (const a of EDGE)
        for (const b of EDGE) {
          const q = facePoint(n.face, ...gridAt(n, a, b));
          const l = Math.hypot(...q);
          ways.push(aside([q[0] / l, q[1] / l, q[2] / l], p.map.radiusKm));
        }
      if (this.footprints.size > 4000) this.footprints.clear();
      this.footprints.set(key, ways);
    }
    if (!lacking) return wanted.every((l) => p.lod.holdsAll(l, ways));
    // (Those it lacks told, for them to be asked for: at most a few a node.)
    let ready = true;
    for (const l of wanted) {
      const keys = p.lod.lacking(l, ways, 4);
      if (keys.length) {
        ready = false;
        lacking.push(...keys);
      }
    }
    return ready;
  }

  /** A slot given up: the patch used longest ago, if not this beat. */
  private evict(): number | undefined {
    let oldest: [number, Patch] | null = null;
    for (const entry of this.patches) if (entry[1].used < this.beat && (!oldest || entry[1].used < oldest[1].used)) oldest = entry;
    if (!oldest) return undefined;
    this.patches.delete(oldest[0]);
    return oldest[1].slot;
  }

  /** Drawn, its program (glTrial.ts's far land's, with TERRAIN_VS) in use with its view; `round`, `under`: the near land's middle and how far round it the terrain is sunk under it. */
  draw(u: Made['u'], round: { x: number; z: number }, under: number, upTo = Infinity) {
    if (!this.count || !this.seen) return;
    // (Only those that may come within this range of the depth: the nearest first.)
    let shown = this.count;
    if (upTo < Infinity) for (shown = 0; shown < this.count && this.nears[shown]! < upTo; ) shown++;
    if (!shown) return;
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_atlas!, ATLAS_UNIT);
    gl.uniformMatrix3fv(u.u_eyeFrame!, false, this.seen.frame.flat());
    gl.uniform1fv(u.u_range!, this.ranges.range.map((r) => (Number.isFinite(r) ? r : 1e30)));
    gl.uniform1fv(u.u_start!, this.ranges.start);
    gl.uniform3f(u.u_terrain!, this.seen.ground, this.seen.sea, under);
    gl.uniform2f(u.u_round!, round.x, round.z);
    gl.bindVertexArray(this.vao);
    // (Sent once a beat: it is drawn in each range of the depth it reaches.)
    if (this.sent !== this.beat) {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
      if (gl.getBufferParameter(gl.ARRAY_BUFFER, gl.BUFFER_SIZE) < this.count * INSTANCE * 4) gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data, 0, this.count * INSTANCE);
      this.sent = this.beat;
    }
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, gl.UNSIGNED_SHORT, 0, shown);
    gl.bindVertexArray(null);
  }

  /** The heights it made for a node, read back (the console's check against land.ts heightAt): own and target, SIDE by SIDE. */
  readBack(n: Node): Float32Array | null {
    const patch = this.patches.get(keyOf(n));
    if (!patch) return null;
    const gl = this.gl;
    const out = new Uint32Array(SIDE * SIDE * 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.readPixels((patch.slot % COLS) * SIDE, Math.floor(patch.slot / COLS) * SIDE, SIDE, SIDE, gl.RGBA_INTEGER, gl.UNSIGNED_INT, out);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    const f = new Float32Array(out.buffer);
    return Float32Array.from({ length: SIDE * SIDE * 2 }, (_, i) => f[(i >> 1) * 4 + (i & 1)]!);
  }
  /** The patches it holds now. */
  held(): Node[] {
    return [...this.patches.values()].map((p) => p.node);
  }
}


/**
 * The console's check (docs/PLANET_TERRAIN_PLAN.md phase 2: "a patch against heightAt"): each finest patch held, its heights read back from the card,
 * against land.ts heightAt at the same places (its sea's surface where under it); and some coarser ones, which differ by what their spacing fades.
 * From the console: globalThis.compareTerrain().
 */
export function compareTerrain(depths: readonly number[] = [16, 14, 12, 10]): { depth: number; patches: number; worst: number; mean: number; from: number; there: unknown }[] | string {
  const t = (globalThis as { terrainNow?: Terrain }).terrainNow;
  const p = planetMade();
  if (!t || !p) return 'No terrain drawn yet.';
  const turn = p.turn;
  const fromMap = (q: V3): V3 => [0, 1, 2].map((k) => turn[3 * k]! * q[0] + turn[3 * k + 1]! * q[1] + turn[3 * k + 2]! * q[2]) as unknown as V3;
  return depths.map((depth) => {
    const nodes = t.held().filter((n) => n.depth === depth).slice(0, 12);
    let [worst, sum, count, from] = [0, 0, 0, Infinity];
    let there: unknown = null;
    for (const n of nodes) {
      const heights = t.readBack(n)!;
      const f = patchFrame(n, fromMap);
      for (let y = 0; y < SIDE; y += 2)
        for (let x = 0; x < SIDE; x += 2) {
          const { d } = wayOf(f, x - BORDER, y - BORDER);
          const { x: fx, z: fz } = flatAt(d);
          const cpu = Math.max(p.sea, heightAt(fx, fz));
          const diff = Math.abs(heights[(y * SIDE + x) * 2]! - cpu);
          // (Where it is worst: the card's and the processor's there and either side, to tell which is off.)
          if (diff > worst && x > 0 && x < SIDE - 1) {
            const card = [-1, 0, 1].map((k) => Math.round(heights[(y * SIDE + x + k) * 2]! * 10) / 10);
            const cpus = [-1, 0, 1].map((k) => {
              const q = flatAt(wayOf(f, x - BORDER + k, y - BORDER).d);
              return Math.round(Math.max(p.sea, heightAt(q.x, q.z)) * 10) / 10;
            });
            there = { card, cpus, at: [Math.round(fx), Math.round(fz)] };
          }
          [worst, sum, count, from] = [Math.max(worst, diff), sum + diff, count + 1, Math.min(from, Math.hypot(fx, fz))];
        }
    }
    return { depth, patches: nodes.length, worst, mean: count ? sum / count : 0, from, there };
  });
}
(globalThis as { compareTerrain?: typeof compareTerrain }).compareTerrain = compareTerrain;

/**
 * The console's check for holes and sparkles (docs/PLANET_TERRAIN_PLAN.md phase 3), with ?holes (the clear magenta, no sky): the next frame read
 * back whole, and every magenta pixel counted that has land above it (a dozen pixels of it, not a treetop) and below it in its column: a gap in the land, not the sky over it. Where the
 * first few are, in pixels from the top left. From the console: await globalThis.terrainHoles().
 */
export function terrainHoles(): Promise<{ width: number; height: number; holes: number; at: [number, number][] } | string> {
  const t = (globalThis as { terrainNow?: Terrain }).terrainNow;
  if (!t) return Promise.resolve('No terrain drawn yet.');
  const gl = t['gl'];
  return new Promise((done) => {
    const draw = t.draw;
    t.draw = function (...args: Parameters<Terrain['draw']>) {
      const drawn = draw.apply(this, args);
      // (Once the whole frame is drawn: what is queued runs after the beat, before the page shows it.)
      queueMicrotask(() => {
        t.draw = draw;
        const [w, h] = [gl.drawingBufferWidth, gl.drawingBufferHeight];
        const px = new Uint8Array(w * h * 4);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, px);
        const magenta = (x: number, y: number) => px[(y * w + x) * 4]! > 240 && px[(y * w + x) * 4 + 1]! < 15 && px[(y * w + x) * 4 + 2]! > 240;
        let holes = 0;
        const at: [number, number][] = [];
        for (let x = 0; x < w; x++)
          for (let y = h - 1, run = 0, land = false; y >= 0; y--) {
            // (Land: a dozen pixels of it in a row, not a treetop against the sky.)
            if (!magenta(x, y)) land ||= ++run >= 12;
            else if (((run = 0), land) && [1, 2, 3].some((k) => y - k >= 0 && !magenta(x, y - k))) {
              holes++;
              if (at.length < 8) at.push([x, h - 1 - y]);
            }
          }
        done({ width: w, height: h, holes, at });
      });
      return drawn;
    };
  });
}
(globalThis as { terrainHoles?: typeof terrainHoles }).terrainHoles = terrainHoles;

/**
 * The console's check that the gate stands on its land seen from afar (docs/PLANET_TERRAIN_PLAN.md phase 3): the piece drawn under the gate now, and
 * the land's height there as it draws it (between its vertices, as its triangles lie, at its own heights), against the gate's own ground (land.ts
 * heightAt at the gate): how far it floats over it (or sinks, less than 0), m. From the console: globalThis.gateOnLand().
 */
export function gateOnLand(): { depth: number; drawn: number; ground: number; floats: number } | string {
  const t = (globalThis as { terrainNow?: Terrain }).terrainNow;
  const p = planetMade();
  if (!t || !p) return 'No terrain drawn yet.';
  const turn = p.turn;
  const gate = onMap(turn, [0, 1, 0]);
  // (The finest piece held and drawn that holds the gate's way.)
  const drawn = new Set<number>();
  for (let n = 0; n < t['count']; n++) drawn.add(t['data'][n * 16 + 15]!);
  let best: { node: Node; a: number; b: number } | null = null;
  for (const patch of t['patches'].values()) {
    if (!drawn.has(patch.slot)) continue;
    const at = nodeAt(gate, patch.node.depth);
    if (keyOf(at.node) === keyOf(patch.node) && (!best || patch.node.depth > best.node.depth)) best = { node: patch.node, a: at.a, b: at.b };
  }
  if (!best) return 'The gate is not under a piece drawn now.';
  const heights = t.readBack(best.node)!;
  const own = (a: number, b: number) => heights[((b + BORDER) * SIDE + a + BORDER) * 2]!;
  const [i, j] = [Math.floor(best.a), Math.floor(best.b)];
  const [u, v] = [best.a - i, best.b - j];
  // (Each quad cut along its main diagonal: the lower triangle where u > v.)
  const drawnAt = u >= v ? own(i, j) + (own(i + 1, j) - own(i, j)) * u + (own(i + 1, j + 1) - own(i + 1, j)) * v : own(i, j) + (own(i + 1, j + 1) - own(i, j + 1)) * u + (own(i, j + 1) - own(i, j)) * v;
  const ground = Math.max(p.sea, heightAt(0, 0));
  return { depth: best.node.depth, drawn: drawnAt, ground, floats: drawnAt - ground };
}
(globalThis as { gateOnLand?: typeof gateOnLand }).gateOnLand = gateOnLand;

/**
 * The console's probe of one point of a piece (a debugging aid): the way there, which tile of its level the processor reads it from and where, that
 * tile's four cells round it and the next tile's over the edge, the levels' reading (lod.ts `at`) and the card's height. From the console:
 * globalThis.terrainProbe({ face, depth, i, j }, a, b).
 */
export function terrainProbe(n: Node, a: number, b: number): unknown {
  const t = (globalThis as { terrainNow?: Terrain }).terrainNow;
  const p = planetMade();
  if (!t || !p) return 'No terrain drawn yet.';
  const level = levelOf(n.depth, p.lod.levels ? LEVELS : 0);
  const turn = p.turn;
  const fromMap = (q: V3): V3 => [0, 1, 2].map((k) => turn[3 * k]! * q[0] + turn[3 * k + 1]! * q[1] + turn[3 * k + 2]! * q[2]) as unknown as V3;
  const { d } = wayOf(patchFrame(n, fromMap), a, b);
  const q = aside(onMap(turn, d), p.map.radiusKm);
  const key = p.lod.keyAt(level, q);
  const cells = (k: { level: number; face: number; i: number; j: number }, x: number, y: number) => {
    const h = (p.lod as unknown as { held: Map<number, { data: Float32Array }> }).held.get(tileId(k));
    if (!h) return 'not held';
    const [i, j] = [Math.min(TILE, Math.floor(x)), Math.min(TILE, Math.floor(y))];
    return [[0, 0], [1, 0], [0, 1], [1, 1]].map(([di, dj]) => Math.round(h.data[((j + dj!) * TILE_SIDE + i + di!) * CHANNELS]! * 10) / 10);
  };
  const heights = t.readBack(n);
  // (The card's copy of that tile, round the cell read: the atlas on the tiles' unit, glSky360.ts TILE_UNITS[0].)
  const held = (p.lod as unknown as { held: Map<number, { data: Float32Array; slot: number }> }).held.get(tileId(key));
  let card: number[] | string = 'not held';
  if (held) {
    const gl = t['gl'];
    gl.activeTexture(gl.TEXTURE10);
    const atlas = gl.getParameter(gl.TEXTURE_BINDING_2D_ARRAY) as WebGLTexture;
    gl.activeTexture(gl.TEXTURE0);
    const fbo = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, atlas, 0, held.slot);
    const out = new Float32Array(TILE_SIDE * TILE_SIDE * 4);
    gl.readPixels(0, 0, TILE_SIDE, TILE_SIDE, gl.RGBA, gl.FLOAT, out);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(fbo);
    let worst = 0;
    let where = [0, 0];
    for (let k = 0; k < TILE_SIDE * TILE_SIDE; k++) {
      const d = Math.abs(out[k * 4]! - held.data[k * CHANNELS]!);
      if (d > worst) [worst, where] = [d, [k % TILE_SIDE, Math.floor(k / TILE_SIDE)]];
    }
    const [i, j] = [Math.min(TILE, Math.floor(key.x)), Math.min(TILE, Math.floor(key.y))];
    card = [Math.round(out[(j * TILE_SIDE + i) * 4]! * 10) / 10, Math.round(worst * 10) / 10, ...where, held.slot];
  }
  return {
    cardTile: card,
    level,
    key: { ...key },
    cells: cells(key, key.x, key.y),
    right: cells({ ...key, i: key.i + 1 }, key.x - TILE, key.y),
    below: cells({ ...key, j: key.j + 1 }, key.x, key.y - TILE),
    lod: Math.round(p.lod.at(q)[0]! * 10) / 10,
    card: heights ? Math.round(heights[((b + BORDER) * SIDE + a + BORDER) * 2]! * 10) / 10 : null,
  };
}
(globalThis as { terrainProbe?: typeof terrainProbe }).terrainProbe = terrainProbe;
