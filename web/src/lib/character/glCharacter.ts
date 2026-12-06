// The experimental character drawn by the graphics card (WebGL2 only, docs/CHARACTER_PLAN.md): his mesh (lib/character/
// figure.ts) carried by his bones (lib/character/body.ts), seen from where the platform is seen from (lib/character/
// ground.ts), flat and crisp as the scene: each colour in two tones, lit and shaded, an even line between them. What
// stands between him and the eye (the platform or the ramp, when he is beside it) hides him: drawn first for its depth,
// and for the soft shade he makes under him, which lies on whatever is there: the ground, a tread, the landing.
// A layer of the scene's canvas (lib/glCompositor.ts), no bigger than he is, drawn again only when he moves or his
// light changes; antialiased by multisampling.
import type { Figure } from '@stargate/shared';
import { BONES, CHEST, HEAD, JOINTS, PELVIS, TAIL, armBones, carried, legBones } from './body.ts';
import { scaleAt, seen, type Cover, type Eye, type Place } from './ground.ts';
import { CORNER, figure } from './figure.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from '../gl3d.ts';
import { requestProgram, type Program, type ProgramRef } from '../glProgram.ts';
import { RING_METRES } from '../mount.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';

type V3 = readonly [number, number, number];
/** His light: the hour's (each channel 0 to 1), where it comes from, how dark his shaded side is (a share of the lit one). */
export type CharacterLight = { light: V3; from: V3; shade: V3; veil: { color: V3; amount: number } | null };

/** How dark his shade is under his soles. */
const SHADE = 0.62;

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
layout(location = 3) in vec4 a_bone;
uniform vec4 u_bones[${BONES * 3}];
${EYE_GLSL}
out vec3 v_out;
out vec3 v_color;
out vec3 v_dark;
vec3 carry(int b, vec4 p) { return vec3(dot(u_bones[b], p), dot(u_bones[b + 1], p), dot(u_bones[b + 2], p)); }
void main() {
  int a = int(a_bone.x) * 3;
  int b = int(a_bone.y) * 3;
  vec4 p = vec4(a_at, 1.0);
  vec3 at = mix(carry(a, p), carry(b, p), a_bone.z);
  vec4 n = vec4(a_out, 0.0);
  v_out = mix(carry(a, n), carry(b, n), a_bone.z);
  v_color = a_color;
  v_dark = vec3(a_bone.w, at.x, at.z);
  gl_Position = seen(at);
}`;

/** GLSL: how much shows of something at (x, z): none past the gate's plane when its event horizon or its iris fills it (`u_filled`), as far as the ring goes at his feet. */
const GATE_GLSL = `uniform float u_filled;
float before(float x, float z) {
  float edge = clamp(z / max(fwidth(z), 1e-5) + 0.5, 0.0, 1.0);
  return u_filled > 0.5 && abs(x) < ${(RING_METRES * 0.407).toFixed(2)} ? edge : 1.0;
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_out;
in vec3 v_color;
in vec3 v_dark;
${GATE_GLSL}
uniform vec3 u_light;
uniform vec3 u_shade;
uniform vec3 u_from;
uniform vec4 u_veil;
out vec4 o;
void main() {
  float shown = before(v_dark.y, v_dark.z);
  float lit = dot(normalize(v_out), u_from) - v_dark.x;
  float edge = max(fwidth(lit), 0.002);
  vec3 c = v_color * mix(u_shade, u_light, smoothstep(-edge, edge, lit - 0.12));
  if (shown <= 0.0) discard;
  o = vec4(mix(c, u_veil.rgb, u_veil.a), 1.0) * shown;
}`;

// The shade under him on the ground and the platform: the sky he keeps from it, most right under his soles, thinner as
// a foot or he himself is higher over it; soft, with no edge, gone SHADE_REACH m from him; hardly any on what stands
// upright (the steps' risers).
const SHADE_REACH = 0.66;
const SHADE_VS = `#version 300 es
layout(location = 0) in vec4 a_at;
${EYE_GLSL}
out vec4 v_at;
void main() {
  v_at = a_at;
  gl_Position = seen(a_at.xyz);
}`;
const SHADE_FS = `#version 300 es
precision highp float;
in vec4 v_at;
// Each sole's middle; the way it points and its length's share; his middle.
uniform vec3 u_soles[2];
uniform vec2 u_ways[2];
uniform vec3 u_body;
uniform float u_strength;
${GATE_GLSL}
out vec4 o;
void main() {
  float shown = before(v_at.x, v_at.z);
  float s = 0.0;
  for (int i = 0; i < 2; i++) {
    vec2 d = v_at.xz - u_soles[i].xz;
    vec2 a = vec2(dot(d, u_ways[i]) / 0.34, dot(d, vec2(u_ways[i].y, -u_ways[i].x)) / 0.19);
    float near = max(0.0, 1.0 - dot(a, a));
    float up = max(0.0, u_soles[i].y - v_at.y);
    s += 0.9 * near * near * max(0.0, 1.0 - up * 3.5) * step(v_at.y, u_soles[i].y + 0.1);
  }
  vec2 b = (v_at.xz - u_body.xz) / ${SHADE_REACH.toFixed(2)};
  float near = max(0.0, 1.0 - dot(b, b));
  float over = max(0.0, u_body.y - v_at.y - 0.95);
  s += 0.5 * near * near * near / (1.0 + 2.2 * over);
  o = vec4(0.0, 0.0, 0.0, shown * u_strength * v_at.w * (1.0 - exp(-s)));
}`;

/** Points of him, and how far round each he goes, m: what his layer must hold. */
const PARTS: [number, V3, number][] = [
  [HEAD, [0, 1.7, 0.02], 0.18],
  [TAIL, [0, 1.6, -0.13], 0.12],
  [CHEST, [0, 1.3, -0.05], 0.27],
  [PELVIS, [0, 0.95, 0], 0.22],
  ...([0, 1] as const).flatMap((side): [number, V3, number][] => {
    const s = side ? -1 : 1;
    const a = armBones(side);
    const l = legBones(side);
    const { elbow, wrist, knee } = JOINTS;
    return [
      [a.forearm, [s * elbow[0], elbow[1], elbow[2]], 0.09],
      [a.hand, [s * wrist[0], wrist[1] - 0.08, wrist[2]], 0.13],
      [l.shin, [s * knee[0], knee[1], 0], 0.12],
      [l.foot, [s * knee[0], 0.05, -0.02], 0.12],
      [l.toes, [s * knee[0], 0.03, 0.18], 0.1],
    ];
  }),
];
/** Those of one planet lie over the land in front of the gate (`data-gl-z` 3), the nearest last. */
const orderOf = (z: number) => 3.1 + (Math.round(z * 20) / 20 + 1) * 0.005;
/** His mesh, and hers: one of each for all of a canvas. */
const bodies = new WeakMap<WebGL2RenderingContext, Partial<Record<Figure, Buffers>>>();
function bodyOn(gl: WebGL2RenderingContext, who: Figure): Buffers {
  const here = bodies.get(gl) ?? {};
  bodies.set(gl, here);
  return (here[who] ??= uploadMesh(gl, figure(who), [[0, 3, 0], [1, 3, 3], [2, 3, 6], [3, 4, 9]], CORNER));
}
/** The layer's sizes go in steps, px, and it only shrinks when it is this many too big: made again only now and then. */
const SIZES = 128;
const SLACK = 3;

/** The layer's box round him, scene px on the screen's pixels, what of him is in the view; `was`: its last size, kept if it will do. */
export function boxOf(bones: Float32Array, ground: Place, eye: Eye, view: { width: number; height: number }, dpr: number, was?: { w: number; h: number }): Rect {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const [bone, point, round] of PARTS) {
    const [x, y, z] = carried(bones, bone, point);
    const k = scaleAt(eye, Math.min(eye.distance - 0.5, z + round / 2));
    const at = seen(eye, { x, y, z });
    x0 = Math.min(x0, at.x - round * k);
    x1 = Math.max(x1, at.x + round * k);
    y0 = Math.min(y0, at.y - round * k);
    y1 = Math.max(y1, at.y + round * k);
  }
  // His shade, on the ground round him.
  const [hx, , hz] = carried(bones, PELVIS, JOINTS.pelvis);
  for (const dz of [-SHADE_REACH, SHADE_REACH]) {
    const z = Math.min(eye.distance - 0.5, hz + dz);
    for (const dx of [-SHADE_REACH, SHADE_REACH]) {
      const at = seen(eye, { x: hx + dx, y: ground.y, z });
      x0 = Math.min(x0, at.x);
      x1 = Math.max(x1, at.x);
      y1 = Math.max(y1, at.y);
    }
  }
  x0 = Math.max(0, x0);
  y0 = Math.max(0, y0);
  x1 = Math.min(view.width, x1);
  y1 = Math.min(view.height, y1);
  const size = (v: number, last = 0) => {
    const steps = Math.max(1, Math.ceil((v * dpr + 2) / SIZES));
    const had = Math.round((last * dpr) / SIZES);
    return ((had >= steps && had <= steps + SLACK ? had : steps) * SIZES) / dpr;
  };
  const snap = (v: number) => Math.floor(v * dpr) / dpr;
  return { x: snap(x0), y: snap(y0), w: size(x1 - x0, was?.w), h: size(y1 - y0, was?.h) };
}

/** A piece of ground about him, level, as far as his shade goes. */
function groundPiece(at: Place): Float32Array {
  const y = at.y - 0.012;
  const r = SHADE_REACH + 0.3;
  return new Float32Array([at.x - r, y, at.z - r, 1, at.x + r, y, at.z - r, 1, at.x - r, y, at.z + r, 1, at.x + r, y, at.z + r, 1]);
}

export class CharacterRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private shade: ProgramRef;
  private ground: { vao: WebGLVertexArrayObject; vertices: WebGLBuffer } | null = null;
  private around: Buffers | null = null;
  private cover: Cover | null = null;
  private samples: Samples;

  static create(target: HTMLCanvasElement | Surface): CharacterRenderer | null {
    const surface = surfaceFor(target);
    return surface && new CharacterRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
    this.shade = requestProgram(this.gl, SHADE_VS, SHADE_FS);
  }

  get failed() {
    return this.ref.failed || this.shade.failed;
  }

  /** Draws him, and his shade on the ground (at `ground`, under him), `filled` the gate hiding what of him is past it; false while his programs are still compiling. */
  draw(frame: { figure: Figure; bones: Float32Array; ground: Place; eye: Eye; view: { width: number; height: number }; dpr: number; cover: Cover | null; light: CharacterLight; filled: boolean }): boolean {
    const gl = this.gl;
    const program = this.ref.get();
    const shade = this.shade.get();
    if (!program || !shade || gl.isContextLost()) return false;
    const body = bodyOn(gl, frame.figure);
    if (this.cover !== frame.cover) {
      freeMesh(gl, this.around);
      this.around = frame.cover && uploadMesh(gl, frame.cover, [[0, 4, 0]], 4);
      this.cover = frame.cover;
    }
    const { eye, light } = frame;
    const box = boxOf(frame.bones, frame.ground, eye, frame.view, frame.dpr, this.surface.box);
    const w = Math.max(1, Math.round(box.w * frame.dpr));
    const h = Math.max(1, Math.round(box.h * frame.dpr));
    this.surface.place(w, h, box);
    this.surface.order?.(orderOf(frame.ground.z));
    this.samples.begin(w, h);
    // (The air in front of it veils it, as it does him.)
    this.drawShade(frame.bones, frame.ground, shade, eye, box, SHADE * (1 - (light.veil?.amount ?? 0)), frame.filled);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniform4fv(u.u_bones!, frame.bones);
    setEye(gl, program, eye, box);
    gl.uniform1f(u.u_filled!, frame.filled ? 1 : 0);
    gl.uniform3fv(u.u_light!, light.light as unknown as number[]);
    gl.uniform3fv(u.u_shade!, light.shade as unknown as number[]);
    gl.uniform3fv(u.u_from!, light.from as unknown as number[]);
    const veil = light.veil;
    gl.uniform4f(u.u_veil!, veil?.color[0] ?? 0, veil?.color[1] ?? 0, veil?.color[2] ?? 0, veil?.amount ?? 0);
    gl.bindVertexArray(body.vao);
    gl.drawElements(gl.TRIANGLES, body.count, gl.UNSIGNED_SHORT, 0);
    this.samples.end(this.surface);
    return true;
  }

  /** His shade on what is under him; the depth of what can hide him with it (the ground's is left out: nothing of him is under it). */
  private drawShade(bones: Float32Array, ground: Place, program: Program, eye: Eye, box: Rect, strength: number, filled: boolean) {
    const gl = this.gl;
    const u = program.u;
    gl.useProgram(program.program);
    setEye(gl, program, eye, box);
    const soles = ([0, 1] as const).map((side) => {
      const x = (side ? -1 : 1) * JOINTS.ankle[0];
      const bone = legBones(side).foot;
      return [carried(bones, bone, [x, 0, -0.07]), carried(bones, bone, [x, 0, 0.2])] as const;
    });
    gl.uniform3fv(u.u_soles!, soles.flatMap(([a, b]) => [(a[0] + b[0]) / 2, Math.min(a[1], b[1]), (a[2] + b[2]) / 2]));
    gl.uniform2fv(u.u_ways!, soles.flatMap(([a, b]) => {
      const n = Math.hypot(b[0] - a[0], b[2] - a[2]) || 1;
      return [(b[0] - a[0]) / n, (b[2] - a[2]) / n];
    }));
    gl.uniform3fv(u.u_body!, carried(bones, PELVIS, JOINTS.pelvis) as unknown as number[]);
    gl.uniform1f(u.u_strength!, strength);
    gl.uniform1f(u.u_filled!, filled ? 1 : 0);
    if (this.around) {
      gl.bindVertexArray(this.around.vao);
      gl.drawElements(gl.TRIANGLES, this.around.count, gl.UNSIGNED_SHORT, 0);
    }
    if (!this.ground) {
      const vao = gl.createVertexArray()!;
      const vertices = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 0, 0);
      this.ground = { vao, vertices };
    }
    gl.bindVertexArray(this.ground.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.ground.vertices);
    gl.bufferData(gl.ARRAY_BUFFER, groundPiece(ground), gl.DYNAMIC_DRAW);
    gl.depthMask(false);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.depthMask(true);
  }

  /** Nothing of him: he is through the gate. */
  hide() {
    // (Never drawn yet: nothing to clear, and no texture of its own to clear it in.)
    if (!this.surface.width) return;
    const gl = this.gl;
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  dispose() {
    if (this.ground) {
      this.gl.deleteVertexArray(this.ground.vao);
      this.gl.deleteBuffer(this.ground.vertices);
    }
    freeMesh(this.gl, this.around);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
