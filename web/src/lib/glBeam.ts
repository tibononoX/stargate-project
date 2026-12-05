// A cave's shaft of daylight on the graphics card (the owner's request, 2026-12-05: a realistic one, following the
// sun): light scattered by the dust in the cave's air, in a column from the opening in the vault down to the patch the
// sun lights on the floor (lib/realms.ts shaftBeam places it): the opening's ellipse swept down to the patch's, so it
// leaves the opening by its round rim and ends on the patch's, never cut straight across. Across the beam, brightest where the eye looks through most
// of it, its edges softening with the distance from the opening (the sun's disc and the opening's ragged rim blur
// them); slow uneven streaks along it, fading lower down; the dust's density in it varying a little; the patch on the
// floor far brighter (the sun itself), with a little light bounced round it; the opening blown out, the rock round it
// lit. One draw over a canvas boxed to the beam, at half resolution (all of it soft), on the game clock's beat a few
// times a second while its streaks drift; screen-blended over the scene by its layer (features/GlBeam.tsx).
import type { ShaftBeam } from './realms.ts';
import { parseColor } from './glPath.ts';

const VS = `#version 300 es
layout(location = 0) in vec2 a_unit;
uniform vec4 u_box;
out vec2 v_pos;
void main() {
  v_pos = u_box.xy + a_unit * u_box.zw;
  gl_Position = vec4(a_unit.x * 2.0 - 1.0, 1.0 - a_unit.y * 2.0, 0.0, 1.0);
}`;

const FS = `#version 300 es
precision highp float;
in vec2 v_pos;
uniform vec4 u_top;
uniform vec4 u_foot;
uniform vec3 u_hole;
uniform vec2 u_poly[16];
uniform int u_n;
uniform vec3 u_color;
uniform vec3 u_s;
out vec4 o;

float hash(float n) { return fract(sin(n) * 43758.5453); }
float noise(float x) {
  float i = floor(x);
  float f = fract(x);
  f = f * f * (3.0 - 2.0 * f);
  return mix(hash(i), hash(i + 1.0), f);
}
float noise2(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  float n = i.x + i.y * 57.0;
  return mix(mix(hash(n), hash(n + 1.0), f.x), mix(hash(n + 57.0), hash(n + 58.0), f.x), f.y);
}

// The signed distance (px) to the hole's outline: negative inside it.
float hole(vec2 p) {
  float d = dot(p - u_poly[0], p - u_poly[0]);
  float inside = 1.0;
  for (int i = 0; i < 16; i++) {
    if (i >= u_n) break;
    vec2 a = u_poly[i];
    vec2 b = u_poly[i == 0 ? u_n - 1 : i - 1];
    vec2 e = b - a;
    vec2 w = p - a;
    vec2 q = w - e * clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, dot(q, q));
    bvec3 c = bvec3(p.y >= a.y, p.y < b.y, e.x * w.y > e.y * w.x);
    if (all(c) || all(not(c))) inside = -inside;
  }
  return inside * sqrt(d);
}

// How far out from the column's middle a pixel is (1 at its edge) at a point k of the way down it.
float across(vec2 p, float k) {
  return length((p - mix(u_top.xy, u_foot.xy, k)) / mix(u_top.zw, u_foot.zw, k));
}

void main() {
  float strength = u_s.x;
  float time = u_s.y;
  float seed = u_s.z;
  vec2 dir = normalize(u_foot.xy - u_top.xy + vec2(0.0, 1e-3));
  vec2 side = vec2(-dir.y, dir.x);
  // The beam is the opening's ellipse swept down to the patch's on the floor (a column of light seen from the side):
  // where it is nearest this pixel (s, a share of the way down: found coarsely, then exactly, so the light along it
  // changes smoothly, never in steps) and how far out from its middle (r, 1 at its edge).
  float s = 0.0;
  float r = 1e9;
  for (int i = 0; i <= 16; i++) {
    float k = float(i) / 16.0;
    float dk = across(v_pos, k);
    if (dk < r) { r = dk; s = k; }
  }
  float lo = max(0.0, s - 1.0 / 16.0);
  float hi = min(1.0, s + 1.0 / 16.0);
  for (int i = 0; i < 12; i++) {
    float a = mix(lo, hi, 0.382);
    float b = mix(lo, hi, 0.618);
    if (across(v_pos, a) < across(v_pos, b)) hi = b; else lo = a;
  }
  s = (lo + hi) * 0.5;
  r = across(v_pos, s);
  // Across it (-1 to 1), for its streaks: they run along it.
  float w = mix(length(vec2(side.x * u_top.z, side.y * u_top.w)), u_foot.z, s);
  float u = dot(v_pos - mix(u_top.xy, u_foot.xy, s), side) / w;
  // Soft edges, softer away from the opening; thickest through its middle (the longest way through the light).
  float soft = mix(0.2, 0.55, s);
  float edge = 1.0 - smoothstep(1.0 - soft, 1.0 + soft * 0.3, r);
  float body = 0.4 + 0.6 * sqrt(max(0.0, 1.0 - min(r * r, 1.0)));
  // Streaks along it, from the opening's ragged rim: drifting slowly, fading out lower down.
  float streak = 0.6 + 0.4 * (0.6 * noise(u * 4.0 + seed + time * 0.03) + 0.4 * noise(u * 9.0 + seed * 1.7 - time * 0.05));
  streak = mix(streak, 1.0, 0.5 * s);
  // The dust in the air, a little denser here and there.
  float dust = 0.9 + 0.1 * noise2(vec2(s * 3.0 - time * 0.04, u * 1.2 + seed));
  // From inside the opening down to the floor, a little dimmer as it goes (the light the dust above took).
  float beam = edge * body * streak * dust * smoothstep(0.0, 0.12, s) * mix(1.0, 0.65, s) * 0.3;
  // The patch the sun lights on the floor: bright, its rim soft and a little uneven; light bounced round it.
  vec2 q = (v_pos - u_foot.xy) / u_foot.zw;
  float ang = atan(q.y, q.x);
  float uneven = 1.0 + 0.1 * (0.6 * noise(ang * 3.0 + seed) + 0.4 * noise(ang * 6.0 + seed * 2.3) - 0.5);
  float pd = length(q) / uneven;
  float spot = (1.0 - smoothstep(0.5, 1.05, pd)) * 0.36 + (1.0 - smoothstep(0.9, 1.9, pd)) * 0.06;
  // The opening, blown out by day; its glow on the rock round it in its own ragged shape (by the distance to its
  // outline): a tight one and a wide one.
  float size = u_hole.x;
  float dh = u_n >= 3 ? hole(v_pos) : (length((v_pos - u_top.xy) / u_hole.xy) - 1.0) * size;
  float core = 1.0 - smoothstep(-0.05 * size, 0.04 * size, dh);
  float halo = exp(-max(dh, 0.0) / (0.1 * size)) * 0.3 + exp(-max(dh, 0.0) / (0.4 * size)) * 0.12;
  float glare = (core * 0.8 + halo * (1.0 - core)) * u_hole.z;
  // A little noise under the light's least step, so its long soft gradients show no bands.
  float dither = (hash(dot(gl_FragCoord.xy, vec2(12.9898, 78.233))) - 0.5) / 255.0;
  float alpha = clamp((beam + spot) * strength + glare + dither, 0.0, 1.0);
  o = vec4(u_color * alpha, alpha);
}`;

function program(gl: WebGL2RenderingContext): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, src);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
    gl.attachShader(p, shader);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) ?? 'program');
  return p;
}

/** The most corners of the hole's outline its glow follows (shapes.ts caveVault cuts it with 14). */
const MAX_POINTS = 16;
/** How often its streaks move on (ms): they drift slowly, so a few steps a second. */
export const BEAM_STEP = 150;
/** Drawn at this share of the screen's pixels: all of it is soft. */
const RESOLUTION = 0.5;

export class BeamRenderer {
  private canvas: HTMLCanvasElement;
  private gl: WebGL2RenderingContext;
  private p: WebGLProgram;
  private u = new Map<string, WebGLUniformLocation | null>();
  private box = { x: 0, y: 0, w: 1, h: 1 };
  private dpr = 1;
  private beam: ShaftBeam | null = null;
  private color: [number, number, number] = [1, 1, 1];
  private seed = 0;
  private step = -1;
  private dirty = false;

  static create(canvas: HTMLCanvasElement): BeamRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new BeamRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    this.p = program(gl);
    gl.bindVertexArray(gl.createVertexArray());
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  }

  private at(name: string) {
    if (!this.u.has(name)) this.u.set(name, this.gl.getUniformLocation(this.p, name));
    return this.u.get(name)!;
  }

  /** Its canvas's box in the scene (px), the beam, its light's colour (CSS), the planet's seed. */
  set(box: { x: number; y: number; w: number; h: number }, beam: ShaftBeam, color: string, seed: number, dpr: number) {
    const resized = box.w !== this.box.w || box.h !== this.box.h || dpr !== this.dpr;
    if (resized) {
      this.canvas.width = Math.max(1, Math.round(box.w * dpr * RESOLUTION));
      this.canvas.height = Math.max(1, Math.round(box.h * dpr * RESOLUTION));
    }
    if (resized || box.x !== this.box.x || box.y !== this.box.y) {
      this.box = { ...box };
      this.dpr = dpr;
      Object.assign(this.canvas.style, { left: `${box.x}px`, top: `${box.y}px`, width: `${box.w}px`, height: `${box.h}px` });
    }
    const c = parseColor(color);
    this.color = [c[0], c[1], c[2]];
    this.beam = beam;
    this.seed = (seed % 1000) * 0.731;
    this.dirty = true;
  }

  /** Draws it when it changed, or when its streaks have drifted a step on (`now`, ms). */
  draw(now: number) {
    const gl = this.gl;
    const b = this.beam;
    const step = Math.floor(now / BEAM_STEP);
    if (!b || gl.isContextLost() || (!this.dirty && step === this.step)) return;
    this.dirty = false;
    this.step = step;
    gl.useProgram(this.p);
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform4f(this.at('u_box'), this.box.x, this.box.y, this.box.w, this.box.h);
    gl.uniform4f(this.at('u_top'), b.top.x, b.top.y, b.top.half, b.top.ry);
    gl.uniform4f(this.at('u_foot'), b.foot.x, b.foot.y, b.foot.half, b.foot.half * 0.3);
    gl.uniform3f(this.at('u_hole'), b.hole.rx, b.hole.ry, b.hole.glare);
    const outline = b.hole.outline.slice(0, MAX_POINTS);
    gl.uniform1i(this.at('u_n'), outline.length);
    if (outline.length) gl.uniform2fv(this.at('u_poly'), outline.flat());
    gl.uniform3f(this.at('u_color'), ...this.color);
    gl.uniform3f(this.at('u_s'), b.strength, (step * BEAM_STEP) / 1000, this.seed);
    gl.disable(gl.BLEND);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }

  dispose() {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
