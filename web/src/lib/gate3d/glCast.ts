// Our own gate's shadow under the sun, or a close pair's two (docs/GATE_PLAN.md; WebGL2 only), as dark and as coloured as the characters' (lib/character/light.ts sunlightOf): on the ground as it rolls, the
// platform, its steps; and the platform's on the ground. Worked out at each place: the line from there to the sun goes through the ring (a slab with a round hole; none while the gate is open or its
// iris shut), or misses it. Crisp near its foot, softer further off. What falls behind the gate is a second layer, under it. Drawn again only as the sun moves.
import { scaleAt, seen, type Ground } from '../character/ground.ts';
import { groundMesh, type Side, type Sunlight } from '../character/glShadow.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../gl3d.ts';
import { centreOf } from '../gateShine.ts';
import { requestProgram, type ProgramRef } from '../glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';
import { PLATFORM } from '../mount.ts';
import { FADES, RING_GLSL, SLAB } from './shade.ts';

/** The platform, as far back as the landing goes behind the gate. */
const BOX = { half: PLATFORM.width / 2, top: PLATFORM.height, back: -1.4, front: PLATFORM.landing } as const;

const VS = `#version 300 es
layout(location = 0) in vec4 a_at;
${EYE_GLSL}
out vec4 v_at;
void main() {
  v_at = a_at;
  gl_Position = seen(a_at.xyz);
}`;
const f = (v: number) => v.toFixed(4);
const FS = `#version 300 es
precision highp float;
in vec4 v_at;
// Each sun: the way to it, half its width; how dark its shadow is. Their colour. The gate's middle, how much of its opening is filled; whether there is a platform.
uniform vec4 u_sun[2];
uniform vec2 u_strength;
uniform vec3 u_color;
uniform vec2 u_gate;
uniform float u_platform;
// 1: only what is in front of the gate's plane, -1: only what is behind it, 0: all of it.
uniform float u_half;
out vec4 o;
${RING_GLSL}
// The platform's, on the ground: how far the line to the sun goes through it.
float platform(vec3 p, vec4 s) {
  vec3 way = mix(s.xyz, vec3(0.001), lessThan(abs(s.xyz), vec3(0.001)));
  vec3 a = (vec3(-${f(BOX.half)}, -1.0, ${f(BOX.back)}) - p) / way;
  vec3 b = (vec3(${f(BOX.half)}, ${f(BOX.top)}, ${f(BOX.front)}) - p) / way;
  vec3 lo = min(a, b);
  vec3 hi = max(a, b);
  return smoothstep(0.0, 0.06, min(hi.x, min(hi.y, hi.z)) - max(0.0, max(lo.x, max(lo.y, lo.z))));
}
void main() {
  float shown = u_half == 0.0 ? 1.0 : clamp(u_half * v_at.z / max(fwidth(v_at.z), 1e-5) + 0.5, 0.0, 1.0);
  float k = 0.0;
  for (int i = 0; i < 2; i++) {
    vec4 s = u_sun[i];
    float hidden = ring(v_at.xyz, s, u_gate);
    if (u_platform > 0.5 && u_half == 0.0) hidden = max(hidden, platform(v_at.xyz, s));
    // (What stands upright takes none with the sun behind it: it is in its own shade.)
    k += u_strength[i] * hidden * (v_at.w > 0.5 ? 1.0 : clamp(s.z * 4.0, 0.0, 1.0));
  }
  k *= shown;
  o = vec4(u_color * k, k);
}`;

/** The box on the screen it may fall in (scene px), or null. */
export function castBox(g: Ground, suns: readonly Sunlight[], side: Side): Rect | null {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  const centre = centreOf(g.footing, g.raised);
  const add = (x: number, y: number, z: number) => {
    if (side === 'front' ? z < -1.6 : z > g.line + 0.6) return;
    const p = seen(g.eye, { x, y, z: Math.min(g.eye.distance - 0.6, z) });
    [x0, y0, x1, y1] = [Math.min(x0, p.x), Math.min(y0, p.y), Math.max(x1, p.x), Math.max(y1, p.y)];
  };
  for (const { from } of suns)
    for (const reach of [0, 0.25, 0.5, 0.75, 1])
      for (let a = 0; a < 2 * Math.PI; a += 0.2) {
        const [x, y] = [1.25 * SLAB.outer * Math.sin(a), centre + SLAB.outer * Math.cos(a)];
        const t = (reach * Math.max(0, y)) / Math.max(0.05, from[1]);
        const z = -from[2] * Math.min(FADES[1], t);
        for (const up of [-0.3, g.solids.length ? PLATFORM.height + 0.1 : 0.3]) for (const dz of [-1.6, 1.8]) add(x - from[0] * Math.min(FADES[1], t), up, z + dz);
      }
  x0 = Math.max(0, x0);
  y0 = Math.max(0, y0);
  x1 = Math.min(g.view.width, x1);
  y1 = Math.min(g.view.height, y1);
  return x1 - x0 < 1 || y1 - y0 < 1 || !Number.isFinite(scaleAt(g.eye, 0)) ? null : { x: Math.floor(x0), y: Math.floor(y0), w: Math.ceil(x1) - Math.floor(x0), h: Math.ceil(y1) - Math.floor(y0) };
}

export class CastRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private samples: Samples;
  private ground: Ground | null = null;
  private parts: Buffers[] = [];
  private drawn = '';
  private side: Side;

  static create(target: HTMLCanvasElement | Surface, side: Side): CastRenderer | null {
    const surface = surfaceFor(target);
    return surface && new CastRenderer(surface, side);
  }

  private constructor(surface: Surface, side: Side) {
    this.side = side;
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
  }

  get failed() {
    return this.ref.failed;
  }

  draw(g: Ground, suns: readonly Sunlight[], filled: boolean, dpr: number) {
    const key = [filled, dpr, ...suns.flatMap((s) => [...s.from, s.strength, ...s.color]).map((v) => v.toFixed(3))].join();
    if (key === this.drawn && g === this.ground) return;
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    this.drawn = key;
    if (g !== this.ground) {
      for (const p of this.parts) freeMesh(gl, p);
      this.parts = [groundMesh(g, this.side), ...(g.cover ? [g.cover] : [])].map((c) => uploadMesh(gl, c, [[0, 4, 0]], 4));
      this.ground = g;
    }
    const box = suns.length ? castBox(g, suns, this.side) : null;
    this.surface.gain?.(box ? 1 : 0);
    if (!box) return;
    const [w, h] = [Math.max(1, Math.round(box.w * dpr)), Math.max(1, Math.round(box.h * dpr))];
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    const { u } = program;
    gl.useProgram(program.program);
    setEye(gl, program, g.eye, box);
    const [a, b = a] = suns as [Sunlight, Sunlight?];
    gl.uniform4fv(u.u_sun!, [...a.from, a.spread, ...b!.from, b!.spread]);
    gl.uniform2f(u.u_strength!, a.strength, suns[1]?.strength ?? 0);
    gl.uniform3fv(u.u_color!, a.color as unknown as number[]);
    gl.uniform2f(u.u_gate!, centreOf(g.footing, g.raised), filled ? 1 : 0);
    gl.uniform1f(u.u_platform!, g.footing === 'ramp' ? 1 : 0);
    for (const [i, p] of this.parts.entries()) {
      // (The ground is cut by its own edge; a platform, by the gate's plane.)
      gl.uniform1f(u.u_half!, i === 0 ? 0 : this.side === 'front' ? 1 : -1);
      gl.bindVertexArray(p.vao);
      gl.drawElements(gl.TRIANGLES, p.count, gl.UNSIGNED_SHORT, 0);
    }
    gl.bindVertexArray(null);
    this.samples.end(this.surface);
    this.samples.free();
  }

  dispose() {
    for (const p of this.parts) freeMesh(this.gl, p);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
