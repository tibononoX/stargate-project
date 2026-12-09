// The opening's blur (the owner's request, 2026-12-07): the vortex's outline softened, all inside it as crisp as ever (`edge`); and,
// off unless asked for, what moves smeared the way it goes, as far as it goes while a camera's shutter is open (lib/vortex.ts
// `smearAt`, `discSmear`: how far; nothing as it stands still), and all of it softened.
// A renderer draws into its picture (`target`) instead of its surface, and `lay` puts that on the surface, blurred: one shader,
// used by the vortex (lib/glVortex.ts) and the disc (lib/glHorizon.ts) while the gate opens, never at rest.
import { ZERO_GLSL, requestProgram, type ProgramRef, type Sources } from './glProgram.ts';
import type { Surface } from './glSurface.ts';

/** How many places each pixel is taken from; along an outline. */
const TAPS = 24;
const EDGE_TAPS = 44;

const VS = `#version 300 es
out vec2 v_at;
void main() {
  v_at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
  gl_Position = vec4(v_at * 2.0 - 1.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_at;
uniform sampler2D u_drawn;
uniform vec2 u_size;
// What it grows from (0 to 1 across), and by how much meanwhile.
uniform vec3 u_grows;
// A disc's (it fills the picture): how far it is drawn inward all over, then in its middle, and how fast that falls towards its rim.
uniform vec4 u_disc;
uniform float u_soft;
// How far its outline is blurred, px (0: not).
uniform float u_edge;
${ZERO_GLSL}
out vec4 o;
// Whether there is any of it there (its clear water too).
float there(vec4 c) {
  return min(1.0, c.a * 4.0);
}
void main() {
  vec2 q = v_at * 2.0 - 1.0;
  float r = length(q);
  bool disc = u_disc.w > 0.0;
  vec2 way = disc ? 0.5 * q / max(r, 0.04) * (u_disc.x * smoothstep(0.0, 0.4, r) + u_disc.y * pow(max(0.0, 1.0 - r), u_disc.z) * smoothstep(0.0, 0.2, r)) : (v_at - u_grows.xy) * u_grows.z;
  vec4 sum = vec4(0.0);
  // (Its outline alone blurred: the rest as it is.)
  bool still = !disc && u_soft <= 0.0 && u_grows.z == 0.0;
  if (still) sum = textureLod(u_drawn, v_at, 0.0) * ${TAPS.toFixed(1)};
  else for (int i = 0; i < ${TAPS} + u_zero; i++) {
    float k = (float(i) + 0.5) / ${TAPS.toFixed(1)};
    float turn = float(i) * 2.399963;
    vec2 at = v_at + way * (fract(float(i) * 0.618034) - 0.5) + u_soft * sqrt(k) * vec2(cos(turn), sin(turn)) / u_size;
    // (A disc goes on to its rim: nothing of what lies past it comes in.)
    if (disc) {
      vec2 d = at * 2.0 - 1.0;
      at = 0.5 + 0.5 * d * min(1.0, 0.985 / max(length(d), 0.001));
    }
    sum += textureLod(u_drawn, at, 0.0);
  }
  o = sum / ${TAPS.toFixed(1)};
  if (disc) o *= 1.0 - smoothstep(1.0 - 3.0 / u_size.x, 1.0, r);
  if (u_edge > 0.0) {
    // Its outline near, or not: most pixels are all inside, or all outside.
    float near = there(textureLod(u_drawn, v_at, 0.0));
    for (int i = 0; i < 12 + u_zero; i++) {
      float turn = float(i) * 2.399963;
      near += there(textureLod(u_drawn, v_at + u_edge * (i < 8 ? 1.0 : 0.5) * vec2(cos(turn), sin(turn)) / u_size, 0.0));
    }
    if (near > 0.0 && near < 12.99) {
      vec4 wide = vec4(0.0);
      float inside = 0.0;
      for (int i = 0; i < ${EDGE_TAPS} + u_zero; i++) {
        float turn = float(i) * 2.399963;
        vec4 c = textureLod(u_drawn, v_at + way * (fract(float(i) * 0.618034) - 0.5) + u_edge * sqrt((float(i) + 0.5) / ${EDGE_TAPS.toFixed(1)}) * vec2(cos(turn), sin(turn)) / u_size, 0.0);
        wide += c;
        inside += there(c);
      }
      // (Going over into what is inside, which stays as it is.)
      o = mix(o, wide / ${EDGE_TAPS.toFixed(1)}, smoothstep(0.0, 0.3, 1.0 - inside / ${EDGE_TAPS.toFixed(1)}));
    }
  }
}`;
export const BLUR_SOURCES: Sources = [VS, FS];

/** How it is blurred: `soft` and `edge`, px of the picture; the rest as the shader's. */
export type Smear = { soft: number; edge?: number; grows?: readonly [x: number, y: number, by: number]; disc?: readonly [inward: number, middle: number, falls: number] };

export class Blur {
  private ref: ProgramRef | null = null;
  private empty: WebGLVertexArrayObject | null = null;
  private made: { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number } | null = null;

  constructor(private gl: WebGL2RenderingContext) {}

  /** What to draw into, or null while its program is on its way (drawn as it is meanwhile). */
  target(w: number, h: number): Pick<Surface, 'fbo' | 'bind'> | null {
    const gl = this.gl;
    this.ref ??= requestProgram(gl, VS, FS);
    if (!this.ref.get()) return null;
    if (this.made?.w !== w || this.made.h !== h) {
      this.free();
      const tex = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
      for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      this.made = { tex, fbo, w, h };
    }
    const { fbo } = this.made!;
    return {
      fbo,
      bind() {
        gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
        gl.viewport(0, 0, w, h);
      },
    };
  }

  /** What was drawn, laid on a surface of the same size, blurred. */
  lay(surface: Surface, smear: Smear) {
    const gl = this.gl;
    const program = this.ref?.get();
    if (!program || !this.made) return;
    const { u } = program;
    surface.bind();
    gl.disable(gl.BLEND);
    gl.useProgram(program.program);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.made.tex);
    gl.uniform1i(u.u_drawn!, 0);
    gl.uniform2f(u.u_size!, this.made.w, this.made.h);
    gl.uniform3f(u.u_grows!, ...(smear.grows ?? ([0, 0, 0] as const)));
    gl.uniform4f(u.u_disc!, ...(smear.disc ?? ([0, 0, 1] as const)), smear.disc ? 1 : 0);
    gl.uniform1f(u.u_soft!, smear.soft);
    gl.uniform1f(u.u_edge!, smear.edge ?? 0);
    this.empty ??= gl.createVertexArray();
    gl.bindVertexArray(this.empty);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  free() {
    if (!this.made) return;
    this.gl.deleteFramebuffer(this.made.fbo);
    this.gl.deleteTexture(this.made.tex);
    this.made = null;
  }

  dispose() {
    this.free();
    if (this.empty) this.gl.deleteVertexArray(this.empty);
    this.empty = null;
  }
}
