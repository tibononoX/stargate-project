// The finer levels' tiles made on the graphics card (tileGlsl.ts, tileLists.ts; the owner's request, 2026-12-09): the planet's first level and its plan
// given to the card once (five textures of its cells' numbers, its summers by latitude, its plates), then each tile its lists (some texels) and one draw
// of its 66 by 66 cells into a float picture, its land then its water (two draws), read back as the processor's own tile (globeMap.ts tileOf): whoever asks
// (mapWorker.ts, surfaceWorker.ts) has the same arrays either way. On a canvas of its own, off the page where there is one. None where the card
// cannot draw into float pictures (EXT_color_buffer_float) or its program will not compile: the processor's then, as while its program compiles.
// Its program is the costly part (some 3 s to compile; the owner's Floorp, 2026-12-09: "became very slow since the gpu migration"): Firefox compiles
// on the thread that draws every canvas and keeps nothing between two loads, where Chrome compiles aside and keeps it. So: ONE canvas and one program
// for all the planets a worker ever makes (`Card`: a new planet is new textures, never a new program; mapClient.ts keeps its worker from one world
// to the next); its program never waited for (asked whether it is done only when that cannot wait: KHR_parallel_shader_compile's status, or a
// fence behind it, lib/glProgram.ts's way), and asked for as soon as its worker starts (`prepareCard`); and where the browser does not compile
// aside, ONE card for the whole page, the map's worker's: whoever else needs tiles (the baked ground's workers, surfaceWorker.ts) is sent them
// from it (mapClient.ts `bake`) and compiles nothing (six more programs, each compiled in turn, held Floorp's page some 15 s a world: measured
// there, 2026-12-09). Where it compiles aside (Chrome, Edge), those workers have a card each as well: their tiles' lists are made side by side.
import { jetsOf } from './climate.ts';
import { CHANNELS, COOLING, ownSalt, TILE_SIDE, TILE_WATER, WET, type GlobeMap, type MapPlan, type TileKey } from './globeMap.ts';
import { DOMES } from './marks.ts';
import { DISTRICT_SCALES } from './shapes.ts';
import { LIST_WIDE, PLATES, TILE_FS, TILE_VS } from './tileGlsl.ts';
import { RECTS, RIVER_LEVELS, tileLists } from './tileLists.ts';
import { RIVERS_KEPT, TRIBUTARIES } from './valleys.ts';

type GL = WebGL2RenderingContext;

/** The card as this worker (or this page) has it: its canvas's context, its one program, whose planet its textures hold. */
type Card = {
  gl: GL;
  program: WebGLProgram;
  shaders: WebGLShader[];
  /** The browser compiles aside and says when it is done; else a fence behind its program, passed once it is. */
  aside: { COMPLETION_STATUS_KHR: number } | null;
  fence: WebGLSync | null;
  state: 'compiling' | 'ready' | 'broken';
  loc: Map<string, WebGLUniformLocation | null>;
  /** Its lists' texture's rows, and what is copied into it. */
  rows: number;
  scratch: Float32Array;
  /** The planet's own textures (deleted for the next planet's), and whose they are. */
  planet: WebGLTexture[];
  owner: TileMaker | null;
};
/** This worker's card: undefined till asked for, null where there is none. */
let card: Card | null | undefined;

/** `alone`: for the map's worker, the page's one; else for one of several workers at once, which has a card only where the browser compiles aside. */
function cardHere(alone = true): Card | null {
  if (card !== undefined) return card;
  card = null;
  try {
    const canvas = typeof OffscreenCanvas !== 'undefined' ? new OffscreenCanvas(TILE_SIDE, TILE_SIDE) : typeof document !== 'undefined' ? Object.assign(document.createElement('canvas'), { width: TILE_SIDE, height: TILE_SIDE }) : null;
    const gl = canvas?.getContext('webgl2', { antialias: false, depth: false, stencil: false, alpha: false, preserveDrawingBuffer: false }) as GL | null | undefined;
    if (!gl || !gl.getExtension('EXT_color_buffer_float')) return null;
    // Its program asked for, never waited for (asking how it went waits for the card).
    const aside = gl.getExtension('KHR_parallel_shader_compile') as Card['aside'];
    if (!alone && !aside) {
      // (Nothing compiled: the context given back.)
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return null;
    }
    const program = gl.createProgram()!;
    const shaders = ([[gl.VERTEX_SHADER, TILE_VS], [gl.FRAGMENT_SHADER, TILE_FS]] as const).map(([type, source]) => {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
      return shader;
    });
    gl.linkProgram(program);
    const fence = aside ? null : gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    card = { gl, program, shaders, aside, fence, state: 'compiling', loc: new Map(), rows: 0, scratch: new Float32Array(0), planet: [], owner: null };
  } catch (e) {
    console.warn('The finer levels stay on the processor:', e);
  }
  return card;
}
/** Whether the card's program is there, without ever waiting for it: once it is, what is the same for every planet set up. */
function cardReady(c: Card): boolean {
  const { gl, program } = c;
  if (c.state !== 'compiling') return c.state === 'ready';
  if (gl.isContextLost()) return false;
  if (c.aside ? !gl.getProgramParameter(program, c.aside.COMPLETION_STATUS_KHR) : c.fence !== null && gl.getSyncParameter(c.fence, gl.SYNC_STATUS) !== gl.SIGNALED) return false;
  if (c.fence) gl.deleteSync(c.fence);
  c.fence = null;
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    c.state = 'broken';
    console.warn('The tiles’ program does not compile; the finer levels stay on the processor:', gl.getProgramInfoLog(program), ...c.shaders.map((s) => gl.getShaderInfoLog(s)));
    return false;
  }
  try {
    gl.useProgram(program);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.pixelStorei(gl.PACK_ALIGNMENT, 1);
    // Its lists' texture; its picture, its land then its water (one a draw: tileGlsl.ts u_pass).
    gl.activeTexture(gl.TEXTURE4);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    nearest(gl, gl.TEXTURE_2D);
    gl.uniform1i(at(c, 'u_lists'), 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer());
    gl.activeTexture(gl.TEXTURE7);
    const picture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, picture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, TILE_SIDE, TILE_SIDE);
    nearest(gl, gl.TEXTURE_2D);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, picture, 0);
    gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error('its pictures cannot be drawn into');
    gl.viewport(0, 0, TILE_SIDE, TILE_SIDE);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.uniform1i(at(c, 'u_zero'), 0);
    c.state = 'ready';
  } catch (e) {
    c.state = 'broken';
    console.warn('The finer levels stay on the processor:', e);
  }
  return c.state === 'ready';
}
/** The card's program asked for ahead of the first planet: compiled while its map is made. Whether the browser compiles it aside (false: no card, too). */
export function prepareCard(): boolean {
  return !!cardHere()?.aside;
}
function at(c: Card, name: string) {
  if (!c.loc.has(name)) c.loc.set(name, c.gl.getUniformLocation(c.program, name));
  return c.loc.get(name)!;
}
function nearest(gl: GL, target: number) {
  gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
  gl.texParameteri(target, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  gl.texParameteri(target, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(target, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
}

export class TileMaker {
  /** How long its last tile took: its lists on the processor, its draw and its reading back, ms. */
  last = { lists: 0, draw: 0 };

  /**
   * A maker for a planet, or none where the card cannot (or there is no canvas: tests). `alone`: this worker is the map's, whose card is the page's
   * one where the browser does not compile aside; one of several at once (surfaceWorker.ts) has a card only where it does.
   */
  static for(plan: MapPlan, base: GlobeMap, alone = true): TileMaker | null {
    const c = cardHere(alone);
    return c && c.state !== 'broken' ? new TileMaker(c, plan, base) : null;
  }

  private constructor(
    private readonly card: Card,
    private readonly plan: MapPlan,
    private readonly base: GlobeMap,
  ) {}

  /** Whether it will never make a tile again: its program did not compile, or the card has been lost. */
  get gone(): boolean {
    return this.card.state === 'broken' || this.card.gl.isContextLost();
  }
  /** Whether its tiles can be made now: the card's program there, the planet given to the card (the last planet's textures let go). */
  get ready(): boolean {
    const c = this.card;
    if (!cardReady(c)) return false;
    if (c.owner === this) return true;
    try {
      this.setUp();
      c.owner = this;
    } catch (e) {
      c.state = 'broken';
      console.warn('The finer levels stay on the processor:', e);
    }
    return c.owner === this;
  }
  private setUp() {
    const { card: c, plan, base } = this;
    const { gl } = c;
    const n = base.size * base.size * 6;
    for (const t of c.planet.splice(0)) gl.deleteTexture(t);
    // The first level: its cells; what its rivers' rock raised, its settled ground, its lakes, its water's surface; its salt, its belts' rain, its lake
    // districts' share and kind; its marks of deep time: its benches; its loess, inselbergs and scablands; its coasts and
    // its sea's floor.
    const planes = (values: ArrayLike<number>[]) => {
      const out = new Float32Array(n * 4);
      values.forEach((v, k) => {
        for (let i = 0; i < n; i++) out[i * 4 + k] = v[i]!;
      });
      return out;
    };
    const layers = (unit: number, name: string, values: Float32Array) => {
      gl.activeTexture(gl.TEXTURE0 + unit);
      const tex = gl.createTexture()!;
      c.planet.push(tex);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
      gl.texImage3D(gl.TEXTURE_2D_ARRAY, 0, gl.RGBA32F, base.size, base.size, 6, 0, gl.RGBA, gl.FLOAT, values);
      nearest(gl, gl.TEXTURE_2D_ARRAY);
      gl.uniform1i(at(c, name), unit);
    };
    layers(0, 'u_cells', base.cells);
    layers(1, 'u_planeB', planes([plan.raised, plan.settled, plan.lakes, plan.surface]));
    layers(2, 'u_planeC', planes([plan.salt, plan.baseRain, plan.shapes.lakeShare, plan.shapes.district]));
    layers(5, 'u_planeD', plan.benches);
    layers(6, 'u_planeE', plan.mantle);
    layers(8, 'u_planeF', plan.shelves);
    gl.activeTexture(gl.TEXTURE3);
    const summers = gl.createTexture()!;
    c.planet.push(summers);
    gl.bindTexture(gl.TEXTURE_2D, summers);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, plan.summers.length, 1, 0, gl.RED, gl.FLOAT, plan.summers);
    nearest(gl, gl.TEXTURE_2D);
    gl.uniform1i(at(c, 'u_summers'), 3);
    // What is the planet's, whatever the tile.
    const { land } = plan;
    gl.uniform1i(at(c, 'u_size'), base.size);
    gl.uniform1f(at(c, 'u_radiusKm'), plan.radiusKm);
    gl.uniform1f(at(c, 'u_peak'), land.peak);
    gl.uniform1f(at(c, 'u_lapse'), land.lapse);
    gl.uniform1i(at(c, 'u_saltN'), land.salt % 997);
    gl.uniform1i(at(c, 'u_own'), ownSalt(land));
    gl.uniform1f(at(c, 'u_level'), plan.level);
    gl.uniform4f(at(c, 'u_standing'), plan.inside, plan.up, plan.down, plan.scale);
    gl.uniform1f(at(c, 'u_spread'), plan.spread);
    gl.uniform1f(at(c, 'u_tropics'), plan.tropics);
    gl.uniform1f(at(c, 'u_lastJet'), plan.jets === 0 ? -1 : jetsOf(plan.tropics, plan.jets).at(-1)!);
    gl.uniform1f(at(c, 'u_spin'), plan.retrograde ? -1 : 1);
    gl.uniform4f(at(c, 'u_sunward'), ...(plan.sunward ?? ([0, 1, 0] as const)), plan.sunward ? 1 : 0);
    gl.uniform2f(at(c, 'u_ice'), COOLING[plan.history.iceAges], plan.history.iceAges === 'none' && plan.history.climate !== 'frozen' ? 0 : 1);
    const plates = plan.plates.slice(0, PLATES);
    gl.uniform1i(at(c, 'u_plates'), plates.length);
    if (plates.length) {
      gl.uniform4fv(at(c, 'u_plateAt'), plates.flatMap((p) => [...p.at, p.weight]));
      gl.uniform4fv(at(c, 'u_plateSpin'), plates.flatMap((p) => [...p.spin, p.continent ? 1 : 0]));
    }
  }

  /** A tile, as globeMap.ts tileOf gives it: its land, and its water into `water`. None while its program compiles or if the card has been lost: the processor makes it then. */
  tile(key: TileKey, water: Float32Array | null = null): Float32Array | null {
    const { card: c, plan, base } = this;
    const { gl } = c;
    if (gl.isContextLost() || !this.ready) return null;
    const t0 = performance.now();
    const lists = tileLists(plan, base, key);
    const { setup } = lists;
    const t1 = performance.now();
    // Its lists, as many rows of the texture as they take.
    const rows = Math.max(1, Math.ceil(lists.used / LIST_WIDE));
    gl.activeTexture(gl.TEXTURE4);
    if (rows > c.rows) {
      c.rows = Math.max(64, 2 ** Math.ceil(Math.log2(rows)));
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, LIST_WIDE, c.rows, 0, gl.RGBA, gl.FLOAT, null);
      c.scratch = new Float32Array(LIST_WIDE * c.rows * 4);
    }
    c.scratch.set(lists.texels.subarray(0, lists.used * 4));
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, LIST_WIDE, rows, gl.RGBA, gl.FLOAT, c.scratch, 0);
    const [rects, rectsAt] = [new Int32Array(RIVER_LEVELS * RECTS * 4), new Int32Array(RIVER_LEVELS * RECTS * 2)];
    lists.rects.forEach((level, l) =>
      level.forEach((r, k) => {
        rects.set([r.face, r.i0, r.j0, r.w], (l * RECTS + k) * 4);
        rectsAt.set([r.h, r.at], (l * RECTS + k) * 2);
      }),
    );
    gl.uniform4iv(at(c, 'u_rects'), rects);
    gl.uniform2iv(at(c, 'u_rectsAt'), rectsAt);
    gl.uniform1i(at(c, 'u_streams'), Math.min(TRIBUTARIES, key.level - 1));
    gl.uniform2i(at(c, 'u_volcanoes'), ...lists.volcanoes);
    gl.uniform2i(at(c, 'u_fans'), ...lists.fans);
    gl.uniform2i(at(c, 'u_mouths'), ...lists.mouths);
    gl.uniform4i(at(c, 'u_tile'), key.level, key.face, key.i, key.j);
    gl.uniform1f(at(c, 'u_G'), setup.G);
    gl.uniform1f(at(c, 'u_box'), setup.box);
    gl.uniform1f(at(c, 'u_cellRad'), setup.cellRad);
    gl.uniform1f(at(c, 'u_step'), setup.step);
    gl.uniform1f(at(c, 'u_faceSide'), setup.faceSide);
    const f = setup.finer;
    gl.uniform1iv(at(c, 'u_finer'), [f.warp, f.crust, f.interior, f.floor, f.worn, f.swell, f.rough, f.rift]);
    gl.uniform1iv(at(c, 'u_districtG'), DISTRICT_SCALES.map((g) => Math.max(1, Math.round(setup.faceSide / g))));
    gl.uniform1i(at(c, 'u_domesG'), Math.max(1, Math.round(setup.faceSide / DOMES.spacing)));
    const out = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    gl.uniform1i(at(c, 'u_pass'), 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.readPixels(0, 0, TILE_SIDE, TILE_SIDE, gl.RGBA, gl.FLOAT, out);
    if (water) {
      // (Its water as the card draws it, then a picture for each river of the land near one, where asked for: globeMap.ts NEAR.)
      const each = TILE_SIDE * TILE_SIDE * WET;
      for (let pass = 1; pass <= (water.length >= TILE_WATER ? 1 + RIVERS_KEPT : 1); pass++) {
        gl.uniform1i(at(c, 'u_pass'), pass);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.readPixels(0, 0, TILE_SIDE, TILE_SIDE, gl.RGBA, gl.FLOAT, water.subarray((pass - 1) * each, pass * each));
      }
    }
    this.last = { lists: t1 - t0, draw: performance.now() - t1 };
    return gl.isContextLost() ? null : out;
  }
}
