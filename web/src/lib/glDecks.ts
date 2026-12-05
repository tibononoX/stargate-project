// The sky's cloud decks on the graphics card (weather plan, phase 3; lib/skyDecks.ts says what they are). One
// fragment shader over the sky: each pixel's line of sight (the inverse of lib/skyProjection.ts) meets each deck's
// plane; there a noise field (gradient noise, a few octaves, slowly changing) is cut at the deck's cover. Its detail
// fades where a pixel spans more than a cell (towards the horizon, by perspective), the field then going to its mean
// (a far deck a translucent band at its cover); the far air's colour veils it. Drawn in the art's few flat tones with
// soft edges: the thin edges lit, the body, the shaded base, the dark core of a thick deck; the sun's side brighter;
// the undersides in the sunset's colour. The low deck is nearest, then the mid, then the high one. Drawn at half the
// screen's resolution (the clouds are soft) on the game clock's beat, no oftener than they visibly move.
import { parseColor } from './glPath.ts';
import type { Deck, Decks } from './skyDecks.ts';
import { ACROSS, UP } from './skyProjection.ts';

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
// The view (its width, the horizon's height), the projection's ACROSS and UP.
uniform vec4 u_view;
// Per deck (low, mid, high): a = height, cover, cell, stretch; b = lumps, soft, dark, opacity;
// c = the wind's offset now (km, along its plane), its direction (cos, sin); d = ragged, sunset, evolution, -.
uniform vec4 u_a[3];
uniform vec4 u_b[3];
uniform vec4 u_c[3];
uniform vec4 u_d[3];
uniform vec3 u_lit;
uniform vec3 u_body;
uniform vec3 u_shade;
uniform vec3 u_haze;
uniform vec3 u_sunset;
// The sun's direction (right, up, ahead) and how much it shows (0 set or hidden); the halo.
uniform vec4 u_sun;
uniform float u_halo;
// The overcast's veil over the decks (premultiplied): the light's share of the grey.
uniform vec4 u_veil;
out vec4 o;

vec3 hash3(vec3 p) {
  p = fract(p * vec3(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return -1.0 + 2.0 * fract((p.xxy + p.yxx) * p.zyx);
}
float gnoise(vec3 x) {
  vec3 i = floor(x);
  vec3 f = fract(x);
  vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  float a = dot(hash3(i), f);
  float b = dot(hash3(i + vec3(1.0, 0.0, 0.0)), f - vec3(1.0, 0.0, 0.0));
  float c = dot(hash3(i + vec3(0.0, 1.0, 0.0)), f - vec3(0.0, 1.0, 0.0));
  float d = dot(hash3(i + vec3(1.0, 1.0, 0.0)), f - vec3(1.0, 1.0, 0.0));
  float e = dot(hash3(i + vec3(0.0, 0.0, 1.0)), f - vec3(0.0, 0.0, 1.0));
  float g = dot(hash3(i + vec3(1.0, 0.0, 1.0)), f - vec3(1.0, 0.0, 1.0));
  float h = dot(hash3(i + vec3(0.0, 1.0, 1.0)), f - vec3(0.0, 1.0, 1.0));
  float k = dot(hash3(i + vec3(1.0, 1.0, 1.0)), f - vec3(1.0, 1.0, 1.0));
  return mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(h, k, u.x), u.y), u.z);
}

// The field at q (in cells), its octaves faded where a pixel spans them (fw: a pixel's size in cells); and how much
// of its variation is left (1 near, 0 where all of it is finer than a pixel).
vec2 field(vec3 q, float fw) {
  float sum = 0.0;
  float amp = 0.5;
  float kept = 0.0;
  float total = 0.0;
  for (int i = 0; i < 5; i++) {
    float keep = 1.0 - smoothstep(0.25, 0.7, fw);
    sum += amp * gnoise(q) * keep;
    kept += amp * amp * keep;
    total += amp * amp;
    q = q * 2.03 + vec3(17.1, 3.7, 0.0);
    q.z *= 0.5;
    fw *= 2.03;
    amp *= 0.5;
  }
  return vec2(0.5 + 1.1 * sum, sqrt(kept / total));
}

// Where the field is cut for a cover (it spreads about 0.5 +- 0.2): none at 0, all of it at 1.
float threshold(float cover) {
  return mix(0.82, 0.18, cover) - smoothstep(0.9, 1.0, cover) * 0.6;
}

void main() {
  float vw = u_view.x;
  float horizon = u_view.y;
  float X = (v_pos.x - vw * 0.5) / (vw * u_view.z);
  float Y = (horizon - v_pos.y) / (horizon * u_view.w);
  float r2 = X * X + Y * Y;
  vec3 dir = vec3(2.0 * X, 2.0 * Y, 1.0 - r2) / (1.0 + r2);
  if (dir.y <= 0.0005) discard;
  float toSun = dot(dir, u_sun.xyz);
  vec4 acc = vec4(0.0);
  for (int i = 0; i < 3; i++) {
    vec4 a = u_a[i];
    vec4 b = u_b[i];
    vec4 c = u_c[i];
    vec4 d = u_d[i];
    float cover = a.y;
    if (cover < 0.005 || acc.a > 0.995) continue;
    float t = a.x / dir.y;
    vec2 p = dir.xz * t + c.xy;
    // Into the wind's frame, longer along it (rolls, streaks), in cells.
    vec2 w = vec2(dot(p, c.zw), dot(p, vec2(-c.w, c.z)));
    vec3 q = vec3(w.x / (a.w * a.z), w.y / a.z, d.z);
    float fw = max(length(fwidth(q.xy)), 1e-4);
    vec2 f = field(q, fw);
    float thr = threshold(cover);
    float soft = b.y;
    // Detail lost to distance: the field's own variation gone, the cloud its mean (the cover) there.
    float near = smoothstep(0.15, 0.6, f.y);
    float dens = mix(cover, smoothstep(thr - soft, thr + soft, f.x), near);
    if (dens < 0.003) continue;
    // Tones on the cells' own pattern, even where the deck is whole (cut no lower than a broken deck's): thin lit
    // edges (where whole, the paler seams between the cells), the body, the thick base, the dark core.
    float whole = smoothstep(0.75, 1.0, cover);
    float tt = max(thr, 0.36);
    float body = smoothstep(tt + 0.02, tt + 0.08, f.x);
    float thick = smoothstep(tt + 0.12, tt + 0.2, f.x);
    float core = smoothstep(tt + 0.24, tt + 0.34, f.x);
    // Broad darker and lighter patches across a ceiling.
    float blotch = gnoise(vec3(q.xy * 0.23, d.z * 0.5 + 9.0));
    // Smooth decks (altostratus, a veil) keep little of their cells; far ones none (their mean).
    float shows = b.x * near;
    body = mix(0.85, body, shows);
    thick = mix(0.35 + 0.25 * whole, thick, shows);
    core = mix(0.15 * whole, core, shows);
    vec3 col = mix(mix(u_lit, u_body, 0.4 * whole), u_body, body);
    col = mix(col, u_shade, thick * b.z);
    col = mix(col, u_shade * 0.78, core * b.z * 0.8);
    col *= 1.0 + 0.12 * blotch;
    // A rain deck's base: ragged, darker fragments of scud.
    if (d.x > 0.01) {
      float scud = smoothstep(0.55, 0.75, 0.5 + 0.9 * gnoise(vec3(q.xy * 3.1, d.z * 2.0 + 4.0)));
      col = mix(col, u_shade * 0.8, scud * d.x * 0.45);
    }
    // The sun's side: its thin edges shining (a silver lining), the body a little brighter.
    float sunward = pow(max(0.0, toSun), 10.0) * u_sun.w;
    col += u_lit * sunward * (1.0 - thick) * 0.55;
    // At sunset the undersides take its colour, more towards its side of the sky.
    vec2 flat2 = normalize(dir.xz + 1e-5);
    vec2 sun2 = normalize(u_sun.xz + 1e-5);
    float side = 0.45 + 0.55 * max(0.0, dot(flat2, sun2));
    col = mix(col, u_sunset * (0.75 + 0.35 * (1.0 - thick)), d.y * side * 0.8);
    // The far air between.
    float hz = 1.0 - exp(-t / 70.0);
    col = mix(col, u_haze, hz * 0.85);
    float alpha = dens * b.w * (1.0 - 0.25 * hz);
    acc.rgb += (1.0 - acc.a) * col * alpha;
    acc.a += (1.0 - acc.a) * alpha;
  }
  // The 22-degree halo round the sun, in a thin veil: a faint ring, reddish inside.
  if (u_halo > 0.01 && u_sun.w > 0.01) {
    float ang = acos(clamp(toSun, -1.0, 1.0));
    float ring = exp(-pow((ang - 0.384) / 0.014, 2.0));
    vec3 hc = mix(vec3(1.0, 0.82, 0.7), vec3(1.0), smoothstep(0.37, 0.40, ang));
    acc.rgb += hc * ring * u_halo * u_sun.w * 0.22 * (1.0 - acc.a * 0.6);
    acc.a = max(acc.a, ring * u_halo * u_sun.w * 0.12);
  }
  acc = u_veil + acc * (1.0 - u_veil.a);
  if (acc.a < 0.002) discard;
  o = acc;
}`;

/** What a frame draws with: the decks, the light's colours (CSS colours), the sun's direction and how much it shows. */
export type DeckFrame = {
  decks: Decks;
  colors: { lit: string; body: string; shade: string; haze: string; sunset: string };
  /** The sun's direction (right, up, ahead) and how much of it shows (0 to 1). */
  sun: [number, number, number, number];
  /** The sunset's colour on each deck's underside (low, mid, high), 0 to 1. */
  sunset: [number, number, number];
  /** The overcast's veil over them (a CSS colour, its opacity): drawn here, over the decks, under the clouds. */
  veil?: { color: string; opacity: number };
};

/**
 * How much of the sunset's colour a deck at `height` km takes with the sun at `altitude` degrees: from a few degrees
 * up to a little below the horizon, the higher decks longer (they still see the sun after the ground has lost it).
 */
export function sunsetOn(height: number, altitude: number, planet = 6371): number {
  // The sun's depression below which a deck at that height is in the planet's shadow (`planet`: its radius, km;
  // degrees): a small world's clouds catch the sun longer after it has set.
  const below = (Math.acos(planet / (planet + height)) * 180) / Math.PI;
  const rise = Math.min(1, Math.max(0, (altitude + below) / Math.max(0.5, below)));
  const fall = 1 - Math.min(1, Math.max(0, (altitude - 2) / 10));
  return rise * fall;
}

/** The decks on their canvas: `place` when the scene's size changes, `draw` on each beat. */
export class DeckRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private program: WebGLProgram;
  private u: Record<string, WebGLUniformLocation | null> = {};
  private vao: WebGLVertexArrayObject;
  private box = { w: 1, h: 1, vw: 1, horizon: 1 };
  private start = performance.now();
  private last = -Infinity;
  private offsets: [number, number][] = [
    [0, 0],
    [0, 0],
    [0, 0],
  ];
  private lastTime = 0;
  private shown = false;
  still = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;

  static create(canvas: HTMLCanvasElement): DeckRenderer | null {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false });
    if (!gl || gl.isContextLost()) return null;
    try {
      return new DeckRenderer(canvas, gl);
    } catch {
      return null;
    }
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    const program = gl.createProgram()!;
    for (const [type, src] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, FS]] as const) {
      const shader = gl.createShader(type)!;
      gl.shaderSource(shader, src);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader');
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'program');
    this.program = program;
    const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) as number;
    for (let i = 0; i < count; i++) {
      const name = gl.getActiveUniform(program, i)!.name.replace(/\[0\]$/, '');
      this.u[name] = gl.getUniformLocation(program, name);
    }
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  /** The sky's box: the scene `width` wide, down to the horizon; the view `vw` wide (the projection's). */
  place(width: number, horizon: number, vw: number, dpr: number) {
    this.box = { w: width, h: Math.ceil(horizon) + 2, vw, horizon };
    // Half the screen's resolution: the clouds are soft, and every pixel is a few octaves of noise for three decks.
    const scale = Math.max(0.5, dpr * 0.5);
    this.canvas.width = Math.max(1, Math.round(width * scale));
    this.canvas.height = Math.max(1, Math.round(this.box.h * scale));
    Object.assign(this.canvas.style, { left: '0px', top: '0px', width: `${width}px`, height: `${this.box.h}px` });
    this.last = -Infinity;
  }

  /** Draws the decks at `now` (ms), at most `rate` times a second. */
  draw(now: number, frame: DeckFrame, rate: number) {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    const list: Deck[] = [frame.decks.low, frame.decks.mid, frame.decks.high];
    const veil = frame.veil && frame.veil.opacity > 0.003 ? frame.veil : null;
    const visible = list.some((d) => d.cover > 0.005) || frame.decks.halo > 0.01 || veil !== null;
    if (!visible) {
      if (this.shown) {
        gl.clearColor(0, 0, 0, 0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        this.shown = false;
      }
      return;
    }
    if (this.shown && now - this.last < 1000 / rate) return;
    this.last = now;
    this.shown = true;
    // Each deck carried by its wind since the last frame (its wind may change from moment to moment).
    const t = this.still ? 0 : (now - this.start) / 1000;
    const dt = Math.max(0, Math.min(5, t - this.lastTime));
    this.lastTime = t;
    list.forEach((d, i) => {
      this.offsets[i]![0] += d.wind[0] * dt;
      this.offsets[i]![1] += d.wind[1] * dt;
    });
    gl.viewport(0, 0, this.canvas.width, this.canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(this.program);
    gl.uniform4f(this.u.u_box!, 0, 0, this.box.w, this.box.h);
    gl.uniform4f(this.u.u_view!, this.box.vw, this.box.horizon, ACROSS, UP);
    const a: number[] = [];
    const b: number[] = [];
    const c: number[] = [];
    const dd: number[] = [];
    list.forEach((d, i) => {
      const angle = Math.atan2(d.wind[1], d.wind[0]);
      a.push(d.height, d.cover, d.cell, d.stretch);
      b.push(d.lumps, d.soft, d.dark, d.opacity);
      c.push(this.offsets[i]![0], this.offsets[i]![1], Math.cos(angle), Math.sin(angle));
      // The field changes slowly: a cell grows or goes in a few minutes.
      dd.push(d.ragged, frame.sunset[i]!, t / (240 + 60 * i) + i * 7.3, 0);
    });
    gl.uniform4fv(this.u.u_a!, a);
    gl.uniform4fv(this.u.u_b!, b);
    gl.uniform4fv(this.u.u_c!, c);
    gl.uniform4fv(this.u.u_d!, dd);
    for (const key of ['lit', 'body', 'shade', 'haze', 'sunset'] as const) gl.uniform3fv(this.u[`u_${key}`]!, parseColor(frame.colors[key]).slice(0, 3));
    gl.uniform4f(this.u.u_sun!, ...frame.sun);
    gl.uniform1f(this.u.u_halo!, frame.decks.halo);
    const [vr, vg, vb, va] = veil ? parseColor(veil.color) : [0, 0, 0, 0];
    const v = va * (veil?.opacity ?? 0);
    gl.uniform4f(this.u.u_veil!, vr * v, vg * v, vb * v, v);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }

  dispose() {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
