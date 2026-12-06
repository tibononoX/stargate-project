// The gate on the graphics card (docs/GL_PLAN.md phase 3): the live art's parts, drawn by the browser into pictures
// (features/gate/gateRaster.tsx), laid in the art's order and lit as the art's CSS filters lit them
// (lib/gateLight.ts gateTint). Two layers of the scene's canvas (lib/glCompositor.ts), with the event horizon
// between them: behind, the wormhole's flat gradient; in front, the iris's blades, the stone (the dark rings, the
// glyph ring, the frame with the lock chevron's moving parts) and the lit chevrons. A part at rest is its picture
// in that pose, on whole pixels: the browser's own drawing. A part on its way (the ring turning, a blade, the lock
// chevron) is a picture turned or slid by the shader, each pixel the mean of four samples. Each group with a filter
// in the art (the iris, the stone, the lights) is laid whole into a texture first, then filtered as it is laid, as
// a CSS filter filters a layer. Drawn again only when something changes.
import type { Surface } from './glSurface.ts';
import type { Box, GateParts, Raster } from '../features/gate/gateRaster.tsx';
import { RING_CENTRE } from './gateMotion.ts';
import { requestProgram, type ProgramRef } from './glProgram.ts';

/**
 * How much the lit chevrons give off for the bloom (lib/glBloom.ts), times their light as seen: more than the event
 * horizon (features/gate/EventHorizon.tsx HORIZON_BLOOM), which is larger (the owner's tuning, 2026-12-05).
 */
export const CHEVRON_BLOOM = 1.8;

/** A group's filter: each channel times `k`, plus `o` (lib/gateLight.ts gateTint), or none. */
export type Tint = { k: [number, number, number]; o: [number, number, number] } | null;

/** What the gate shows, this frame. */
export type GatePose = {
  open: boolean;
  /** The glyph ring's angle (degrees). */
  ring: number;
  /** How far down the lock chevron's top and bottom parts are (units), and the lit one's. */
  lockTop: number;
  lockBottom: number;
  nineTop: number;
  nineBottom: number;
  /** Lit chevrons (1 to 8, in order), and the lock chevron. */
  lit: number;
  lockLit: boolean;
  /** The iris's blades' angle (0 open, IRIS.closed closed). */
  iris: number;
  stone: Tint;
  irisTint: Tint;
  lights: Tint;
};

/** A part's name, as the renderer keeps its pictures: `ring`, `blade3`, `chevron0`... */
export type PartName = 'wormhole' | 'bg' | 'ring' | 'frameBelow' | 'frameAbove' | 'lockTop' | 'lockBottom' | 'nineTop' | 'nineBottom' | `chevron${number}` | `blade${number}`;

type Picture = { tex: WebGLTexture; x: number; y: number; w: number; h: number; scale: number; pose: number };

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_rect;
uniform vec3 u_m0;
uniform vec3 u_m1;
uniform vec2 u_size;
uniform float u_flip;
out vec2 v_uv;
void main() {
  vec2 p = u_rect.xy + a_unit * u_rect.zw;
  p = vec2(dot(u_m0, vec3(p, 1.0)), dot(u_m1, vec3(p, 1.0)));
  vec2 c = p / u_size * 2.0 - 1.0;
  v_uv = vec2(a_unit.x, u_flip > 0.5 ? 1.0 - a_unit.y : a_unit.y);
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;

// A picture laid (on its way: four samples a pixel, its edges as smooth as the browser's), or a group filtered.
const FS = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform float u_smooth;
uniform vec3 u_k;
uniform vec3 u_o;
out vec4 o;
void main() {
  vec4 c;
  if (u_smooth > 0.5) {
    vec2 dx = dFdx(v_uv) * 0.25;
    vec2 dy = dFdy(v_uv) * 0.25;
    c = 0.25 * (texture(u_tex, v_uv + dx + dy) + texture(u_tex, v_uv + dx - dy) + texture(u_tex, v_uv - dx + dy) + texture(u_tex, v_uv - dx - dy));
  } else {
    c = texture(u_tex, v_uv);
  }
  // Premultiplied: the filter's colour times alpha.
  o = vec4(u_k * c.rgb + u_o * c.a, c.a);
}`;

type Affine = [number, number, number, number, number, number];
const IDENTITY: Affine = [1, 0, 0, 1, 0, 0];

/** Turned by `angle` degrees (clockwise on the screen) about (cx, cy), then slid by (dx, dy): a, b, c, d, e, f. */
export function turnAbout(angle: number, cx: number, cy: number, dx = 0, dy = 0): Affine {
  const r = (angle * Math.PI) / 180;
  const cos = Math.cos(r);
  const sin = Math.sin(r);
  return [cos, sin, -sin, cos, cx - cos * cx + sin * cy + dx, cy - sin * cx - cos * cy + dy];
}

/** The union of boxes. */
export function unionBox(boxes: Box[]): Box {
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (const b of boxes) {
    if (b.w <= 0 || b.h <= 0) continue;
    x0 = Math.min(x0, b.x);
    y0 = Math.min(y0, b.y);
    x1 = Math.max(x1, b.x + b.w);
    y1 = Math.max(y1, b.y + b.h);
  }
  return x0 > x1 ? { x: 0, y: 0, w: 0, h: 0 } : { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

/** What the layer in front holds at most, in units: every part, at rest and at the far end of its motion. */
export function frontBox(parts: GateParts, closed: number, lockBottom: number, lockTop: number): Box {
  return unionBox([
    parts.bg.boxAt(0),
    parts.ring.boxAt(0),
    parts.frameBelow.boxAt(0),
    parts.frameAbove.boxAt(0),
    parts.lockTop.boxAt(lockTop),
    parts.lockBottom.boxAt(lockBottom),
    parts.nineTop.boxAt(lockTop),
    parts.nineBottom.boxAt(lockBottom),
    ...parts.chevrons.map((c) => c.boxAt(0)),
    ...parts.blades.flatMap((b) => [b.boxAt(0), b.boxAt(closed)]),
  ]);
}

class Layer {
  /** Its pixels' grid: the art's at the renderer's scale, from (x0, y0). */
  x0 = 0;
  y0 = 0;
  constructor(readonly surface: Surface) {}

  place(box: Box, scale: number, dpr: number) {
    this.x0 = Math.floor(box.x * scale);
    this.y0 = Math.floor(box.y * scale);
    const w = Math.max(1, Math.ceil((box.x + box.w) * scale) - this.x0);
    const h = Math.max(1, Math.ceil((box.y + box.h) * scale) - this.y0);
    // Its place: from the gate's top left (the compositor lays it where the gate's placeholder is).
    this.surface.place(w, h, { x: this.x0 / dpr, y: this.y0 / dpr, w: w / dpr, h: h / dpr });
  }
}

export class GateRenderer {
  private gl: WebGL2RenderingContext;
  private back: Layer;
  private front: Layer;
  /** Compiled aside (lib/glProgram.ts); drawn once it is ready. */
  private programRef: ProgramRef;
  private program: WebGLProgram | null = null;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private vao!: WebGLVertexArrayObject;
  private pictures = new Map<string, Picture[]>();
  /** A group's texture, laid whole and then filtered. */
  private group: { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number } | null = null;
  private scale = 1;
  private drawn = '';
  private version = 0;

  static create(back: Surface, front: Surface): GateRenderer | null {
    try {
      return new GateRenderer(back, front);
    } catch {
      return null;
    }
  }

  private constructor(back: Surface, front: Surface) {
    this.gl = front.gl;
    this.back = new Layer(back);
    this.front = new Layer(front);
    const gl = this.gl;
    this.programRef = prepareGate(gl);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /**
   * The gate's size: `scale` device pixels a unit of the art, `dpr` device pixels a CSS pixel, the boxes (units) its
   * two layers hold. Pictures at another scale are kept until replaced (drawn scaled meanwhile).
   */
  setSize(scale: number, dpr: number, back: Box, front: Box) {
    this.scale = scale;
    this.back.place(back, scale, dpr);
    this.front.place(front, scale, dpr);
    this.freeGroup();
    this.drawn = '';
  }

  /** A part's picture in a pose (a motion picture: `motion`, kept apart from those at rest). Its canvas is let go. */
  add(name: PartName, raster: Raster, pose: number, motion = false) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, raster.canvas);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const picture: Picture = { tex, x: raster.x, y: raster.y, w: raster.canvas.width, h: raster.canvas.height, scale: raster.scale, pose };
    raster.canvas.width = raster.canvas.height = 0;
    const key = motion ? `${name}@motion` : name;
    const list = (this.pictures.get(key) ?? []).filter((p) => {
      // One picture a pose at a scale; those of another scale go when one of this scale comes.
      const old = p.pose === pose || p.scale !== picture.scale;
      if (old) gl.deleteTexture(p.tex);
      return !old;
    });
    // A rest picture of the ring: only the newest angle is kept.
    if (name === 'ring' && !motion) for (const p of list.splice(0)) gl.deleteTexture(p.tex);
    list.push(picture);
    this.pictures.set(key, list);
    this.version++;
  }

  /** Whether a part has a picture in this pose at the gate's scale. */
  has(name: PartName, pose: number, motion = false): boolean {
    return !!this.pictures.get(motion ? `${name}@motion` : name)?.some((p) => p.pose === pose && (motion || p.scale === this.scale));
  }

  /** Lets go of every picture (a new size: the parts are drawn again). */
  clear() {
    for (const list of this.pictures.values()) for (const p of list) this.gl.deleteTexture(p.tex);
    this.pictures.clear();
    this.version++;
  }

  /** Its program is ready: it can draw. */
  get ready(): boolean {
    if (this.program) return true;
    const p = this.programRef.get();
    if (!p) return false;
    this.program = p.program;
    this.u = p.u;
    return true;
  }

  /** Its program will never be ready (it did not compile): the gate goes back to the browser's art. */
  get failed(): boolean {
    return this.programRef.failed;
  }

  /** Draws the gate as `pose` says, if anything changed since it last did (nothing before its program is ready). */
  draw(pose: GatePose) {
    const gl = this.gl;
    if (gl.isContextLost() || !this.ready) return;
    const key = `${this.version}|${JSON.stringify(pose)}`;
    if (key === this.drawn) return;
    this.drawn = key;
    gl.useProgram(this.program);
    gl.bindVertexArray(this.vao);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(this.u.u_tex!, 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

    // Behind the event horizon: the wormhole's gradient (no filter).
    gl.uniform3f(this.u.u_k!, 1, 1, 1);
    gl.uniform3f(this.u.u_o!, 0, 0, 0);
    this.target(this.back);
    if (pose.open) this.lay(this.back, 'wormhole', 0, 0);

    // In front: the iris, the stone, the lights, each a group with its filter.
    this.target(this.front);
    this.inGroup(pose.irisTint, () => {
      for (let i = 0; this.pictures.has(`blade${i}`); i++) this.lay(this.front, `blade${i}`, pose.iris, 0);
    });
    this.inGroup(pose.stone, () => {
      this.lay(this.front, 'bg', 0, 0);
      this.lay(this.front, 'ring', pose.ring, 0);
      this.lay(this.front, 'frameBelow', 0, 0);
      this.lay(this.front, 'lockTop', 0, pose.lockTop);
      this.lay(this.front, 'lockBottom', 0, pose.lockBottom);
      this.lay(this.front, 'frameAbove', 0, 0);
    });
    const lit = pose.lit > 0 || pose.lockLit;
    const chevrons = () => {
      for (let i = 0; i < Math.min(8, pose.lit); i++) this.lay(this.front, `chevron${i}`, 0, 0);
      if (pose.lockLit) {
        this.lay(this.front, 'nineTop', 0, pose.nineTop);
        this.lay(this.front, 'nineBottom', 0, pose.nineBottom);
      }
    };
    // In the scene's canvas, the lit chevrons are lights too (the bloom): laid once more, alone, into the lights'
    // texture, as seen through the air in front, brighter.
    const lights = this.front.surface.lights?.();
    if (lights && lit) {
      this.inGroup(pose.lights, chevrons, { surface: lights, weight: CHEVRON_BLOOM });
      lights.lit = true;
    } else {
      if (lit) this.inGroup(pose.lights, chevrons);
      if (lights?.lit) {
        lights.bind();
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        lights.lit = false;
      }
    }
    gl.bindVertexArray(null);
  }

  private target(layer: Layer) {
    const gl = this.gl;
    layer.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    this.size(layer.surface.width, layer.surface.height);
  }

  private size(w: number, h: number) {
    this.gl.uniform2f(this.u.u_size!, w, h);
  }

  /**
   * Draws a group (into a texture of its own when it has a filter, then laid filtered). `light`: laid also into that
   * texture (the lights', for the bloom), times `weight`.
   */
  private inGroup(tint: Tint, draw: () => void, light?: { surface: { bind(): void; width: number; height: number }; weight: number }) {
    const gl = this.gl;
    const plain = () => {
      gl.uniform3f(this.u.u_k!, 1, 1, 1);
      gl.uniform3f(this.u.u_o!, 0, 0, 0);
    };
    plain();
    if (!tint && !light) return draw();
    const s = this.front.surface;
    const g = this.groupTexture(s.width, s.height);
    gl.bindFramebuffer(gl.FRAMEBUFFER, g.fbo);
    gl.viewport(0, 0, g.w, g.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    draw();
    const k = tint?.k ?? [1, 1, 1];
    const o = tint?.o ?? [0, 0, 0];
    const layInto = (target: { bind(): void }, w: number) => {
      target.bind();
      // The layer's pixel size: the group's texture covers it whole, whatever the target's resolution.
      this.size(s.width, s.height);
      gl.uniform3f(this.u.u_k!, k[0] * w, k[1] * w, k[2] * w);
      gl.uniform3f(this.u.u_o!, o[0] * w, o[1] * w, o[2] * w);
      gl.uniform4f(this.u.u_rect!, 0, 0, s.width, s.height);
      gl.uniform3f(this.u.u_m0!, 1, 0, 0);
      gl.uniform3f(this.u.u_m1!, 0, 1, 0);
      // Drawn as the canvas is: its top is the texture's last row.
      gl.uniform1f(this.u.u_flip!, 1);
      gl.uniform1f(this.u.u_smooth!, 0);
      gl.bindTexture(gl.TEXTURE_2D, g.tex);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    };
    layInto(s, 1);
    if (light) {
      light.surface.bind();
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      layInto(light.surface, light.weight);
      s.bind();
      this.size(s.width, s.height);
    }
    plain();
  }

  private groupTexture(w: number, h: number) {
    const gl = this.gl;
    if (this.group && this.group.w === w && this.group.h === h) return this.group;
    this.freeGroup();
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    this.group = { tex, fbo, w, h };
    return this.group;
  }

  private freeGroup() {
    if (!this.group) return;
    this.gl.deleteTexture(this.group.tex);
    this.gl.deleteFramebuffer(this.group.fbo);
    this.group = null;
  }

  /**
   * Lays a part at `angle` (degrees: the ring about the art's centre, a blade about its own point) and slid down
   * `dy` (units): its picture in that very pose as it is, else the nearest one turned or slid by the difference.
   */
  private lay(layer: Layer, name: PartName, angle: number, dy: number) {
    const pose = angle || dy;
    const rest = this.pictures.get(name);
    const exact = rest?.find((p) => p.pose === pose && p.scale === this.scale);
    let p = exact;
    if (!p) {
      const motion = this.pictures.get(`${name}@motion`);
      const pool = motion?.length ? motion : rest;
      if (!pool?.length) return;
      p = pool.reduce((a, b) => (Math.abs(b.pose - pose) < Math.abs(a.pose - pose) ? b : a));
    }
    const gl = this.gl;
    const k = this.scale / p.scale;
    const rect: [number, number, number, number] = [p.x * k - layer.x0, p.y * k - layer.y0, p.w * k, p.h * k];
    let m = IDENTITY;
    if (p !== exact) {
      if (angle) {
        const [cx, cy] = name === 'ring' ? RING_CENTRE : (this.origins.get(name) ?? [0, 0]);
        m = turnAbout(angle - p.pose, cx * this.scale - layer.x0, cy * this.scale - layer.y0);
      } else if (dy || p.pose) m = [1, 0, 0, 1, 0, (dy - p.pose) * this.scale];
    }
    gl.uniform4f(this.u.u_rect!, rect[0], rect[1], rect[2], rect[3]);
    gl.uniform3f(this.u.u_m0!, m[0], m[2], m[4]);
    gl.uniform3f(this.u.u_m1!, m[1], m[3], m[5]);
    gl.uniform1f(this.u.u_flip!, 0);
    gl.uniform1f(this.u.u_smooth!, p === exact && k === 1 ? 0 : 1);
    gl.bindTexture(gl.TEXTURE_2D, p.tex);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  /** The points the blades turn about (units), from the art. */
  private origins = new Map<string, [number, number]>();
  setOrigins(parts: GateParts) {
    parts.blades.forEach((b, i) => this.origins.set(`blade${i}`, b.origin));
  }

  /** What it holds on the graphics card, bytes. */
  memory(): number {
    let bytes = 0;
    for (const list of this.pictures.values()) for (const p of list) bytes += p.w * p.h * 4;
    if (this.group) bytes += this.group.w * this.group.h * 4;
    return bytes;
  }

  dispose() {
    const gl = this.gl;
    if (!gl.isContextLost()) {
      this.clear();
      this.freeGroup();
      // (Its program stays the context's: lib/glProgram.ts.)
      gl.deleteVertexArray(this.vao);
    }
  }
}

/**
 * The gate's program, asked for (compiled aside, lib/glProgram.ts). As the scene's canvas is made
 * (features/GlCompositor.tsx), before the scene's own programs: where the browser compiles them one wave after
 * another (Firefox), the gate's is in the first, and the gate shows before the sky and the land.
 */
export function prepareGate(gl: WebGL2RenderingContext): ProgramRef {
  return requestProgram(gl, VS, FS);
}
