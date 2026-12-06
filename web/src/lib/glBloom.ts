// Bloom (docs/GL_PLAN.md phase 3; the owner's choice, 2026-12-05: from the lights alone): the scene's lights (the sun's
// disc, the event horizon, the lit chevrons, lava, glowing life, a cave's shaft of daylight) spread over what lies round
// them, in their own shapes, as a lens and the air spread a bright light. The compositor (lib/glCompositor.ts) lays each
// layer's lights into a buffer at half the canvas's resolution, hidden by whatever lies in front of them (each layer's
// own cover), then this blurs it at four sizes (half, quarter, eighth, sixteenth resolution) and adds it to the canvas
// as light (screen), stronger in thick air. In half floats where the card can draw them, so a light can be brighter
// than white (the sun).
const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
out vec2 v_uv;
void main() {
  v_uv = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;

// A 9-tap Gaussian along one axis in five samples (each between two texels, the card's own blend weighing them).
const FS_BLUR = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_step;
out vec4 o;
void main() {
  o = texture(u_tex, v_uv) * 0.2270270270;
  o += (texture(u_tex, v_uv + u_step * 1.3846153846) + texture(u_tex, v_uv - u_step * 1.3846153846)) * 0.3162162162;
  o += (texture(u_tex, v_uv + u_step * 3.2307692308) + texture(u_tex, v_uv - u_step * 3.2307692308)) * 0.0702702703;
}`;

// A level drawn at half its size (the card's blend averages each two by two).
const FS_COPY = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
out vec4 o;
void main() { o = texture(u_tex, v_uv); }`;

// The levels added up, as light: its alpha the brightest channel, so that over the page (Earth's empty canvas) it adds
// as light does.
const FS_ADD = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_l0;
uniform sampler2D u_l1;
uniform sampler2D u_l2;
uniform sampler2D u_l3;
uniform vec4 u_weights;
out vec4 o;
void main() {
  vec3 b = texture(u_l0, v_uv).rgb * u_weights.x + texture(u_l1, v_uv).rgb * u_weights.y + texture(u_l2, v_uv).rgb * u_weights.z + texture(u_l3, v_uv).rgb * u_weights.w;
  b = min(b, vec3(1.0));
  o = vec4(b, max(b.r, max(b.g, b.b)));
}`;

/** How much each size adds: the finest round the light, the widest the haze round it. */
export const BLOOM_LEVELS = [0.5, 0.42, 0.34, 0.3] as const;

/** How strong it is in thick air (`air`: 0 clear, 1 the thickest fog): more light scattered round each light. */
export function bloomStrength(air: number): number {
  return 1 + 1.6 * Math.min(1, Math.max(0, air));
}

type Target = { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number };

function compile(gl: WebGL2RenderingContext, fs: string): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, fs]] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, src);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s) ?? 'bloom shader');
    gl.attachShader(p, s);
    gl.deleteShader(s);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'bloom program');
  return p;
}

export class Bloom {
  private gl: WebGL2RenderingContext;
  /** Half floats where the card can draw into them (a light brighter than white), else bytes. */
  readonly hdr: boolean;
  private blur: WebGLProgram;
  private copy: WebGLProgram;
  private add: WebGLProgram;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private quad: WebGLVertexArrayObject;
  /** The lights at half the canvas's resolution (where the compositor lays them), then each level and its scratch. */
  private levels: Target[] = [];
  private scratch: Target[] = [];

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.hdr = !!gl.getExtension('EXT_color_buffer_float') || !!gl.getExtension('EXT_color_buffer_half_float');
    this.blur = compile(gl, FS_BLUR);
    this.copy = compile(gl, FS_COPY);
    this.add = compile(gl, FS_ADD);
    for (const [p, names] of [
      [this.blur, ['u_tex', 'u_step']],
      [this.copy, ['u_tex']],
      [this.add, ['u_l0', 'u_l1', 'u_l2', 'u_l3', 'u_weights']],
    ] as const)
      for (const n of names) this.u[`${p === this.blur ? 'b' : p === this.copy ? 'c' : 'a'}.${n}`] = gl.getUniformLocation(p, n);
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  private target(w: number, h: number): Target {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, this.hdr ? gl.RGBA16F : gl.RGBA8, w, h);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const)
      gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    return { tex, fbo, w, h };
  }

  private free() {
    for (const t of [...this.levels, ...this.scratch]) {
      this.gl.deleteTexture(t.tex);
      this.gl.deleteFramebuffer(t.fbo);
    }
    this.levels = [];
    this.scratch = [];
  }

  /** Where the compositor lays the lights (cleared), for a canvas of `w` × `h` pixels: half of it. */
  begin(w: number, h: number): { w: number; h: number } {
    const gl = this.gl;
    const hw = Math.max(1, Math.round(w / 2));
    const hh = Math.max(1, Math.round(h / 2));
    if (this.levels[0]?.w !== hw || this.levels[0]?.h !== hh) {
      this.free();
      for (let i = 0; i < BLOOM_LEVELS.length; i++) {
        const lw = Math.max(1, Math.round(hw / 2 ** i));
        const lh = Math.max(1, Math.round(hh / 2 ** i));
        this.levels.push(this.target(lw, lh));
        this.scratch.push(this.target(lw, lh));
      }
    }
    const l0 = this.levels[0]!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, l0.fbo);
    gl.viewport(0, 0, l0.w, l0.h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    return { w: l0.w, h: l0.h };
  }

  private blurInto(t: Target, s: Target) {
    const gl = this.gl;
    gl.useProgram(this.blur);
    gl.uniform1i(this.u['b.u_tex']!, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
    gl.viewport(0, 0, s.w, s.h);
    gl.bindTexture(gl.TEXTURE_2D, t.tex);
    gl.uniform2f(this.u['b.u_step']!, 1 / t.w, 0);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, t.fbo);
    gl.viewport(0, 0, t.w, t.h);
    gl.bindTexture(gl.TEXTURE_2D, s.tex);
    gl.uniform2f(this.u['b.u_step']!, 0, 1 / t.h);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  /**
   * The lights laid: blurred at each size, each size drawn at half the one before, and added to what is bound (the
   * canvas, `w` × `h`) as light, times `strength`.
   */
  finish(target: WebGLFramebuffer | null, w: number, h: number, strength: number) {
    const gl = this.gl;
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.quad);
    gl.activeTexture(gl.TEXTURE0);
    this.blurInto(this.levels[0]!, this.scratch[0]!);
    for (let i = 1; i < this.levels.length; i++) {
      const from = this.levels[i - 1]!;
      const to = this.levels[i]!;
      gl.useProgram(this.copy);
      gl.uniform1i(this.u['c.u_tex']!, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, to.fbo);
      gl.viewport(0, 0, to.w, to.h);
      gl.bindTexture(gl.TEXTURE_2D, from.tex);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      this.blurInto(to, this.scratch[i]!);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, target);
    gl.viewport(0, 0, w, h);
    gl.useProgram(this.add);
    this.levels.forEach((l, i) => {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, l.tex);
      gl.uniform1i(this.u[`a.u_l${i}`]!, i);
    });
    const [a, b, c, d] = BLOOM_LEVELS;
    gl.uniform4f(this.u['a.u_weights']!, a * strength, b * strength, c * strength, d * strength);
    gl.enable(gl.BLEND);
    // Screen: light added, never past white (as the glows drawn by hand were).
    gl.blendFuncSeparate(gl.ONE_MINUS_DST_COLOR, gl.ONE, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindVertexArray(null);
  }

  memory(): number {
    let bytes = 0;
    for (const t of [...this.levels, ...this.scratch]) bytes += t.w * t.h * (this.hdr ? 8 : 4);
    return bytes;
  }

  dispose() {
    if (this.gl.isContextLost()) return;
    this.free();
    this.gl.deleteProgram(this.blur);
    this.gl.deleteProgram(this.copy);
    this.gl.deleteProgram(this.add);
    this.gl.deleteVertexArray(this.quad);
  }
}
