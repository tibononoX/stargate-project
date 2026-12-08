// The SGC's ramp and the clamps that hold the gate, drawn by the graphics card (lib/sgcRamp.ts; WebGL2 only): a layer of
// the scene's canvas in front of Earth's gate, flat tones, the deck's grating worked out for each pixel (so its bars never shimmer, however fine), its
// light boxes' light for the bloom (lib/glBloom.ts). It never moves: drawn once, then again when the window or the lit
// chevrons change. The event horizon's light on it (lib/gateShine.ts) is a second layer, added as light: drawn once too,
// then thrown on it through the surface's waves as they move (lib/glSpill.ts), with the kawoosh's.
import { HORIZON_GLSL, type Shine } from './gateShine.ts';
import type { Spill } from './gateSpill.ts';
import { SPILL_GLSL, setSpill, wavesOf } from './glSpill.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from './gl3d.ts';
import { requestProgram, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from './glSurface.ts';
import { FACE_CORNER, KIND } from './sgcMesh.ts';
import { BASE, FOOTPRINT, LAMPS, RAMP, SHADE_REACH, SLOPE, rampMesh } from './sgcRamp.ts';
import { scaleAt, seen, type Eye } from './character/ground.ts';

/** The most chevrons lit at once. */
const CHEVRONS = 9;
/** How much its light boxes give off for the bloom, times their light as seen. */
const LAMP_BLOOM = 0.4;
/** The event horizon's light on it is drawn again this often, ms. */
const SHINE_EVERY = 30;

const VS = `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
layout(location = 3) in float a_kind;
${EYE_GLSL}
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
flat out float v_kind;
void main() {
  v_at = a_at;
  v_out = a_out;
  v_color = a_color;
  v_kind = a_kind;
  gl_Position = seen(a_at);
}`;

const FS = `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_out;
in vec3 v_color;
flat in float v_kind;
// 1: its lights alone (the rest black), for the bloom; 2: lit by the event horizon alone.
uniform float u_lights;
uniform vec3 u_horizon;
// The lit chevrons, how many, the light of one.
uniform vec3 u_chevrons[${CHEVRONS}];
uniform int u_lit;
uniform vec3 u_orange;
out vec4 o;
${HORIZON_GLSL}
// How much of the pixel bars cover: one at every whole number, each \`w\` wide.
float bars(float at, float w) {
  float f = max(fwidth(at), 1e-4);
  float a = at + 0.5 * w + 0.5 * f;
  float b = a - f;
  return clamp((floor(a) + min(fract(a) / w, 1.0) - floor(b) - min(fract(b) / w, 1.0)) * w / f, 0.0, 1.0);
}
// How deep a shade is, so far outside what makes it on each side.
float shade(vec2 off) {
  float near = max(0.0, 1.0 - length(max(off, 0.0)) / ${SHADE_REACH.toFixed(2)});
  return near * near;
}
void main() {
  float kind = floor(v_kind + 0.5);
  if (kind == ${KIND.floor}.0) {
    if (u_lights > 1.5) discard;
    // The shade they make on the floor: soft, with no edge.
    float near = shade(vec2(abs(v_at.x) - ${FOOTPRINT.half.toFixed(2)}, max(-v_at.z, v_at.z - ${FOOTPRINT.near.toFixed(2)})));
    float base = shade(vec2(max(${BASE.from.toFixed(2)} - abs(v_at.x), abs(v_at.x) - ${BASE.to.toFixed(2)}), max(-0.3 - v_at.z, v_at.z - ${BASE.near.toFixed(2)})));
    o = vec4(0.0, 0.0, 0.0, 0.36 * max(near, base));
    return;
  }
  if (kind == ${KIND.lamp}.0) {
    o = u_lights > 1.5 ? vec4(0.0, 0.0, 0.0, 1.0) : vec4(v_color, 1.0);
    return;
  }
  if (u_lights > 0.5 && u_lights < 1.5) {
    o = vec4(0.0, 0.0, 0.0, 1.0);
    return;
  }
  vec3 n = normalize(v_out);
  float lit = dot(n, vec3(0.0, 0.8, 0.6));
  vec3 c = v_color;
  float tone = 0.62 + 0.4 * max(0.0, lit);
  if (kind == ${KIND.round}.0) {
    float edge = max(fwidth(lit), 0.01);
    tone = mix(0.62, 1.0, smoothstep(-edge, edge, lit - 0.3));
  }
  if (kind == ${KIND.grating}.0) {
    c *= tone;
    tone = 1.0;
    // Light bars up to the gate, a fine weave across them; its three panels, end to end.
    c = mix(c, vec3(0.29, 0.33, 0.345), bars(v_at.z / 0.12, 0.3));
    c = mix(c, vec3(0.16, 0.185, 0.2), bars(v_at.z / ${(RAMP.length / 3).toFixed(4)}, 0.009));
    c = mix(c, vec3(0.62, 0.665, 0.665), bars(v_at.x / ${(RAMP.half / 9).toFixed(4)}, 0.075));
  }
  // The gate's light: half of it in its own colour, as on the land (a blue light on a red clamp still shows blue).
  vec3 own = mix(c, vec3(dot(c, vec3(0.3, 0.6, 0.1)) + 0.04), 0.5);
  if (u_lights > 1.5) {
    // (And it shines off the steel.)
    o = vec4(min((3.4 * own + 0.4) * u_horizon * horizonOn(v_at, n), vec3(1.0)), 1.0);
    return;
  }
  vec3 orange = vec3(0.0);
  for (int i = 0; i < u_lit; i++) {
    vec3 d = u_chevrons[i] - v_at;
    float far = length(d);
    orange += u_orange * max(0.0, 0.25 + 0.75 * dot(n, d / max(far, 1e-3))) / (1.0 + far * far / 0.4);
  }
  c = c * tone + (1.6 * own + 0.08) * orange;
  // The light boxes light the deck beside them.
  if (kind != ${KIND.round}.0 && n.y > 0.9 && v_at.y > 0.6) c *= 1.0 + 0.3 * exp(min(0.0, abs(v_at.x) - ${LAMPS.inner.toFixed(2)}) / 0.24);
  o = vec4(min(c, vec3(1.0)), 1.0);
}`;

/** The layer's box, scene px on the screen's pixels: the ramp, the posts (up out of the view) and their shade, what of them is in the view. */
export function rampBox(eye: Eye, view: { width: number; height: number }, dpr: number): Rect {
  const near = FOOTPRINT.near + SHADE_REACH;
  const side = Math.max((FOOTPRINT.half + SHADE_REACH) * scaleAt(eye, near), (BASE.to + SHADE_REACH) * scaleAt(eye, BASE.near));
  const x0 = Math.max(0, eye.cx - side);
  const x1 = Math.min(view.width, eye.cx + side);
  const y0 = 0;
  const y1 = Math.min(view.height, seen(eye, { x: 0, y: 0, z: near }).y);
  const x = Math.floor(x0 * dpr) / dpr;
  const y = Math.floor(y0 * dpr) / dpr;
  return { x, y, w: Math.max(1, Math.ceil((x1 - x) * dpr)) / dpr, h: Math.max(1, Math.ceil((y1 - y) * dpr)) / dpr };
}

// The event horizon's light on it as it is now: drawn once (`u_lit`, all of it arriving), then through the surface's waves where each place of the
// deck is, and with the kawoosh's over it.
const VS_SHINE = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_rect;
out vec2 v_pos;
out vec2 v_uv;
void main() {
  v_pos = u_rect.xy + a_unit * u_rect.zw;
  v_uv = vec2(a_unit.x, 1.0 - a_unit.y);
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - 2.0 * a_unit.y, 0.0, 1.0);
}`;
const FS_SHINE = `#version 300 es
precision highp float;
in vec2 v_pos;
in vec2 v_uv;
uniform sampler2D u_lit;
uniform vec4 u_eye;
uniform float u_away;
uniform float u_level;
${SPILL_GLSL}
out vec4 o;
void main() {
  vec4 c = texture(u_lit, v_uv);
  if (c.a < 0.003) discard;
  // Where the deck is there; the posts beside it stand at the ring.
  float down = v_pos.y - u_eye.y;
  float z = clamp((u_away * down / u_eye.z - u_eye.w + ${RAMP.top.toFixed(3)}) / (down / u_eye.z - ${SLOPE.toFixed(4)}), 0.4, ${(RAMP.length + 1).toFixed(1)});
  if (down <= 0.0) z = 0.4;
  float k = (u_away - z) / u_eye.z;
  vec3 p = vec3((v_pos.x - u_eye.x) * k, u_eye.w - down * k, z);
  vec3 v = vec3(0.0, u_disc.w, u_plume.x) - p;
  float near = u_plume.y * u_plume.y / (u_plume.y * u_plume.y + dot(v, v));
  float by = 1.7 * u_level * (1.0 + 0.8 * (shimmer(p) - 1.0)) + 7.0 * near * max(u_plumeLight.r, max(u_plumeLight.g, u_plumeLight.b));
  // (However strong, as blue.)
  vec3 lit = c.rgb * vec3(0.85, 0.9, 1.15) * by;
  o = vec4(lit / max(1.0, max(lit.r, max(lit.g, lit.b)) / 0.92), c.a);
}`;

export class RampRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private mesh: Buffers | null = null;
  private samples: Samples;
  private drawn = '';
  private shineRef: ProgramRef | null = null;
  private lit: { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number } | null = null;
  private quad: WebGLVertexArrayObject | null = null;
  private shone = -Infinity;
  private dark = true;

  static create(target: HTMLCanvasElement | Surface): RampRenderer | null {
    const surface = surfaceFor(target);
    return surface && new RampRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, VS, FS);
  }

  get failed() {
    return this.ref.failed || !!this.shineRef?.failed;
  }

  /** The event horizon's light on it alone, as strong as it shines now (`level`, 0 to 1), through its waves; none without it. `ms`: the server's time, `now`: the beat's. */
  drawShine(eye: Eye, view: { width: number; height: number }, dpr: number, spill: Spill | null, level: number, ms: number, now: number) {
    const gl = this.gl;
    const shows = !!spill?.shine.horizon && level > 0.002;
    if (!shows) {
      if (!this.dark) this.surface.gain?.(0);
      this.dark = true;
      return;
    }
    if (now - this.shone < SHINE_EVERY) return;
    this.render(eye, view, dpr, spill.shine, true);
    this.shineRef ??= requestProgram(gl, VS_SHINE, FS_SHINE);
    if (!this.quad) {
      this.quad = gl.createVertexArray()!;
      gl.bindVertexArray(this.quad);
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      gl.bindVertexArray(null);
    }
    const p = this.shineRef.get();
    const waves = wavesOf(gl).now(this.quad);
    if (!p || !waves || !this.lit) return;
    this.shone = now;
    this.surface.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(p.program);
    const { box } = this.surface;
    gl.uniform4f(p.u.u_rect!, box.x, box.y, box.w, box.h);
    gl.uniform4f(p.u.u_eye!, eye.cx, eye.horizon, eye.focal, eye.eye);
    gl.uniform1f(p.u.u_away!, eye.distance);
    gl.uniform1f(p.u.u_level!, level);
    gl.uniform1i(p.u.u_lit!, 0);
    setSpill(gl, p, spill, level, ms, waves, 1);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.lit.tex);
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    if (this.dark) this.surface.gain?.(1);
    this.dark = false;
  }

  /** Where that light is drawn, once a window size. */
  private litTarget(w: number, h: number) {
    const gl = this.gl;
    if (this.lit && this.lit.w === w && this.lit.h === h) return this.lit;
    this.freeLit();
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
    for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.NEAREST);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return (this.lit = { tex, fbo, w, h });
  }

  private freeLit() {
    if (!this.lit) return;
    this.gl.deleteTexture(this.lit.tex);
    this.gl.deleteFramebuffer(this.lit.fbo);
    this.lit = null;
  }

  /** Draws it if the window or the lit chevrons changed since it was (once its program is compiled). */
  draw(eye: Eye, view: { width: number; height: number }, dpr: number, shine: Shine | null = null) {
    this.render(eye, view, dpr, shine, false);
  }

  private render(eye: Eye, view: { width: number; height: number }, dpr: number, shine: Shine | null, horizon: boolean) {
    const key = [eye.cx, eye.horizon, eye.focal, view.width, view.height, dpr, ...(horizon ? shine!.horizon! : (shine?.chevrons.flat() ?? []))].join();
    if (key === this.drawn) return;
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || gl.isContextLost()) return;
    this.drawn = key;
    this.mesh ??= uploadMesh(gl, rampMesh(), [[0, 3, 0], [1, 3, 3], [2, 3, 6], [3, 1, 9]], FACE_CORNER);
    const box = rampBox(eye, view, dpr);
    const w = Math.round(box.w * dpr);
    const h = Math.round(box.h * dpr);
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    gl.useProgram(program.program);
    setEye(gl, program, eye, box);
    gl.uniform1f(program.u.u_lights!, horizon ? 2 : 0);
    if (horizon) gl.uniform3fv(program.u.u_horizon!, shine!.horizon!);
    const lamps = horizon ? [] : (shine?.chevrons.slice(0, CHEVRONS) ?? []);
    gl.uniform1i(program.u.u_lit!, lamps.length);
    if (lamps.length > 0) {
      gl.uniform3fv(program.u.u_chevrons!, lamps.flat());
      gl.uniform3fv(program.u.u_orange!, shine!.orange);
    }
    gl.bindVertexArray(this.mesh.vao);
    gl.drawElements(gl.TRIANGLES, horizon ? rampMesh().solid : this.mesh.count, gl.UNSIGNED_SHORT, 0);
    const lit = horizon ? this.litTarget(w, h) : null;
    this.samples.end(lit ? { fbo: lit.fbo, bind: () => gl.bindFramebuffer(gl.FRAMEBUFFER, lit.fbo) } : this.surface);
    this.samples.free();
    if (horizon) return;
    const lights = this.surface.lights?.();
    if (!lights) return;
    lights.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(program.program);
    gl.uniform1f(program.u.u_lights!, 1);
    gl.bindVertexArray(this.mesh.vao);
    gl.drawElements(gl.TRIANGLES, rampMesh().solid, gl.UNSIGNED_SHORT, 0);
    gl.bindVertexArray(null);
    lights.lit = true;
    lights.weight = LAMP_BLOOM;
  }

  dispose() {
    freeMesh(this.gl, this.mesh);
    this.samples.free();
    this.freeLit();
    this.gl.deleteVertexArray(this.quad);
    releaseSurface(this.surface);
  }
}
