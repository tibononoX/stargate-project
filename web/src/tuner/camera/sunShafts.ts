// The sun's light through what stands before it (docs/backlog: the owner, 2026-12-13, the woods with the sun low behind the trees: "the sun's disc and its glare
// broken by the crowns, the light through their gaps and round their edges, the sky between them"): the frame as drawn, at half its size, the bright sky round
// the sun in it (its brightness, nearer the sun the more), spread from each pixel toward the sun at a quarter of the size, as the air scatters the light that
// comes through the gaps (light scattering in screen space: Mitchell, GPU Gems 3, ch. 13), and laid over the frame as light (screen). Only while the sun is up
// and in the view or near it (what is not seen is not drawn).

/** How many steps toward the sun; how far toward it (a share of the way); how much each step farther gives; how bright the sky must be to give light (a share of
 * white, from, to); how near the sun it gives (degrees: its own light's fall); how far from it the light reaches (degrees); how strong it is; how far out of the
 * window the sun may be (a share of the window). */
export const SHAFTS = { steps: 32, reach: 0.9, fall: 1, bright: [0.8, 0.96], near: 16, far: 18, strength: 2.2, out: 0.6 } as const;

/**
 * Whether the sun, its height's sine there `sine`, is over the planet's edge (a little under it still: its glow), from so `high` over it (its radii): from
 * the ground, over the horizon; from out in space, anywhere but behind the planet, whichever way is up there. (Only over the eye's level before: the
 * shafts went out as another world's pull took the ship, its up the other way round, the sun as much in view as before: 2026-12-15.)
 */
export const sunIsUp = (sine: number, high = 0): boolean => sine > -0.02 - Math.sqrt(Math.max(0, 1 - 1 / (1 + Math.max(0, high)) ** 2));

/** Where the way to the sun falls on the window (0 to 1 each way) and how many pixels a radian is there; null: behind the eye or too far out of the window. */
export function sunOnWindow(see: readonly number[], sun: readonly [number, number, number], h: number): { x: number; y: number; perRad: number } | null {
  const c = [0, 1, 3].map((r) => see[r]! * sun[0] + see[4 + r]! * sun[1] + see[8 + r]! * sun[2]);
  const w = c[2]!;
  if (w <= 1e-6) return null;
  const [x, y] = [c[0]! / w, c[1]! / w];
  if (Math.abs(x) > 1 + 2 * SHAFTS.out || Math.abs(y) > 1 + 2 * SHAFTS.out) return null;
  // (The projection's own scale up the window: its second row's second.)
  return { x: 0.5 + 0.5 * x, y: 0.5 + 0.5 * y, perRad: (see[5]! !== 0 ? Math.hypot(see[1]!, see[5]!, see[9]!) : 1) * 0.5 * h };
}

const VS = `#version 300 es
out vec2 v_uv;
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  v_uv = p;
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;
const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
const SHAFT_FS = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_frame;
// Where the sun is on the window; the window's width over its height; how many window heights a radian is.
uniform vec2 u_sun;
uniform float u_aspect;
uniform float u_perRad;
out vec4 o;
float bright(vec3 c) { return smoothstep(${f(SHAFTS.bright[0])}, ${f(SHAFTS.bright[1])}, dot(c, vec3(0.2126, 0.7152, 0.0722))); }
// How far from the sun, degrees.
float offSun(vec2 p) { return degrees(length((p - u_sun) * vec2(u_aspect, 1.0)) / u_perRad); }
void main() {
  vec2 to = (u_sun - v_uv) * ${f(SHAFTS.reach)};
  // (Each pixel's steps started a little apart from its neighbours': no bands.)
  float jitter = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  float sum = 0.0, weight = 1.0, all = 0.0;
  for (int i = 0; i < ${SHAFTS.steps}; i++) {
    vec2 p = v_uv + to * ((float(i) + jitter) / ${f(SHAFTS.steps)});
    float inside = step(0.0, p.x) * step(p.x, 1.0) * step(0.0, p.y) * step(p.y, 1.0);
    sum += weight * inside * bright(texture(u_frame, p).rgb) * exp(-offSun(p) / ${f(SHAFTS.near)});
    all += weight;
    weight *= ${f(SHAFTS.fall)};
  }
  float k = sum / all * exp(-offSun(v_uv) / ${f(SHAFTS.far)});
  o = vec4(vec3(k), 1.0);
}`;
const LAY_FS = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_shafts;
uniform vec3 u_colour;
out vec4 o;
void main() { o = vec4(min(vec3(1.0), texture(u_shafts, v_uv).r * u_colour), 1.0); }`;

type Made = { p: WebGLProgram | null; u: Record<string, WebGLUniformLocation> };
type Target = { tex: WebGLTexture; fbo: WebGLFramebuffer; w: number; h: number; format: number };

export class SunShafts {
  private readonly gl: WebGL2RenderingContext;
  private readonly shaft: Made;
  private readonly lay: Made;
  private full: Target | null = null;
  private half: Target | null = null;
  private quarter: Target | null = null;
  /** Whether the canvas's samples resolve into RGB8 (a canvas without alpha: Chrome's and Edge's), not RGBA8; tried first by the canvas's own settings. */
  private rgb: boolean | null = null;
  private checked = false;
  private samples: number | null = null;
  constructor(gl: WebGL2RenderingContext, program: (vs: string, fs: string) => Made) {
    this.gl = gl;
    this.shaft = program(VS, SHAFT_FS);
    this.lay = program(VS, LAY_FS);
  }
  /**
   * After all that stands and the sky are drawn on the window (w × h, the canvas's framebuffer bound): its light spread from round the sun (`sun`: sunOnWindow),
   * its colour `colour` (the sun's through the air, as the eye takes it), as much as `strength`.
   */
  draw(w: number, h: number, sun: { x: number; y: number; perRad: number }, colour: readonly [number, number, number], strength: number) {
    const gl = this.gl;
    if (!this.shaft.p || !this.lay.p || strength <= 0 || w < 8 || h < 8) return;
    const half = (this.half = this.fit(this.half, Math.ceil(w / 2), Math.ceil(h / 2)));
    const quarter = (this.quarter = this.fit(this.quarter, Math.ceil(w / 4), Math.ceil(h / 4)));
    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(false);
    // (The canvas's frame, its samples resolved at its own size first where it has them, then halved.)
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
    this.samples ??= gl.getParameter(gl.SAMPLES) as number;
    if (this.samples > 0) {
      // (Its samples resolved into a picture of the same format alone: RGB8 where the canvas has no alpha, RGBA8 where it has; the other if the card refuses.)
      this.rgb ??= gl.getContextAttributes()?.alpha === false;
      const full = (this.full = this.fit(this.full, w, h, this.rgb ? gl.RGB8 : gl.RGBA8));
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, full.fbo);
      // (Whether the card takes it asked once: asking it each frame would wait for it.)
      if (!this.checked) while (gl.getError() !== gl.NO_ERROR);
      gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      const refused = !this.checked && gl.getError() !== gl.NO_ERROR;
      this.checked = true;
      if (refused) {
        this.rgb = !this.rgb;
        this.full = this.fit(this.full, w, h, this.rgb ? gl.RGB8 : gl.RGBA8);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.full.fbo);
        gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      }
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.full.fbo);
    }
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, half.fbo);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, half.w, half.h, gl.COLOR_BUFFER_BIT, gl.LINEAR);
    gl.bindFramebuffer(gl.FRAMEBUFFER, quarter.fbo);
    gl.viewport(0, 0, quarter.w, quarter.h);
    gl.useProgram(this.shaft.p);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, half.tex);
    const u = this.shaft.u;
    gl.uniform1i(u.u_frame!, 0);
    gl.uniform2f(u.u_sun!, sun.x, sun.y);
    gl.uniform1f(u.u_aspect!, w / h);
    gl.uniform1f(u.u_perRad!, sun.perRad / h);
    gl.bindVertexArray(null);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    // (Laid over the frame as light: screen.)
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.useProgram(this.lay.p);
    gl.bindTexture(gl.TEXTURE_2D, quarter.tex);
    gl.uniform1i(this.lay.u.u_shafts!, 0);
    gl.uniform3f(this.lay.u.u_colour!, colour[0] * strength, colour[1] * strength, colour[2] * strength);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_COLOR);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.BLEND);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.depthMask(true);
    gl.enable(gl.DEPTH_TEST);
  }
  private fit(had: Target | null, w: number, h: number, format: number = this.gl.RGBA8): Target {
    if (had && had.w === w && had.h === h && had.format === format) return had;
    const gl = this.gl;
    if (had) {
      gl.deleteTexture(had.tex);
      gl.deleteFramebuffer(had.fbo);
    }
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    return { tex, fbo, w, h, format };
  }
  dispose() {
    for (const t of [this.full, this.half, this.quarter]) {
      if (!t) continue;
      this.gl.deleteTexture(t.tex);
      this.gl.deleteFramebuffer(t.fbo);
    }
    this.full = this.half = this.quarter = null;
  }
}
