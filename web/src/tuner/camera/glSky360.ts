// The whole sky round the rising camera (CameraTrial.tsx): the hour's colours by height, the glow on the sun's side, the sun, the moons lit by it,
// the stars, and the game's own clouds (lib/glDecks.ts) drawn twice, ahead and behind, each half of the sky into a picture. Rough: a trial.
import type { SkyLook } from '../../lib/atmosphere.ts';
import { DeckRenderer, type DeckFrame } from '../../lib/glDecks.ts';
import { parseColor } from '../../lib/glPath.ts';
import type { Rect, Surface } from '../../lib/glSurface.ts';
import { ACROSS, UP } from '../../lib/skyProjection.ts';
import { TABLE, airMassTable } from './air.ts';
import { DAY, GLOBE_GLSL } from './globeGlsl.ts';
import { DRY, LEVELS, TILE, TILE_SIDE, WET, levelSize } from './globeMap.ts';
import { SLOTS, type LodTile } from './lod.ts';
import { HERE, RADIUS, frameAt, outOf, planetMade, type Planet, type V3 as Way } from './globe.ts';
import { TURF_GLSL } from './turf.ts';
import type { GlobeNow } from './world.ts';

type V3 = readonly [number, number, number];
/** What the sky shows: its look, the clouds, where the sun and the moons are (right, up, ahead), the moons' sizes and tints, how the stars have turned. */
export type SkyNow = { look: SkyLook; clouds: DeckFrame; picked: number; sun: V3; moons: { at: V3; size: number; tint: number }[]; latitude: number; turned: number; /** How far the gate's view is turned from the 2D's, to its right, radians (globeMap.ts placeGate). */ facing?: number };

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

/** Where the eye is over the planet: the way there from its middle, how high over the gate's ground (m) and over the ground under it; how much of the planet's own drawing shows (globe.ts `spaceAt`). */
export type Aloft = { up: Way; y: number; high: number; space: number; globe: GlobeNow };
/** The texture units of its air's table and its day's, and of the planet's map. */
const GLOBE_UNITS = [7, 8, 9] as const;
/** The map's finer levels' tiles, and which is where (lod.ts). */
const TILE_UNITS = [10, 11] as const;
/** Its water as it is drawn (globeMap.ts `wet`): the first level's, and its finer levels' tiles, in the same slots as their land. */
const WATER_UNITS = [12, 13] as const;
/** Its climate (globeMap.ts `GlobeMap.climate`): the first level's only. */
const CLIMATE_UNIT = 14;
/** A tile that came without its water: dry. */
const NO_WATER = Float32Array.from({ length: TILE_SIDE * TILE_SIDE * WET }, (_, k) => (k % WET === 0 ? DRY : 0));
/** The widest of the levels' tile grids, a face's side: the finest's. */
const WHERE_SIDE = levelSize(LEVELS) / TILE;
/** How much less the air shines to an eye on the sunlit ground. */
const FROM_ABOVE = 0.15;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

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
// How far the gate's view is turned from the 2D's, which faces the equator, to its right (place.ts placeGate): radians.
uniform float u_facing;
// How big the sun is (radians); how much the clouds seen from the ground show.
uniform vec2 u_seen;
uniform vec3 u_grass;
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
out vec4 o;
${SKY_GLSL}
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${TURF_GLSL}
${GLOBE_GLSL}
/* Where a way is in a half's picture. */
vec2 half_(vec3 f) {
  float k = 1.0 + max(f.z, -0.2);
  return vec2(0.5 + ${ACROSS.toFixed(3)} * f.x / k, (f.y / k * ${UP.toFixed(3)} * ${HIGH}.0 + 2.0) / ${HIGH + 2}.0);
}
float hash(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
void main() {
  vec3 d = normalize(u_way * vec3(v_at, 1.0));
  vec3 up = vec3(d.x, max(d.y, 0.0), d.z);
  // The sky as the 2D scene has it; high up, the dark of space, the planet and its air.
  vec3 c = skyAlong(normalize(up));
  // (As the planet has it: the stars and the moons stay where they are as the eye goes round it.)
  vec3 way = u_frame * vec3(d.x, d.y, -d.z);
  // What shines there: its light, and how much it hides.
  vec4 body = vec4(0.0);
  float px = max(length(fwidth(d)), 1e-5);
  // The stars, turning about the pole.
  if (u_stars.w > 0.01 && (d.y > 0.0 || u_globe.x > 0.0)) {
    vec3 pole = vec3(-sin(u_facing) * u_stars.y, u_stars.x, cos(u_facing) * u_stars.y);
    vec3 d = vec3(way.x, way.y, -way.z);
    float ca = cos(u_stars.z);
    float sa = sin(u_stars.z);
    vec3 s = d * ca + cross(pole, d) * sa + pole * dot(pole, d) * (1.0 - ca);
    vec3 g = s * 62.0;
    vec3 cell = floor(g);
    float h = hash(cell);
    vec3 at = normalize(cell + 0.2 + 0.6 * vec3(hash(cell + 3.0), hash(cell + 7.0), hash(cell + 11.0)));
    float big = pow(hash(cell + 17.0), 5.0);
    float r = px * (0.75 + 1.1 * big);
    body.rgb += vec3(0.9, 0.94, 1.0) * step(0.9, h) * (0.25 + 0.75 * big) * (1.0 - smoothstep(0.3 * r, 1.4 * r, length(s - at))) * u_stars.w * max(u_globe.x, smoothstep(0.0, 0.15, up.y));
  }
  // The moons, each lit by the sun from where it is.
  for (int i = 0; i < ${MOONS}; i++) {
    if (i >= u_moonCount) break;
    vec3 m = u_moons[i].xyz;
    float r = u_moons[i].w;
    float along = dot(d, m);
    vec3 off = (d - m * along) / r;
    float q = length(off);
    if (q > 1.05 || along < 0.0) continue;
    // (A ball, seen from as near as one likes.)
    vec3 n = normalize((d * (along - r * sqrt(max(0.0, 1.0 - q * q))) - m) / r);
    float facing = dot(n, u_sunway);
    float disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
    float lit = mix(smoothstep(-0.03, 0.06, facing), smoothstep(-0.01, 0.03, facing) * (0.3 + 0.7 * sqrt(max(0.0, facing))), u_globe.x);
    vec3 ground = u_tints[i];
    if (u_globe.x > 0.0) {
      // Its plains and its craters, the same side of it always to the planet.
      vec3 face = carried(u_frame * vec3(n.x, n.y, -n.z), normalize(u_frame * vec3(m.x, m.y, -m.z)), vec3(0.0, 1.0, 0.0)) + float(i) * 9.0;
      float fine = px / r;
      float plains = smoothstep(0.42, 0.6, 0.65 * same3(face * 2.3, 61) + 0.35 * same3(face * 5.7, 62));
      float bumps = 0.0;
      float k = 6.0;
      for (int j = 0; j < 5; j++) {
        bumps += (abs(2.0 * same3(face * k, 63 + j) - 1.0) - 0.5) * (1.0 - smoothstep(0.2, 0.7, fine * k));
        k *= 2.4;
      }
      ground *= mix(1.0, mix(0.72, 1.0, plains) * (1.0 + 0.16 * bumps), u_globe.x);
    }
    // (By day its dark side is the sky's; out in space it hides the stars.)
    float there = disc * mix(lit * u_moonShows, 1.0, u_globe.x);
    body = vec4(mix(body.rgb, ground * mix(1.0, lit, u_globe.x), there), 1.0 - (1.0 - body.a) * (1.0 - there));
  }
  // The sun.
  float off = acos(clamp(dot(d, u_sunway), -1.0, 1.0));
  if (u_sun.a > 0.0) {
    float corona = u_sun.a * 0.85 * mix(exp(-max(0.0, off - 0.028) * 32.0), exp(-max(0.0, off - 0.6 * u_seen.x) * 150.0) + 0.12 * exp(-off * 22.0), u_globe.w);
    float disc = u_sun.a * (1.0 - smoothstep(u_seen.x - px, u_seen.x + px, off));
    // (A moon before it hides it.)
    float free = 1.0 - body.a * u_globe.x;
    body = mix(body, vec4(u_sunCorona, 1.0), corona * free);
    body = mix(body, vec4(u_sun.rgb, 1.0), disc * free);
  }
  c = c * (1.0 - body.a) + body.rgb;
  // The clouds: ahead or behind, one fading into the other at the sides.
  vec4 clouds = mix(textureLod(u_behind, half_(vec3(-up.x, up.y, -up.z)), 0.0), textureLod(u_ahead, half_(up), 0.0), smoothstep(-0.07, 0.07, up.z));
  // (Under the horizon, from high up, there are none: the planet is there.)
  clouds *= u_seen.y * mix(1.0, smoothstep(-0.03, 0.0, d.y), u_globe.x);
  if (u_globe.x < 1.0) c = c * (1.0 - clouds.a) + clouds.rgb;
  if (u_globe.x > 0.0) c = mix(c, globeOver(body.rgb, normalize(way), px) * (1.0 - clouds.a) + clouds.rgb, u_globe.x);
  // (As light: what is bright already hardly changes.)
  c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - glareAt(d) * (1.0 - 0.45 * clouds.a));
  o = vec4(c, 1.0);
}`;

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };

export class Sky360 {
  private gl: WebGL2RenderingContext;
  private made: Made;
  private vao: WebGLVertexArrayObject;
  private tables: { through: WebGLTexture; day: WebGLTexture; of: GlobeNow | null };
  /** The planet's map as a cube (globeMap.ts), once it is worked out: till then one cell, never a sampler left without its kind of texture. */
  private map: { tex: WebGLTexture; water: WebGLTexture; climate: WebGLTexture; of: Planet | null } | null = null;
  private halves: { picture: Picture; decks: DeckRenderer; /** When it was last drawn, ms; goes up each time after a while. */ drawn: number; again: number }[];

  /** The map's heights to the float (the planet terrain is made from them: terrain.ts), where the card can read them so between their cells. */
  private readonly exact: boolean;
  constructor(gl: WebGL2RenderingContext, program: (gl: WebGL2RenderingContext, vs: string, fs: string) => Made) {
    this.gl = gl;
    this.exact = !!gl.getExtension('OES_texture_float_linear');
    this.made = program(gl, VS, FS);
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    const table = (w: number, h: number) => {
      const tex = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, w, h, 0, gl.RGBA, gl.FLOAT, null);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
      return tex;
    };
    this.tables = { through: table(TABLE.sun, TABLE.high), day: table(DAY.wide, 2), of: null };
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

  /** The planet's tables for this moment, on their units. */
  private setTables(globe: GlobeNow) {
    const gl = this.gl;
    const put = (unit: number, tex: WebGLTexture, w: number, h: number, data: Float32Array | null) => {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      if (!data) return;
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RGBA, gl.FLOAT, data);
    };
    const { of } = this.tables;
    put(GLOBE_UNITS[0], this.tables.through, TABLE.sun, TABLE.high, of ? null : airMassTable(globe.air));
    put(GLOBE_UNITS[1], this.tables.day, DAY.wide, 2, of === globe ? null : globe.day);
    this.tables.of = globe;
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The planet's map on its unit, made the first time, filled once the planet is. */
  private bindMap(planet: Planet | null) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + GLOBE_UNITS[2]);
    if (!this.map) {
      this.map = { tex: gl.createTexture()!, water: gl.createTexture()!, climate: gl.createTexture()!, of: null };
      for (const [tex, unit, first] of [
        [this.map.tex, GLOBE_UNITS[2], [500, 10, 1, 0]],
        [this.map.water, WATER_UNITS[0], [DRY, 0, 0, 0]],
        [this.map.climate, CLIMATE_UNIT, [8, 0.14, 0.5, 1]],
      ] as const) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_CUBE_MAP, tex);
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v);
        for (let f = 0; f < 6; f++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, 0, tex === this.map.tex && this.exact ? gl.RGBA32F : gl.RGBA16F, 1, 1, 0, gl.RGBA, gl.FLOAT, new Float32Array(first));
      }
    }
    const fill = (tex: WebGLTexture, unit: number, values: Float32Array) => {
      const size = planet!.map.size;
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_CUBE_MAP, tex);
      for (let f = 0; f < 6; f++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, 0, tex === this.map!.tex && this.exact ? gl.RGBA32F : gl.RGBA16F, size, size, 0, gl.RGBA, gl.FLOAT, values.subarray(f * size * size * 4, (f + 1) * size * size * 4));
    };
    if (planet && this.map.of !== planet) {
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      fill(this.map.tex, GLOBE_UNITS[2], planet.map.cells);
      fill(this.map.water, WATER_UNITS[0], planet.map.wet);
      fill(this.map.climate, CLIMATE_UNIT, planet.map.climate);
      this.map.of = planet;
    }
    gl.activeTexture(gl.TEXTURE0 + GLOBE_UNITS[2]);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.tex);
    gl.activeTexture(gl.TEXTURE0 + WATER_UNITS[0]);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.water);
    gl.activeTexture(gl.TEXTURE0 + CLIMATE_UNIT);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.climate);
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The map's finer levels: each tile the planet's levels hold, on the graphics card in its slot, and the slot in the grid of its level and face. */
  private tiles: { atlas: WebGLTexture; where: WebGLTexture; water: WebGLTexture; shown: (LodTile | null)[] } | null = null;
  private bindTiles(planet: Planet | null) {
    const gl = this.gl;
    const [atlasUnit, whereUnit] = TILE_UNITS;
    if (!this.tiles) {
      const [atlas, where, water] = [gl.createTexture()!, gl.createTexture()!, gl.createTexture()!];
      for (const [tex, unit] of [[atlas, atlasUnit], [water, WATER_UNITS[1]]] as const) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
        gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, tex === atlas && this.exact ? gl.RGBA32F : gl.RGBA16F, TILE_SIDE, TILE_SIDE, SLOTS);
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
      }
      gl.activeTexture(gl.TEXTURE0 + whereUnit);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, where);
      // (Nothing anywhere at first: WebGL's textures start at nought.)
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.R8UI, WHERE_SIDE, WHERE_SIDE, LEVELS * 6);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
      this.tiles = { atlas, where, water, shown: new Array(SLOTS).fill(null) };
    }
    const t = this.tiles;
    gl.activeTexture(gl.TEXTURE0 + WATER_UNITS[1]);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, t.water);
    gl.activeTexture(gl.TEXTURE0 + atlasUnit);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, t.atlas);
    gl.activeTexture(gl.TEXTURE0 + whereUnit);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, t.where);
    if (planet) {
      // (On the unit of the grid of where each is.)
      const mark = (h: LodTile, slot: number) => {
        gl.activeTexture(gl.TEXTURE0 + whereUnit);
        gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, h.key.i, h.key.j, (h.key.level - 1) * 6 + h.key.face, 1, 1, 1, gl.RED_INTEGER, gl.UNSIGNED_BYTE, new Uint8Array([slot]));
      };
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
      planet.lod.slots.forEach((h, slot) => {
        const was = t.shown[slot];
        if (was === h) return;
        if (was) mark(was, 0);
        if (h) {
          gl.activeTexture(gl.TEXTURE0 + atlasUnit);
          gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, slot, TILE_SIDE, TILE_SIDE, 1, gl.RGBA, gl.FLOAT, h.data);
          gl.activeTexture(gl.TEXTURE0 + WATER_UNITS[1]);
          gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, slot, TILE_SIDE, TILE_SIDE, 1, gl.RGBA, gl.FLOAT, h.water ?? NO_WATER);
          mark(h, slot + 1);
        }
        t.shown[slot] = h;
      });
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    }
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The map and its finer levels' tiles bound, for a program in use that reads them alone (terrainGlsl.ts MAKER_FS). */
  setLand({ u }: Made) {
    const gl = this.gl;
    const planet = planetMade();
    this.bindMap(planet);
    this.bindTiles(planet);
    if (u.u_map) gl.uniform1i(u.u_map, GLOBE_UNITS[2]);
    if (u.u_tiles) gl.uniform1i(u.u_tiles, TILE_UNITS[0]);
    if (u.u_where) gl.uniform1i(u.u_where, TILE_UNITS[1]);
    if (u.u_toMap) gl.uniformMatrix3fv(u.u_toMap, false, planet ? planet.turn : [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    if (u.u_land) gl.uniform3f(u.u_land, planet?.sea ?? -320, planet?.ridges ?? 1, (planet?.map.land.lapse ?? 6.5) / 1000);
  }

  /** What GLOBE_GLSL needs, for a program in use: the planet as the eye has it (null: on the ground, none of it shows). */
  /** Whether it draws the land under it from high up: the old ring mesh's (?terrain=old); the planet terrain draws its own (glTerrain.ts). */
  flatLand = true;
  setGlobe({ u }: Made, aloft: Aloft | null) {
    if (!u.u_globe) return;
    const gl = this.gl;
    // (Two samplers are never left on one unit with another kind of texture.)
    if (u.u_through) gl.uniform1i(u.u_through, GLOBE_UNITS[0]);
    if (u.u_day) gl.uniform1i(u.u_day, GLOBE_UNITS[1]);
    if (u.u_frame) gl.uniformMatrix3fv(u.u_frame, false, (aloft ? frameAt(aloft.up) : frameAt([0, 1, 0])).flat());
    const planet = planetMade();
    if (u.u_map) {
      this.bindMap(planet);
      gl.uniform1i(u.u_map, GLOBE_UNITS[2]);
      if (u.u_water) gl.uniform1i(u.u_water, WATER_UNITS[0]);
      if (u.u_climate) gl.uniform1i(u.u_climate, CLIMATE_UNIT);
    }
    if (u.u_tiles) {
      this.bindTiles(planet);
      gl.uniform1i(u.u_tiles, TILE_UNITS[0]);
      if (u.u_where) gl.uniform1i(u.u_where, TILE_UNITS[1]);
      if (u.u_waterTiles) gl.uniform1i(u.u_waterTiles, WATER_UNITS[1]);
      const lod = planet?.lod;
      if (u.u_fade && lod) gl.uniform4fv(u.u_fade, lod.fades);
      if (u.u_mapFocus) gl.uniform3fv(u.u_mapFocus, lod ? lod.focus : [0, 1, 0]);
      if (u.u_levelReach) gl.uniform4fv(u.u_levelReach, lod ? lod.reach : [0, 0, 0, 0]);
      if (u.u_levelSeen) gl.uniform4fv(u.u_levelSeen, lod ? lod.seen : [0, 0, 0, 0]);
    }
    if (u.u_toMap) gl.uniformMatrix3fv(u.u_toMap, false, planet ? planet.turn : [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    if (u.u_land) gl.uniform3f(u.u_land, planet?.sea ?? -320, planet?.ridges ?? 1, (planet?.map.land.lapse ?? 6.5) / 1000);
    if (u.u_flatLand) gl.uniform1f(u.u_flatLand, this.flatLand ? 1 : 0);
    // (The gate's own climate: as a 2D forest's till the planet says, land.ts here.)
    if (u.u_here) gl.uniform4f(u.u_here, ...(planet?.here ?? HERE));
    if (!aloft) return gl.uniform4f(u.u_globe, 0, 0, 0, 0);
    const { globe, high, y, up } = aloft;
    this.setTables(globe);
    // (An eye near the ground is used to the light there, as the 2D sky's is; out in space, to the day side's.)
    const altitude = (Math.asin(Math.min(1, Math.max(-1, up.reduce((s, c, i) => s + c * globe.sun[i]!, 0)))) * 180) / Math.PI;
    const space = smooth(15_000, 300_000, high);
    const used = 1 + (1 - space) * (1.5 * (1 - smooth(-2, 12, altitude)) + 4 * (1 - smooth(-12, -1, altitude)));
    // (The 2D sky is exposed for an eye that looks up at it; from above, for the sunlit ground under its air, many times brighter.)
    gl.uniform4f(u.u_globe, aloft.space, y / RADIUS, globe.exposure * used * FROM_ABOVE ** Math.max(smooth(0, 1500, high), aloft.space), space);
    if (u.u_sunAt) gl.uniform3fv(u.u_sunAt, globe.sun);
    if (u.u_airs) gl.uniform4f(u.u_airs, globe.air.gas, globe.air.dust, globe.air.top, smooth(5000, 16_000, high));
    if (u.u_gasScatters) gl.uniform3fv(u.u_gasScatters, globe.air.gasScatters);
    if (u.u_dustScatters) gl.uniform3fv(u.u_dustScatters, globe.air.dustScatters);
    if (u.u_gasTakes) gl.uniform3fv(u.u_gasTakes, globe.air.gasTakes);
    if (u.u_dustTakes) gl.uniform3fv(u.u_dustTakes, globe.air.dustTakes);
    if (u.u_star) gl.uniform3fv(u.u_star, globe.star);
    if (u.u_cloudy) gl.uniform2f(u.u_cloudy, globe.cover, globe.drift * 0.004);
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
  draw(sky: SkyNow, way: readonly number[], aloft: Aloft | null = null, land: Record<'u_grass' | 'u_leaf' | 'u_rock' | 'u_snow', V3> | null = null) {
    const gl = this.gl;
    const { p, u } = this.made;
    const { look } = sky;
    gl.useProgram(p);
    this.setSky(this.made, sky);
    this.setGlobe(this.made, aloft);
    if (land) for (const [name, value] of Object.entries(land)) gl.uniform3fv(u[name]!, value);
    // (From the ground, as big as the 2D scene has them; as one rises, as big as they are.)
    const real = aloft ? smooth(5000, 200_000, aloft.high) : 0;
    gl.uniform2f(u.u_seen!, 0.029 + (0.0049 - 0.029) * real, aloft ? 1 - smooth(3000, 9000, aloft.high) : 1);
    gl.uniformMatrix3fv(u.u_way!, false, way);
    this.halves.forEach(({ picture }, i) => {
      gl.activeTexture(gl.TEXTURE1 + i);
      gl.bindTexture(gl.TEXTURE_2D, picture.tex);
      gl.uniform1i(i ? u.u_behind! : u.u_ahead!, 1 + i);
    });
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform4f(u.u_sun!, ...(parseColor(look.sun.core).slice(0, 3) as [number, number, number]), aloft || sky.sun[1] > -0.06 ? Math.max(look.sun.opacity, aloft?.space ?? 0) : 0);
    gl.uniform3fv(u.u_sunCorona!, parseColor(look.sun.corona).slice(0, 3));
    const there = aloft && frameAt(aloft.up);
    const moons = !aloft
      ? sky.moons.filter((m) => m.at[1] > -0.1).map((m) => ({ ...m, wide: 0.022 * m.size })).slice(0, MOONS)
      : sky.moons.slice(0, MOONS).map((m, i) => {
          // Where it really is, from where the eye is (its place, from the gate).
          const { at, radius, shown } = aloft.globe.moons[i]!;
          const eye = aloft.up.map((c, k) => c * (RADIUS + aloft.y) - (k === 1 ? RADIUS : 0));
          const to = outOf(there!, at.map((c, k) => c - eye[k]!) as unknown as Way);
          const far = Math.hypot(...to);
          return { ...m, at: [to[0] / far, to[1] / far, -to[2] / far] as V3, wide: Math.min(0.9999, (radius / far) * (shown + (1 - shown) * real)) };
        });
    gl.uniform1i(u.u_moonCount!, moons.length);
    gl.uniform1f(u.u_moonShows!, (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));
    if (moons.length) {
      gl.uniform4fv(u.u_moons!, moons.flatMap((m) => [...m.at, m.wide]));
      gl.uniform3fv(u.u_tints!, moons.flatMap((m) => [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint]));
    }
    // (The pole: in front of the view below the horizon, as far as the latitude.)
    const lat = (Math.abs(sky.latitude) * Math.PI) / 180;
    gl.uniform4f(u.u_stars!, -Math.sin(lat), Math.cos(lat), sky.turned, Math.max(look.stars, aloft ? smooth(25_000, 90_000, aloft.high) : 0));
    if (u.u_facing) gl.uniform1f(u.u_facing, sky.facing ?? 0);
    gl.depthFunc(gl.LEQUAL);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }
}
