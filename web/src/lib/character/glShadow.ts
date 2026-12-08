// The characters' shadows under the sun (docs/CHARACTER_PLAN.md phase 3; WebGL2 only): each one's own shape, whatever
// they do, seen from the sun (a small depth map), falls on the ground as it rolls, the platform, its steps and its walls.
// Crisp at their feet, softer further off, as wide a sun as the planet's makes it; fainter as the sun gets low or the
// clouds hide it. All of them in one layer of the scene's canvas, under the characters themselves, drawn after they moved
// (lib/glCompositor.ts `last`), and only when one did or the sun has. Two that fall on the same place are no darker,
// nor what falls in our own gate's (lib/gate3d/glCast.ts).
// What of them falls behind the gate is a second layer (`Side`), under the gate, which hides it.
import { GATE_GLSL, MODEL_GLSL, SKIN_GLSL, drawModel, middleOf, stepped } from './glPerson.ts';
import type { Model } from './rig/model.ts';
import { scaleAt, seen, type Cover, type Ground, type Place } from './ground.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../gl3d.ts';
import { requestProgram, type ProgramRef } from '../glProgram.ts';
import { RING_GLSL } from '../gate3d/shade.ts';
import { centreOf } from '../gateShine.ts';
import { PLATFORM } from '../mount.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';

type V3 = readonly [number, number, number];
/** Someone who casts one: their shape, their place (feet, m), the way they face. */
export type Caster = { model: Model; skin: Float32Array; at: Place; facing: number };
/** The sun on them: the way to it, how dark a shadow it makes (0 to 1) and its colour, half how wide it is in the sky (radians). */
export type Sunlight = { from: V3; strength: number; color: V3; spread: number };

/** The near ground and what stands in front of the gate's plane, or the land's ground behind them and the back of a platform. */
export type Side = 'front' | 'behind';

/** A shadow goes no further than this from what makes it, m, fading from `FADE`. */
const REACH = 8;
const FADE = 4.5;
/** How far round someone's middle they go at most, m; their map's size, texels. */
const AROUND = 1.3;
const MAP = 512;
/** Its edges are never softer than this, m (its samples would show). */
const SOFTEST = 0.045;

const MAP_VS = `#version 300 es
${MODEL_GLSL}
${SKIN_GLSL}
uniform vec3 u_middle;
uniform vec3 u_side;
uniform vec3 u_up;
uniform vec3 u_from;
void main() {
  vec3 d = (skinned(vec4(a_at, 1.0)) - u_middle) / ${AROUND.toFixed(2)};
  gl_Position = vec4(dot(d, u_side), dot(d, u_up), -dot(d, u_from), 1.0);
}`;
const MAP_FS = `#version 300 es
precision mediump float;
void main() {}`;

const VS = `#version 300 es
layout(location = 0) in vec4 a_at;
${EYE_GLSL}
out vec4 v_at;
void main() {
  v_at = a_at;
  gl_Position = seen(a_at.xyz);
}`;
const FS = `#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec4 v_at;
uniform sampler2DShadow u_map;
// Where their map is in it: its corner, its size.
uniform vec4 u_cell;
uniform vec3 u_middle;
uniform vec3 u_side;
uniform vec3 u_up;
uniform vec3 u_from;
uniform float u_spread;
uniform vec4 u_dark;
// How much of it what stands upright takes (none when the sun is behind it: it is in its own shade).
uniform float u_upright;
// 1: only what is in front of the gate's plane, -1: only what is behind it, 0: all of it.
uniform float u_half;
${GATE_GLSL}
// Our own gate, whose shadow is there already: how high its middle is, whether its opening is filled, whether it is there.
uniform vec3 u_ring;
${RING_GLSL}
out vec4 o;
void main() {
  float shown = before(v_at.x, v_at.z) * (u_half == 0.0 ? 1.0 : clamp(u_half * v_at.z / max(fwidth(v_at.z), 1e-5) + 0.5, 0.0, 1.0));
  vec3 d = v_at.xyz - u_middle;
  // How far behind them, along the light.
  float far = -dot(d, u_from);
  vec2 at = vec2(dot(d, u_side), dot(d, u_up)) / ${(2 * AROUND).toFixed(2)} + 0.5;
  float soft = clamp(far * u_spread, ${((1.1 * 2 * AROUND) / MAP).toFixed(5)}, ${SOFTEST.toFixed(3)}) / ${(2 * AROUND).toFixed(2)};
  vec2 off = abs(at - 0.5);
  float s = 0.0;
  if (max(off.x, off.y) < 0.5 - 2.0 * soft) {
    float depth = min(0.9999, 0.5 + 0.5 * far / ${AROUND.toFixed(2)} - 0.004);
    for (int i = 0; i < 16; i++) {
      float r = sqrt((float(i) + 0.5) / 16.0) * soft;
      float a = float(i) * 2.39996;
      s += 1.0 - texture(u_map, vec3(u_cell.xy + (at + r * vec2(cos(a), sin(a))) * u_cell.zw, depth));
    }
    s /= 16.0;
  }
  float takes = v_at.w > 0.5 ? 1.0 : u_upright;
  float k = shown * u_dark.a * s * takes * (1.0 - smoothstep(${FADE.toFixed(1)}, ${REACH.toFixed(1)}, far)) * (1.0 - u_ring.z * ring(v_at.xyz, vec4(u_from, u_spread), u_ring.xy));
  o = vec4(u_dark.rgb * k, k);
}`;

const cross = (a: V3, b: V3): [number, number, number] => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): [number, number, number] => {
  const n = Math.hypot(...a) || 1;
  return [a[0] / n, a[1] / n, a[2] / n];
};

/** How far a shadow goes along the ground for each metre of height, at most `REACH`. */
const runOf = (from: V3) => Math.hypot(from[0], from[2]) / Math.max(0.02, from[1]);

/** The box on the screen the shadows fall in, on one side of the gate, scene px (what of it is in the view), or null: none is. */
export function shadowBox(casters: readonly Caster[], g: Ground, from: V3, where: Side = 'front'): Rect | null {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  const run = runOf(from);
  const flat = Math.hypot(from[0], from[2]) || 1;
  const way = [-from[0] / flat, -from[2] / flat] as const;
  for (const { at } of casters) {
    const ground = g.earth(at.x, at.z);
    const gone = (up: number) => at.z + way[1] * Math.min(REACH, up * run);
    const ends = [gone(Math.max(0, at.y - ground)), gone(at.y - ground + 1.9)];
    if (where === 'front' ? Math.max(...ends) < -0.75 : Math.min(...ends) > g.line + 0.75) continue;
    const heights = g.solids.length ? [ground - 0.1, Math.max(at.y, PLATFORM.height)] : [ground - 0.1, ground + 0.1];
    // From under their feet to their head's.
    for (const up of [Math.max(0, at.y - ground), at.y - ground + 1.9]) {
      const gone = Math.min(REACH, up * run);
      const [x, z] = [at.x + way[0] * gone, at.z + way[1] * gone];
      for (const dx of [-0.75, 0.75])
        for (const dz of [-0.75, 0.75])
          for (const y of heights) {
            const p = seen(g.eye, { x: x + dx, y, z: Math.min(g.eye.distance - 0.5, z + dz) });
            x0 = Math.min(x0, p.x);
            x1 = Math.max(x1, p.x);
            y0 = Math.min(y0, p.y);
            y1 = Math.max(y1, p.y);
          }
    }
  }
  x0 = Math.max(0, x0);
  y0 = Math.max(0, y0);
  x1 = Math.min(g.view.width, x1);
  y1 = Math.min(g.view.height, y1);
  return x1 - x0 < 1 || y1 - y0 < 1 ? null : { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

const ACROSS = 64;
const DEEP = 36;
/** The ground on one side of the gate as far as the screen shows it, as it rolls: from its far edge to the near ground's, or from there to the bottom of the screen. */
export function groundMesh(g: Ground, where: Side = 'front'): Cover {
  const { eye, view } = g;
  const near = Math.min(eye.distance - 0.8, eye.distance - (eye.eye * eye.focal) / Math.max(1, view.height - eye.horizon) + 0.4);
  const corners = new Float32Array((ACROSS + 1) * (DEEP + 1) * 4);
  const triangles = new Uint16Array(ACROSS * DEEP * 6);
  let t = 0;
  for (let i = 0; i <= DEEP; i++)
    for (let j = 0; j <= ACROSS; j++) {
      // (On a line of the screen's: its far edge is where that line meets it.)
      const px = -40 + ((view.width + 80) * j) / ACROSS;
      const at = (z: number) => (px - eye.cx) / scaleAt(eye, z);
      const z = where === 'front' ? g.line + (near - g.line) * (i / DEEP) ** 1.15 : ((back: number) => back + (Math.max(back, g.line) - back) * (i / DEEP))(g.drawn(at(-2)));
      const x = at(z);
      const k = i * (ACROSS + 1) + j;
      corners.set([x, g.earth(x, z) - 0.012, z, 1], k * 4);
      if (i === DEEP || j === ACROSS) continue;
      triangles.set([k, k + 1, k + ACROSS + 1, k + 1, k + ACROSS + 2, k + ACROSS + 1], t);
      t += 6;
    }
  return { corners, triangles };
}

export class ShadowRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private map: ProgramRef;
  private ref: ProgramRef;
  private samples: Samples;
  private maps: { tex: WebGLTexture; fbo: WebGLFramebuffer; rows: number; columns: number } | null = null;
  private ground: Ground | null = null;
  private parts: Buffers[] = [];
  private empty = true;
  private side: Side;

  static create(target: HTMLCanvasElement | Surface, side: Side = 'front'): ShadowRenderer | null {
    const surface = surfaceFor(target);
    return surface && new ShadowRenderer(surface, side);
  }

  private constructor(surface: Surface, side: Side) {
    this.side = side;
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.map = requestProgram(this.gl, MAP_VS, MAP_FS);
    this.ref = requestProgram(this.gl, VS, FS);
  }

  get failed() {
    return this.map.failed || this.ref.failed;
  }

  /** No shadow: nothing of it is laid. */
  hide() {
    if (this.empty) return;
    this.empty = true;
    this.surface.gain?.(0);
    this.samples.free();
  }

  /** Draws everyone's; `filled`: the gate hides what is past it. False while its programs are still compiling. */
  draw(casters: readonly Caster[], g: Ground, sun: Sunlight, dpr: number, filled: boolean): boolean {
    const gl = this.gl;
    const map = this.map.get();
    const program = this.ref.get();
    if (!map || !program || gl.isContextLost()) return false;
    const around = sun.strength > 0.01 ? shadowBox(casters, g, sun.from, this.side) : null;
    if (!around) {
      this.hide();
      return true;
    }
    if (this.ground !== g) {
      for (const p of this.parts) freeMesh(gl, p);
      this.parts = [groundMesh(g, this.side), ...(g.cover ? [g.cover] : [])].map((c) => uploadMesh(gl, c, [[0, 4, 0]], 4));
      this.ground = g;
    }
    const side = unit(cross(Math.abs(sun.from[1]) > 0.98 ? [0, 0, 1] : [0, 1, 0], sun.from));
    const up = cross(sun.from, side);
    const middles = casters.map((c) => middleOf(c.model, c.skin));
    const way = (u: Record<string, WebGLUniformLocation | null>, middle: V3) => {
      gl.uniform3f(u.u_middle!, ...(middle as [number, number, number]));
      gl.uniform3f(u.u_side!, ...side);
      gl.uniform3f(u.u_up!, ...up);
      gl.uniform3f(u.u_from!, ...(sun.from as [number, number, number]));
    };

    // Each seen from the sun, in a map of their own.
    const { fbo, tex, rows, columns } = this.mapsFor(casters.length);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.SCISSOR_TEST);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    gl.useProgram(map.program);
    const cell = (i: number) => [i % columns, Math.floor(i / columns)] as const;
    casters.forEach((c, i) => {
      const [x, y] = cell(i);
      gl.viewport(x * MAP, y * MAP, MAP, MAP);
      way(map.u, middles[i]!);
      gl.uniform4fv(map.u.u_bones!, c.skin);
      drawModel(gl, c.model);
    });

    // What they fall on: what is nearest the eye, then each one's shadow on it.
    const had = this.surface.box;
    const snap = (v: number) => Math.floor(v * dpr) / dpr;
    const box = { x: snap(around.x), y: snap(around.y), w: stepped(around.w, dpr, had.w), h: stepped(around.h, dpr, had.h) };
    const w = Math.max(1, Math.round(box.w * dpr));
    const h = Math.max(1, Math.round(box.h * dpr));
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    const { u } = program;
    gl.useProgram(program.program);
    setEye(gl, program, g.eye, box);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.uniform1i(u.u_map!, 0);
    gl.uniform1f(u.u_filled!, filled && this.side === 'front' ? 1 : 0);
    gl.uniform1f(u.u_spread!, sun.spread);
    gl.uniform3f(u.u_ring!, centreOf(g.footing, g.raised), filled ? 1 : 0, g.raised ? 1 : 0);
    gl.uniform4f(u.u_dark!, sun.color[0], sun.color[1], sun.color[2], sun.strength);
    gl.uniform1f(u.u_upright!, Math.min(1, Math.max(0, sun.from[2] * 4)));
    const parts = () => {
      for (const [i, p] of this.parts.entries()) {
        // (The ground is cut by its own edge; a platform, by the gate's plane.)
        gl.uniform1f(u.u_half!, i === 0 ? 0 : this.side === 'front' ? 1 : -1);
        gl.bindVertexArray(p.vao);
        gl.drawElements(gl.TRIANGLES, p.count, gl.UNSIGNED_SHORT, 0);
      }
    };
    gl.colorMask(false, false, false, false);
    way(u, middles[0]!);
    parts();
    gl.colorMask(true, true, true, true);
    gl.depthMask(false);
    gl.enable(gl.BLEND);
    gl.blendEquation(gl.MAX);
    casters.forEach((_, i) => {
      const [x, y] = cell(i);
      way(u, middles[i]!);
      gl.uniform4f(u.u_cell!, x / columns, y / rows, 1 / columns, 1 / rows);
      parts();
    });
    gl.blendEquation(gl.FUNC_ADD);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindTexture(gl.TEXTURE_2D, null);
    this.samples.end(this.surface);
    this.surface.gain?.(1);
    this.empty = false;
    return true;
  }

  private mapsFor(count: number) {
    const columns = Math.min(4, count);
    const rows = Math.ceil(count / 4);
    if (this.maps && this.maps.columns === columns && this.maps.rows === rows) return this.maps;
    const gl = this.gl;
    this.freeMaps();
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT16, columns * MAP, rows * MAP);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
    gl.drawBuffers([gl.NONE]);
    return (this.maps = { tex, fbo, rows, columns });
  }

  private freeMaps() {
    if (!this.maps) return;
    this.gl.deleteFramebuffer(this.maps.fbo);
    this.gl.deleteTexture(this.maps.tex);
    this.maps = null;
  }

  dispose() {
    for (const p of this.parts) freeMesh(this.gl, p);
    this.freeMaps();
    this.samples.free();
    releaseSurface(this.surface);
  }
}
