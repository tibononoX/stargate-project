// The unstable vortex bursting out of the gate (the owner's request, 2026-12-07), drawn by the graphics card (WebGL2 only):
// a layer of the scene's canvas in front of the gate, among the characters by its depth. When and how far it comes is
// lib/vortex.ts's; here its look, after the owner's clip of the show seen from the ramp: a round burst coming at whoever
// looks, in metres and in the ground's perspective (lib/gl3d.ts); smooth at first, swelling into billows; tufts at its edge;
// four flat tones, white above, pale blue below, broken by fine streaks that run out from its centre. No splash is thrown off
// it, and it does not turn (the owner). Under the sea, bubbles rise from it. Drawn only while there is something of it: the
// rest of the time the layer is one pixel. Its programs, and the event horizon's, are asked for a moment after the scene is
// there, so that they are ready when the gate opens.
import { NOISE } from './eventHorizon.ts';
import type { Veil } from './gateLight.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from './gl3d.ts';
import { horizonPrograms } from './glHorizon.ts';
import { ZERO_GLSL, requestProgram, resolveAll, type Program, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from './glSurface.ts';
import { CAP, NARROWS, WHEN, inSea, lastOf, leant, ownOf, radiusAt, reachAt, roomiest, widthAt, type Vortex, type VortexParams } from './vortex.ts';
import { scaleAt, type Eye } from './character/ground.ts';
import { orderOf } from './character/glPerson.ts';

/** Its skin: rings from its tip to its foot, half of them on its head. */
const RINGS = 112;
const ROUND = 224;
const BUBBLES = 900;
/** At most this many pixels are drawn (a phone's three pixels a px would be four times as many samples). */
const MOST_PIXELS = 1_700_000;
/** Its programs are asked for this long after the scene is made, ms (at once if the gate stirs before). */
const PREPARED = 3000;
/** An iris closing on it: it is gone in this long, ms. */
const CUT = 250;
/** How deep its tufts are, m, at the most frayed. */
const TUFTS = 0.34;

const VS = `#version 300 es
precision highp float;
// From its tip (0) to its foot (1); round it, in turns.
layout(location = 0) in vec2 a_st;
uniform float u_reach;
uniform float u_time;
// Its head's radius, its neck's; its billows' depth and how many a metre.
uniform vec4 u_shape;
// Where its tip leans (m), its whole length, its own number.
uniform vec4 u_lean;
uniform float u_centre;
uniform float u_tufts;
// Its head's length now.
uniform float u_cap;
${EYE_GLSL}
out vec3 v_at;
// The way it faces: as a smooth dome, and with its billows.
out vec3 v_dome;
out vec3 v_out;
// Round it, as a point of a circle; how far from its tip along it, m; how far it stands out.
out vec4 v_in;
${NOISE}
// Rounded billows with soft creases between them, of two sizes.
float swollen(vec3 q) {
  float d = noise(q) - 0.5;
  return min(1.0, 2.6 * sqrt(d * d + 0.002));
}
float billows(vec3 p) {
  vec3 q = vec3(p.xy, 0.6 * p.z) * u_shape.w + u_lean.w * 60.0;
  vec3 way = vec3(0.3, 0.2, 0.15) * u_time;
  return 0.68 * swollen(q + way) + 0.32 * swollen(q * 2.3 - way * 1.7 + 4.7);
}
void main() {
  float turn = a_st.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float back;
  float r;
  vec3 n;
  if (a_st.x < 0.5) {
    float phi = a_st.x * 3.14159265;
    back = u_cap * (1.0 - cos(phi));
    r = u_shape.x * sin(phi);
    n = normalize(vec3(round * sin(phi) / u_shape.x, cos(phi) / u_cap));
  } else {
    back = u_cap + (a_st.x - 0.5) * 2.0 * max(0.0, u_reach - u_cap);
    r = mix(u_shape.x, u_shape.y, smoothstep(0.0, ${NARROWS.toFixed(2)}, back - u_cap));
    n = vec3(round, 0.0);
  }
  // What is not out of the gate yet stays flat on it.
  float z = u_reach - back;
  if (z < 0.0) {
    back = u_reach;
    z = 0.0;
    r = u_reach < u_cap ? u_shape.x * sqrt(max(0.0, 1.0 - pow(1.0 - u_reach / u_cap, 2.0))) : r;
  }
  vec3 p = vec3(round * r, -back);
  float h = billows(p);
  vec3 g = vec3(billows(p + vec3(0.05, 0.0, 0.0)), billows(p + vec3(0.0, 0.05, 0.0)), billows(p + vec3(0.0, 0.0, 0.05))) - h;
  // Smooth as it comes, lumpier the further out it is.
  float depth = u_shape.z * smoothstep(0.1, 0.9, z) * smoothstep(0.3, 4.2, u_reach);
  g *= depth / 0.05;
  v_dome = n;
  v_out = normalize(n - (g - dot(g, n) * n));
  float far = length(vec2(r, back));
  v_in = vec4(round, far, h);
  // Tufts, thrown out where it is seen from the side.
  float tuft = 0.8 * (noise(vec3(round * 8.0, far * 1.1 - 1.3 * u_time) + u_lean.w * 23.0) - 0.5) + 0.8 * (noise(vec3(round * 18.0, far * 2.0 - 2.0 * u_time) + 9.0) - 0.5);
  vec3 at = vec3(p.xy, z) + n * depth * (h - 0.34) + vec3(round, 0.25) * u_tufts * tuft * smoothstep(0.25, 0.8, r / u_shape.x) * smoothstep(0.0, 0.5, z);
  at.z = max(at.z, 0.0);
  v_at = vec3(at.xy + u_lean.xy * pow(max(0.0, z) / u_lean.z, 1.4) + vec2(0.0, u_centre), at.z);
  gl_Position = seen(v_at);
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_dome;
in vec3 v_out;
in vec4 v_in;
uniform vec2 u_eye;
uniform float u_time;
// Its streaks, how blue it is, how frayed; whiter as it comes out and goes back in.
uniform vec4 u_look;
// How far it has grown, 0 to 1: its streaks break up into clumps.
uniform float u_grown;
uniform float u_seed;
uniform vec4 u_veil;
${ZERO_GLSL}
out vec4 o;
${NOISE}
void main() {
  vec3 n = normalize(v_out);
  vec3 eye = normalize(vec3(0.0, u_eye) - v_at);
  // Fine streaks from its centre, flying outwards.
  float fine = 0.0;
  float a = 0.5;
  vec3 q = vec3(v_in.xy * 5.5, 1.15 * v_in.z - 1.9 * u_time) + u_seed * 31.0;
  for (int i = 0; i < 3 + u_zero; i++) {
    fine += a * (noise(q) - 0.5);
    q = q * 2.15 + 3.1;
    a *= 0.7;
  }
  // (Never a star at its very centre.)
  float centre = smoothstep(0.0, 0.6, v_in.z);
  vec3 c0 = vec3(v_at.xy * 1.5, 0.7 * v_in.z - 0.9 * u_time) + u_seed * 13.0;
  float clumps = 0.62 * (noise(c0) - 0.5) + 0.4 * (noise(c0 * 2.4 + 5.0) - 0.5) + 0.26 * (noise(c0 * 5.5 + 2.0) - 0.5);
  fine = mix(fine, clumps, max(0.8 * (1.0 - centre), 0.3 * u_grown));
  float turned = 1.0 - abs(dot(n, eye));
  float whole = u_look.z > 0.0 ? 1.0 - smoothstep(-0.05, 0.05, turned - mix(1.3, 0.82, u_look.z) + 1.3 * u_look.z * fine) : 1.0;
  // Lit from above: as the dome it is, more than as its billows; its thin edge bright, the white disc behind it.
  float light = 0.5 + 0.34 * dot(normalize(v_dome), vec3(-0.18, 0.95, 0.25)) + 0.4 * (dot(n - normalize(v_dome), vec3(-0.3, 0.85, 0.43))) + 0.2 * (v_in.w - 0.34);
  light += 0.75 * u_look.x * fine + 0.16 * smoothstep(0.55, 0.95, turned) + u_look.w;
  float f = max(0.012, 0.75 * fwidth(light));
  float blue = mix(-0.22, 0.26, u_look.y);
  vec3 c = vec3(0.47, 0.61, 0.79);
  c = mix(c, vec3(0.64, 0.76, 0.90), smoothstep(-f, f, light - blue - 0.18));
  c = mix(c, vec3(0.82, 0.89, 0.97), smoothstep(-f, f, light - blue - 0.38));
  c = mix(c, vec3(0.97, 0.985, 1.0), smoothstep(-f, f, light - blue - 0.60));
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.1, 0.14, 0.2), u_veil.a);
  o = vec4(min(c, vec3(1.0)), whole);
}`;

// Under the sea: the bubbles it leaves, rising.
const BUBBLE_VS = `#version 300 es
precision highp float;
uniform float u_ms;
uniform vec4 u_shape;
uniform vec4 u_lean;
uniform float u_centre;
// When an iris cut it off, ms.
uniform float u_cut;
// When it bursts out, when it is fully out, when it is back in, ms.
uniform vec3 u_when;
${EYE_GLSL}
out vec2 v_corner;
vec4 hash(float i, float s) {
  vec4 p = fract(vec4(i + s * 91.7) * vec4(0.1031, 0.1030, 0.0973, 0.1099));
  p += dot(p, p.wzxy + 33.33);
  return fract((p.xxyz + p.yzzw) * p.zywx);
}
void main() {
  vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  v_corner = corner;
  vec4 a = hash(float(gl_InstanceID), u_lean.w);
  vec4 b = hash(float(gl_InstanceID), u_lean.w + 1.0);
  float born = mix(u_when.x + 40.0, u_when.z - 200.0, a.x);
  float t = (u_ms - born) / 1000.0;
  float life = mix(0.9, 2.9, b.y);
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  if (t < 0.0 || t > life || born > u_cut) return;
  // Off its head, where it was then.
  float turn = a.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float out_ = clamp((born - u_when.x) / (u_when.y - u_when.x), 0.0, 1.0);
  float back = mix(0.5, 2.6, a.z);
  float z = max(0.05, 0.95 * u_lean.z * (1.0 - (1.0 - out_) * (1.0 - out_)) - back);
  float r = u_shape.x * (back < ${CAP.toFixed(2)} ? sqrt(1.0 - pow(1.0 - back / ${CAP.toFixed(2)}, 2.0)) : 1.0);
  float slowed = (1.0 - exp(-4.0 * t)) / 4.0;
  vec3 at = vec3(round * r + u_lean.xy * pow(z / u_lean.z, 1.4) + vec2(0.0, u_centre), z) + vec3(round * 0.7 * a.w, 0.5 * b.x) * slowed;
  at.y += mix(0.5, 1.2, b.z) * (t - slowed);
  at.x += 0.06 * sin(t * 7.0 + a.y * 40.0) * b.z;
  float size = mix(0.025, 0.11, b.z * b.z) * smoothstep(0.0, 0.2, t) * smoothstep(0.0, 0.15, life - t);
  vec4 p = seen(at);
  gl_Position = vec4(p.xy + corner * size * u_view.xy, p.zw);
}`;

const BUBBLE_FS = `#version 300 es
precision highp float;
in vec2 v_corner;
uniform vec4 u_veil;
out vec4 o;
void main() {
  // Its rim, and the light on its upper side.
  float r = length(v_corner);
  float f = fwidth(r);
  float rim = smoothstep(0.62 - f, 0.62 + f, r);
  float glint = 1.0 - smoothstep(0.2, 0.2 + f, length(v_corner - vec2(-0.28, 0.3)));
  vec3 c = mix(vec3(0.62, 0.82, 0.95), vec3(0.95, 0.99, 1.0), max(glint, rim));
  float a = (1.0 - smoothstep(1.0 - f, 1.0, r)) * max(max(rim, glint), 0.28);
  if (a < 0.02) discard;
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.1, 0.14, 0.2), u_veil.a);
  o = vec4(c, a);
}`;

/** Its skin's corners (tip to foot, round it) and triangles. */
export function skin(): { corners: Float32Array; triangles: Uint16Array } {
  const corners = new Float32Array((RINGS + 1) * (ROUND + 1) * 2);
  const triangles = new Uint16Array(RINGS * ROUND * 6);
  let c = 0;
  let t = 0;
  for (let i = 0; i <= RINGS; i++)
    for (let j = 0; j <= ROUND; j++) {
      corners[c++] = i / RINGS;
      corners[c++] = j / ROUND;
      if (i === RINGS || j === ROUND) continue;
      const at = i * (ROUND + 1) + j;
      for (const k of [at, at + 1, at + ROUND + 1, at + 1, at + ROUND + 2, at + ROUND + 1]) triangles[t++] = k;
    }
  return { corners, triangles };
}

/** The layer's box, scene px: the vortex at its longest and widest, what of it is in the view. */
export function vortexBox(eye: Eye, centre: number, view: { width: number; height: number }, tuned: VortexParams): Rect {
  const p = roomiest(tuned);
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let z = 0; z <= p.length; z += 0.2) {
    const k = leant(z, p.length);
    const r = Math.max(z < 0.5 ? p.neck : 0, radiusAt(p.length + 0.4 - z, p)) + 0.66 * p.lumps + TUFTS;
    const s = scaleAt(eye, z);
    x0 = Math.min(x0, eye.cx - (k * p.lean + r) * s);
    x1 = Math.max(x1, eye.cx + (k * p.lean + r) * s);
    y0 = Math.min(y0, eye.horizon + (eye.eye - centre - k * p.lean - r) * s);
    y1 = Math.max(y1, eye.horizon + (eye.eye - centre + 0.12 * k * p.lean + r) * s);
  }
  const [x, y] = [Math.max(0, Math.floor(x0)), Math.max(0, Math.floor(y0))];
  return { x, y, w: Math.max(1, Math.min(view.width, Math.ceil(x1)) - x), h: Math.max(1, Math.min(view.height, Math.ceil(y1)) - y) };
}

export type VortexFrame = {
  /** The opening shown, and how long it has, ms; null: none. */
  vortex: Vortex | null;
  ms: number;
  eye: Eye;
  /** The gate's middle over the ground, m. */
  centre: number;
  view: { width: number; height: number };
  dpr: number;
  /** Under the sea. */
  sea: boolean;
  veil: Veil | null;
  params: VortexParams;
  /** The gate stirs: its programs are wanted soon. */
  soon: boolean;
};

export class VortexRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private refs: Record<'burst' | 'bubbles', ProgramRef> | null = null;
  private programs: Record<'burst' | 'bubbles', Program> | null = null;
  private mesh: Buffers | null = null;
  private empty: WebGLVertexArrayObject | null = null;
  private samples: Samples;
  private made: number | null = null;
  private shown = false;
  /** When the iris closed on this opening's, ms into it. */
  private cut: { at: number; ms: number } | null = null;
  private readonly still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(target: HTMLCanvasElement | Surface): VortexRenderer | null {
    const surface = surfaceFor(target);
    return surface && new VortexRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
  }

  private hide() {
    if (!this.shown) return;
    this.shown = false;
    this.samples.free();
    this.surface.place(1, 1, { x: 0, y: 0, w: 1, h: 1 });
    this.clear();
  }

  private clear() {
    const gl = this.gl;
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  /** (Programs that would not compile: it never shows, the gate opens without it.) */
  draw(now: number, f: VortexFrame) {
    const gl = this.gl;
    if (gl.isContextLost() || this.still) return;
    this.made ??= now;
    if (!this.refs) {
      if (!f.soon && !f.vortex && now - this.made < PREPARED) return;
      horizonPrograms(gl);
      this.refs = { burst: requestProgram(gl, VS, FS), bubbles: requestProgram(gl, BUBBLE_VS, BUBBLE_FS) };
    }
    const { vortex, ms, sea, params } = f;
    const t = ms - params.later;
    // (From a little before: its layer is there as it bursts out.)
    if (!vortex || t < WHEN.flare || ms > lastOf(sea, params.later)) return this.hide();
    if (this.cut && this.cut.at !== vortex.at) this.cut = null;
    if (!vortex.clear) this.cut ??= { at: vortex.at, ms };
    // (Shut before it came: nothing comes.)
    if (this.cut && this.cut.ms < WHEN.burst + params.later) return this.hide();
    this.programs ??= resolveAll(this.refs).programs;
    if (!this.programs) return;
    this.mesh ??= uploadMesh(gl, skin(), [[0, 2, 0]], 2);
    this.empty ??= gl.createVertexArray()!;

    const { shape: p, lean, seed } = inSea(ownOf(vortex.at, params), sea);
    const box = vortexBox(f.eye, f.centre, f.view, params);
    const scale = Math.min(f.dpr, Math.sqrt(MOST_PIXELS / (box.w * box.h)));
    const w = Math.max(1, Math.round(box.w * scale));
    const h = Math.max(1, Math.round(box.h * scale));
    this.surface.place(w, h, box);
    this.shown = true;
    const reach = reachAt(ms, p) * (this.cut ? Math.max(0, 1 - (ms - this.cut.ms) / CUT) : 1);
    this.surface.order?.(orderOf({ x: 0, y: 0, z: 0.55 * reach }));
    if (t <= WHEN.burst || (reach <= 0.02 && !sea)) return this.clear();

    const v = f.veil;
    const wide = widthAt(ms, p.later);
    const use = (program: Program, k = 1) => {
      const { u } = program;
      gl.useProgram(program.program);
      setEye(gl, program, f.eye, box);
      gl.uniform4f(u.u_shape!, k * p.head, k * p.neck, p.lumps, 1 / p.lumpSize);
      gl.uniform4f(u.u_lean!, lean.x, lean.y, p.length, seed);
      gl.uniform1f(u.u_centre!, f.centre);
      gl.uniform4f(u.u_veil!, v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0);
      return u;
    };
    this.samples.begin(w, h);
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    if (reach > 0.02) {
      const u = use(this.programs.burst, wide);
      gl.uniform1f(u.u_cap!, CAP * wide);
      gl.uniform1f(u.u_reach!, reach);
      // Its streaks fly out as it comes, and back in as it goes.
      gl.uniform1f(u.u_time!, (Math.min(t, WHEN.back) - WHEN.burst - 1.1 * Math.max(0, t - WHEN.back)) / 1000);
      gl.uniform1f(u.u_seed!, seed);
      gl.uniform1f(u.u_tufts!, TUFTS * p.frayed);
      gl.uniform1f(u.u_grown!, Math.min(1, Math.max(0, (wide - 0.5) / 0.4)));
      const near = Math.max(0, 1 - reach / 1.6);
      gl.uniform4f(u.u_look!, p.streaks, p.blue, p.frayed, 0.3 * near * near);
      gl.bindVertexArray(this.mesh.vao);
      gl.drawElements(gl.TRIANGLES, this.mesh.count, gl.UNSIGNED_SHORT, 0);
    }
    if (sea) {
      const u = use(this.programs.bubbles);
      gl.uniform1f(u.u_ms!, ms);
      gl.uniform1f(u.u_cut!, this.cut?.ms ?? 1e6);
      gl.uniform3f(u.u_when!, WHEN.burst + p.later, WHEN.full + p.later, WHEN.flat + p.later);
      gl.bindVertexArray(this.empty);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, BUBBLES);
    }
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    this.samples.end(this.surface);
  }

  dispose() {
    const gl = this.gl;
    if (!gl.isContextLost()) {
      freeMesh(gl, this.mesh);
      if (this.empty) gl.deleteVertexArray(this.empty);
      this.samples.free();
    }
    releaseSurface(this.surface);
  }
}
