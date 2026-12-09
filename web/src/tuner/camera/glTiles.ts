// The finer levels' tiles made on the graphics card (tileGlsl.ts, tileLists.ts; the owner's request, 2026-12-09): the planet's first level and its plan
// given to the card once (three textures of its cells' numbers, its warmth by latitude, its plates), then each tile its lists (some texels) and one draw
// of its 66 by 66 cells into two float pictures, its land and its water, read back as the processor's own tile (globeMap.ts tileOf): whoever asks
// (mapWorker.ts, surfaceWorker.ts) has the same arrays either way. On a canvas of its own, off the page where there is one. None where the card
// cannot draw into float pictures (EXT_color_buffer_float) or its program will not compile: the processor's then, as while its program compiles (some
// seconds the first time a browser sees it, aside where the browser can: KHR_parallel_shader_compile; kept by the browser after that).
import { jetsOf } from './climate.ts';
import { CHANNELS, COOLING, TILE_SIDE, WET, type GlobeMap, type MapPlan, type TileKey } from './globeMap.ts';
import { DISTRICT_SCALES } from './shapes.ts';
import { LIST_WIDE, PLATES, TILE_FS, TILE_VS } from './tileGlsl.ts';
import { RECTS, RIVER_LEVELS, tileLists } from './tileLists.ts';
import { TRIBUTARIES } from './valleys.ts';

type GL = WebGL2RenderingContext;

export class TileMaker {
  private readonly loc = new Map<string, WebGLUniformLocation | null>();
  private rows = 0;
  /** Its program still compiling, ready, or of no use. */
  private state: 'compiling' | 'ready' | 'broken' = 'compiling';
  private scratch = new Float32Array(0);
  /** How long its last tile took: its lists on the processor, its draw and its reading back, ms. */
  last = { lists: 0, draw: 0 };

  /** A maker for a planet, or none where the card cannot (or there is no canvas: tests). */
  static for(plan: MapPlan, base: GlobeMap): TileMaker | null {
    try {
      const canvas = typeof OffscreenCanvas !== 'undefined' ? new OffscreenCanvas(TILE_SIDE, TILE_SIDE) : typeof document !== 'undefined' ? Object.assign(document.createElement('canvas'), { width: TILE_SIDE, height: TILE_SIDE }) : null;
      const gl = canvas?.getContext('webgl2', { antialias: false, depth: false, stencil: false, alpha: false, preserveDrawingBuffer: false }) as GL | null | undefined;
      if (!gl || !gl.getExtension('EXT_color_buffer_float')) return null;
      return new TileMaker(gl, plan, base);
    } catch (e) {
      console.warn('The finer levels stay on the processor:', e);
      return null;
    }
  }

  private readonly program: WebGLProgram;
  private readonly shaders: WebGLShader[];
  private readonly aside: { COMPLETION_STATUS_KHR: number } | null;

  private constructor(
    private readonly gl: GL,
    private readonly plan: MapPlan,
    private readonly base: GlobeMap,
  ) {
    // Its program asked for, never waited for here (asking how it went waits for the card).
    this.aside = gl.getExtension('KHR_parallel_shader_compile');
    this.program = gl.createProgram()!;
    this.shaders = ([[gl.VERTEX_SHADER, TILE_VS], [gl.FRAGMENT_SHADER, TILE_FS]] as const).map(([type, source]) => {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(this.program, shader);
      return shader;
    });
    gl.linkProgram(this.program);
  }
  /** Whether its program is there: once it is, the planet given to the card. */
  get ready(): boolean {
    const { gl, program } = this;
    if (this.state !== 'compiling') return this.state === 'ready';
    if (this.aside && !gl.getProgramParameter(program, this.aside.COMPLETION_STATUS_KHR)) return false;
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      this.state = 'broken';
      console.warn('The tiles’ program does not compile; the finer levels stay on the processor:', gl.getProgramInfoLog(program), ...this.shaders.map((s) => gl.getShaderInfoLog(s)));
      return false;
    }
    try {
      this.setUp();
      this.state = 'ready';
    } catch (e) {
      this.state = 'broken';
      console.warn('The finer levels stay on the processor:', e);
    }
    return this.state === 'ready';
  }
  private setUp() {
    const { gl, program, plan, base } = this;
    const n = base.size * base.size * 6;
    gl.useProgram(program);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.pixelStorei(gl.PACK_ALIGNMENT, 1);
    // The first level: its cells; what its rivers' rock raised, its settled ground, its lakes, its water's surface; its salt, its belts' rain, its lake
    // districts' share and kind.
    const planes = (values: ArrayLike<number>[]) => {
      const out = new Float32Array(n * 4);
      values.forEach((v, k) => {
        for (let c = 0; c < n; c++) out[c * 4 + k] = v[c]!;
      });
      return out;
    };
    this.layers(0, 'u_cells', base.cells, base.size);
    this.layers(1, 'u_planeB', planes([plan.raised, plan.settled, plan.lakes, plan.surface]), base.size);
    this.layers(2, 'u_planeC', planes([plan.salt, plan.baseRain, plan.shapes.lakeShare, plan.shapes.district]), base.size);
    gl.activeTexture(gl.TEXTURE3);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R32F, plan.warmths.length, 1, 0, gl.RED, gl.FLOAT, plan.warmths);
    this.nearest(gl.TEXTURE_2D);
    gl.uniform1i(this.at('u_warmths'), 3);
    gl.activeTexture(gl.TEXTURE4);
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    this.nearest(gl.TEXTURE_2D);
    gl.uniform1i(this.at('u_lists'), 4);
    // Its two pictures: its land, its water.
    gl.bindFramebuffer(gl.FRAMEBUFFER, gl.createFramebuffer());
    for (let k = 0; k < 2; k++) {
      gl.activeTexture(gl.TEXTURE5 + k);
      const tex = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, TILE_SIDE, TILE_SIDE);
      this.nearest(gl.TEXTURE_2D);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + k, gl.TEXTURE_2D, tex, 0);
    }
    gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) throw new Error('its pictures cannot be drawn into');
    gl.viewport(0, 0, TILE_SIDE, TILE_SIDE);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    // What is the planet's, whatever the tile.
    const { land } = plan;
    gl.uniform1i(this.at('u_size'), base.size);
    gl.uniform1f(this.at('u_radiusKm'), plan.radiusKm);
    gl.uniform1f(this.at('u_peak'), land.peak);
    gl.uniform1f(this.at('u_abyss'), land.abyss);
    gl.uniform1f(this.at('u_lapse'), land.lapse);
    gl.uniform1i(this.at('u_saltN'), land.salt % 997);
    gl.uniform1f(this.at('u_level'), plan.level);
    gl.uniform1f(this.at('u_tropics'), plan.tropics);
    gl.uniform1f(this.at('u_lastJet'), plan.jets === 0 ? -1 : jetsOf(plan.tropics, plan.jets).at(-1)!);
    gl.uniform1f(this.at('u_spin'), plan.retrograde ? -1 : 1);
    gl.uniform2f(this.at('u_ice'), COOLING[plan.history.iceAges], plan.history.iceAges === 'none' && plan.history.climate !== 'frozen' ? 0 : 1);
    const plates = plan.plates.slice(0, PLATES);
    gl.uniform1i(this.at('u_plates'), plates.length);
    if (plates.length) {
      gl.uniform4fv(this.at('u_plateAt'), plates.flatMap((p) => [...p.at, p.weight]));
      gl.uniform4fv(this.at('u_plateSpin'), plates.flatMap((p) => [...p.spin, p.continent ? 1 : 0]));
    }
  }

  private at(name: string) {
    if (!this.loc.has(name)) this.loc.set(name, this.gl.getUniformLocation(this.program, name));
    return this.loc.get(name)!;
  }
  private nearest(target: number) {
    const gl = this.gl;
    gl.texParameteri(target, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(target, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(target, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(target, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  }
  /** A first level's numbers, a layer a face. */
  private layers(unit: number, name: string, values: Float32Array, size: number) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, gl.createTexture());
    gl.texImage3D(gl.TEXTURE_2D_ARRAY, 0, gl.RGBA32F, size, size, 6, 0, gl.RGBA, gl.FLOAT, values);
    this.nearest(gl.TEXTURE_2D_ARRAY);
    gl.uniform1i(this.at(name), unit);
  }

  /** A tile, as globeMap.ts tileOf gives it: its land, and its water into `water`. None if the card has been lost. */
  tile(key: TileKey, water: Float32Array | null = null): Float32Array | null {
    const { gl, plan, base } = this;
    // (None while its program compiles, or if the card has been lost: the processor makes it then.)
    if (gl.isContextLost() || !this.ready) return null;
    const t0 = performance.now();
    const lists = tileLists(plan, base, key);
    const { setup } = lists;
    const t1 = performance.now();
    // Its lists, as many rows of the texture as they take.
    const rows = Math.max(1, Math.ceil(lists.used / LIST_WIDE));
    gl.activeTexture(gl.TEXTURE4);
    if (rows > this.rows) {
      this.rows = Math.max(64, 2 ** Math.ceil(Math.log2(rows)));
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, LIST_WIDE, this.rows, 0, gl.RGBA, gl.FLOAT, null);
      this.scratch = new Float32Array(LIST_WIDE * this.rows * 4);
    }
    this.scratch.set(lists.texels.subarray(0, lists.used * 4));
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, LIST_WIDE, rows, gl.RGBA, gl.FLOAT, this.scratch, 0);
    const [rects, rectsAt] = [new Int32Array(RIVER_LEVELS * RECTS * 4), new Int32Array(RIVER_LEVELS * RECTS * 2)];
    lists.rects.forEach((level, l) =>
      level.forEach((r, k) => {
        rects.set([r.face, r.i0, r.j0, r.w], (l * RECTS + k) * 4);
        rectsAt.set([r.h, r.at], (l * RECTS + k) * 2);
      }),
    );
    gl.uniform4iv(this.at('u_rects'), rects);
    gl.uniform2iv(this.at('u_rectsAt'), rectsAt);
    gl.uniform1i(this.at('u_streams'), Math.min(TRIBUTARIES, key.level - 1));
    gl.uniform2i(this.at('u_volcanoes'), ...lists.volcanoes);
    gl.uniform2i(this.at('u_fans'), ...lists.fans);
    gl.uniform2i(this.at('u_mouths'), ...lists.mouths);
    gl.uniform4i(this.at('u_tile'), key.level, key.face, key.i, key.j);
    gl.uniform1f(this.at('u_G'), setup.G);
    gl.uniform1f(this.at('u_box'), setup.box);
    gl.uniform1f(this.at('u_cellRad'), setup.cellRad);
    gl.uniform1f(this.at('u_step'), setup.step);
    gl.uniform1f(this.at('u_faceSide'), setup.faceSide);
    const f = setup.finer;
    gl.uniform1iv(this.at('u_finer'), [f.warp, f.crust, f.interior, f.floor, f.worn, f.swell, f.rough, f.rift]);
    gl.uniform1iv(this.at('u_districtG'), DISTRICT_SCALES.map((g) => Math.max(1, Math.round(setup.faceSide / g))));
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    const out = new Float32Array(TILE_SIDE * TILE_SIDE * CHANNELS);
    gl.readBuffer(gl.COLOR_ATTACHMENT0);
    gl.readPixels(0, 0, TILE_SIDE, TILE_SIDE, gl.RGBA, gl.FLOAT, out);
    if (water) {
      gl.readBuffer(gl.COLOR_ATTACHMENT1);
      gl.readPixels(0, 0, TILE_SIDE, TILE_SIDE, gl.RGBA, gl.FLOAT, water.length === TILE_SIDE * TILE_SIDE * WET ? water : new Float32Array(TILE_SIDE * TILE_SIDE * WET));
    }
    this.last = { lists: t1 - t0, draw: performance.now() - t1 };
    return gl.isContextLost() ? null : out;
  }
}

