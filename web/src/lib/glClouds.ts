// The clouds drawn by the graphics card (the owner's request of 2026-12-05: the scene on WebGL where it fits), as
// PlanetScene's SVG draws them: each cloud's body in its colour, its shade (a gradient down its own box, clipped to
// the body) and its lit side (clipped to the body), the whole blurred by its softness (CSS blur: a Gaussian of that
// deviation), drifting across the sky (app.css scene-drift: from -its width to the screen's width, linearly).
//
// Each cloud is drawn once, when the scene is built, into an atlas: not its colours (they change with the light) but
// how much of each it shows at each pixel (red: the body's, green: the shade's, blue: the light's, alpha: its own;
// all premultiplied, so blurring them is blurring the cloud). A frame is one instanced draw: each cloud's quad at its
// place now, its colour the three colours of the moment weighted. Pure parts are exported and tested.
import type { Cloud } from './clouds.ts';
import { boundsOf, fans, flatten, parseColor } from './glPath.ts';

/** Where a drifting cloud's box is across the sky `t` s after it was shown (app.css scene-drift), or a still one's. */
export function cloudX(c: Cloud, t: number, viewportWidth: number, still: boolean): number {
  if (c.duration === 0) return c.width > viewportWidth ? (viewportWidth - c.width) / 2 : c.x * (viewportWidth - c.width);
  if (still) return 0;
  const u = t - c.delay;
  if (u < 0) return 0;
  return -c.width + (viewportWidth + c.width) * ((u / c.duration) % 1);
}

/** The shade's gradient (objectBoundingBox, down): transparent, 0.85 at 55 %, whole at the bottom. */
export function shadeAlpha(t: number): number {
  const v = Math.min(1, Math.max(0, t));
  return v < 0.55 ? (v / 0.55) * 0.85 : 0.85 + ((v - 0.55) / 0.45) * 0.15;
}

/** Room round a cloud in the atlas: its blur (three deviations) and a pixel. */
export const cloudPad = (c: Cloud, k: number) => Math.ceil(3 * c.blur * k) + 2;

/** Packs boxes in rows (shelves) into a strip `width` wide: each box's place, and the strip's height. */
export function shelfPack(sizes: [number, number][], width: number): { places: [number, number][]; height: number } {
  const order = sizes.map((s, i) => i).sort((a, b) => sizes[b]![1] - sizes[a]![1]);
  const places: [number, number][] = sizes.map(() => [0, 0]);
  let x = 0;
  let y = 0;
  let row = 0;
  for (const i of order) {
    const [w, h] = sizes[i]!;
    if (x > 0 && x + w > width) {
      x = 0;
      y += row;
      row = 0;
    }
    places[i] = [x, y];
    x += w;
    row = Math.max(row, h);
  }
  return { places, height: y + row };
}

const VS_LOCAL = `#version 300 es
layout(location = 0) in vec2 a_pos;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = a_pos;
  vec2 c = (a_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;
// A cover: whole, or the shade's gradient down its box.
const FS_COVER = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform int u_gradient;
uniform vec2 u_span;
out vec4 o;
void main() {
  float a = 1.0;
  if (u_gradient == 1) {
    float t = clamp((v_pos.y - u_span.x) / max(0.001, u_span.y - u_span.x), 0.0, 1.0);
    a = t < 0.55 ? t / 0.55 * 0.85 : 0.85 + (t - 0.55) / 0.45 * 0.15;
  }
  o = vec4(a);
}`;
// A pass over a region, reading the same corner (u_scale: its share) of a scratch texture.
const VS_FULL = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec2 u_scale;
out vec2 v_uv;
void main() {
  v_uv = a_unit * u_scale;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`;
// The masks (body, shade, light in red, green, blue) as the cloud's weights: shade and light clipped to the body,
// each over the last.
const FS_COMBINE = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
out vec4 o;
void main() {
  vec4 m = texture(u_tex, v_uv);
  float b = m.r;
  float s = m.g * b;
  float l = m.b * b;
  float a = l + (s + b * (1.0 - s)) * (1.0 - l);
  o = vec4(b * (1.0 - s) * (1.0 - l), s * (1.0 - l), l, a);
}`;
// A blur, one direction at a time, of all four (they are premultiplied weights).
const FS_BLUR = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_tex;
uniform vec2 u_step;
uniform vec2 u_scale;
uniform float u_sigma;
out vec4 o;
void main() {
  int r = int(ceil(u_sigma * 3.0));
  vec4 sum = vec4(0.0);
  float total = 0.0;
  for (int i = -64; i <= 64; i++) {
    if (i < -r || i > r) continue;
    float w = exp(-float(i * i) / (2.0 * u_sigma * u_sigma));
    vec2 uv = v_uv + u_step * float(i);
    float inside = step(0.0, uv.x) * step(uv.x, u_scale.x) * step(0.0, uv.y) * step(uv.y, u_scale.y);
    sum += texture(u_tex, uv) * w * inside;
    total += w;
  }
  o = sum / total;
}`;
// The frame: each cloud's quad where it is now, its colour the light's three colours weighted.
const VS_CLOUD = `#version 300 es
layout(location = 0) in vec2 a_unit;
layout(location = 1) in vec4 i_box;
layout(location = 2) in vec4 i_uv;
layout(location = 3) in vec4 i_drift;
layout(location = 4) in vec2 i_look;
uniform vec4 u_canvas;
uniform float u_time;
uniform float u_span;
uniform int u_still;
out vec2 v_uv;
flat out vec2 v_look;
// Where it is in the scene (px), where in its own box (px from its corner), and which cloud it is.
out vec2 v_scene;
out vec2 v_local;
flat out float v_id;
void main() {
  // i_drift: duration (0: still), delay, its still place, its width.
  float x = i_drift.z;
  if (i_drift.x > 0.0) {
    float u = u_time - i_drift.y;
    x = u_still == 1 || u < 0.0 ? 0.0 : -i_drift.w + (u_span + i_drift.w) * fract(u / i_drift.x);
  }
  vec2 p = vec2(x, 0.0) + i_box.xy + a_unit * i_box.zw;
  v_uv = i_uv.xy + a_unit * i_uv.zw;
  v_look = i_look;
  v_scene = p;
  v_local = a_unit * i_box.zw;
  v_id = float(gl_InstanceID);
  vec2 c = (p - u_canvas.xy) / u_canvas.zw * 2.0 - 1.0;
  gl_Position = vec4(c.x, -c.y, 0.0, 1.0);
}`;
const FS_CLOUD = `#version 300 es
precision highp float;
in vec2 v_uv;
flat in vec2 v_look;
in vec2 v_scene;
in vec2 v_local;
flat in float v_id;
uniform sampler2D u_atlas;
uniform vec3 u_body[4];
uniform vec3 u_shade;
uniform vec3 u_lit;
// As the cloud decks are drawn (lib/glDecks.ts): the far air's colour, the horizon's height, the sun (x, y, how much
// of it shows), the scene's scale.
uniform vec3 u_haze;
uniform float u_horizon;
uniform vec3 u_sun;
uniform float u_k;
out vec4 o;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float vnoise(vec2 x) {
  vec2 i = floor(x);
  vec2 f = fract(x);
  vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

void main() {
  vec4 w = texture(u_atlas, v_uv);
  if (w.a < 0.002) discard;
  vec3 body = u_body[int(v_look.x + 0.5)];
  vec3 col = body * w.r + u_shade * w.g + u_lit * w.b;
  // Its lumps, in the decks' tones: a texture of its own (it moves with it), brighter and darker, the thick parts
  // of its body (away from its lit top) going to the shade.
  vec2 q = v_local / (46.0 * u_k) + vec2(v_id * 7.31, v_id * 3.17);
  float n = vnoise(q) * 0.62 + vnoise(q * 2.07 + 5.3) * 0.28 + vnoise(q * 4.3 + 1.7) * 0.1;
  col *= 1.0 + 0.2 * (n - 0.5);
  float core = smoothstep(0.52, 0.72, n) * w.r;
  col = mix(col, u_shade * w.a, core * 0.35);
  // Its edges towards the sun shine (a silver lining), as the decks' do.
  float toSun = length(v_scene - u_sun.xy) / (520.0 * u_k);
  float lining = exp(-toSun * toSun) * u_sun.z;
  col += u_lit * lining * (w.b * 0.6 + (w.a - w.r) * 0.35);
  // The far air between: clouds near the horizon are far off, veiled in its colour.
  float far = smoothstep(0.45, 1.0, v_scene.y / max(1.0, u_horizon));
  col = mix(col, u_haze * w.a, far * 0.6);
  o = vec4(col, w.a) * v_look.y;
}`;

type Program = { program: WebGLProgram; u: Record<string, WebGLUniformLocation | null> };
const TINTS = ['', 'amber', 'iris', 'ice'] as const;
/** Floats per cloud: box (x offset, y, w, h), atlas rect (u, v, w, h), drift (duration, delay, still x, width), look (tint, opacity). */
const FLOATS = 14;

/** The clouds on their canvas: `setClouds` when the sky's clouds change, `draw` on each beat. */
export class CloudRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private cover!: Program;
  private combine!: Program;
  private blur!: Program;
  private cloud!: Program;
  private unit!: WebGLBuffer;
  private atlas: WebGLTexture | null = null;
  private vao: WebGLVertexArrayObject | null = null;
  private instances: WebGLBuffer | null = null;
  private data = new Float32Array(0);
  private clouds: Cloud[] = [];
  private opacities: number[] = [];
  private start = performance.now();
  private box = { x: 0, y: 0, w: 1, h: 1 };
  private shown = false;
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(canvas: HTMLCanvasElement): CloudRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new CloudRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    const compile = (vs: string, fs: string): Program => {
      const program = gl.createProgram()!;
      for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
        const shader = gl.createShader(type)!;
        gl.shaderSource(shader, src);
        gl.compileShader(shader);
        if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
        gl.attachShader(program, shader);
      }
      gl.linkProgram(program);
      if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'program');
      const u: Program['u'] = {};
      const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) as number;
      for (let i = 0; i < count; i++) {
        const name = gl.getActiveUniform(program, i)!.name.replace(/\[0\]$/, '');
        u[name] = gl.getUniformLocation(program, name);
      }
      return { program, u };
    };
    this.cover = compile(VS_LOCAL, FS_COVER);
    this.combine = compile(VS_FULL, FS_COMBINE);
    this.blur = compile(VS_FULL, FS_BLUR);
    this.cloud = compile(VS_CLOUD, FS_CLOUD);
    this.unit = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.unit);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
  }

  /**
   * The sky's clouds, in a scene `width` wide whose viewport is `viewportWidth` (the drift's span), scaled by `k`
   * (their softness is in the scene's pixels times k): each drawn into the atlas.
   */
  setClouds(clouds: Cloud[], width: number, viewportWidth: number, k: number, dpr: number) {
    const gl = this.gl;
    this.free();
    this.clouds = clouds;
    this.opacities = clouds.map(() => -1);
    if (clouds.length === 0) return;
    const pads = clouds.map((c) => cloudPad(c, k));
    // Each cloud's region: its box and all its paths draw (they may reach out of its box: the SVG lets them), with
    // room for its blur.
    const regions = clouds.map((c, i) => {
      const pts = [c.body, c.shade, c.light].filter(Boolean).flatMap((d) => flatten(d).flatMap((p) => p.points));
      const b = boundsOf(pts) ?? [0, 0, c.width, c.height];
      const x0 = Math.floor(Math.min(0, b[0]) - pads[i]!);
      const y0 = Math.floor(Math.min(0, b[1]) - pads[i]!);
      const x1 = Math.ceil(Math.max(c.width, b[2]) + pads[i]!);
      const y1 = Math.ceil(Math.max(c.height, b[3]) + pads[i]!);
      return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
    });
    const sizes = regions.map((r) => [Math.ceil(r.w * dpr), Math.ceil(r.h * dpr)] as [number, number]);
    const max = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
    const atlasWidth = Math.min(max, Math.max(2048, ...sizes.map((s) => s[0])));
    const { places, height } = shelfPack(sizes, atlasWidth);
    const atlasHeight = Math.min(max, Math.max(1, height));
    const texture = (w: number, h: number) => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA8, w, h);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
      return { t, fbo };
    };
    // Every pass below replaces what it draws over: the frame's blending (left on by `draw`) would lay each cloud's
    // masks, weights and blur over what the cloud before it left in the scratch textures, and a rebuilt sky's clouds
    // came out as boxes (the owner's screenshot, 2026-12-05).
    gl.disable(gl.BLEND);
    const atlas = texture(atlasWidth, atlasHeight);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    // Scratch, as big as the biggest cloud: the masks multisampled (with a stencil), resolved, combined, blurred.
    const sw = Math.max(...sizes.map((s) => s[0]));
    const sh = Math.max(...sizes.map((s) => s[1]));
    const samples = Math.min(4, gl.getParameter(gl.MAX_SAMPLES) as number);
    const color = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, color);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, sw, sh);
    const stencil = gl.createRenderbuffer()!;
    gl.bindRenderbuffer(gl.RENDERBUFFER, stencil);
    gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH24_STENCIL8, sw, sh);
    const ms = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, color);
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_STENCIL_ATTACHMENT, gl.RENDERBUFFER, stencil);
    const a = texture(sw, sh);
    const b = texture(sw, sh);
    const local = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(local);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const full = gl.createVertexArray()!;
    gl.bindVertexArray(full);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.unit);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.activeTexture(gl.TEXTURE0);
    clouds.forEach((c, i) => {
      const [w, h] = sizes[i]!;
      const region = { ...regions[i]!, w: w / dpr, h: h / dpr };
      // The scratch emptied: the blur reads past this cloud's corner, where the cloud before it was.
      for (const t of [a, b]) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, t.fbo);
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
      }
      // The masks: each path's windings counted in the stencil, covered into its channel (the SVG's nonzero rule).
      gl.bindFramebuffer(gl.FRAMEBUFFER, ms);
      gl.viewport(0, 0, w, h);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(0, 0, w, h);
      gl.colorMask(true, true, true, true);
      gl.clearColor(0, 0, 0, 0);
      gl.stencilMask(0xff);
      gl.clearStencil(0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);
      gl.useProgram(this.cover.program);
      gl.uniform4f(this.cover.u.u_box!, region.x, region.y, region.w, region.h);
      gl.bindVertexArray(local);
      gl.enable(gl.STENCIL_TEST);
      const paths: [string, number][] = [[c.body, 0], [c.shade, 1], [c.light, 2]];
      for (const [d, channel] of paths) {
        if (!d) continue;
        const polys = flatten(d);
        const tris = fans(polys);
        const bx = boundsOf(polys.flatMap((p) => p.points));
        if (!tris.length || !bx) continue;
        const coverQuad = [bx[0], bx[1], bx[2], bx[1], bx[2], bx[3], bx[0], bx[1], bx[2], bx[3], bx[0], bx[3]];
        // (The buffer bound to ARRAY_BUFFER is not the vertex array's: bound here, or the last bound one is filled.)
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([...tris, ...coverQuad]), gl.STREAM_DRAW);
        gl.colorMask(false, false, false, false);
        gl.stencilFunc(gl.ALWAYS, 0, 0xff);
        gl.stencilOpSeparate(gl.FRONT, gl.KEEP, gl.KEEP, gl.INCR_WRAP);
        gl.stencilOpSeparate(gl.BACK, gl.KEEP, gl.KEEP, gl.DECR_WRAP);
        gl.drawArrays(gl.TRIANGLES, 0, tris.length / 2);
        gl.colorMask(channel === 0, channel === 1, channel === 2, false);
        gl.stencilFunc(gl.NOTEQUAL, 0, 0xff);
        gl.stencilOp(gl.ZERO, gl.ZERO, gl.ZERO);
        gl.uniform1i(this.cover.u.u_gradient!, channel === 1 ? 1 : 0);
        gl.uniform2f(this.cover.u.u_span!, bx[1], bx[3]);
        gl.drawArrays(gl.TRIANGLES, tris.length / 2, 6);
      }
      gl.disable(gl.STENCIL_TEST);
      gl.disable(gl.SCISSOR_TEST);
      gl.colorMask(true, true, true, true);
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, ms);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, a.fbo);
      gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      // Combined into weights (in b), blurred across (into a) and down (into the atlas), or copied there.
      gl.bindVertexArray(full);
      gl.bindFramebuffer(gl.FRAMEBUFFER, b.fbo);
      gl.viewport(0, 0, w, h);
      gl.useProgram(this.combine.program);
      gl.bindTexture(gl.TEXTURE_2D, a.t);
      gl.uniform1i(this.combine.u.u_tex!, 0);
      // The scratch textures are as big as the biggest cloud: read only this one's corner.
      gl.uniform2f(this.combine.u.u_scale!, w / sw, h / sh);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      const [px, py] = places[i]!;
      const sigma = c.blur * k * dpr;
      if (sigma > 0.05) {
        gl.useProgram(this.blur.program);
        gl.uniform1i(this.blur.u.u_tex!, 0);
        gl.uniform1f(this.blur.u.u_sigma!, sigma);
        gl.uniform2f(this.blur.u.u_scale!, w / sw, h / sh);
        gl.bindFramebuffer(gl.FRAMEBUFFER, a.fbo);
        gl.viewport(0, 0, w, h);
        gl.bindTexture(gl.TEXTURE_2D, b.t);
        gl.uniform2f(this.blur.u.u_step!, 1 / sw, 0);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        gl.bindFramebuffer(gl.FRAMEBUFFER, atlas.fbo);
        gl.viewport(px, py, w, h);
        gl.bindTexture(gl.TEXTURE_2D, a.t);
        gl.uniform2f(this.blur.u.u_step!, 0, 1 / sh);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      } else {
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, b.fbo);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, atlas.fbo);
        gl.blitFramebuffer(0, 0, w, h, px, py, px + w, py + h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
      }
    });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    for (const t of [a, b]) {
      gl.deleteTexture(t.t);
      gl.deleteFramebuffer(t.fbo);
    }
    gl.deleteFramebuffer(atlas.fbo);
    gl.deleteFramebuffer(ms);
    gl.deleteRenderbuffer(color);
    gl.deleteRenderbuffer(stencil);
    gl.deleteBuffer(buffer);
    gl.deleteVertexArray(local);
    gl.deleteVertexArray(full);
    this.atlas = atlas.t;
    // The instances: each cloud's quad (its box with its room), atlas rect, drift and look.
    this.data = new Float32Array(clouds.length * FLOATS);
    clouds.forEach((c, i) => {
      const r = regions[i]!;
      const [w, h] = sizes[i]!;
      const [px, py] = places[i]!;
      // In the atlas, its region's top is the last row (drawn with y down as clip y up).
      this.data.set([r.x, c.y + r.y, w / dpr, h / dpr, px / atlasWidth, (py + h) / atlasHeight, w / atlasWidth, -h / atlasHeight, c.duration, c.delay, cloudX(c, 0, viewportWidth, false), c.width, TINTS.indexOf(c.tint ?? ''), 0], i * FLOATS);
    });
    // The canvas: across the scene, from the highest cloud's top to the lowest's bottom.
    // (Nothing above the scene's top shows.)
    const top = Math.max(0, Math.min(...clouds.map((c, i) => c.y + regions[i]!.y)));
    const bottom = Math.max(...clouds.map((c, i) => c.y + regions[i]!.y + regions[i]!.h));
    this.box = { x: 0, y: Math.floor(top), w: width, h: Math.ceil(bottom) - Math.floor(top) };
    this.canvas.width = Math.max(1, Math.round(this.box.w * dpr));
    this.canvas.height = Math.max(1, Math.round(this.box.h * dpr));
    Object.assign(this.canvas.style, { left: '0px', top: `${this.box.y}px`, width: `${this.box.w}px`, height: `${this.box.h}px` });
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.unit);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    this.instances = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
    gl.bufferData(gl.ARRAY_BUFFER, this.data, gl.DYNAMIC_DRAW);
    const attribs: [number, number, number][] = [[1, 4, 0], [2, 4, 4], [3, 4, 8], [4, 2, 12]];
    for (const [loc, size, offset] of attribs) {
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, size, gl.FLOAT, false, FLOATS * 4, offset * 4);
      gl.vertexAttribDivisor(loc, 1);
    }
    gl.bindVertexArray(null);
    gl.useProgram(this.cloud.program);
    gl.uniform4f(this.cloud.u.u_canvas!, this.box.x, this.box.y, this.box.w, this.box.h);
    gl.uniform1f(this.cloud.u.u_span!, viewportWidth);
    gl.uniform1i(this.cloud.u.u_atlas!, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.atlas);
    this.shown = false;
  }

  /**
   * Draws the clouds at `now` (ms): each at its opacity now (the weather's, `opacities`), in the light's colours (the
   * scene's CSS variables: --cloud, --cloud-amber, --cloud-iris, --cloud-ice, --cloud-shade, --cloud-lit).
   */
  draw(now: number, opacities: number[], vars: Record<string, string>, sky: { horizon: number; sun: [number, number, number]; k: number } = { horizon: 1e6, sun: [0, 0, 0], k: 1 }) {
    const gl = this.gl;
    if (gl.isContextLost() || !this.vao || !this.instances) return;
    let changed = false;
    opacities.forEach((o, i) => {
      const v = o < 0.02 ? 0 : o;
      if (v !== this.opacities[i]) {
        this.opacities[i] = v;
        this.data[i * FLOATS + 13] = v;
        changed = true;
      }
    });
    if (changed) {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.instances);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.data);
    }
    const visible = this.opacities.some((o) => o > 0);
    if (!visible && !this.shown) return;
    this.shown = visible;
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (!visible) return;
    gl.useProgram(this.cloud.program);
    gl.uniform1f(this.cloud.u.u_time!, (now - this.start) / 1000);
    gl.uniform1i(this.cloud.u.u_still!, this.still ? 1 : 0);
    const body = ['--cloud', '--cloud-amber', '--cloud-iris', '--cloud-ice'].flatMap((v) => parseColor(vars[v]).slice(0, 3));
    gl.uniform3fv(this.cloud.u.u_body!, body);
    gl.uniform3fv(this.cloud.u.u_shade!, parseColor(vars['--cloud-shade']).slice(0, 3));
    gl.uniform3fv(this.cloud.u.u_lit!, parseColor(vars['--cloud-lit']).slice(0, 3));
    gl.uniform3fv(this.cloud.u.u_haze!, parseColor(vars['--haze']).slice(0, 3));
    gl.uniform1f(this.cloud.u.u_horizon!, sky.horizon);
    gl.uniform3f(this.cloud.u.u_sun!, ...sky.sun);
    gl.uniform1f(this.cloud.u.u_k!, sky.k);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.vao);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, this.clouds.length);
    gl.bindVertexArray(null);
  }

  private free() {
    const gl = this.gl;
    if (this.atlas) gl.deleteTexture(this.atlas);
    if (this.instances) gl.deleteBuffer(this.instances);
    if (this.vao) gl.deleteVertexArray(this.vao);
    this.atlas = null;
    this.instances = null;
    this.vao = null;
  }

  dispose() {
    this.free();
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
