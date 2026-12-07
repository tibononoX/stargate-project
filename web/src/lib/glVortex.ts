// The unstable vortex bursting out of the gate (the owner's request, 2026-12-07), drawn by the graphics card (WebGL2 only):
// a layer of the scene's canvas in front of the gate, among the characters by its depth. When and how far it comes is
// lib/vortex.ts's; here its shape, a plume in metres seen as the ground is (lib/gl3d.ts), swollen into billows by a noise
// that rides with its head (so what comes out goes back in), in four flat tones by how each part faces the light and how far
// it stands out. No splash is thrown off it (the owner, 2026-12-07; the tuner can still show some); under the sea, bubbles rise. Drawn
// only while there is something of it: the rest of the time the layer is one pixel. Its programs, and the event horizon's,
// are asked for a moment after the scene is there, so that they are ready when the gate opens.
import { NOISE } from './eventHorizon.ts';
import type { Veil } from './gateLight.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from './gl3d.ts';
import { horizonPrograms } from './glHorizon.ts';
import { ZERO_GLSL, requestProgram, resolveAll, type Program, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from './glSurface.ts';
import { CAP, NARROWS, ROOMIEST, billowsAt, inMedium, lastOf, leant, ownOf, radiusAt, reachAt, type Medium, type Vortex, type VortexParams } from './vortex.ts';
import { scaleAt, type Eye } from './character/ground.ts';
import { orderOf } from './character/glPerson.ts';

/** Its skin: rings from its tip to its foot, half of them on its head. */
const RINGS = 96;
const ROUND = 128;
/** Drops at the most splash the tuner can ask for; bubbles under the sea. */
const DROPS = 1100;
const BUBBLES = 900;
/** At most this many pixels are drawn (a phone's three pixels a px would be four times as many samples). */
const MOST_PIXELS = 1_700_000;
/** Its programs are asked for this long after the scene is made, ms (at once if the gate stirs before). */
const PREPARED = 3000;
/** An iris closing on it: it is gone in this long, ms. */
const CUT = 250;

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
// How far round it twists, radians a metre.
uniform float u_twist;
// How much of the small billows lies on the big ones; how uneven it is; its tongues, and how thin.
uniform vec4 u_make;
${ZERO_GLSL}
${EYE_GLSL}
out vec3 v_at;
out vec3 v_out;
// Where it is in the water itself, how far it stands out (0 to 1).
out vec3 v_in;
out float v_crest;
${NOISE}
// Rounded billows with creases between them, of three sizes, each churning its own way; drawn out along the way it flies.
float billows(vec3 p) {
  float s = 0.0;
  float a = 0.6;
  vec3 way = vec3(0.31, 0.22, 0.13) * u_time;
  vec3 q = vec3(p.xy, 0.62 * p.z) * u_shape.w + u_lean.w * 60.0;
  for (int i = 0; i < 3 + u_zero; i++) {
    s += a * min(1.0, 2.6 * abs(noise(q + way) - 0.5));
    q = vec3(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y, q.z) * 2.17 + 4.7;
    way = -way.zxy * 1.9;
    a *= u_make.x;
  }
  // It swells out more on some sides than on others.
  if (u_make.y > 0.0) s += 0.5 * u_make.y * (noise(vec3(p.xy * 0.45, 0.35 * p.z) + u_lean.w * 17.0) - 0.5);
  // Tongues thrown out round its head.
  if (u_make.z > 0.0) {
    float r = length(p.xy) / u_shape.x;
    vec2 round = p.xy / max(r * u_shape.x, 0.001);
    float t = max(0.0, noise(vec3(round * mix(2.3, 4.4, u_make.w), 0.6 * p.z + 0.28 * u_time) + u_lean.w * 17.0) - 0.45) / 0.4;
    s += u_make.z * pow(min(t, 1.3), mix(1.0, 2.2, u_make.w)) * smoothstep(0.38, 1.0, r);
  }
  return s;
}
void main() {
  float turn = a_st.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float coil = u_twist * u_reach;
  float back;
  float r;
  vec3 n;
  if (a_st.x < 0.5) {
    float phi = a_st.x * 3.14159265;
    back = ${CAP.toFixed(2)} * (1.0 - cos(phi));
    r = u_shape.x * sin(phi);
    n = normalize(vec3(round * sin(phi) / u_shape.x, cos(phi) / ${CAP.toFixed(2)}));
  } else {
    back = ${CAP.toFixed(2)} + (a_st.x - 0.5) * 2.0 * max(0.0, u_reach - ${CAP.toFixed(2)});
    r = mix(u_shape.x, u_shape.y, smoothstep(0.0, ${NARROWS.toFixed(2)}, back - ${CAP.toFixed(2)}));
    n = vec3(round, 0.0);
  }
  // What is not out of the gate yet stays flat on it.
  float z = u_reach - back;
  if (z < 0.0) {
    back = u_reach;
    z = 0.0;
    r = u_reach < ${CAP.toFixed(2)} ? u_shape.x * sqrt(max(0.0, 1.0 - pow(1.0 - u_reach / ${CAP.toFixed(2)}, 2.0))) : r;
  }
  vec3 p = vec3(round * r, -back);
  float h = billows(p);
  vec3 g = vec3(billows(p + vec3(0.05, 0.0, 0.0)), billows(p + vec3(0.0, 0.05, 0.0)), billows(p + vec3(0.0, 0.0, 0.05))) - h;
  float out_ = smoothstep(0.0, 0.9, z);
  float depth = u_shape.z * out_;
  g *= depth / 0.05;
  v_crest = h;
  v_out = normalize(n - (g - dot(g, n) * n));
  v_in = p;
  vec3 at = vec3(p.xy, z) + n * depth * (h - 0.32);
  at.z = max(at.z, 0.02 * out_);
  // (It turns as it comes, and back as it goes.)
  mat2 coiled = mat2(cos(coil), sin(coil), -sin(coil), cos(coil));
  at.xy = coiled * at.xy;
  v_out.xy = coiled * v_out.xy;
  float k = pow(max(0.0, z) / u_lean.z, 1.4);
  v_at = vec3(at.xy + u_lean.xy * k + vec2(0.0, u_centre), at.z);
  gl_Position = seen(v_at);
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_out;
in vec3 v_in;
in float v_crest;
uniform vec2 u_eye;
uniform float u_time;
// How much of it is white, how much the deepest blue, how dark that is; more of it white as it is drawn back.
uniform vec4 u_tones;
// What makes a part of it light: how it faces the light, how far it stands out, the speckle, the disc behind its thin edges.
uniform vec4 u_lit;
// The speckle's scale, how drawn out from its middle; how frayed its edges are.
uniform vec3 u_foam;
uniform float u_seed;
uniform vec4 u_veil;
${ZERO_GLSL}
out vec4 o;
${NOISE}
void main() {
  vec3 n = normalize(v_out);
  vec3 eye = normalize(vec3(0.0, u_eye) - v_at);
  // Torn small pieces, riding on its billows: what breaks the edges of the tones into foam.
  float small = 0.0;
  float a = 0.5;
  float r = length(v_in.xy);
  vec2 round = v_in.xy / max(r, 0.001);
  vec3 q = mix(vec3(v_in.xy, 0.8 * v_in.z + 0.3 * u_time), vec3(round * (0.85 + 0.6 * r), 0.5 * r - 0.42 * v_in.z - 0.6 * u_time), u_foam.y) * u_foam.x + u_seed * 31.0;
  for (int i = 0; i < 4 + u_zero; i++) {
    small += a * (noise(q) - 0.5);
    q = vec3(0.8 * q.x - 0.6 * q.y, 0.6 * q.x + 0.8 * q.y, q.z) * 2.2 + 3.1;
    a *= 0.66;
  }
  float turned = 1.0 - abs(dot(n, eye));
  // Its edges may be torn.
  float whole = u_foam.z > 0.0 ? 1.0 - smoothstep(-0.05, 0.05, turned - mix(1.25, 0.7, u_foam.z) + 1.8 * u_foam.z * small) : 1.0;
  float light = u_lit.x * (dot(n, vec3(-0.40, 0.70, 0.59)) - 0.5) + u_lit.y * (v_crest - 0.34) + u_lit.z * small;
  // The white disc behind it: through its thin edges, and on its foot.
  light += u_lit.w * smoothstep(0.42, 0.9, turned) + 0.6 * (1.0 - smoothstep(0.0, 1.3, v_at.z));
  light += u_tones.w;
  float f = max(0.015, 0.75 * fwidth(light));
  float white = mix(0.62, -0.08, u_tones.x);
  float deep = mix(-0.75, 0.1, u_tones.y);
  vec3 c = mix(vec3(0.26, 0.46, 0.70), vec3(0.09, 0.22, 0.40), u_tones.z);
  c = mix(c, vec3(0.38, 0.60, 0.82), smoothstep(-f, f, light - deep));
  c = mix(c, vec3(0.70, 0.85, 0.96), smoothstep(-f, f, light - mix(deep, white, 0.5)));
  c = mix(c, vec3(0.97, 0.99, 1.0), smoothstep(-f, f, light - white));
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.1, 0.14, 0.2), u_veil.a);
  o = vec4(min(c, vec3(1.0)), whole);
}`;

const DROP_VS = `#version 300 es
precision highp float;
uniform float u_ms;
uniform vec4 u_shape;
uniform vec4 u_lean;
uniform float u_centre;
// The gravity (m/s2), the air's drag (a second), the wind across (m/s), 1 under the sea.
uniform vec4 u_medium;
// When an iris cut it off, ms.
uniform float u_cut;
// When it bursts out, when it is fully out, when it is back in, ms.
uniform vec3 u_when;
${EYE_GLSL}
out vec2 v_corner;
flat out float v_tone;
vec4 hash(float i, float s) {
  vec4 p = fract(vec4(i + s * 91.7) * vec4(0.1031, 0.1030, 0.0973, 0.1099));
  p += dot(p, p.wzxy + 33.33);
  return fract((p.xxyz + p.yzzw) * p.zywx);
}
// How far out it is (lib/vortex.ts reachAt), until it starts back.
float reach(float ms) {
  float k = clamp((ms - u_when.x) / max(1.0, u_when.y - u_when.x), 0.0, 1.0);
  return 0.96 * u_lean.z * (1.0 - pow(1.0 - k, 2.6));
}
void main() {
  vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  v_corner = corner;
  vec4 a = hash(float(gl_InstanceID), u_lean.w);
  vec4 b = hash(float(gl_InstanceID), u_lean.w + 1.0);
  bool sea = u_medium.w > 0.5;
  float born = mix(u_when.x + 40.0, sea ? u_when.z - 250.0 : u_when.y + 200.0, sea ? a.x : a.x * a.x);
  float t = (u_ms - born) / 1000.0;
  float life = sea ? mix(0.9, 2.9, b.y) : mix(0.35, 1.05, b.y) * (u_medium.y < 0.05 ? 2.2 : 1.0);
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  v_tone = b.w;
  if (t < 0.0 || t > life || born > u_cut) return;
  // Off its head, where it was then.
  float turn = a.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float back = mix(0.5, 2.6, a.z);
  float z = max(0.05, reach(born) - back);
  float r = u_shape.x * (back < ${CAP.toFixed(2)} ? sqrt(1.0 - pow(1.0 - back / ${CAP.toFixed(2)}, 2.0)) : 1.0) * 1.02;
  vec3 from = vec3(round * r + u_lean.xy * pow(z / u_lean.z, 1.4) + vec2(0.0, u_centre), z);
  vec3 v = sea ? vec3(round * 0.7 * a.w, 0.5 * b.x) : vec3(round * mix(0.5, 3.4, a.w * a.w * a.w), mix(0.2, 2.4, b.x)) + vec3(0.0, 0.5, 0.0);
  // (The finest drops hang in the air and go with the wind.)
  float drag = max(0.04, u_medium.y * (sea ? 3.0 : mix(5.0, 0.6, b.z)));
  float far = (1.0 - exp(-drag * t)) / drag;
  float up = sea ? mix(0.5, 1.2, b.z) : -u_medium.x / drag;
  vec3 drift = vec3(u_medium.z, up, 0.0);
  vec3 at = from + v * far + drift * (t - far);
  if (sea) at.x += 0.06 * sin(t * 7.0 + a.y * 40.0) * b.z;
  if (at.y < 0.03 || at.z > 7.0) return;
  vec3 speed = v * exp(-drag * t) + drift * (1.0 - exp(-drag * t));
  float size = sea ? mix(0.025, 0.11, b.z * b.z) * smoothstep(0.0, 0.2, t) * smoothstep(0.0, 0.15, life - t) : mix(0.013, 0.085, b.z * b.z * b.z) * (1.0 - 0.75 * t / life);
  vec4 p = seen(at);
  // Drawn out along its way, as the eye sees it.
  vec4 next = seen(at + speed * 0.02);
  vec2 way = (next.xy / next.w - p.xy / p.w) / u_view.xy;
  float go = length(way) * p.w;
  vec2 along = sea || go < 1e-5 ? vec2(0.0, 1.0) : normalize(way);
  float longer = sea ? 1.0 : 1.0 + min(2.2, go / (size + 1e-4));
  vec2 off = along * corner.y * size * longer + vec2(along.y, -along.x) * corner.x * size;
  gl_Position = vec4(p.xy + off * u_view.xy, p.zw);
}`;

const DROP_FS = `#version 300 es
precision highp float;
in vec2 v_corner;
flat in float v_tone;
uniform vec4 u_medium;
uniform vec4 u_veil;
out vec4 o;
void main() {
  float r = length(v_corner);
  float f = fwidth(r);
  float a = 1.0 - smoothstep(1.0 - f, 1.0, r);
  vec3 c = v_tone < 0.6 ? vec3(0.97, 0.99, 1.0) : vec3(0.66, 0.82, 0.95);
  if (u_medium.w > 0.5) {
    // A bubble: its rim, and the light on its upper side.
    float rim = smoothstep(0.62 - f, 0.62 + f, r);
    float glint = 1.0 - smoothstep(0.2, 0.2 + f, length(v_corner - vec2(-0.28, 0.3)));
    c = mix(vec3(0.62, 0.82, 0.95), vec3(0.95, 0.99, 1.0), max(glint, rim));
    a *= max(max(rim, glint), 0.28);
  }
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

/** The layer's box, scene px: the vortex at its longest, its spray round it, what of them is in the view. */
export function vortexBox(eye: Eye, centre: number, view: { width: number; height: number }, tuned: VortexParams): Rect {
  const p = { ...tuned, length: tuned.length * ROOMIEST.length, head: tuned.head * ROOMIEST.head, neck: tuned.neck * ROOMIEST.neck, lumps: tuned.lumps * ROOMIEST.lumps };
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let z = 0; z <= p.length + 0.5; z += 0.25) {
    const k = leant(Math.min(z, p.length), p.length);
    const r = Math.max(z < 0.5 ? p.neck : 0, radiusAt(p.length + 0.6 - z, p)) + 0.7 * p.lumps + 0.45;
    const s = scaleAt(eye, z);
    x0 = Math.min(x0, eye.cx - (k * p.lean + r) * s);
    x1 = Math.max(x1, eye.cx + (k * p.lean + r) * s);
    y0 = Math.min(y0, eye.horizon + (eye.eye - centre - k * p.lean - r) * s);
    y1 = Math.max(y1, eye.horizon + (eye.eye - Math.max(0, centre - 0.12 * k * p.lean - r)) * s);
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
  medium: Medium;
  veil: Veil | null;
  params: VortexParams;
  /** The gate stirs: its programs are wanted soon. */
  soon: boolean;
};

export class VortexRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private refs: Record<'plume' | 'drops', ProgramRef> | null = null;
  private programs: Record<'plume' | 'drops', Program> | null = null;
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

  draw(now: number, f: VortexFrame) {
    const gl = this.gl;
    if (gl.isContextLost() || this.still) return;
    this.made ??= now;
    if (!this.refs) {
      if (!f.soon && !f.vortex && now - this.made < PREPARED) return;
      horizonPrograms(gl);
      this.refs = { plume: requestProgram(gl, VS, FS), drops: requestProgram(gl, DROP_VS, DROP_FS) };
    }
    const { vortex, ms, medium } = f;
    const tuned = inMedium(f.params, medium);
    // (From a little before: its layer is there as it bursts out.)
    if (!vortex || ms < tuned.flareAt || ms > lastOf(medium, tuned)) return this.hide();
    if (this.cut && this.cut.at !== vortex.at) this.cut = null;
    if (!vortex.clear) this.cut ??= { at: vortex.at, ms };
    // (Shut before it came: nothing comes.)
    if (this.cut && this.cut.ms < tuned.burstAt) return this.hide();
    this.programs ??= resolveAll(this.refs).programs;
    if (!this.programs) return;
    this.mesh ??= uploadMesh(gl, skin(), [[0, 2, 0]], 2);
    this.empty ??= gl.createVertexArray()!;

    const { params: p, lean, twist, seed } = ownOf(vortex.at, tuned);
    const box = vortexBox(f.eye, f.centre, f.view, tuned);
    const scale = Math.min(f.dpr, Math.sqrt(MOST_PIXELS / (box.w * box.h)));
    const w = Math.max(1, Math.round(box.w * scale));
    const h = Math.max(1, Math.round(box.h * scale));
    this.surface.place(w, h, box);
    this.shown = true;
    const reach = reachAt(ms, p) * (this.cut ? Math.max(0, 1 - (ms - this.cut.ms) / CUT) : 1);
    this.surface.order?.(orderOf({ x: 0, y: 0, z: 0.55 * reach }));
    if (ms <= p.burstAt) return this.clear();

    const v = f.veil;
    const veil = [v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0] as const;
    const grain = billowsAt(ms, p);
    const use = (program: Program) => {
      const { u } = program;
      gl.useProgram(program.program);
      setEye(gl, program, f.eye, box);
      // (Smaller billows, as much less deep.)
      gl.uniform4f(u.u_shape!, p.head, p.neck, p.lumps / Math.sqrt(grain), grain / p.lumpSize);
      gl.uniform4f(u.u_lean!, lean.x, lean.y, p.length, seed);
      gl.uniform1f(u.u_centre!, f.centre);
      gl.uniform4f(u.u_veil!, ...veil);
      return u;
    };
    this.samples.begin(w, h);
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    if (reach > 0.02) {
      const u = use(this.programs.plume);
      gl.uniform1f(u.u_reach!, reach);
      gl.uniform1f(u.u_time!, (ms / 1000) * p.churn);
      gl.uniform1f(u.u_seed!, seed);
      gl.uniform1f(u.u_twist!, twist);
      gl.uniform4f(u.u_make!, p.detail, p.uneven, p.tongues, p.thin);
      gl.uniform4f(u.u_lit!, p.shade, p.crest, p.speckle, p.rimLight);
      gl.uniform3f(u.u_foam!, p.grain * grain, p.streaks, p.torn);
      gl.uniform4f(u.u_tones!, p.foam, p.blue, p.dark, 0.35 * Math.min(1, Math.max(0, (ms - p.backAt) / Math.max(1, p.flatAt - p.backAt))));
      gl.bindVertexArray(this.mesh.vao);
      gl.drawElements(gl.TRIANGLES, this.mesh.count, gl.UNSIGNED_SHORT, 0);
    }
    const drops = medium.sea ? BUBBLES : Math.round(DROPS * p.spray);
    if (drops > 0) {
      const u = use(this.programs.drops);
      gl.uniform1f(u.u_ms!, ms);
      gl.uniform1f(u.u_cut!, this.cut?.ms ?? 1e6);
      gl.uniform3f(u.u_when!, p.burstAt, p.fullAt, p.flatAt);
      gl.uniform4f(u.u_medium!, 9.81 * medium.gravity, Math.min(3, medium.air), medium.wind, medium.sea ? 1 : 0);
      gl.bindVertexArray(this.empty);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, drops);
    }
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    this.samples.end(this.surface);
  }

  /** Its programs would not compile: it never shows (the gate opens without it). */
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
