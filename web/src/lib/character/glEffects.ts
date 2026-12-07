// The characters' traces drawn by the graphics card (WebGL2 only; effects.ts has what there is): boot prints lying on the
// ground, a layer under the characters, drawn again as one is made or fades; what is thrown up, a layer over them, while
// there is any. Flat and crisp as the scene: a print is a sole's outline and its tread, a puff a few lobes with one even
// tone. Each layer is boxed to what it holds.
import { EYE_GLSL, Samples, setEye } from '../gl3d.ts';
import { requestProgram, type ProgramRef } from '../glProgram.ts';
import { releaseSurface, surfaceFor, type Surface } from '../glSurface.ts';
import { stepped } from './glPerson.ts';
import type { Print, Puff } from './effects.ts';
import { isBehind, scaleAt, seen, type Ground } from './ground.ts';

const PRINT_VS = `#version 300 es
layout(location = 0) in vec4 a_at;
layout(location = 1) in vec4 a_how;
${EYE_GLSL}
out vec2 v_at;
out float v_alpha;
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1));
  // Along the boot from behind its heel to past its toes; across it.
  v_at = vec2(mix(-0.1, 0.245, c.x), mix(-0.07, 0.07, c.y));
  v_alpha = a_how.x;
  float s = sin(a_at.w);
  float k = cos(a_at.w);
  vec2 p = vec2(s, k) * v_at.x + vec2(k, -s) * v_at.y * a_how.y;
  gl_Position = seen(vec3(a_at.x + p.x * a_how.z, a_at.y, a_at.z + p.y * a_how.z));
}`;
const PRINT_FS = `#version 300 es
precision highp float;
in vec2 v_at;
in float v_alpha;
uniform vec3 u_color;
out vec4 o;
void main() {
  // A sole: as wide as a boot is all along it, narrow under the arch, round at both ends; its inner side straighter.
  float x = v_at.x;
  float wide = mix(mix(0.031, 0.022, smoothstep(-0.02, 0.045, x)), 0.045, smoothstep(0.045, 0.125, x));
  wide *= sqrt(clamp((x + 0.08) / 0.035, 0.0, 1.0) * clamp((0.224 - x) / 0.075, 0.0, 1.0));
  float y = v_at.y - 0.005 * smoothstep(0.05, 0.14, x);
  float d = abs(y) - wide;
  float edge = max(fwidth(v_at.y) * 0.8, 1e-4);
  float shown = 1.0 - smoothstep(-edge, edge, d);
  // Its lugs, deeper than between them; its heel's and its toes' ends deepest. (Too far off to tell: none.)
  float lug = smoothstep(0.3, 0.55, abs(fract(x * 26.0 + 0.3) - 0.5) * 2.0);
  float told = clamp(0.0075 / max(fwidth(x), 1e-5) - 1.0, 0.0, 1.0);
  float deep = 0.62 + 0.38 * max(smoothstep(0.15, 0.2, x), smoothstep(-0.035, -0.06, x));
  float a = shown * v_alpha * deep * mix(0.85, 0.6 + 0.4 * lug, told);
  if (a < 0.003) discard;
  o = vec4(u_color * a, a);
}`;
const PUFF_VS = `#version 300 es
layout(location = 0) in vec4 a_at;
layout(location = 1) in vec4 a_how;
layout(location = 2) in float a_seed;
${EYE_GLSL}
out vec2 v_at;
out vec4 v_color;
out float v_seed;
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 2.0 - 1.0;
  v_at = c * 1.25;
  v_color = a_how;
  v_seed = a_seed;
  gl_Position = seen(a_at.xyz + vec3(v_at * a_at.w, 0.0));
}`;
const PUFF_FS = `#version 300 es
precision highp float;
in vec2 v_at;
in vec4 v_color;
in float v_seed;
out vec4 o;
void main() {
  // Three lobes round its middle, turned by its seed.
  float d = length(v_at) - 0.62;
  for (int i = 0; i < 3; i++) {
    float a = v_seed * 43.0 + float(i) * 2.2;
    d = min(d, length(v_at - vec2(cos(a), sin(a)) * 0.45) - 0.4 - 0.12 * fract(v_seed * 17.0 + float(i) * 0.37));
  }
  float edge = max(fwidth(d), v_color.a > 0.6 ? 0.06 : 0.3);
  float a = v_color.a * (1.0 - smoothstep(-edge, edge, d));
  if (a < 0.003) discard;
  o = vec4(v_color.rgb * a, a);
}`;

type Kind = 'prints' | 'puffs';
export class TraceRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private samples: Samples;
  private vao: WebGLVertexArrayObject | null = null;
  private buffer: WebGLBuffer | null = null;
  private kind: Kind;
  private empty = true;

  static create(target: HTMLCanvasElement | Surface, kind: Kind): TraceRenderer | null {
    const surface = surfaceFor(target);
    return surface && new TraceRenderer(surface, kind);
  }

  private constructor(surface: Surface, kind: Kind) {
    this.surface = surface;
    this.gl = surface.gl;
    this.kind = kind;
    this.samples = new Samples(this.gl);
    this.ref = kind === 'prints' ? requestProgram(this.gl, PRINT_VS, PRINT_FS) : requestProgram(this.gl, PUFF_VS, PUFF_FS);
  }

  get failed() {
    return this.ref.failed;
  }

  hide() {
    if (this.empty) return;
    this.empty = true;
    this.surface.gain?.(0);
    this.samples.free();
  }

  /** Draws them; false while its program is still compiling. `color`: the prints' shade. */
  draw(list: readonly (Print | Puff)[], g: Ground, dpr: number, color: readonly [number, number, number] = [0, 0, 0]): boolean {
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return false;
    const shown = list.filter((p) => p.age >= 0 && p.z < g.eye.distance - 1 && !(this.kind === 'prints' && isBehind(p)));
    let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
    for (const p of shown) {
      const at = seen(g.eye, p);
      const r = scaleAt(g.eye, p.z) * ('r' in p ? (p.r + p.grows * p.age) * 1.3 : 0.28);
      x0 = Math.min(x0, at.x - r);
      x1 = Math.max(x1, at.x + r);
      y0 = Math.min(y0, at.y - r);
      y1 = Math.max(y1, at.y + r);
    }
    x0 = Math.max(0, x0);
    y0 = Math.max(0, y0);
    x1 = Math.min(g.view.width, x1);
    y1 = Math.min(g.view.height, y1);
    if (x1 - x0 < 1 || y1 - y0 < 1) {
      this.hide();
      return true;
    }
    const had = this.surface.box;
    const snap = (v: number) => Math.floor(v * dpr) / dpr;
    const box = { x: snap(x0), y: snap(y0), w: stepped(x1 - x0, dpr, had.w), h: stepped(y1 - y0, dpr, had.h) };
    const w = Math.max(1, Math.round(box.w * dpr));
    const h = Math.max(1, Math.round(box.h * dpr));
    this.surface.place(w, h, box);
    // (Puffs lie over everyone there is: lib/glCompositor.ts orders by number.)
    if (this.kind === 'puffs') this.surface.order?.(3.8);
    this.samples.begin(w, h);
    const each = this.kind === 'prints' ? 8 : 9;
    const data = new Float32Array(shown.length * each);
    shown.forEach((p, i) => {
      if ('r' in p) {
        const t = p.age / p.lasts;
        data.set([p.x, p.y, p.z, p.r + p.grows * p.age, ...p.color, p.alpha * Math.min(1, (1 - t) * 1.6) * Math.min(1, p.age * 22 + 0.2), p.seed], i * each);
      } else data.set([p.x, p.y + 0.002, p.z, p.heading, p.alpha * Math.min(1, (1 - p.age / p.lasts) * 2.5), p.side ? -1 : 1, p.size, 0], i * each);
    });
    if (!this.vao) {
      this.vao = gl.createVertexArray()!;
      this.buffer = gl.createBuffer()!;
      gl.bindVertexArray(this.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
      for (const [at, n, from] of this.kind === 'prints' ? [[0, 4, 0], [1, 4, 4]] : [[0, 4, 0], [1, 4, 4], [2, 1, 8]]) {
        gl.enableVertexAttribArray(at!);
        gl.vertexAttribPointer(at!, n!, gl.FLOAT, false, each * 4, from! * 4);
        gl.vertexAttribDivisor(at!, 1);
      }
    }
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
    gl.useProgram(program.program);
    setEye(gl, program, g.eye, box);
    if (this.kind === 'prints') gl.uniform3f(program.u.u_color!, ...(color as [number, number, number]));
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, shown.length);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(null);
    this.samples.end(this.surface);
    this.surface.gain?.(1);
    this.empty = false;
    return true;
  }

  dispose() {
    if (this.vao) this.gl.deleteVertexArray(this.vao);
    if (this.buffer) this.gl.deleteBuffer(this.buffer);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
