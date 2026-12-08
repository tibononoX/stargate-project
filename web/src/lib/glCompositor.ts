// The scene on one canvas (docs/GL_PLAN.md phase 3): one WebGL2 context the scene's renderers share (the sky, the gas
// giant's light, the aurora, the clouds (the decks and the heaps rising from them), the land with the ground and the
// weather, a cave's shaft of light), each drawing into a texture of its own (lib/glSurface.ts), laid on the canvas in
// the scene's order. A layer keeps a placeholder in the page (features/useGlCanvas.ts): its place among the others is
// its order, its CSS blend mode (screen: added as light) and transform (the air's sway on the gas giant) are how it is
// laid. Laid again when a layer was drawn or moved: on the game clock's beat (lib/frameClock.ts), or at once when a
// layer is drawn as the page renders (before it paints). Instead of a canvas each: the browser keeps about sixteen
// contexts on a page, and only what one canvas holds can add its light exactly to what lies under it. Its lights bloom
// (lib/glBloom.ts): a layer gives off its own pixels as light (`emits`), or draws its lights into a second texture of
// its own (Surface.lights). A layer with water in it (the near ground's puddles) mirrors what lies behind it: the layers
// before it laid small into a texture of its own as the canvas is laid (Surface.mirror), so a frame late.
import { Bloom, bloomStrength } from './glBloom.ts';
import { onBeat } from './frameClock.ts';
import { GL_ATTRIBUTES, type Lights, type Mirror, type Rect, type Surface } from './glSurface.ts';
import { compiling } from './glProgram.ts';

const layersOff = new Set<string>();
let layersChanged = 0;
/** How many beats a scene made asleep draws on first (`Compositor.sleep`). */
const WARM_FRAMES = 120;
/**
 * The day/night bench's switches (bench/DayNight.tsx): the layers whose placeholder has this class are not laid (each
 * still draws: what laying it costs, and what it hides).
 */
export function setLayerOff(className: string, off: boolean) {
  if (off) layersOff.add(className);
  else layersOff.delete(className);
  layersChanged++;
}

let bloomOff = false;
/** The bench's switch for the bloom (lib/glBloom.ts): its cost, and what it adds. */
export function setBloomOff(off: boolean) {
  bloomOff = off;
  layersChanged++;
}

/** A layer's texture in the shared context: where its renderer draws. */
class TextureSurface implements Surface {
  readonly canvas = null;
  readonly gl: WebGL2RenderingContext;
  fbo: WebGLFramebuffer | null = null;
  tex: WebGLTexture | null = null;
  width = 0;
  height = 0;
  box: Rect = { x: 0, y: 0, w: 0, h: 0 };
  /** Its lights' texture, once its renderer asks for it: half its size, the same box. */
  light: TextureSurface | null = null;
  /** Whether its renderer drew any light into it (a lights' texture), and how much brighter than drawn it is. */
  lit = false;
  weight = 1;
  /** How many times it was drawn (what mirrors it asks). */
  draws = 0;
  /** What lies behind it, once its renderer asks for it. */
  behind: (Mirror & { fbo: WebGLFramebuffer | null; seen: string }) | null = null;
  order?: (z: number) => void;
  /** How much of it is laid. */
  strength = 1;
  private touched: () => void;
  private format: number;

  constructor(gl: WebGL2RenderingContext, touched: () => void, format?: number) {
    this.gl = gl;
    this.touched = touched;
    this.format = format ?? gl.RGBA8;
  }

  /** The texture its lights are drawn into (for the bloom): half its size, brighter than white where the card can. */
  lights(): Lights {
    if (!this.light) {
      const gl = this.gl;
      const hdr = !!gl.getExtension('EXT_color_buffer_float') || !!gl.getExtension('EXT_color_buffer_half_float');
      this.light = new TextureSurface(gl, this.touched, hdr ? gl.RGBA16F : gl.RGBA8);
      if (this.width) this.light.place(this.width / 2, this.height / 2, this.box);
    }
    return this.light;
  }

  gain(k: number) {
    if (k === this.strength) return;
    this.strength = k;
    this.draws++;
    this.touched();
  }

  mirror(): Mirror {
    return (this.behind ??= { tex: null, fbo: null, width: 0, height: 0, scale: 0, version: 0, used: false, seen: '' });
  }

  place(width: number, height: number, box: Rect) {
    width = Math.max(1, Math.round(width));
    height = Math.max(1, Math.round(height));
    this.box = { ...box };
    this.light?.place(width / 2, height / 2, box);
    if (width === this.width && height === this.height && this.tex) return;
    const gl = this.gl;
    this.free();
    this.width = width;
    this.height = height;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, this.format, width, height);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    // Empty until drawn (a texture's first contents are undefined until written).
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.tex = tex;
    this.fbo = fbo;
  }

  bind() {
    const gl = this.gl;
    this.draws++;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.viewport(0, 0, this.width, this.height);
    // The state every renderer starts from (others draw in this context too).
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.STENCIL_TEST);
    gl.disable(gl.SCISSOR_TEST);
    gl.disable(gl.CULL_FACE);
    gl.colorMask(true, true, true, true);
    this.touched();
  }

  /** Frees what it mirrors (drawn again if its renderer still uses it). */
  freeBehind() {
    const m = this.behind;
    if (!m?.tex) return;
    this.gl.deleteFramebuffer(m.fbo);
    this.gl.deleteTexture(m.tex);
    Object.assign(m, { tex: null, fbo: null });
  }

  free() {
    const gl = this.gl;
    this.light?.free();
    this.freeBehind();
    if (this.fbo) gl.deleteFramebuffer(this.fbo);
    if (this.tex) gl.deleteTexture(this.tex);
    this.fbo = null;
    this.tex = null;
    this.width = 0;
    this.height = 0;
  }
}

/** A mirror's texels a px of the scene: half, at most MIRROR_WIDTH across. */
const MIRROR_SCALE = 0.5;
const MIRROR_WIDTH = 1280;

type Layer = {
  holder: HTMLElement;
  surface: TextureSurface;
  draw: ((now: number) => void) | null;
  /** Its order among the page's layers: the `data-gl-z` of the nearest element that has one (as a CSS z-index). */
  z: number;
  /** Laid where its placeholder is in the page (its surface's box is from the placeholder's top left), else in the scene. */
  anchored: boolean;
  /** Where the placeholder was last seen, scene px. */
  at: { x: number; y: number };
  /** Its own pixels as light, times this (0: none). */
  emits: number;
  /** Drawn after the others on a beat, wherever it is laid. */
  last: boolean;
};

/**
 * How a layer is laid: `anchored`, from where its placeholder is in the page (the gate, which the page's layout places);
 * `emits`, its own pixels as light for the bloom, times this (the event horizon); `last`, drawn after the others on each
 * beat (the characters' shadows, once they have moved).
 */
export type LayerOptions = { anchored?: boolean; emits?: number; last?: boolean };

/** A layer as its renderer sees it: its surface, its draw on the beat, how much of its own light blooms, its removal. */
export type LayerHandle = { surface: Surface; setDraw(draw: (now: number) => void): void; setEmits(emits: number): void; remove(): void };

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
uniform vec4 u_rect;
// The layer's CSS transform (scene px): x' = a x + c y + e, y' = b x + d y + f.
uniform vec3 u_m0;
uniform vec3 u_m1;
out vec2 v_uv;
void main() {
  vec2 p = u_rect.xy + a_unit * u_rect.zw;
  p = vec2(dot(u_m0, vec3(p, 1.0)), dot(u_m1, vec3(p, 1.0)));
  vec2 c = (p - u_box.xy) / u_box.zw * 2.0 - 1.0;
  // Its renderer drew it the canvas's way up: its top is the texture's last row.
  v_uv = vec2(a_unit.x, 1.0 - a_unit.y);
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;
const FS = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform float u_gain;
out vec4 o;
void main() { o = texture(u_tex, v_uv) * u_gain; }`;
// A layer's lights laid for the bloom: its own pixels times u_own, plus its lights' texture, over the lights behind it,
// which its own cover hides (a layer added as light hides nothing).
const FS_LIGHT = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform sampler2D u_light;
uniform float u_own;
uniform float u_hasLight;
uniform float u_weight;
uniform float u_add;
out vec4 o;
void main() {
  vec4 c = texture(u_tex, v_uv);
  vec3 e = c.rgb * u_own;
  if (u_hasLight > 0.5) e += texture(u_light, v_uv).rgb * u_weight;
  o = vec4(e, u_add > 0.5 ? 0.0 : c.a);
}`;

export class Compositor {
  readonly gl: WebGL2RenderingContext;
  readonly canvas: HTMLCanvasElement;
  private layers: Layer[] = [];
  private sorted = true;
  private dirty = true;
  private queued = false;
  private program!: WebGLProgram;
  private lightProgram!: WebGLProgram;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private ul: Record<string, WebGLUniformLocation | null> = {};
  private bloom: Bloom | null = null;
  /** How thick the air is (0 clear, 1 the thickest fog): the bloom grows with it. */
  private air = 0;
  private quad!: WebGLVertexArrayObject;
  private scene = { width: 1, height: 1, dpr: 1 };
  private transforms = '';
  private switches = layersChanged;
  private stop: () => void;
  private lostHandlers = new Set<() => void>();
  lost = false;
  private asleep = false;
  /** Beats it has drawn on. */
  private drawn = 0;

  /** A compositor on `canvas`, or null without WebGL2. */
  static create(canvas: HTMLCanvasElement): Compositor | null {
    const gl = canvas.getContext('webgl2', GL_ATTRIBUTES);
    if (!gl || gl.isContextLost()) return null;
    try {
      return new Compositor(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    this.init();
    canvas.addEventListener('webglcontextlost', this.onLost);
    this.stop = onBeat((now) => this.frame(now), 'gl compositor');
  }

  private onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    for (const f of this.lostHandlers) f();
  };

  /** Told when the context is lost (the scene then draws its layers the browser's way). */
  onContextLost(f: () => void): () => void {
    this.lostHandlers.add(f);
    return () => this.lostHandlers.delete(f);
  }

  private init() {
    const gl = this.gl;
    const compile = (fs: string) => {
      const program = gl.createProgram()!;
      for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, fs]] as const) {
        const shader = gl.createShader(type)!;
        gl.shaderSource(shader, src);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
        gl.attachShader(program, shader);
      }
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'program');
      return program;
    };
    this.program = compile(FS);
    for (const name of ['u_box', 'u_rect', 'u_m0', 'u_m1', 'u_tex', 'u_gain']) this.u[name] = gl.getUniformLocation(this.program, name);
    this.lightProgram = compile(FS_LIGHT);
    for (const name of ['u_box', 'u_rect', 'u_m0', 'u_m1', 'u_tex', 'u_light', 'u_own', 'u_hasLight', 'u_add', 'u_weight']) this.ul[name] = gl.getUniformLocation(this.lightProgram, name);
    // No bloom if the card can't make it (the scene is drawn all the same).
    try {
      this.bloom = new Bloom(gl);
    } catch {
      this.bloom = null;
    }
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /** The scene's size (px) and the screen's resolution: the canvas covers all of it. */
  size(width: number, height: number, dpr: number) {
    if (width === this.scene.width && height === this.scene.height && dpr === this.scene.dpr) return;
    this.scene = { width, height, dpr };
    this.canvas.width = Math.max(1, Math.round(width * dpr));
    this.canvas.height = Math.max(1, Math.round(height * dpr));
    Object.assign(this.canvas.style, { left: '0px', top: '0px', width: `${width}px`, height: `${height}px` });
    this.touch();
  }

  /**
   * A layer for the renderer whose placeholder is `holder`. Its order: the `data-gl-z` of the nearest element that has
   * one (0 if none: the scene behind the gate), then its place in the page.
   */
  add(holder: HTMLElement, options: LayerOptions = {}): LayerHandle {
    const z = Number(holder.closest('[data-gl-z]')?.getAttribute('data-gl-z') ?? 0) || 0;
    const layer: Layer = { holder, surface: new TextureSurface(this.gl, () => this.touch()), draw: null, z, anchored: !!options.anchored, at: { x: 0, y: 0 }, emits: options.emits ?? 0, last: !!options.last };
    if (layer.anchored) layer.at = this.placeOf(holder);
    layer.surface.order = (order) => {
      if (order === layer.z) return;
      layer.z = order;
      this.sorted = false;
      this.touch();
    };
    this.layers.push(layer);
    this.sorted = false;
    this.touch();
    return {
      surface: layer.surface,
      setDraw: (draw) => {
        layer.draw = draw;
      },
      setEmits: (emits) => {
        if (emits === layer.emits) return;
        layer.emits = emits;
        this.touch();
      },
      remove: () => {
        layer.surface.free();
        this.layers = this.layers.filter((l) => l !== layer);
        this.touch();
      },
    };
  }

  /** Something was drawn: the canvas is laid again before the page paints. */
  private touch() {
    this.dirty = true;
    if (this.queued || this.lost) return;
    this.queued = true;
    queueMicrotask(() => {
      this.queued = false;
      if (this.dirty && !this.resting) this.composite();
    });
  }

  /**
   * Asleep while something else is shown in the scene's place (features/SceneStage.tsx): nothing drawn, all of it kept; back,
   * what changed drawn at once. It first draws for a while (`WARM_FRAMES`) if it has not yet: a scene made behind the map
   * has asked for all its programs by the time it is seen.
   */
  sleep(on: boolean) {
    if (on === this.asleep) return;
    this.asleep = on;
    if (on) return;
    this.dirty = true;
    this.frame(performance.now());
  }

  private get resting() {
    return this.asleep && this.drawn >= WARM_FRAMES;
  }

  /** The beat: each layer draws what changed, then the canvas is laid again if anything did (or moved). */
  frame(now: number) {
    if (this.lost || this.resting) return;
    // Programs compiling without the browser's help (Firefox): the scene holds still until they are done, its layers
    // undrawn, as anything drawn now would wait for them, and hold the page (lib/glProgram.ts compiling).
    if (compiling(this.gl)) return;
    this.drawn++;
    for (const last of [false, true]) for (const l of this.layers) if (l.last === last) l.draw?.(now);
    if (this.transformKey() !== this.transforms || this.switches !== layersChanged) this.dirty = true;
    for (const l of this.layers) {
      if (!l.anchored) continue;
      const at = this.placeOf(l.holder);
      if (at.x !== l.at.x || at.y !== l.at.y) {
        l.at = at;
        this.dirty = true;
      }
    }
    if (this.dirty) this.composite();
  }

  /**
   * Where a placeholder is in the scene (px), on whole pixels of the screen (a layer drawn on its own pixels lands on
   * the canvas's). The canvas may be scaled by the page (the scene viewer's stage): measured on the screen, then
   * brought back to the scene's pixels.
   */
  private placeOf(holder: HTMLElement): { x: number; y: number } {
    const c = this.canvas.getBoundingClientRect();
    const h = holder.getBoundingClientRect();
    if (c.width === 0 || c.height === 0) return { x: 0, y: 0 };
    const dpr = this.scene.dpr;
    const x = ((h.left - c.left) * this.scene.width) / c.width;
    const y = ((h.top - c.top) * this.scene.height) / c.height;
    return { x: Math.round(x * dpr) / dpr, y: Math.round(y * dpr) / dpr };
  }

  private transformKey(): string {
    let key = '';
    for (const l of this.layers) key += `${l.holder.style.transform}|${l.holder.style.transformOrigin};`;
    return key;
  }

  /** How thick the air is (0 clear, 1 the thickest fog: lib/glBloom.ts bloomStrength), for the bloom. */
  setAir(air: number) {
    if (Math.abs(air - this.air) < 0.005) return;
    this.air = air;
    this.touch();
  }

  /** Whether a layer is laid: drawn, not hidden by its placeholder or the bench's switches. */
  private shown(l: Layer): boolean {
    const s = l.surface;
    if (!s.tex || s.box.w <= 0 || s.box.h <= 0 || s.strength <= 0) return false;
    if (l.holder.style.display === 'none') return false;
    return !(layersOff.size && [...layersOff].some((c) => l.holder.classList.contains(c)));
  }

  /** Where a layer is laid (its box, moved by its placeholder's place and transform), for `u`'s program. */
  private place(l: Layer, u: Record<string, WebGLUniformLocation | null>) {
    const gl = this.gl;
    const s = l.surface;
    const style = l.holder.style;
    const m = matrixOf(style.transform, style.transformOrigin);
    gl.uniform3f(u.u_m0!, m[0], m[2], m[4]);
    gl.uniform3f(u.u_m1!, m[1], m[3], m[5]);
    const dx = l.anchored ? l.at.x : 0;
    const dy = l.anchored ? l.at.y : 0;
    gl.uniform4f(u.u_rect!, s.box.x + dx, s.box.y + dy, s.box.w, s.box.h);
  }

  /** Lays every layer's texture on the canvas, in the page's order, each as its placeholder says; then the bloom. */
  composite() {
    if (this.lost) return;
    this.dirty = false;
    this.transforms = this.transformKey();
    this.switches = layersChanged;
    if (!this.sorted) {
      this.layers.sort((a, b) => a.z - b.z || (a.holder.compareDocumentPosition(b.holder) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
      this.sorted = true;
    }
    const gl = this.gl;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.STENCIL_TEST);
    gl.disable(gl.SCISSOR_TEST);
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniform4f(this.u.u_box!, 0, 0, this.scene.width, this.scene.height);
    gl.uniform1i(this.u.u_tex!, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindVertexArray(this.quad);
    gl.enable(gl.BLEND);
    const shown = this.layers.filter((l) => this.shown(l));
    shown.forEach((l, i) => {
      if (l.surface.behind?.used) this.mirrorOf(l.surface, shown.slice(0, i));
      this.lay(l);
    });
    if (this.bloom && !bloomOff && shown.some((l) => l.emits > 0 || (l.surface.light?.lit && l.surface.light.tex))) this.bloomOf(shown, this.bloom);
    gl.bindVertexArray(null);
  }

  /** Lays a layer's texture where it is, over what is there (the canvas's program and quad set). */
  private lay(l: Layer) {
    const gl = this.gl;
    // Screen: what is there, plus the light times what it leaves (CSS mix-blend-mode: screen).
    if (l.holder.style.mixBlendMode === 'screen') gl.blendFuncSeparate(gl.ONE, gl.ONE_MINUS_SRC_COLOR, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    // Multiply: what is there times it, as much as it covers.
    else if (l.holder.style.mixBlendMode === 'multiply') gl.blendFuncSeparate(gl.DST_COLOR, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE);
    else gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    this.place(l, this.u);
    gl.uniform1f(this.u.u_gain!, l.surface.strength);
    gl.bindTexture(gl.TEXTURE_2D, l.surface.tex);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  /** The layers behind a layer laid small into its mirror, if any was drawn or moved since. */
  private mirrorOf(surface: TextureSurface, behind: Layer[]) {
    const gl = this.gl;
    const m = surface.behind!;
    const { width, height } = this.scene;
    const seen = behind.map((l) => `${l.surface.draws},${l.at.x},${l.at.y},${l.holder.style.transform}`).join('|') + `|${width}x${height}`;
    if (seen === m.seen) return;
    m.seen = seen;
    const scale = Math.min(MIRROR_SCALE, MIRROR_WIDTH / width);
    const w = Math.max(1, Math.round(width * scale));
    const h = Math.max(1, Math.round(height * scale));
    if (!m.tex || m.width !== width || m.height !== height) {
      surface.freeBehind();
      const tex = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(w, h))) + 1, gl.RGBA8, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      Object.assign(m, { tex, fbo, width, height, scale: w / width });
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, m.fbo);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    for (const l of behind) this.lay(l);
    gl.bindTexture(gl.TEXTURE_2D, m.tex);
    gl.generateMipmap(gl.TEXTURE_2D);
    m.version++;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
  }

  /**
   * The bloom: each layer's lights laid in the page's order into the bloom's buffer, over those behind it, which its
   * cover hides; then blurred and added to the canvas as light (lib/glBloom.ts).
   */
  private bloomOf(shown: Layer[], bloom: Bloom) {
    const gl = this.gl;
    bloom.begin(this.canvas.width, this.canvas.height);
    gl.useProgram(this.lightProgram);
    gl.bindVertexArray(this.quad);
    gl.uniform4f(this.ul.u_box!, 0, 0, this.scene.width, this.scene.height);
    gl.uniform1i(this.ul.u_tex!, 0);
    gl.uniform1i(this.ul.u_light!, 1);
    gl.enable(gl.BLEND);
    for (const l of shown) {
      const light = l.surface.light?.lit && l.surface.light.tex ? l.surface.light : null;
      const add = l.holder.style.mixBlendMode === 'screen';
      // A layer added as light, with no light of its own, changes nothing here.
      if (add && !light && !l.emits) continue;
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      this.place(l, this.ul);
      gl.uniform1f(this.ul.u_own!, l.emits);
      gl.uniform1f(this.ul.u_hasLight!, light ? 1 : 0);
      gl.uniform1f(this.ul.u_weight!, light ? light.weight : 1);
      gl.uniform1f(this.ul.u_add!, add ? 1 : 0);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, light ? light.tex : null);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, l.surface.tex);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.activeTexture(gl.TEXTURE0);
    bloom.finish(null, this.canvas.width, this.canvas.height, bloomStrength(this.air));
  }

  /** What it holds on the graphics card, bytes (the canvas and the layers' textures). */
  memory(): number {
    let bytes = this.canvas.width * this.canvas.height * 8 + (this.bloom?.memory() ?? 0);
    for (const l of this.layers) {
      bytes += l.surface.width * l.surface.height * 4;
      if (l.surface.light) bytes += l.surface.light.width * l.surface.light.height * 8;
      const m = l.surface.behind;
      if (m?.tex) bytes += (m.width * m.scale * m.height * m.scale * 4 * 4) / 3;
    }
    return bytes;
  }

  dispose() {
    this.stop();
    this.canvas.removeEventListener('webglcontextlost', this.onLost);
    for (const l of this.layers) l.surface.free();
    this.layers = [];
    this.bloom?.dispose();
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}

/**
 * A CSS transform (and its origin, px) as the matrix a, b, c, d, e, f: x' = a x + c y + e, y' = b x + d y + f. None:
 * the identity.
 */
export function matrixOf(transform: string, origin: string): [number, number, number, number, number, number] {
  if (!transform || transform === 'none') return [1, 0, 0, 1, 0, 0];
  let m: DOMMatrix;
  try {
    m = new DOMMatrix(transform);
  } catch {
    return [1, 0, 0, 1, 0, 0];
  }
  const [ox, oy] = (origin || '0px 0px').split(/\s+/).map((v) => parseFloat(v) || 0) as [number, number];
  // About its origin: move the origin to 0, transform, move back.
  const at = new DOMMatrix().translate(ox, oy).multiply(m).translate(-ox, -oy);
  return [at.a, at.b, at.c, at.d, at.e, at.f];
}
