// The SGC's ramp and the clamps that hold the gate, drawn by the graphics card (lib/sgcRamp.ts; WebGL2 only): a layer of
// the scene's canvas in front of Earth's gate, flat tones, the deck's grating worked out for each pixel (so its bars never shimmer, however fine), its
// light boxes' light for the bloom (lib/glBloom.ts). It never moves: drawn once, then again when the window changes.
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from './gl3d.ts';
import { requestProgram, type ProgramRef } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from './glSurface.ts';
import { FACE_CORNER, KIND } from './sgcMesh.ts';
import { BASE, FOOTPRINT, LAMPS, RAMP, SHADE_REACH, rampMesh } from './sgcRamp.ts';
import { scaleAt, seen, type Eye } from './character/ground.ts';

/** How much its light boxes give off for the bloom, times their light as seen. */
const LAMP_BLOOM = 0.4;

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
// 1: its lights alone (the rest black), for the bloom.
uniform float u_lights;
out vec4 o;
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
    // The shade they make on the floor: soft, with no edge.
    float near = shade(vec2(abs(v_at.x) - ${FOOTPRINT.half.toFixed(2)}, max(-v_at.z, v_at.z - ${FOOTPRINT.near.toFixed(2)})));
    float base = shade(vec2(max(${BASE.from.toFixed(2)} - abs(v_at.x), abs(v_at.x) - ${BASE.to.toFixed(2)}), max(-0.3 - v_at.z, v_at.z - ${BASE.near.toFixed(2)})));
    o = vec4(0.0, 0.0, 0.0, 0.36 * max(near, base));
    return;
  }
  if (kind == ${KIND.lamp}.0) {
    o = vec4(v_color, 1.0);
    return;
  }
  if (u_lights > 0.5) {
    o = vec4(0.0, 0.0, 0.0, 1.0);
    return;
  }
  vec3 n = normalize(v_out);
  float lit = dot(n, vec3(0.0, 0.8, 0.6));
  vec3 c = v_color;
  if (kind == ${KIND.round}.0) {
    float edge = max(fwidth(lit), 0.01);
    c *= mix(0.62, 1.0, smoothstep(-edge, edge, lit - 0.3));
  } else c *= 0.62 + 0.4 * max(0.0, lit);
  if (kind == ${KIND.grating}.0) {
    // Light bars up to the gate, a fine weave across them; its three panels, end to end.
    c = mix(c, vec3(0.29, 0.33, 0.345), bars(v_at.z / 0.12, 0.3));
    c = mix(c, vec3(0.16, 0.185, 0.2), bars(v_at.z / ${(RAMP.length / 3).toFixed(4)}, 0.009));
    c = mix(c, vec3(0.62, 0.665, 0.665), bars(v_at.x / ${(RAMP.half / 9).toFixed(4)}, 0.075));
  }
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

export class RampRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private mesh: Buffers | null = null;
  private samples: Samples;
  private drawn = '';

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
    return this.ref.failed;
  }

  /** Draws it if the window changed since it was (once its program is compiled). */
  draw(eye: Eye, view: { width: number; height: number }, dpr: number) {
    const key = [eye.cx, eye.horizon, eye.focal, view.width, view.height, dpr].join();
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
    gl.uniform1f(program.u.u_lights!, 0);
    gl.bindVertexArray(this.mesh.vao);
    gl.drawElements(gl.TRIANGLES, this.mesh.count, gl.UNSIGNED_SHORT, 0);
    this.samples.end(this.surface);
    this.samples.free();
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
    releaseSurface(this.surface);
  }
}
