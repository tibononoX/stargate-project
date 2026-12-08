// What is drawn in three dimensions in front of the gate (the experimental character, lib/character/glPerson.ts; the
// SGC's ramp, lib/glRamp.ts): places in metres seen from where the ground in front of the gate is seen from
// (lib/character/ground.ts `Eye`), with a depth, several samples a pixel, then laid on the renderer's layer.
import { maxSamples } from './glLimits.ts';
import type { Program } from './glProgram.ts';
import type { Rect, Surface } from './glSurface.ts';
import type { Eye } from './character/ground.ts';

/** GLSL: a place (m) as the eye sees it, in the layer's box (`setEye`); nearest 0.3 m, farthest 20. */
export const EYE_GLSL = `
// The eye's height and how far it is from the gate's plane; the box: its half sizes at one metre, its middle.
uniform vec2 u_eye;
uniform vec4 u_view;
vec4 seen(vec3 at) {
  float w = u_eye.y - at.z;
  return vec4(at.x * u_view.x + u_view.z * w, (at.y - u_eye.x) * u_view.y + u_view.w * w, (20.3 * w - 12.0) / 19.7, w);
}`;

/** The eye's uniforms, for a layer laid at `box` (scene px); the program in use. */
export function setEye(gl: WebGL2RenderingContext, { u }: Program, eye: Eye, box: Rect) {
  gl.uniform2f(u.u_eye!, eye.eye, eye.distance);
  gl.uniform4f(u.u_view!, (2 * eye.focal) / box.w, (2 * eye.focal) / box.h, ((eye.cx - box.x) / box.w) * 2 - 1, 1 - ((eye.horizon - box.y) / box.h) * 2);
}

export type Buffers = { vao: WebGLVertexArrayObject; vertices: WebGLBuffer; indices: WebGLBuffer; count: number };

/** A mesh on the card: `each` its attributes (place, numbers, from), `corner` numbers a corner. */
export function uploadMesh(gl: WebGL2RenderingContext, mesh: { corners: Float32Array; triangles: Uint16Array }, each: readonly (readonly [number, number, number])[], corner: number): Buffers {
  const vao = gl.createVertexArray()!;
  gl.bindVertexArray(vao);
  const vertices = gl.createBuffer()!;
  gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
  gl.bufferData(gl.ARRAY_BUFFER, mesh.corners, gl.STATIC_DRAW);
  const indices = gl.createBuffer()!;
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indices);
  gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, mesh.triangles, gl.STATIC_DRAW);
  for (const [i, n, from] of each) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, n, gl.FLOAT, false, corner * 4, from * 4);
  }
  gl.bindVertexArray(null);
  return { vao, vertices, indices, count: mesh.triangles.length };
}

export function freeMesh(gl: WebGL2RenderingContext, b: Buffers | null) {
  if (!b) return;
  gl.deleteVertexArray(b.vao);
  gl.deleteBuffer(b.vertices);
  gl.deleteBuffer(b.indices);
}

/**
 * Where it is drawn, four samples a pixel (as many as the card allows), with a depth. `split`: a shader's first output only says
 * how many of a pixel's samples it covers (its alpha, with SAMPLE_ALPHA_TO_COVERAGE), its second is what is drawn there: so
 * frayed edges and something see-through can go together.
 */
export class Samples {
  private gl: WebGL2RenderingContext;
  private samples: number;
  private split: boolean;
  private made: { fbo: WebGLFramebuffer; color: WebGLRenderbuffer; cover: WebGLRenderbuffer | null; depth: WebGLRenderbuffer; w: number; h: number } | null = null;

  constructor(gl: WebGL2RenderingContext, split = false) {
    this.gl = gl;
    this.split = split;
    this.samples = Math.min(4, maxSamples(gl));
  }

  /** Makes it the target, empty, the nearest shown; nothing blended. */
  begin(w: number, h: number) {
    const gl = this.gl;
    if (!this.made || this.made.w !== w || this.made.h !== h) {
      this.free();
      const store = (format: number, attachment: number) => {
        const r = gl.createRenderbuffer()!;
        gl.bindRenderbuffer(gl.RENDERBUFFER, r);
        gl.renderbufferStorageMultisample(gl.RENDERBUFFER, this.samples, format, w, h);
        gl.framebufferRenderbuffer(gl.FRAMEBUFFER, attachment, gl.RENDERBUFFER, r);
        return r;
      };
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      const cover = this.split ? store(gl.RGBA4, gl.COLOR_ATTACHMENT0) : null;
      this.made = { fbo, cover, color: store(gl.RGBA8, cover ? gl.COLOR_ATTACHMENT1 : gl.COLOR_ATTACHMENT0), depth: store(gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT), w, h };
      if (cover) gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.made.fbo);
    gl.viewport(0, 0, w, h);
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.disable(gl.STENCIL_TEST);
    gl.disable(gl.SCISSOR_TEST);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.colorMask(true, true, true, true);
    gl.clearColor(0, 0, 0, 0);
    gl.clearDepth(1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  }

  /** What was drawn, laid on a surface of the same size (null: nowhere). */
  end(surface: Pick<Surface, 'fbo' | 'bind'> | null): void {
    const gl = this.gl;
    gl.bindVertexArray(null);
    gl.disable(gl.DEPTH_TEST);
    if (!surface || !this.made) return gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    const { fbo, w, h } = this.made;
    surface.bind();
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fbo);
    if (this.split) gl.readBuffer(gl.COLOR_ATTACHMENT1);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, surface.fbo);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  free() {
    if (!this.made) return;
    this.gl.deleteFramebuffer(this.made.fbo);
    this.gl.deleteRenderbuffer(this.made.color);
    this.gl.deleteRenderbuffer(this.made.cover);
    this.gl.deleteRenderbuffer(this.made.depth);
    this.made = null;
  }
}

/** The grain of the gate's stone and the DHD's (its `hash` is theirs). */
export const SPANGLE_GLSL = `// Little patches cut straight, each its own tone, as on galvanised steel: 0 to 1; w: how much of one a pixel is.
float spangle(vec2 p, float w) {
  vec2 c = floor(p);
  vec2 near = vec2(9.0);
  vec2 tone = vec2(0.5);
  for (int i = 0; i < 9; i++) {
    vec2 g = c + vec2(float(i % 3), float(i / 3)) - 1.0;
    float h = hash(g.x * 1.31 + g.y * 17.17);
    float d = length(g + vec2(h, hash(h * 61.7 + 0.3)) - p);
    if (d < near.x) {
      near = vec2(d, near.x);
      tone = vec2(h, tone.x);
    } else if (d < near.y) {
      near.y = d;
      tone.y = h;
    }
  }
  return mix(0.5 * (tone.x + tone.y), tone.x, smoothstep(0.0, 1.4 * w, near.y - near.x));
}`;
