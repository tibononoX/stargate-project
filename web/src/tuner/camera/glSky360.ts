// The whole sky round the rising camera (CameraTrial.tsx): the hour's colours by height, the glow on the sun's side, the sun, the moons lit by it,
// the stars, and the game's own clouds (lib/glDecks.ts) drawn twice, ahead and behind, each half of the sky into a picture. Rough: a trial.
import type { SkyLook } from '../../lib/atmosphere.ts';
import { DeckRenderer, type DeckFrame } from '../../lib/glDecks.ts';
import { parseColor } from '../../lib/glPath.ts';
import type { Rect, Surface } from '../../lib/glSurface.ts';
import { ACROSS, UP } from '../../lib/skyProjection.ts';

type V3 = readonly [number, number, number];
/** What the sky shows: its look, the clouds, where the sun and the moons are (right, up, ahead), the moons' sizes and tints, how the stars have turned. */
export type SkyNow = { look: SkyLook; clouds: DeckFrame; picked: number; sun: V3; moons: { at: V3; size: number; tint: number }[]; latitude: number; turned: number };

/** A picture of half the sky, px: as fine as the eye sees it ahead. */
const WIDE = 3600;
const HIGH = Math.round((WIDE * ACROSS) / UP);
export const MOONS = 4;

/** A texture a renderer draws into, in this context. */
export class Picture implements Surface {
  readonly gl: WebGL2RenderingContext;
  readonly canvas = null;
  readonly tex: WebGLTexture;
  readonly fbo: WebGLFramebuffer;
  width = 0;
  height = 0;
  box: Rect = { x: 0, y: 0, w: 1, h: 1 };

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.tex = gl.createTexture()!;
    this.fbo = gl.createFramebuffer()!;
  }
  place(width: number, height: number, box: Rect) {
    const gl = this.gl;
    this.box = box;
    if (width === this.width && height === this.height) return;
    [this.width, this.height] = [width, height];
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.tex, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }
  bind() {
    this.gl.bindFramebuffer(this.gl.FRAMEBUFFER, this.fbo);
    this.gl.viewport(0, 0, this.width, this.height);
  }
}

/** GLSL: the sky's colour along a way (right, up, ahead), without its bodies and clouds: what the far land fades into, too. */
export const SKY_GLSL = `
uniform vec3 u_stops[5];
uniform vec4 u_inner;
uniform vec4 u_outer;
uniform vec3 u_sunway;
// The sun's glare, in the colour the air leaves it, so far off it: how strong it is.
uniform vec4 u_glare;
vec3 glareAt(vec3 d) {
  float off = acos(clamp(dot(d, u_sunway), -1.0, 1.0));
  return u_glare.rgb * u_glare.a * (0.5 * exp(-off * 11.0) + 0.3 * exp(-off * 3.6));
}
vec3 skyAlong(vec3 d) {
  // (The 2D scene shows the sky up to 62 degrees over its horizon: the deep blue comes as low here, or a level eye would only see the pale air.)
  float h = 64.0 * (1.0 - exp(-degrees(asin(clamp(d.y, 0.0, 1.0))) / 19.0));
  vec3 c = mix(u_stops[4], u_stops[3], smoothstep(1.0, 7.0, h));
  c = mix(c, u_stops[2], smoothstep(5.0, 16.0, h));
  c = mix(c, u_stops[1], smoothstep(12.0, 34.0, h));
  c = mix(c, u_stops[0], smoothstep(26.0, 62.0, h));
  float off = acos(clamp(dot(d, u_sunway), -1.0, 1.0));
  c = mix(c, u_outer.rgb, u_outer.a * exp(-off * 2.5));
  return mix(c, u_inner.rgb, u_inner.a * (0.75 * exp(-off * 8.0) + 0.25 * exp(-off * 3.4)));
}`;

const VS = `#version 300 es
layout(location = 0) in vec2 a_at;
out vec2 v_at;
void main() { v_at = a_at; gl_Position = vec4(a_at, 0.99999, 1.0); }`;
const FS = `#version 300 es
precision highp float;
in vec2 v_at;
// The way through the window's middle, and how it changes to its sides.
uniform mat3 u_way;
uniform sampler2D u_ahead;
uniform sampler2D u_behind;
uniform vec4 u_sun;
uniform vec3 u_sunCorona;
uniform vec4 u_moons[${MOONS}];
uniform vec3 u_tints[${MOONS}];
uniform float u_moonShows;
uniform int u_moonCount;
uniform vec4 u_stars;
out vec4 o;
${SKY_GLSL}
/* Where a way is in a half's picture. */
vec2 half_(vec3 f) {
  float k = 1.0 + max(f.z, -0.2);
  return vec2(0.5 + ${ACROSS.toFixed(3)} * f.x / k, (f.y / k * ${UP.toFixed(3)} * ${HIGH}.0 + 2.0) / ${HIGH + 2}.0);
}
float hash(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
void main() {
  vec3 d = normalize(u_way * vec3(v_at, 1.0));
  vec3 up = vec3(d.x, max(d.y, 0.0), d.z);
  vec3 c = skyAlong(normalize(up));
  float px = max(length(fwidth(d)), 1e-5);
  // The stars, turning about the pole.
  if (u_stars.w > 0.01 && d.y > 0.0) {
    vec3 pole = vec3(0.0, u_stars.x, u_stars.y);
    float ca = cos(u_stars.z);
    float sa = sin(u_stars.z);
    vec3 s = d * ca + cross(pole, d) * sa + pole * dot(pole, d) * (1.0 - ca);
    vec3 g = s * 62.0;
    vec3 cell = floor(g);
    float h = hash(cell);
    vec3 at = normalize(cell + 0.2 + 0.6 * vec3(hash(cell + 3.0), hash(cell + 7.0), hash(cell + 11.0)));
    float big = pow(hash(cell + 17.0), 5.0);
    float r = px * (0.75 + 1.1 * big);
    c += vec3(0.9, 0.94, 1.0) * step(0.9, h) * (0.25 + 0.75 * big) * (1.0 - smoothstep(0.3 * r, 1.4 * r, length(s - at))) * u_stars.w * smoothstep(0.0, 0.15, d.y);
  }
  // The moons, each lit by the sun from where it is.
  for (int i = 0; i < ${MOONS}; i++) {
    if (i >= u_moonCount) break;
    vec3 m = u_moons[i].xyz;
    float r = u_moons[i].w;
    vec3 off = (d - m * dot(d, m)) / r;
    float q = length(off);
    if (q > 1.05 || dot(d, m) < 0.0) continue;
    vec3 n = normalize(off - m * sqrt(max(0.0, 1.0 - q * q)));
    float lit = smoothstep(-0.03, 0.06, dot(n, u_sunway));
    float disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
    c = mix(c, u_tints[i], disc * lit * u_moonShows);
  }
  // The sun.
  float off = acos(clamp(dot(d, u_sunway), -1.0, 1.0));
  if (u_sun.a > 0.0) {
    c = mix(c, u_sunCorona, u_sun.a * 0.85 * exp(-max(0.0, off - 0.028) * 32.0));
    c = mix(c, u_sun.rgb, u_sun.a * (1.0 - smoothstep(0.029 - px, 0.029 + px, off)));
  }
  // The clouds: ahead or behind, one fading into the other at the sides.
  vec4 clouds = mix(textureLod(u_behind, half_(vec3(-up.x, up.y, -up.z)), 0.0), textureLod(u_ahead, half_(up), 0.0), smoothstep(-0.07, 0.07, up.z));
  c = c * (1.0 - clouds.a) + clouds.rgb;
  // (As light: what is bright already hardly changes.)
  c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - glareAt(d) * (1.0 - 0.45 * clouds.a));
  o = vec4(c, 1.0);
}`;

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };

export class Sky360 {
  private gl: WebGL2RenderingContext;
  private made: Made;
  private vao: WebGLVertexArrayObject;
  private halves: { picture: Picture; decks: DeckRenderer; /** When it was last drawn, ms; goes up each time after a while. */ drawn: number; again: number }[];

  constructor(gl: WebGL2RenderingContext, program: (gl: WebGL2RenderingContext, vs: string, fs: string) => Made) {
    this.gl = gl;
    this.made = program(gl, VS, FS);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    this.halves = [0, 1].map(() => {
      const picture = new Picture(gl);
      const decks = DeckRenderer.create(picture)!;
      decks.place(WIDE, HIGH, WIDE, 1.2);
      // (A strip a beat: whole, the two of them held a frame up six times a second.)
      decks.strips = 8;
      return { picture, decks, drawn: 0, again: 0 };
    });
  }

  /** The clouds' two pictures, as they move: a half only while the window shows some of it (`way`: `draw`'s), and at once when it does again. */
  prepare(sky: SkyNow, now: number, way: readonly number[]) {
    const sides = [-1, 1].flatMap((x) => [-1, 1].map((y) => {
      const [a, b, c] = [0, 1, 2].map((i) => way[i]! * x + way[3 + i]! * y + way[6 + i]!) as [number, number, number];
      return c / Math.hypot(a, b, c);
    }));
    this.halves.forEach((h, i) => {
      if (i === 0 ? Math.max(...sides) < -0.1 : Math.min(...sides) > 0.1) return;
      if (now - h.drawn > 600) h.again++;
      h.drawn = now;
      h.decks.draw(now, { ...sky.clouds, behind: i === 1 }, sky.picked * 10_000 + h.again);
    });
  }

  /** What SKY_GLSL needs, for a program in use. */
  setSky({ u }: Made, { look, sun }: SkyNow) {
    const gl = this.gl;
    const four = (css: string) => parseColor(css) as [number, number, number, number];
    if (u.u_stops) gl.uniform3fv(u.u_stops, look.stops.flatMap((s) => four(s.color).slice(0, 3)));
    if (u.u_inner) gl.uniform4fv(u.u_inner, four(look.glow.inner));
    if (u.u_outer) gl.uniform4fv(u.u_outer, four(look.glow.outer));
    if (u.u_sunway) gl.uniform3fv(u.u_sunway, sun);
    // (None once it is down; less of it high up, where the sky is bright.)
    const up = Math.min(1, Math.max(0, (sun[1] + 0.03) / 0.06));
    if (u.u_glare) gl.uniform4f(u.u_glare, ...(four(look.sun.cast).slice(0, 3) as [number, number, number]), up * look.sun.opacity * (1 - look.overcast.opacity) * look.sun.reach);
  }

  /** Behind all that is drawn; `way`: from the window (right, up, 1) to the sky's ways (right, up, ahead), by columns. */
  draw(sky: SkyNow, way: readonly number[]) {
    const gl = this.gl;
    const { p, u } = this.made;
    const { look } = sky;
    gl.useProgram(p);
    this.setSky(this.made, sky);
    gl.uniformMatrix3fv(u.u_way!, false, way);
    this.halves.forEach(({ picture }, i) => {
      gl.activeTexture(gl.TEXTURE1 + i);
      gl.bindTexture(gl.TEXTURE_2D, picture.tex);
      gl.uniform1i(i ? u.u_behind! : u.u_ahead!, 1 + i);
    });
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform4f(u.u_sun!, ...(parseColor(look.sun.core).slice(0, 3) as [number, number, number]), sky.sun[1] > -0.06 ? look.sun.opacity : 0);
    gl.uniform3fv(u.u_sunCorona!, parseColor(look.sun.corona).slice(0, 3));
    const moons = sky.moons.filter((m) => m.at[1] > -0.1).slice(0, MOONS);
    gl.uniform1i(u.u_moonCount!, moons.length);
    gl.uniform1f(u.u_moonShows!, (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));
    if (moons.length) {
      gl.uniform4fv(u.u_moons!, moons.flatMap((m) => [...m.at, 0.022 * m.size]));
      gl.uniform3fv(u.u_tints!, moons.flatMap((m) => [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint]));
    }
    // (The pole: in front of the view below the horizon, as far as the latitude.)
    const lat = (Math.abs(sky.latitude) * Math.PI) / 180;
    gl.uniform4f(u.u_stars!, -Math.sin(lat), Math.cos(lat), sky.turned, look.stars);
    gl.depthFunc(gl.LEQUAL);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }
}
