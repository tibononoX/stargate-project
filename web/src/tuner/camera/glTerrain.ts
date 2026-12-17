// The planet terrain (docs/PLANET_TERRAIN_PLAN.md phase 2): each beat, the quadtree's nodes the eye needs (quadtree.ts), their patches' heights made
// by the graphics card into an atlas a few a beat, the coarsest first, then the nearest (terrainGlsl.ts MAKER_FS), kept while they are used, and
// drawn as quarters of a patch, each placed from the eye (terrainGlsl.ts TERRAIN_VS, with the far land's fragment shader: glTrial.ts).
// The processor only chooses and places: it never works out a height for the drawing.
import { aside, CHANNELS, faceWay, LEVELS, onMap, TILE, TILE_SIDE, tileId, type GlobeMap, type TileKey, type V3 } from './globeMap.ts';
import { NO_CRATERS } from './craters.ts';
import { EARTHLIKE } from './kit.ts';
import { flatAt, frameAt, globeHeight, mapHere, planetMade, RADIUS, wayTo } from './globe.ts';
import { EACH_FIRE, nearOf, type Fire, fireNumbers, firesNear, MOST_FIRES } from './fire.ts';
import { FINE_AT_GATE, fires, groundAt, heightAt, surfaceAt } from './land.ts';
import { apartOf, boundsOf, GRID, LEAF, MapBounds, nearer, nodeAt, nodeSide, TERRAIN_DEFAULTS, gridAt, rangesOf, selected, shareFor, type Culling, type Node, type TerrainLod } from './quadtree.ts';
import { farFrom } from './landParts.ts';
import { BIG_FORMS, BORDER, SIDE, SLOPES, exactRead, levelOf, patchFrame, spacingOf, stepsFrom, tilesRead, wayOf, type ExactRead, type PatchFrame } from './terrain.ts';
import { COLS, MAKER_FS, MAKER_VS, PATCHES, SLOPE_ATLAS, quarterCode, slotCode } from './terrainGlsl.ts';
import { WIDE, wideCells } from './place.ts';
import { cellsOf, LATTICES, pointOf } from './relief.ts';
import { blockOn, markPiece, pieceCode, WINDOW, windowAt, windowDepth, WINDOWS } from './drawnLand.ts';
import type { Sky360 } from './glSky360.ts';

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
/** What a piece takes on the graphics card, bytes: its heights and climate (four 32-bit numbers a point), its slopes and its big forms' (twice as fine, two). */
export const PIECE_BYTES = SIDE * SIDE * 16 + SLOPES * SLOPES * 8;
/** And where it keeps its water or, on a dry world, its craters with its slopes (terrain.ts WATER_KEPT_GLSL, CRATERS_KEPT_GLSL: four numbers there, the last its rivers': riverPixels.ts). */
export const CRATERED_BYTES = SIDE * SIDE * 16 + SLOPES * SLOPES * 16;
/** Whether a world's pieces keep its craters (GLSL cratersKept: the same). */
export const keepsCraters = (map: Pick<GlobeMap, 'kit' | 'craters'>) => (map.kit ?? EARTHLIKE).noWater > 0.5 && (map.craters ?? NO_CRATERS).rate > 0;
/** Whether they keep a third number with their slopes: its craters, or its water (GLSL waterKept: the same). */
export const keepsMore = (map: Pick<GlobeMap, 'kit' | 'craters'>) => (map.kit ?? EARTHLIKE).noWater < 0.5 || keepsCraters(map);
/** Its atlas's texture unit (glSky360.ts has 7 to 14, the shadows 3 to 5, the gate's waves 6). */
export const ATLAS_UNIT = 15;
/** The unit of the map of which piece is drawn where (drawnLand.ts; the trees' pictures have 26 and 27). */
const PIECES_UNIT = 28;
/** The units of the slopes' atlas (the far land's) and of a patch's heights at twice its resolution (its maker's): none other uses them (glTrial.ts LAND_UNIT 16). */
const SLOPES_UNIT = 18;
const FINE_UNIT = 17;
const FINE_RIVERS_UNIT = 30;
/** The land's own shadow's pieces no finer than this depth (some 30 m between points on this planet, its map's texel 39 m: glsl.ts LAND_SHADOWS). */
const SHADOW_DEPTH = 12;
/** How long a patch new or made again takes to fade in from its parent's, ms. */
export const FADE = 600;
/** What the relief may add over the map's first level, m, for the culling (its finer levels, rolling land, hills, ranges, bumps). */
const LIFT = [-1500, 4000] as const;
/** The most the land rises or falls from a patch's middle on the sphere, m, for how near it may come (LIFT and the map's own: generous). */
const REACHES = 12_000;
/** Each quarter drawn: its patch's middle, depth; along, quarter; across, fade; from the eye, slot. */
const INSTANCE = 16;

type Patch = { node: Node; frame: PatchFrame; slot: number; made: number; used: number; fires?: { of: readonly Fire[]; mask: number } };
/** Which of the volcanoes `near` have anything on a piece, a bit each. */
const firesOn = (patch: Patch, depth: number, near: readonly Fire[]) => {
  const L = Math.hypot(...patch.frame.middle);
  const q = pointOf(patch.frame.middle.map((v) => v / L) as unknown as V3, RADIUS);
  return near.reduce((mask, v, n) => (nearOf(v, q) < 0.9 * nodeSide(depth, RADIUS) ? mask | (1 << n) : mask), 0);
};
const keyOf = (n: Node) => ((n.depth * 6 + n.face) * 196_608 + n.i) * 196_608 + n.j;
/** A texture of whole numbers, read texel by texel, so big; the unit and texture bound before are bound again. */
function blank(gl: WebGL2RenderingContext, format: number, w: number, h: number): WebGLTexture {
  const was = gl.getParameter(gl.TEXTURE_BINDING_2D) as WebGLTexture | null;
  const tex = gl.createTexture()!;
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h);
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
  gl.bindTexture(gl.TEXTURE_2D, was);
  return tex;
}

/** The cells a middle lies in, of its land's own relief (relief.ts cellsOf) and of its wide noises (place.ts wideCells): written over each time (`landFrom`). */
const CELLS = { own: new Int32Array(3 * LATTICES.length), ownIn: new Float32Array(3 * LATTICES.length), wide: new Int32Array(3 * WIDE), wideIn: new Float32Array(3 * WIDE) };
const FIRES = new Float32Array(4 * EACH_FIRE * MOST_FIRES);
/** How far from under the eye its volcanoes' lava is painted, m: the nearest of them. */
const FIRES_SEEN = 600_000;
/** The live volcanoes that reach within `reach` m of the point q (land.ts `Land.q`), told from it, given to a program in use (fire.ts FIRE_GLSL). */
export function giveFires(gl: WebGL2RenderingContext, u: Made['u'], q: V3, reach: number) {
  if (u.u_fireCount) putFires(gl, u, q, fires.all.length ? firesNear(fires.all, q, reach) : []);
}
function putFires(gl: WebGL2RenderingContext, u: Made['u'], q: V3, near: readonly Fire[]) {
  if (!u.u_fireCount) return;
  gl.uniform1i(u.u_fireCount, near.length);
  if (near.length) gl.uniform4fv(u.u_fires!, fireNumbers(near, q, FIRES), 0, 4 * EACH_FIRE * near.length);
}
/**
 * What a program that has the land round a middle (terrainGlsl.ts LAND_AT_GLSL; in use, its map given: glSky360.ts setLand) is told of that middle, worked out
 * here in doubles so that it goes from there in small steps: a piece's, a tile of the woods' (glWoods.ts). `on`: the middle on the cube, the gate's land's
 * frame; `way`: the way there, the map's; `exact`: its points' places on the map, worked out here too (terrain.ts exactOf; none: in steps); `reach`: how far from its middle its points lie, m.
 */
export function landFrom(gl: WebGL2RenderingContext, u: Made['u'], on: V3, way: V3, exact: ExactRead | null, reach: number) {
  const L = Math.hypot(...on);
  const middle: V3 = [on[0] / L, on[1] / L, on[2] / L];
  gl.uniform3f(u.u_middle!, ...on);
  gl.uniform1f(u.u_fine!, FINE_AT_GATE);
  // (Its own relief read from its middle's point: relief.ts. Its rolling land and how cut it is, the same: globeGlsl.ts WIDE_GLSL.)
  cellsOf(pointOf(middle, RADIUS), CELLS.own, CELLS.ownIn);
  gl.uniform3iv(u.u_cell!, CELLS.own);
  gl.uniform3fv(u.u_in!, CELLS.ownIn);
  wideCells(middle, RADIUS, CELLS.wide, CELLS.wideIn);
  gl.uniform3iv(u.u_wideCell!, CELLS.wide);
  gl.uniform3fv(u.u_wideIn!, CELLS.wideIn);
  // (Its map read from its middle in small steps, its points' places worked out here where it is fine enough: the land drawn is the land walked
  // on, land.ts groundAt. Its first level alone is read by the way there, which only the steps have whole.)
  const steps = stepsFrom(way, planetMade()!.map.radiusKm);
  gl.uniform2i(u.u_exact!, exact ? 1 : 0, exact ? exact.face >> 1 : 0);
  if (exact) {
    steps.base.set([exact.face, ...exact.base], 3 * (exact.face >> 1));
    gl.uniform2fv(u.u_local!, exact.local);
    gl.uniform4fv(u.u_ring!, exact.ring);
  }
  gl.uniform3fv(u.u_aside!, steps.aside);
  gl.uniform3iv(u.u_base!, steps.base);
  gl.uniform2fv(u.u_inBase!, steps.inBase);
  gl.uniform3iv(u.u_warpCell!, steps.warpCell);
  gl.uniform3fv(u.u_warpIn!, steps.warpIn);
  gl.uniform3fv(u.u_warpAt!, steps.warpAt);
  gl.uniform1f(u.u_high!, Math.round(mapHere(middle)[0]!));
  // (The live volcanoes that reach it: fire.ts.)
  giveFires(gl, u, pointOf(middle, RADIUS), reach);
}

/** With no land to stand on (a picture taken of them alone), the units its heights are looked up on (`Terrain.stand`), and textures of its kinds with nothing in them, each context's. */
const NO_LAND_UNITS = [28, 29] as const;
const nothing = new WeakMap<WebGL2RenderingContext, [WebGLTexture, WebGLTexture]>();
/** The land as it is drawn (drawnLand.ts) given to a program in use, for what stands on it far off: `land`'s, or none's. */
export function drawnGround(gl: WebGL2RenderingContext, u: Made['u'], land: Terrain | null) {
  if (land) return void land.stand(u);
  let made = nothing.get(gl);
  if (!made) nothing.set(gl, (made = [gl.createTexture()!, gl.createTexture()!]));
  for (const [k, tex, target] of [[0, made[0], gl.TEXTURE_2D_ARRAY], [1, made[1], gl.TEXTURE_2D]] as const) {
    gl.activeTexture(gl.TEXTURE0 + NO_LAND_UNITS[k]);
    gl.bindTexture(target, tex);
    if (k) gl.texImage2D(target, 0, gl.RGBA32UI, 1, 1, 0, gl.RGBA_INTEGER, gl.UNSIGNED_INT, new Uint32Array(4));
    else gl.texImage3D(target, 0, gl.R32UI, 1, 1, 1, 0, gl.RED_INTEGER, gl.UNSIGNED_INT, new Uint32Array(1));
    gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(target, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }
  gl.activeTexture(gl.TEXTURE0);
  gl.uniform1i(u.u_pieces!, NO_LAND_UNITS[0]);
  gl.uniform1i(u.u_atlas!, NO_LAND_UNITS[1]);
}

export class Terrain {
  private readonly gl: WebGL2RenderingContext;
  private readonly maker: Made;
  private atlas!: WebGLTexture;
  private readonly fbo: WebGLFramebuffer;
  /** Its atlases' rows of patches (COLS a row): as many patches as Graphics' "Pieces held" (`sized`). */
  private rows = 0;
  /** The pieces chosen when its debug view froze them (Graphics, "Freeze the terrain's pieces"): drawn whatever the eye sees. */
  private frozen: ReturnType<typeof selected> | null = null;
  private readonly empty: WebGLVertexArrayObject;
  private readonly vao: WebGLVertexArrayObject;
  private readonly instances: WebGLBuffer;
  private readonly indices: number;
  private data = new Float32Array(INSTANCE * 2048);
  private count = 0;
  private patches = new Map<number, Patch>();
  /** Each node waiting, the map's tiles it is made from (terrain.ts tilesRead), kept while it waits. */
  private reads = new Map<number, TileKey[]>();
  private free: number[] = Array.from({ length: PATCHES }, (_, i) => PATCHES - 1 - i);
  private beat = 0;
  /** How near each quarter drawn may come, m, in their order: those of the near part of its program first, then from `split` on those of the far. */
  private nears: number[] = [];
  /** How many pieces it has made: what is drawn from them (the land's own shadow) is as old as it was then. */
  version = 0;
  /** The same of those its own shadow is drawn from alone (as coarse as `SHADOW_DEPTH`, or coarser). */
  broad = 0;
  private split = 0;
  private sent = -1;
  private bounds: { of: unknown; bounds: MapBounds } | null = null;
  private ranges: { key: string; range: number[]; start: number[] } = { key: '', range: [], start: [] };
  /** To what share of the distances it is set to it is drawn in detail, where the eye is: all of them where its pieces have room (quadtree.ts shareFor). */
  share = 1;
  /** How far apart its points may be drawn where the eye is, for each metre off it (quadtree.ts apartOf). */
  apart = apartOf();
  /** The eye's frame this beat, for the land's shadow's own choice of pieces (`shadow`). */
  private frameNow: { E: V3; frame: V3[]; toMap: (v: V3) => V3; radius: number; bounds: MapBounds; ground: number; sea: number } | null = null;
  private shadowVao: WebGLVertexArrayObject;
  /** The view's quarters again, from where the far part's start (`split`). */
  private farVao: WebGLVertexArrayObject;
  private shadowInstances: WebGLBuffer;
  /** Whether its slopes' atlas has room for its craters or its water (keepsMore), as its world is. */
  private cratered = false;
  /** Each patch's slopes, in its slot (terrain.ts SLOPES); the heights at twice a patch's resolution they are made from, one patch's at a time. */
  private slopes: { tex: WebGLTexture; fbo: WebGLFramebuffer };
  private fine: { tex: WebGLTexture; rivers: WebGLTexture; fbo: WebGLFramebuffer };
  /** Which of its pieces is drawn where this beat (drawnLand.ts), a window a face that has some: what stands far off stands on them. */
  /** Its quarters' grid and their triangles' corners (made once a terrain: `dispose`). */
  private readonly grid: [WebGLBuffer, WebGLBuffer];
  private readonly pieces: { tex: WebGLTexture; maps: Uint32Array[]; faces: number[]; bases: [number, number][]; depth: number };
  /** How many quarters the land's shadow drew last (the debug view's). */
  shadowCount = 0;
  /** What the eye had this beat, for the drawing. */
  /** The volcanoes its ground is painted by, the same list till the eye is far from where they were looked for (`burningNow`); as the card has them, from under the eye. */
  private readonly burning: { near: readonly Fire[]; all: readonly Fire[]; q: V3; reach: number } = { near: [], all: [], q: [NaN, 0, 0], reach: 0 };
  private burningNow(up: V3, high: number) {
    const b = this.burning;
    if (!fires.all.length) return void (b.near.length && Object.assign(b, { near: [], all: fires.all }));
    const q = pointOf(up, RADIUS);
    const reach = Math.min(FIRES_SEEN, 1.15 * Math.sqrt(2 * RADIUS * Math.max(60, high + 400)));
    if (b.all === fires.all && Math.hypot(q[0] - b.q[0], q[1] - b.q[1], q[2] - b.q[2]) < 0.04 * b.reach && Math.abs(reach / b.reach - 1) < 0.2) return;
    const near = firesNear(fires.all, q, reach);
    // (The same ones: the same list, nothing on any piece asked again.)
    const same = near.length === b.near.length && near.every((v) => b.near.includes(v));
    Object.assign(b, { all: fires.all, q, reach, near: same ? b.near : near });
  }
  private seen: { frame: V3[]; ground: number; sea: number; lift: V3; up: V3 } | null = null;
  /** Its own relief's cells under the eye (relief.ts cellsOf). */
  private eyeCells = { cell: new Int32Array(3 * LATTICES.length), inside: new Float32Array(3 * LATTICES.length) };
  /** This beat's figures (the debug view's). */
  counts = { nodes: 0, quarters: 0, patches: 0, made: 0, missing: 0, /** Of these, those its shadow is drawn from. */ broad: 0, tiles: 0 };

  /** The one made last (the console's checks: compareTerrain). */
  static last: Terrain | null = null;
  /** The page's own world's from now on, of those made (glTrial.ts: each world held has its own). */
  static here(t: Terrain) {
    Terrain.last = t;
    // (The console reaches it there: a module imported from it is another copy, Vite's.)
    (globalThis as { terrainNow?: Terrain }).terrainNow = t;
  }
  /** What this beat cost the processor, ms: choosing, making, placing. */
  ms = { chosen: 0, made: 0, placed: 0 };

  constructor(gl: WebGL2RenderingContext, compile: (vs: string, fs: string) => Made) {
    this.gl = gl;
    Terrain.here(this);
    this.maker = compile(MAKER_VS, MAKER_FS);
    this.fbo = gl.createFramebuffer()!;
    // (A patch's heights at twice its resolution, its slopes are made from: terrainGlsl.ts u_pass 1 and 2. Its atlases: `sized`.)
    this.fine = { tex: blank(gl, gl.RGBA32UI, SLOPES + 2, SLOPES + 2), rivers: blank(gl, gl.RG32UI, SLOPES + 2, SLOPES + 2), fbo: gl.createFramebuffer()! };
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fine.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.fine.tex, 0);
    // (And each point's rivers: riverPixels.ts.)
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT1, gl.TEXTURE_2D, this.fine.rivers, 0);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.slopes = { tex: null as unknown as WebGLTexture, fbo: gl.createFramebuffer()! };
    this.sized(COLS);
    const pieces = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + PIECES_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, pieces);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.R32UI, WINDOW, WINDOW, WINDOWS);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
    gl.activeTexture(gl.TEXTURE0);
    this.pieces = { tex: pieces, maps: Array.from({ length: WINDOWS }, () => new Uint32Array(WINDOW * WINDOW)), faces: [], bases: [], depth: windowDepth(RADIUS) };
    this.empty = gl.createVertexArray()!;
    // A quarter of a patch: 17 by 17 vertices, each quad cut along its main diagonal (as its parent's are: quadtree.ts vertexAt).
    const H = GRID / 2;
    const grid = new Float32Array((H + 1) * (H + 1) * 2);
    for (let j = 0; j <= H; j++) for (let i = 0; i <= H; i++) grid.set([i, j], (j * (H + 1) + i) * 2);
    const index: number[] = [];
    const at = (i: number, j: number) => j * (H + 1) + i;
    for (let j = 0; j < H; j++) for (let i = 0; i < H; i++) index.push(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j), at(i + 1, j + 1), at(i, j + 1));
    this.indices = index.length;
    const [gridBuffer, indexBuffer] = (this.grid = [gl.createBuffer()!, gl.createBuffer()!]);
    gl.bindBuffer(gl.ARRAY_BUFFER, gridBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, grid, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indexBuffer);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(index), gl.STATIC_DRAW);
    this.instances = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    this.shadowInstances = gl.createBuffer()!;
    // (The view's quarters, and the land's shadow's: glTrial.ts shade.)
    const [vao, farVao, shadowVao] = [this.instances, this.instances, this.shadowInstances].map((instances) => {
      const vao = gl.createVertexArray()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, gridBuffer);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indexBuffer);
      gl.bindBuffer(gl.ARRAY_BUFFER, instances);
      for (let k = 0; k < 4; k++) {
        gl.enableVertexAttribArray(1 + k);
        gl.vertexAttribPointer(1 + k, 4, gl.FLOAT, false, INSTANCE * 4, k * 16);
        gl.vertexAttribDivisor(1 + k, 1);
      }
      gl.bindVertexArray(null);
      return vao;
    });
    [this.vao, this.farVao, this.shadowVao] = [vao!, farVao!, shadowVao!];
  }

  /** All it holds on the graphics card let go: another world placed in this one's stead, a terrain made anew for it (glTrial.ts worldPlaced). */
  dispose() {
    const gl = this.gl;
    for (const tex of [this.atlas, this.slopes.tex, this.fine.tex, this.fine.rivers, this.pieces.tex]) gl.deleteTexture(tex);
    for (const fbo of [this.fbo, this.fine.fbo, this.slopes.fbo]) gl.deleteFramebuffer(fbo);
    for (const b of [this.instances, this.shadowInstances, ...this.grid]) gl.deleteBuffer(b);
    for (const vao of [this.vao, this.farVao, this.shadowVao, this.empty]) gl.deleteVertexArray(vao);
    this.patches.clear();
  }

  /**
   * Its atlases for so many rows of patches (COLS a row; Graphics, "Pieces held"), made anew, every patch forgotten: the heights' and the slopes'
   * (`megabytes`).
   */
  private sized(rows: number) {
    const gl = this.gl;
    if (this.rows) for (const tex of [this.atlas, this.slopes.tex]) gl.deleteTexture(tex);
    const was = gl.getParameter(gl.FRAMEBUFFER_BINDING) as WebGLFramebuffer | null;
    // (Its heights, own and its parent's, and its climate: docs/LAND_UP_CLOSE_PLAN.md phase 1.)
    this.atlas = blank(gl, gl.RGBA32UI, COLS * SIDE, rows * SIDE);
    this.slopes.tex = blank(gl, this.cratered ? gl.RGBA32UI : gl.RG32UI, SLOPE_ATLAS, rows * SLOPES);
    for (const [fbo, tex] of [[this.fbo, this.atlas], [this.slopes.fbo, this.slopes.tex]] as const) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, was);
    this.rows = rows;
    this.forget();
  }
  /** Every patch forgotten, every slot free. */
  private forget() {
    const slots = this.rows * COLS;
    this.patches.clear();
    this.reads.clear();
    this.frozen = null;
    this.free = Array.from({ length: slots }, (_, i) => slots - 1 - i);
  }
  /** What its atlases take on the graphics card, MB. */
  get megabytes(): number {
    return (this.rows * COLS * (this.cratered ? CRATERED_BYTES : PIECE_BYTES)) / 2 ** 20;
  }

  /** How far the map's finer levels must reach, times their own (lod.ts setReach), for every node to have its tiles: some K times its side (farther, or past what their slots hold, a node waits for its own: `prepare`). */
  static reachFor(lod: TerrainLod = TERRAIN_DEFAULTS): number {
    return ((lod.K + 0.5) * GRID) / (40 * 0.85);
  }

  /**
   * This beat: the nodes the eye sees chosen (from `eye` in the gate's land, its view `see`: the far pass's lens and turn), the patches it lacks made,
   * at most `budget`, the coarsest first, then the nearest, each once its map's tiles are there.
   */
  prepare(eye: { x: number; y: number; z: number }, see: readonly number[], now: number, sky: Sky360, lod: TerrainLod = TERRAIN_DEFAULTS, budget = 16, memory = PATCHES, freeze = false) {
    const p = planetMade();
    if (!p) return void (this.count = 0);
    this.beat++;
    const rows = Math.max(1, Math.min(COLS, Math.round(memory / COLS)));
    if (rows !== this.rows || keepsMore(p.map) !== this.cratered) {
      this.cratered = keepsMore(p.map);
      this.sized(rows);
    }
    if (this.bounds?.of !== p.map) {
      this.bounds = { of: p.map, bounds: boundsOf(p.map) };
      this.forget();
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
    // (Where the land's own relief is read under the eye: the far land's from it, relief.ts.)
    cellsOf(pointOf(up, RADIUS), this.eyeCells.cell, this.eyeCells.inside);
    this.seen = { frame, ground, sea: p.sea, lift: [up[0] * eye.y, up[1] * eye.y, up[2] * eye.y], up: [up[0], up[1], up[2]] };
    this.burningNow([up[0], up[1], up[2]], eye.y - ground);
    this.frameNow = { E, frame, toMap, radius, bounds, ground, sea: p.sea };
    const key = `${radius},${lod.K},${lod.finest},${lod.morph},${this.share}`;
    if (this.ranges.key !== key) this.ranges = { key, ...rangesOf(radius, nearer(lod, this.share)) };
    this.apart = apartOf(nearer(lod, this.share));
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
    let used = 0;
    // (Frozen, its debug view's: the pieces chosen then, kept; none made.)
    const held = freeze && this.frozen;
    const drawn = held
      ? this.frozen!
      : selected(toMap(E), radius, ground - p.sea, this.ranges, cull, {
          ready: (n) => this.patches.has(keyOf(n)),
          used: (n) => ((this.patches.get(keyOf(n))!.used = this.beat), used++),
          missing: (node, near) => missing.push({ node, near }),
        });
    if (held)
      for (const { node } of drawn) {
        const patch = this.patches.get(keyOf(node));
        if (patch) patch.used = this.beat;
      }
    this.frozen = freeze ? drawn : null;
    const t1 = performance.now();
    // The patches it lacks, as many as it may a beat.
    missing.sort((a, b) => a.node.depth - b.node.depth || a.near - b.near);
    let made = 0;
    let full = false;
    const waited: TileKey[] = [];
    if (missing.length) {
      const gl = this.gl;
      const was = { fbo: gl.getParameter(gl.FRAMEBUFFER_BINDING), view: gl.getParameter(gl.VIEWPORT) as Int32Array, depth: gl.isEnabled(gl.DEPTH_TEST), blend: gl.isEnabled(gl.BLEND), cull: gl.isEnabled(gl.CULL_FACE) };
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      for (const cap of [gl.DEPTH_TEST, gl.BLEND, gl.CULL_FACE]) gl.disable(cap);
      const { u } = this.maker;
      gl.useProgram(this.maker.p);
      sky.setLand(this.maker);
      gl.uniform1i(u.u_fineHeights!, FINE_UNIT);
      gl.uniform1i(u.u_fineRivers!, FINE_RIVERS_UNIT);
      // (Its own on both units before its first draw: others draw by them too, the cockpit's HUD by the rivers'. A picture of colours left where a program
      // reads whole numbers has the card refuse the draw: the beat's first piece kept the heights of whichever had its slot before, spikes, 2026-12-17.)
      for (const [unit, tex] of [[FINE_UNIT, this.fine.tex], [FINE_RIVERS_UNIT, this.fine.rivers]] as const) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D, tex);
      }
      gl.activeTexture(gl.TEXTURE0);
      gl.bindVertexArray(this.empty);
      const levels = p.lod.levels ? LEVELS : 0;
      for (const { node } of missing) {
        if (made >= budget) break;
        const reads = this.readsOf(node, levels, p.map.radiusKm);
        if (!p.lod.holdsAll(reads)) {
          waited.push(...reads);
          continue;
        }
        const slot = this.free.pop() ?? this.evict();
        if (slot === undefined) {
          full = true;
          break;
        }
        const f = patchFrame(node, fromMap);
        const [x0, y0] = [(slot % COLS) * SIDE, Math.floor(slot / COLS) * SIDE];
        gl.viewport(x0, y0, SIDE, SIDE);
        landFrom(gl, u, f.middle, faceWay(node.face, ...gridAt(node, GRID / 2, GRID / 2)), levels ? exactRead(node, p.map.radiusKm, turn) : null, spacingOf(node.depth, RADIUS) * GRID);
        gl.uniform3f(u.u_along!, ...f.along);
        gl.uniform3f(u.u_across!, ...f.across);
        gl.uniform2i(u.u_origin!, x0, y0);
        gl.uniform4i(u.u_depth!, node.depth, levelOf(node.depth, levels), levelOf(Math.max(0, node.depth - 1), levels), 0);
        gl.uniform2f(u.u_spacing!, spacingOf(node.depth, RADIUS), spacingOf(Math.max(0, node.depth - 1), RADIUS));
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        // Its slopes at twice its resolution: its heights so (none read meanwhile: they are what is drawn into), then its slopes from them.
        gl.activeTexture(gl.TEXTURE0 + FINE_RIVERS_UNIT);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.activeTexture(gl.TEXTURE0 + FINE_UNIT);
        gl.bindTexture(gl.TEXTURE_2D, null);
        gl.uniform1i(u.u_pass!, 1);
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.fine.fbo);
        gl.viewport(0, 0, SLOPES + 2, SLOPES + 2);
        gl.uniform2i(u.u_origin!, 0, 0);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindTexture(gl.TEXTURE_2D, this.fine.tex);
        gl.activeTexture(gl.TEXTURE0 + FINE_RIVERS_UNIT);
        gl.bindTexture(gl.TEXTURE_2D, this.fine.rivers);
        gl.activeTexture(gl.TEXTURE0);
        gl.uniform1i(u.u_pass!, 2);
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.slopes.fbo);
        const [s0, t0] = [(slot % COLS) * SLOPES, Math.floor(slot / COLS) * SLOPES];
        gl.viewport(s0, t0, SLOPES, SLOPES);
        gl.uniform2i(u.u_origin!, s0, t0);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.uniform1i(u.u_pass!, 0);
        gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
        this.patches.set(keyOf(node), { node, frame: f, slot, made: now, used: this.beat });
        made++;
        this.version++;
        if (node.depth <= SHADOW_DEPTH) this.broad++;
      }
      gl.bindVertexArray(null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, was.fbo);
      gl.viewport(was.view[0]!, was.view[1]!, was.view[2]!, was.view[3]!);
      if (was.depth) gl.enable(gl.DEPTH_TEST);
      if (was.blend) gl.enable(gl.BLEND);
      if (was.cull) gl.enable(gl.CULL_FACE);
    }
    // (The tiles the nodes still waiting read, asked for besides the levels' own, and kept for them: the coarsest and nearest nodes' first; none once none waits.)
    p.lod.also(waited, now);
    // (No room for one: drawn in detail less far from the next beat on, so that none is left out; further again once there is.)
    if (!held) this.share = shareFor(this.share, lod.K, { room: this.rows * COLS, used, waiting: missing.length - made, full });
    const t2 = performance.now();
    // Each quarter drawn, placed from the eye; the nearest first, by how near it may come (its middle less its half and the most the land rises
    // or falls), so that a range of the depth that ends short draws those alone (`draw`'s `upTo`).
    const quarters: { near: number; depth: number; values: number[] }[] = [];
    this.windows(toMap(E));
    for (const { node, quarters: q } of drawn) {
      const patch = this.patches.get(keyOf(node));
      if (!patch) continue;
      const window = this.pieces.faces.indexOf(node.face);
      if (window >= 0) markPiece(this.pieces.maps[window]!, this.pieces.bases[window]!, this.pieces.depth, node, q, pieceCode(patch.slot, node.depth, (now - patch.made) / FADE));
      const { middle, along, across } = patch.frame;
      const L = Math.hypot(...middle);
      const from = [0, 1, 2].map((i) => (middle[i]! / L) * RADIUS - E[i]!);
      const fade = Math.min(1, (now - patch.made) / FADE);
      // (Which of its volcanoes lie on it, a bit each after its depth: the rest of the land asks none of them, fire.ts.)
      if (patch.fires?.of !== this.burning.near) patch.fires = { of: this.burning.near, mask: this.burning.near.length ? firesOn(patch, node.depth, this.burning.near) : 0 };
      const told = node.depth + 64 * patch.fires.mask;
      const near = Math.hypot(...from) - nodeSide(node.depth, RADIUS) * 0.8 - REACHES;
      // (Its parent's slopes too, as it turns into it: the parent is there, the quadtree went through it this beat.)
      const parent = node.depth > 0 ? (this.patches.get(keyOf({ face: node.face, depth: node.depth - 1, i: node.i >> 1, j: node.j >> 1 }))?.slot ?? -1) : -1;
      for (let k = 0; k < 4; k++) if (q & (1 << k)) quarters.push({ near, depth: node.depth, values: [...middle, told, ...along, quarterCode(k, node), ...across, fade, ...from, slotCode(patch.slot, parent)] });
    }
    this.tellWindows();
    // (Those drawn by the far part of its program after those of the near one: landParts.ts farFrom.)
    const deep = farFrom((d) => spacingOf(d, RADIUS), BIG_FORMS);
    quarters.sort((a, b) => Number(a.depth <= deep) - Number(b.depth <= deep) || a.near - b.near);
    this.split = quarters.findIndex((x) => x.depth <= deep);
    if (this.split < 0) this.split = quarters.length;
    if (quarters.length * INSTANCE > this.data.length) this.data = new Float32Array(2 ** Math.ceil(Math.log2(quarters.length * INSTANCE)));
    quarters.forEach((x, i) => this.data.set(x.values, i * INSTANCE));
    this.nears = quarters.map((x) => x.near);
    const count = quarters.length;
    this.count = count;
    this.ms = { chosen: t1 - t0, made: t2 - t1, placed: performance.now() - t2 };
    this.counts = { nodes: drawn.length, quarters: count, patches: this.patches.size, made, missing: missing.length - made, broad: missing.filter(({ node }) => node.depth <= SHADOW_DEPTH && !this.patches.has(keyOf(node))).length, tiles: p.lod.lacking(waited).length };
  }

  /** This beat's windows (drawnLand.ts): a face's each, the eye over it or near it, emptied. */
  private windows(eye: V3) {
    const p = this.pieces;
    [p.faces, p.bases] = [[], []];
    for (let face = 0; face < 6 && p.faces.length < WINDOWS; face++) {
      const base = windowAt(eye, face, p.depth);
      if (!base) continue;
      p.maps[p.faces.length]!.fill(0);
      p.faces.push(face);
      p.bases.push(base);
    }
  }
  /** And told to the graphics card, once written. */
  private tellWindows() {
    const { gl, pieces: p } = this;
    gl.activeTexture(gl.TEXTURE0 + PIECES_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, p.tex);
    p.faces.forEach((_, k) => gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, k, WINDOW, WINDOW, 1, gl.RED_INTEGER, gl.UNSIGNED_INT, p.maps[k]!));
    gl.activeTexture(gl.TEXTURE0);
  }
  /** What a program that stands things on the land as it is drawn (drawnLand.ts drawnGlsl) is given, the program in use. */
  stand(u: Made['u']) {
    const { gl, pieces: p } = this;
    gl.activeTexture(gl.TEXTURE0 + PIECES_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, p.tex);
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_pieces!, PIECES_UNIT);
    gl.uniform1i(u.u_atlas!, ATLAS_UNIT);
    gl.uniform2iv(u.u_windows!, Array.from({ length: WINDOWS }, (_, k) => p.bases[k] ?? [0, 0]).flat());
    gl.uniform1i(u.u_windowDepth!, p.depth);
    gl.uniform1fv(u.u_range!, this.ranges.range.map((r) => (Number.isFinite(r) ? r : 1e30)));
    gl.uniform1fv(u.u_start!, this.ranges.start);
    gl.uniform1f(u.u_level!, this.seen?.ground ?? 0);
  }
  /** Where a block of the woods lies in its face's window (drawnLand.ts blockOn); in none: its window's number -1. */
  blockAt(face: number, i: number, j: number, out: Float32Array): Float32Array {
    const window = this.pieces.faces.indexOf(face);
    if (window >= 0 && this.seen) return blockOn(i, j, this.pieces.bases[window]!, this.pieces.depth, window, out);
    out[3] = -1;
    return out;
  }

  /** The map's tiles a node waiting is made from (terrain.ts tilesRead), worked out once. */
  private readsOf(n: Node, levels: number, radiusKm: number): readonly TileKey[] {
    let reads = this.reads.get(keyOf(n));
    if (!reads) {
      if (this.reads.size > 4000) this.reads.clear();
      this.reads.set(keyOf(n), (reads = tilesRead(n, levels, radiusKm)));
    }
    return reads;
  }

  /** A slot given up: the patch used longest ago, if not this beat. */
  private evict(): number | undefined {
    let oldest: [number, Patch] | null = null;
    for (const entry of this.patches) if (entry[1].used < this.beat && (!oldest || entry[1].used < oldest[1].used)) oldest = entry;
    if (!oldest) return undefined;
    this.patches.delete(oldest[0]);
    return oldest[1].slot;
  }

  /**
   * Drawn, its program (glTrial.ts's far land's, with TERRAIN_VS) in use with its view, as far as `upTo` (its quarters by how near they may come). It
   * is the ground at one's feet too (docs/PLANET_TERRAIN_PLAN.md phase 5: the near land has none of its own, nor sinks it any more).
   */
  draw(u: Made['u'], upTo = Infinity, part: 'near' | 'far' | 'both' = 'both') {
    if (!this.count || !this.seen) return;
    // (Only those that may come within this range of the depth: each part's the nearest first.)
    const within = (from: number, to: number) => {
      let shown = to - from;
      if (upTo < Infinity) for (shown = 0; from + shown < to && this.nears[from + shown]! < upTo; ) shown++;
      return shown;
    };
    const near = part === 'far' ? 0 : within(0, this.split);
    const far = part === 'near' ? 0 : within(this.split, this.count);
    if (!near && !far) return;
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    gl.activeTexture(gl.TEXTURE0 + SLOPES_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.slopes.tex);
    gl.activeTexture(gl.TEXTURE0);
    this.feed(u);
    gl.bindVertexArray(this.vao);
    // (Sent once a beat: it is drawn in each range of the depth it reaches.)
    if (this.sent !== this.beat) {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
      if (gl.getBufferParameter(gl.ARRAY_BUFFER, gl.BUFFER_SIZE) < this.count * INSTANCE * 4) gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data, 0, this.count * INSTANCE);
      this.sent = this.beat;
    }
    if (near) gl.drawElementsInstanced(gl.TRIANGLES, this.indices, gl.UNSIGNED_SHORT, 0, near);
    if (far) {
      // (From where the far ones start in the same buffer: WebGL2 has no first instance to give.)
      gl.bindVertexArray(this.farVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
      for (let k = 0; k < 4; k++) gl.vertexAttribPointer(1 + k, 4, gl.FLOAT, false, INSTANCE * 4, (this.split * INSTANCE + k * 4) * 4);
      gl.drawElementsInstanced(gl.TRIANGLES, this.indices, gl.UNSIGNED_SHORT, 0, far);
    }
    gl.bindVertexArray(null);
  }

  /** The eye's frame, lift and up, as its vertex shader has them: for a pass over the window that works out what it would (glLandOnce.ts B). */
  frameFor(u: Made['u']) {
    const seen = this.seen;
    if (!seen) return;
    const gl = this.gl;
    if (u.u_eyeFrame) gl.uniformMatrix3fv(u.u_eyeFrame, false, seen.frame.flat());
    if (u.u_lift) gl.uniform3f(u.u_lift, ...seen.lift);
    if (u.u_up) gl.uniform3f(u.u_up, ...seen.up);
    putFires(gl, u, pointOf(seen.up, RADIUS), this.burning.near);
  }
  /** What its vertex shader is given each beat (`draw`'s and `shadow`'s). */
  private feed(u: Made['u']) {
    const gl = this.gl;
    const seen = this.seen!;
    gl.uniform1i(u.u_atlas!, ATLAS_UNIT);
    if (u.u_slopes) gl.uniform1i(u.u_slopes, SLOPES_UNIT);
    gl.uniformMatrix3fv(u.u_eyeFrame!, false, seen.frame.flat());
    gl.uniform1fv(u.u_range!, this.ranges.range.map((r) => (Number.isFinite(r) ? r : 1e30)));
    gl.uniform1fv(u.u_start!, this.ranges.start);
    gl.uniform2f(u.u_terrain!, seen.ground, seen.sea);
    gl.uniform3f(u.u_lift!, ...seen.lift);
    putFires(gl, u, pointOf(seen.up, RADIUS), this.burning.near);
    gl.uniform3iv(u.u_cell!, this.eyeCells.cell);
    gl.uniform3fv(u.u_in!, this.eyeCells.inside);
  }

  /**
   * The land's own shadow (docs/PLANET_TERRAIN_PLAN.md phase 7; glTrial.ts shade): its pieces in the sun's box `light` (from the eye, as `draw`'s
   * view is), none finer than `SHADOW_DEPTH` (some 30 m between their points: as fine as its map), whatever the eye sees, drawn by a program of
   * its vertex shader (its depth's).
   */
  shadow(u: Made['u'], light: readonly number[]) {
    const a = this.frameNow;
    if (!a || !this.seen) return;
    const row = (r: number) => [light[r]!, light[4 + r]!, light[8 + r]!, light[12 + r]!];
    const planes = [[0, 1], [0, -1], [1, 1], [1, -1]].map(([axis, sign]) => {
      const [w, b] = [row(3), row(axis!)];
      const n = [0, 1, 2].map((i) => w[i]! + sign! * b[i]!);
      const inTrial: V3 = [0, 1, 2].map((i) => a.frame[0]![i]! * n[0]! + a.frame[1]![i]! * n[1]! + a.frame[2]![i]! * n[2]!) as unknown as V3;
      const long = Math.hypot(...inTrial);
      const m = a.toMap(inTrial);
      const d = w[3]! + sign! * b[3]! - (inTrial[0] * a.E[0] + inTrial[1] * a.E[1] + inTrial[2] * a.E[2]);
      return [m[0] / long, m[1] / long, m[2] / long, d / long] as const;
    });
    const cull: Culling = { heights: (n) => [a.bounds.of(n).low + LIFT[0], a.bounds.of(n).high + LIFT[1]], lowest: a.bounds.lowest + LIFT[0], planes };
    const ranges = { range: this.ranges.range.map((r, d) => (d > SHADOW_DEPTH ? -1 : r)), start: this.ranges.start };
    const drawn = selected(a.toMap(a.E), a.radius, a.ground - a.sea, ranges, cull, {
      ready: (n) => this.patches.has(keyOf(n)),
      used: (n) => void (this.patches.get(keyOf(n))!.used = this.beat),
      missing: () => {},
    });
    const values: number[] = [];
    for (const { node, quarters: q } of drawn) {
      const patch = this.patches.get(keyOf(node));
      if (!patch) continue;
      const { middle, along, across } = patch.frame;
      const L = Math.hypot(...middle);
      const from = [0, 1, 2].map((i) => (middle[i]! / L) * RADIUS - a.E[i]!);
      for (let k = 0; k < 4; k++) if (q & (1 << k)) values.push(...middle, node.depth, ...along, k, ...across, 1, ...from, patch.slot);
    }
    this.shadowCount = values.length / INSTANCE;
    if (!this.shadowCount) return;
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + ATLAS_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    gl.activeTexture(gl.TEXTURE0);
    this.feed(u);
    gl.bindVertexArray(this.shadowVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.shadowInstances);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(values), gl.DYNAMIC_DRAW);
    gl.drawElementsInstanced(gl.TRIANGLES, this.indices, gl.UNSIGNED_SHORT, 0, this.shadowCount);
    gl.bindVertexArray(null);
  }

  /** Its quarters that come within so far of the eye alone (what stands before the gate's lights, glTrial.ts hide), drawn by a program of its vertex shader. */
  drawWithin(u: Made['u'], within: number) {
    this.draw(u, within - REACHES);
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
  // (The 12 of each depth nearest the eye: the held ones round where one was before, far off on the chart, differ by its stretch.)
  const near = (n: Node) => {
    const { x, z } = flatAt(wayOf(patchFrame(n, fromMap), GRID / 2, GRID / 2).d);
    return Math.hypot(x, z);
  };
  return depths.map((depth) => {
    const nodes = t
      .held()
      .filter((n) => n.depth === depth)
      .map((n) => [near(n), n] as const)
      .sort((a, b) => a[0] - b[0])
      .slice(0, 12)
      .map(([, n]) => n);
    let [worst, sum, count, from] = [0, 0, 0, Infinity];
    let there: unknown = null;
    for (const n of nodes) {
      const heights = t.readBack(n)!;
      const f = patchFrame(n, fromMap);
      for (let y = 0; y < SIDE; y += 2)
        for (let x = 0; x < SIDE; x += 2) {
          const { d } = wayOf(f, x - BORDER, y - BORDER);
          const { x: fx, z: fz } = flatAt(d);
          // (The finest against the land walked on, groundAt: its corners, the same rule; the rest against heightAt.)
          const walkedAt = depth === LEAF ? groundAt : heightAt;
          const overWaters = (px: number, pz: number) => Math.max(walkedAt(px, pz), surfaceAt(px, pz));
          const cpu = overWaters(fx, fz);
          const diff = Math.abs(heights[(y * SIDE + x) * 2]! - cpu);
          // (Where it is worst: the card's and the processor's there and either side, to tell which is off.)
          if (diff > worst && x > 0 && x < SIDE - 1) {
            const card = [-1, 0, 1].map((k) => Math.round(heights[(y * SIDE + x + k) * 2]! * 100) / 100);
            const cpus = [-1, 0, 1].map((k) => {
              const q = flatAt(wayOf(f, x - BORDER + k, y - BORDER).d);
              return Math.round(overWaters(q.x, q.z) * 100) / 100;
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
 * The gaps in a picture of the land with what is behind it magenta (RGBA, its first row at the bottom, as WebGL reads it), in pixels from the top left:
 * every pixel under the skyline (a dozen of land over it in its column, not a treetop) that is magenta with land just under it, or gone some way from
 * what is round it to magenta. (A gap between two pieces is often one of a pixel's four samples wide: counted by whole pixels alone, none was found in
 * views that had hundreds, 2026-12-12.)
 */
export function gapsIn(px: Uint8Array, w: number, h: number): [number, number][] {
  const at = (x: number, y: number) => ((h - 1 - y) * w + x) * 4;
  const magenta = (i: number) => px[i]! > 240 && px[i + 1]! < 15 && px[i + 2]! > 240;
  const pink = (x: number, y: number) => px[at(x, y)]! + px[at(x, y) + 2]! - 2 * px[at(x, y) + 1]!;
  const out: [number, number][] = [];
  for (let x = 2; x < w - 2; x++)
    for (let y = 0, run = 0, since = h; y < h - 2; y++) {
      const i = at(x, y);
      if (since === h) {
        run = magenta(i) ? 0 : run + 1;
        if (run === 12) since = y + 2;
        continue;
      }
      if (magenta(i)) {
        if ([1, 2, 3].some((k) => y + k < h && !magenta(at(x, y + k)))) out.push([x, y]);
        continue;
      }
      // (Pinker than both sides of it, two pixels off, one way or the other: else no gap runs through it.)
      const over = pink(x, y) - 20;
      if (y < since || !((over > pink(x, y - 2) && over > pink(x, y + 2)) || (over > pink(x - 2, y) && over > pink(x + 2, y)))) continue;
      const ring: number[] = [];
      for (let k = -2; k <= 2; k++) ring.push(at(x + k, y - 2), at(x + k, y + 2), at(x - 2, y + k), at(x + 2, y + k));
      if (ring.some(magenta)) continue;
      const round = [0, 1, 2].map((c) => ring.map((j) => px[j + c]!).sort((a, b) => a - b)[10]!);
      const to = [255 - round[0]!, -round[1]!, 255 - round[2]!];
      const by = round.map((v, c) => px[i + c]! - v);
      const share = (to[0]! * by[0]! + to[1]! * by[1]! + to[2]! * by[2]!) / (to[0]! ** 2 + to[1]! ** 2 + to[2]! ** 2);
      // (Towards magenta alone: a paler or darker stone goes another way.)
      const aside = Math.hypot(...to.map((v, c) => by[c]! - share * v));
      if (share > 0.2 && aside < 0.35 * share * Math.hypot(...to)) out.push([x, y]);
    }
  return out;
}
/**
 * The console's check for holes and sparkles (docs/PLANET_TERRAIN_PLAN.md phase 3), with ?holes (the clear magenta, no sky): the next frame read back
 * whole, its gaps counted (`gapsIn`), and where the first few are, in pixels from the top left. From the console: await globalThis.terrainHoles().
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
        const gaps = gapsIn(px, w, h);
        done({ width: w, height: h, holes: gaps.length, at: gaps.slice(0, 8) });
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
