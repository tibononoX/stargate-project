// The rising camera's trial, drawn (CameraTrial.tsx): the land, what stands on it, our gate, the DHD and the character under one camera, with one
// depth and one sun's shadows, in flat tones as the game's 3D things. The far land (far.ts) and the whole sky (glSky360.ts)
// round them. Rough: a trial.
import { GLYPHS } from '@stargate/shared';
import { MODEL_GLSL, SKIN_GLSL, drawModel } from '../../lib/character/glPerson.ts';
import type { Model } from '../../lib/character/rig/model.ts';
import { dhdKeys } from '../../lib/dhd/layout.ts';
import { DHD_CORNER, PART as DHD, dhdMesh } from '../../lib/dhd/mesh.ts';
import { toWorld } from '../../lib/dhd/place.ts';
import { gateMeshes } from '../../lib/gate3d/glGate3d.ts';
import { CHEVRONS, RADIUS, RAISED } from '../../lib/gate3d/layout.ts';
import { CORNER, PART, type Mesh } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, textureNow } from '../../lib/gate3d/texture.ts';
import { centreOf } from '../../lib/gateShine.ts';
import { backMesh, sideMesh } from '../models/gateBack.ts';
import { FarLand, farTriangles, tilesRound, treesOf } from './far.ts';
import { SKY_GLSL, Sky360, type SkyNow } from './glSky360.ts';
import { PIECE, THING, groundOfPiece, heightAt, pieceAt, type Piece } from './land.ts';
import type { LandLight } from './light.ts';
import { heldTo } from './pieces.ts';
import { KINDS, TALL, farMesh, thingMesh, type Kind } from './things.ts';
import { GRASS_VS, TURF_GLSL, Turf } from './turf.ts';

type V3 = readonly [number, number, number];
export type Colors = { grass: V3; soil: V3; leaf: V3; leaf2: V3; rock: V3; tuft: V3; moss: V3; bark: V3; floor: V3 };
export type TrialView = {
  width: number;
  height: number;
  dpr: number;
  eye: { x: number; y: number; z: number; pitch: number; yaw: number; level: number };
  focal: number;
  /** Whom it follows; the model, its joints (their x `aside`, their z `from` further on). */
  who: { x: number; y: number; z: number };
  /** Where the land is made round: whoever walks, or the free camera. */
  round: { x: number; y: number; z: number };
  up: number;
  map: number;
  /** The eye so close to things that they need a finer depth; through his eyes: he isn't drawn, only his shadow. */
  close: boolean;
  eyes: boolean;
  model: Model | null;
  skin: Float32Array | null;
  from: number;
  aside: number;
  light: LandLight;
  /** The clouds' share of the sky, and their wind's way, m/s; the wind at the ground: its way, how hard (0 to 1). */
  clouds: { cover: number; wind: readonly [number, number] };
  wind: readonly [x: number, z: number, hard: number];
  sky: SkyNow;
  now: number;
  colors: Colors;
};
export const DHD_AT = { x: -4.1, y: heightAt(-4.1, 4.6), z: 4.6, turn: 0.35 };

const SHADOWS = 4096;
const FAR_SHADOWS = 2048;
/** How far the second, coarser shadows go, m. */
const FAR_REACH = 170;
const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;
uniform mat4 u_sunsee;
uniform mat4 u_sunsee2;`;
const VS = `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
// A thing: where, how big; its turn, how light.
layout(location = 3) in vec4 a_place;
layout(location = 4) in vec2 a_how;
uniform int u_kind;
uniform vec3 u_tints[6];
// Small things are gone this far off, m (0: never).
uniform float u_small;
// Where the eye is, and whom it follows.
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
out vec4 v_paint;
out vec2 v_look;
flat out int v_kind;
void main() {
  vec3 at = a_at;
  vec3 n = a_out;
  vec3 c = a_color;
  v_thin = 0.0;
  v_paint = vec4(0.0);
  v_look = vec2(0.0);
  if (u_kind == 5) {
    // A far tree: none where the near ones stand.
    float off = length(a_place.xz - u_whoAt.xz);
    vec2 t = vec2(cos(a_how.x), sin(a_how.x));
    at = vec3(at.x * t.x - at.z * t.y, at.y, at.x * t.y + at.z * t.x) * a_place.w * smoothstep(225.0, 262.0, off) + a_place.xyz;
    n = vec3(n.x * t.x - n.z * t.y, n.y, n.x * t.y + n.z * t.x);
    c = u_tints[a_how.y > 0.98 ? 0 : 1] * a_how.y;
  }
  if (u_kind == 1) {
    vec2 t = vec2(cos(a_how.x), sin(a_how.x));
    float big = u_small > 0.0 ? 1.0 - smoothstep(u_small * 0.75, u_small, length(a_place.xyz - u_eyeAt)) : 1.0;
    at = vec3(at.x * t.x - at.z * t.y, at.y, at.x * t.y + at.z * t.x) * a_place.w * big + a_place.xyz;
    n = vec3(n.x * t.x - n.z * t.y, n.y, n.x * t.y + n.z * t.x);
    if (c.x < 0.0) {
      v_thin = c.x > -2.5 || abs(c.x + 4.0) < 0.5 ? 0.6 : 0.0;
      c = u_tints[int(-c.x - 0.5)] * c.y * a_how.y;
    }
  }
  v_at = at;
  v_out = n;
  v_color = c;
  v_kind = u_kind;
  // (The planet's curve.)
  vec2 away = at.xz - u_eyeAt.xz;
  vec3 seen = at - vec3(0.0, u_kind == 4 ? dot(away, away) / 12742000.0 : 0.0, 0.0);
  gl_Position = u_see * vec4(seen, 1.0);
}`;
const PERSON = `${HEAD}
${MODEL_GLSL}
${SKIN_GLSL}
uniform vec2 u_from;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
out vec4 v_paint;
out vec2 v_look;
flat out int v_kind;
void main() {
  v_thin = 0.0;
  v_at = skinned(vec4(a_at, 1.0)) - vec3(u_from.x, 0.0, u_from.y);
  v_out = skinned(vec4(a_out, 0.0));
  v_color = a_color;
  v_paint = a_paint;
  v_look = a_look;
  v_kind = 2;
  gl_Position = u_see * vec4(v_at, 1.0);
}`;
const FS = `${HEAD}
precision highp sampler2DShadow;
in vec3 v_at;
in vec3 v_out;
in vec3 v_color;
in float v_thin;
in vec4 v_paint;
in vec2 v_look;
flat in int v_kind;
uniform sampler2DShadow u_shadow;
uniform sampler2DShadow u_shadow2;
uniform vec3 u_direct;
uniform vec3 u_ambient;
uniform vec3 u_sun;
uniform vec4 u_wash;
// The clouds' shadows: how much of the sky they cover, how far the wind has taken them, m.
uniform vec3 u_clouds;
uniform vec3 u_floor;
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
uniform vec3 u_grass;
uniform vec3 u_soil;
uniform vec3 u_eye;
out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${SKY_GLSL}
${TURF_GLSL}
float tone(float v, float w) { float e = max(fwidth(v), w); return smoothstep(-e, e, v); }
// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie.
vec3 farLand(vec3 n, float off) {
  vec2 p = v_at.xz;
  float px = max(length(fwidth(p)), 0.01);
  float near = 1.0 - smoothstep(1500.0, 2600.0, off);
  // (A wood's edge is ragged, tree by tree.)
  float close = same(p / 38.0, 5) * 0.75 + same(p / 15.0, 6) * 0.25 + 0.2 * (same(p / 5.0, 7) - 0.5) * (1.0 - smoothstep(2.0, 8.0, px));
  float broad = noise(p / 420.0) * 0.6 + noise(p / 150.0 + 9.0) * 0.4;
  float woods = max(near * tone(close - 0.4, 0.02), (1.0 - near) * tone(broad - 0.4, 0.02));
  // (Their tops: lumps, lost as they get too small to see.)
  float tops = noise(p / 11.0) * 0.6 + noise(p / 5.0 + 4.0) * 0.4;
  float groves = noise(p / 60.0 + 2.0);
  vec3 wood = u_leaf * (0.84 + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px)) + 0.14 * mix(0.5, tone(groves - 0.5, 0.03), 1.0 - smoothstep(12.0, 50.0, px)));
  vec3 c = mix(mix(u_grass * vec3(0.8, 0.9, 0.78), grassAt(u_grass, noise(p / 47.0)), 0.5), wood, woods);
  float rough = 260.0 * (noise(p / 900.0) - 0.5) + 120.0 * (noise(p / 230.0 + 5.0) - 0.5);
  float bare = max(tone(v_at.y + rough - 760.0, 12.0), tone(0.74 - n.y + 0.00012 * (v_at.y - 300.0), 0.01));
  vec3 stone = u_rock * (0.9 + 0.16 * tone(noise(vec2(p.x + p.y, v_at.y * 2.4) / 190.0) - 0.5, 0.03));
  c = mix(c, stone, bare);
  return mix(c, u_snow, tone(v_at.y + 0.7 * rough - 1180.0 - 900.0 * max(0.0, 0.78 - n.y), 14.0));
}
// Small flat shapes strewn about, one in each square of a grid turned its own way: how much of one is here, its chance, which half of it.
vec3 strewn(vec2 p, float size, float narrow, int n, float px) {
  float t = float(n);
  p = vec2(p.x * cos(t) - p.y * sin(t), p.x * sin(t) + p.y * cos(t)) / size;
  ivec2 i = ivec2(floor(p));
  vec3 r = vec3(one(i, n), one(i, n + 50), one(i, n + 90));
  vec2 q = fract(p) - 0.5 - 0.34 * (r.xy - 0.5);
  float a = r.z * 6.283;
  q = vec2(q.x * cos(a) + q.y * sin(a), q.y * cos(a) - q.x * sin(a));
  float w = narrow * (1.0 - pow(abs(q.x) / (0.2 + 0.12 * r.x), 1.6));
  float e = px / size;
  return vec3(smoothstep(-e, e, w - abs(q.y)) * (1.0 - smoothstep(narrow * 0.7, narrow * 2.4, e)), r.x * 0.5 + r.y * 0.5, step(0.0, q.y));
}
vec3 nearGround(vec2 p, float steep, float px, out float wood) {
  vec4 turf = turfAt(p);
  wood = turf.y;
  vec3 grass = grassAt(u_grass, turf.w);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  vec3 earth = u_soil * (0.9 + 0.2 * same(p / 4.3, 37));
  vec3 under = mix(earth, u_floor * (0.9 + 0.2 * same(p / 5.1, 38)), smoothstep(0.15, 0.6, wood));
  float grown = turf.x * (1.0 - smoothstep(0.1, 0.3, steep));
  vec3 a = strewn(p, 0.25, 0.1, 61, px);
  vec3 b = strewn(p, 0.16, 0.11, 62, px);
  vec3 d = strewn(p + 3.1, 0.1, 0.13, 63, px);
  vec3 c = mix(under, grass * 0.86, smoothstep(0.3, 0.55, grown + 0.35 * (same(p / 0.31, 39) - 0.5)));
  // (Where one becomes the other, leaf by leaf and blade by blade: never an outline.)
  for (int i = 0; i < 3; i++) {
    vec3 s = i == 0 ? a : i == 1 ? b : d;
    float chance = fract(s.y * 9.7);
    vec3 blade = grass * (0.74 + 0.36 * s.y + 0.07 * s.z);
    vec3 litter = mix(u_floor * (0.72 + 0.75 * s.y), vec3(0.56, 0.38, 0.17), step(0.86, chance) * 0.7) * (0.92 + 0.12 * s.z);
    vec3 grit = mix(u_soil * (0.78 + 0.5 * s.y), u_rock * 0.9, step(0.8, chance));
    c = mix(c, chance < grown * 1.15 ? blade : wood > 0.3 * chance + 0.12 ? litter : grit, s.x * step(0.25, s.y));
  }
  return c;
}
float shadowAt(sampler2DShadow map, vec3 q, float texel, float bias) {
  float sum = 0.0;
  for (int i = 0; i < 4; i++) sum += 0.25 * textureLod(map, vec3(q.xy + (vec2(float(i & 1), float(i >> 1)) - 0.5) * texel, q.z - bias), 0.0);
  return sum;
}
// Our gate and the DHD, as the game lights them (lib/gate3d/look.ts): in the sun by how they face it; in the shade by the open sky, which still shows every relief.
vec3 stone(vec3 c, vec3 n, vec3 all, float open_) {
  vec3 to = normalize(vec3(u_eye.x - v_at.x, 0.0, u_eye.z - v_at.z));
  vec3 sky = normalize(to * 0.6 + vec3(-0.2 * to.z, 0.8, 0.2 * to.x));
  float shade = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  float sun = clamp(1.0 + 1.0 * (dot(n, u_sun) - 0.62), 0.55, 1.4);
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(all, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 shaded = all * mix(vec3(1.0), vec3(0.77, 0.79, 0.84), strong) * shade;
  // (Grazed by the sun it has the sky's light still: never darker than in the shade.)
  return c * mix(shaded, max(shaded, all * 1.08 * sun), strong * open_ * tone(dot(n, u_sun) - 0.04, 0.02));
}
// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
vec3 person(vec3 n, vec3 eye, vec3 all, float open_) {
  vec3 own = mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002));
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(all, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 from = normalize(mix(vec3(0.0, 1.0, 0.0) + 0.25 * vec3(eye.x, 0.0, eye.z), u_sun * 1.6, strong));
  float dark = v_look.x;
  float facing = dot(n, from);
  float seen_ = facing - 0.7 * dark;
  float lit = (0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002)) * mix(1.0, open_, strong);
  float high = tone(seen_ - 0.8, 0.002) * lit;
  float deep = tone(dark - 0.62 - 0.2 * facing, 0.002);
  float gloss = v_look.y;
  float low = 0.76 - 0.14 * strong;
  vec3 dim = all * vec3(low, low + 0.015, low + 0.06);
  vec3 shade = dim * (abs(gloss - 0.15) < 0.05 ? vec3(1.14, 0.98, 0.9) : vec3(1.0));
  vec3 light = mix(shade * (1.0 - 0.3 * deep), all * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  float rim = 1.0 - dot(n, eye);
  light += (all - dim) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * (1.0 - deep);
  float glint = tone(dot(n, normalize(from + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all * glint * 0.6;
}
void main() {
  vec3 n = normalize(v_out);
  vec3 c = v_color;
  float off = length(u_eye - v_at);
  float px = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  vec3 way = normalize(v_at - u_eye);
  float facing = dot(n, u_sun);
  // Level ground has the light as it is; what is turned to a low sun more of it.
  float level = max(u_sun.y, 0.3);
  float lit = v_kind == 0 || v_kind == 6 ? min(1.7, max(0.0, facing) / level) : v_kind == 4 ? (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45)) : (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
  float sky = v_kind == 1 || v_kind == 5 ? 0.92 + 0.14 * n.y : 1.0;
  if (v_kind == 0) {
    float wood = 0.0;
    if (off < 235.0) c = nearGround(v_at.xz, 1.0 - n.y, px, wood);
    c = mix(c, farLand(n, off), smoothstep(130.0, 235.0, off));
    sky *= 1.0 - 0.28 * wood;
  } else if (v_kind == 4) c = farLand(n, off);
  else if (v_kind == 6) sky = 0.84 + 0.2 * v_thin;
  // What stands in the way of the light: finely near, coarsely further off; the clouds.
  float open_ = 1.0;
  vec3 q = (u_sunsee * vec4(v_at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  vec3 q2 = (u_sunsee2 * vec4(v_at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
  float in1 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  float in2 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
  if (in2 > 0.0 && in1 < 1.0) open_ = mix(1.0, shadowAt(u_shadow2, q2, 1.0 / ${FAR_SHADOWS}.0, 0.0012), in2);
  if (in1 > 0.0) open_ = mix(open_, shadowAt(u_shadow, q, 1.0 / ${SHADOWS}.0, 0.00012), in1);
  if (u_clouds.x > 0.02) {
    vec2 up = v_at.xz + u_sun.xz / max(u_sun.y, 0.15) * max(0.0, 900.0 - v_at.y) - u_clouds.yz;
    float cloud = same(up / 520.0, 71) * 0.65 + same(up / 190.0, 72) * 0.35;
    open_ *= 1.0 - 0.72 * smoothstep(-0.07, 0.07, cloud - 0.78 + 0.5 * u_clouds.x);
  }
  vec3 light = u_ambient * sky + u_direct * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  float through = max(dot(way, u_sun), 0.0);
  light += u_direct * open_ * v_thin * 0.75 * through * through * through * vec3(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  light += u_direct * u_grass * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  if (v_kind == 2) c = person(n, -way, u_ambient + u_direct, open_);
  else if (v_kind == 3) c = stone(c, n, u_ambient + u_direct, open_);
  else c *= light;
  c = mix(c, u_wash.rgb, u_wash.a * (v_kind == 0 || v_kind == 6 ? 0.45 : v_kind == 4 || v_kind == 5 ? 1.0 : 0.6));
  // The air between: it fades into the sky behind it; mist low in the valleys.
  vec3 behind = skyAlong(normalize(vec3(way.x, max(0.015, way.y * 0.5), -way.z)));
  float low = exp(-max(0.0, v_at.y + 110.0) / 120.0);
  float air = 1.0 - exp(-off / 15000.0 - max(0.0, off - 220.0) * low / 4200.0);
  c = mix(c, behind * vec3(0.97, 0.99, 1.0), air * 0.96);
  // (Towards the sun, the air before all that is there shines too.)
  o = vec4(1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - glareAt(vec3(way.x, way.y, -way.z)) * (0.35 + 0.65 * (1.0 - exp(-off / 260.0)))), 1.0);
}`;
const FS_DEPTH = `#version 300 es
precision lowp float;
void main() {}`;

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
function program(gl: WebGL2RenderingContext, vs: string, fs: string): Made {
  const p = gl.createProgram()!;
  for (const [type, source] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, source);
    gl.compileShader(s);
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`camera trial: ${gl.getProgramInfoLog(p)} ${gl.getAttachedShaders(p)!.map((s) => gl.getShaderInfoLog(s)).join()}`);
  const names = Array.from({ length: gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS) as number }, (_, i) => gl.getActiveUniform(p, i)!.name.replace('[0]', ''));
  return { p, u: Object.fromEntries(names.map((n) => [n, gl.getUniformLocation(p, n)!])) };
}

/** A far tree: two cones, no more. */
function farTree(): Float32Array {
  const out: number[] = [];
  for (const [y0, y1, r] of [[0.08, 0.72, 0.22], [0.42, 1, 0.15]] as const)
    for (let i = 0; i < 6; i++) {
      const [a, b] = [(i / 6) * 2 * Math.PI, ((i + 1) / 6) * 2 * Math.PI];
      const n = [Math.cos((a + b) / 2) * 0.94, 0.34, Math.sin((a + b) / 2) * 0.94];
      for (const p of [[Math.cos(a) * r, y0, Math.sin(a) * r], [Math.cos(b) * r, y0, Math.sin(b) * r], [0, y1, 0]]) out.push(...p, ...n, 0, 0, 0);
    }
  return new Float32Array(out);
}

/** Drawn in full this near, m (to a piece's middle). */
const NEAR = 80;
/** Small things are gone this far off, m. */
const SMALL = 50;

type Shadow = { tex: WebGLTexture; fbo: WebGLFramebuffer };
type Solid = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
type Things = Solid & { places: WebGLBuffer; corners: number };

const DHD_COLORS: Record<number, V3> = { [DHD.key]: [0.27, 0.25, 0.225], [DHD.bevel]: [0.4, 0.36, 0.32], [DHD.dome]: [0.36, 0.07, 0.05], [DHD.rim]: [0.3, 0.28, 0.26] };
/** Our gate and the DHD where they stand: place, way out, colour. */
function built(): Float32Array {
  const out: number[] = [];
  const { palette } = textureNow();
  const middle = centreOf('buried', RAISED);
  const lay = (mesh: Mesh, turn: number, flip: 1 | -1) => {
    const [c, s] = [Math.cos(turn), Math.sin(turn)];
    for (const t of mesh.triangles) {
      const v = mesh.corners.subarray(t * CORNER, t * CORNER + CORNER);
      if (v[7]! % 10 >= PART.blade) continue;
      const stone = 3 * (v[6]! + (flip < 0 && v[6]! < STONE_NAMES.length ? STONE_NAMES.length : 0));
      out.push((v[0]! * c + v[1]! * s) * RADIUS, (v[1]! * c - v[0]! * s) * RADIUS + middle, v[2]! * RADIUS * flip);
      out.push(v[3]! * c + v[4]! * s, v[4]! * c - v[3]! * s, v[5]! * flip, palette[stone]!, palette[stone + 1]!, palette[stone + 2]!);
    }
  };
  const { sector, ring } = gateMeshes();
  const [side, back] = [sideMesh(), backMesh()];
  for (let i = 0; i < CHEVRONS; i++) {
    const turn = (i * 2 * Math.PI) / CHEVRONS;
    lay(sector, turn, 1);
    lay(side, turn, 1);
    lay(back, turn, -1);
  }
  lay(ring, 0, 1);
  const dhd = dhdMesh(dhdKeys(GLYPHS.filter((g) => !g.exclusive)));
  const foot = toWorld(DHD_AT, [0, 0, 0]);
  for (const t of dhd.triangles.subarray(0, dhd.solid)) {
    const v = dhd.corners.subarray(t * DHD_CORNER, t * DHD_CORNER + DHD_CORNER);
    const way = toWorld(DHD_AT, [v[3]!, v[4]!, v[5]!]);
    out.push(...toWorld(DHD_AT, [v[0]!, v[1]!, v[2]!]), way[0] - foot[0], way[1] - foot[1], way[2] - foot[2], ...(DHD_COLORS[Math.round(v[6]!)] ?? [0.2, 0.185, 0.17]).map((c) => c * 1.08));
  }
  return new Float32Array(out);
}

/** Two matrices as one, by columns: `b` first. */
const times = (a: readonly number[], b: readonly number[]) => Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((t, k) => t + a[k * 4 + (i % 4)]! * b[(i >> 2) * 4 + k]!, 0));

export class TrialRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private main: readonly [Made, Made];
  private depth: readonly [Made, Made];
  private built: Solid;
  private pieces = new Map<string, { piece: Piece; ground: Solid }>();
  /** What stands near, in full; further off, roughly; all of it roughly, for the far shadows. */
  private things = {} as Record<Kind, Things>;
  private rough = {} as Partial<Record<Kind, { far: Things; all: Things }>>;
  private close = '';
  /** New land whose things aren't handed over yet, and when some last were, ms. */
  private fresh = { some: false, at: -1e9 };
  private turf: Turf;
  private grass: Made;
  private shadow: Shadow;
  private shadow2: Shadow & { at: readonly number[]; see: number[] };
  private begun = false;
  private sky: Sky360;
  private far: { land: FarLand | null; solid: Solid; at: { x: number; z: number } | null };
  private tiles = new Map<string, Float32Array>();
  private farTrees: Solid & { places: WebGLBuffer; corners: number };

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const gl = canvas.getContext('webgl2', { antialias: true, alpha: true, premultipliedAlpha: true });
    if (!gl) throw new Error('This browser has no WebGL2.');
    this.gl = gl;
    this.main = [program(gl, VS, FS), program(gl, PERSON, FS)];
    this.depth = [program(gl, VS, FS_DEPTH), program(gl, PERSON, FS_DEPTH)];
    this.built = this.solid(built(), 9);
    for (const kind of KINDS) this.things[kind] = this.instanced(thingMesh(kind));
    for (const kind of TALL) this.rough[kind] = { far: this.instanced(farMesh(kind)), all: this.instanced(farMesh(kind)) };
    this.grass = program(gl, `${HEAD}${GRASS_VS}`, FS);
    this.turf = new Turf(gl);
    this.farTrees = this.instanced(farTree());
    this.far = { land: null, solid: this.solid(new Float32Array(6), 6, farTriangles()), at: null };
    this.sky = new Sky360(gl, program);
    this.shadow = this.shadowMap(SHADOWS);
    this.shadow2 = { ...this.shadowMap(FAR_SHADOWS), at: [], see: [] };
  }

  private shadowMap(size: number): Shadow {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, size, size);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE], [gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { tex, fbo };
  }

  private instanced(mesh: Float32Array) {
    const gl = this.gl;
    const s = this.solid(mesh, 9);
    const places = gl.createBuffer()!;
    gl.bindVertexArray(s.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, places);
    for (const [at, n, from] of [[3, 4, 0], [4, 2, 4]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, THING * 4, from * 4);
      gl.vertexAttribDivisor(at, 1);
    }
    gl.bindVertexArray(null);
    return { ...s, places, corners: s.count, count: 0 };
  }

  private fill(t: { places: WebGLBuffer; count: number }, lists: readonly Float32Array[]) {
    const gl = this.gl;
    const all = new Float32Array(lists.reduce((n, l) => n + l.length, 0));
    let at = 0;
    for (const l of lists) {
      all.set(l, at);
      at += l.length;
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, t.places);
    gl.bufferData(gl.ARRAY_BUFFER, all, gl.DYNAMIC_DRAW);
    t.count = all.length / THING;
  }

  /** The far land made again round whoever walks once they have gone far enough, a few rings a beat; its trees, a tile a beat. */
  private prepareFar(who: { x: number; z: number }) {
    const gl = this.gl;
    const f = this.far;
    const gone = f.at ? Math.hypot(f.at.x - who.x, f.at.z - who.z) : Infinity;
    if (!f.land && gone > 45) f.land = new FarLand(who.x, who.z);
    if (f.land?.step(!f.at || gone > 6000 ? 999 : gone > 150 ? 14 : 4)) {
      gl.bindBuffer(gl.ARRAY_BUFFER, f.solid.buffers[0]!);
      gl.bufferData(gl.ARRAY_BUFFER, f.land.corners, gl.DYNAMIC_DRAW);
      f.at = { x: f.land.x0, z: f.land.z0 };
      f.land = null;
    }
    const wanted = tilesRound(who.x, who.z);
    const missing = wanted.filter((w) => !this.tiles.has(w.join()));
    if (missing.length === 0) return;
    for (const [tx, tz] of this.tiles.size ? missing.slice(0, gone > 150 ? 5 : 1) : missing) this.tiles.set(`${tx},${tz}`, treesOf(tx, tz));
    if (this.tiles.size > wanted.length + 40) {
      const keep = new Set(wanted.map((w) => w.join()));
      for (const key of this.tiles.keys()) if (!keep.has(key)) this.tiles.delete(key);
    }
    this.fill(this.farTrees, [...this.tiles.values()]);
  }

  private solid(data: Float32Array, size: 6 | 9, triangles?: Uint16Array | Uint32Array): Solid {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffers = [gl.createBuffer()!];
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let i = 0; i < size / 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, size * 4, i * 12);
    }
    if (triangles) {
      buffers.push(gl.createBuffer()!);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    }
    gl.bindVertexArray(null);
    return { vao, buffers, count: triangles?.length ?? data.length / size };
  }

  /** The land round whoever walks made ahead of them, a piece or two a beat, the nearest first; what is far behind let go. */
  private prepare(v: TrialView) {
    const gl = this.gl;
    const wanted = heldTo(v.round);
    let changed = false;
    const until = performance.now() + 3;
    for (const [px, pz] of wanted) {
      const key = `${px},${pz}`;
      if (this.pieces.has(key)) continue;
      if (this.begun && performance.now() > until) break;
      const piece = pieceAt(px, pz);
      const { corners, triangles } = groundOfPiece(piece);
      this.pieces.set(key, { piece, ground: this.solid(corners, 6, triangles) });
      changed = true;
    }
    this.begun = true;
    if (this.pieces.size > wanted.length + 60) {
      const keep = new Set(wanted.map((w) => w.join()));
      for (const [key, { ground }] of this.pieces) {
        if (keep.has(key)) continue;
        gl.deleteVertexArray(ground.vao);
        ground.buffers.forEach((b) => gl.deleteBuffer(b));
        this.pieces.delete(key);
      }
      changed = true;
    }
    const isNear = (p: Piece) => Math.hypot(p.x + PIECE / 2 - v.round.x, p.z + PIECE / 2 - v.round.z) < NEAR;
    const all = [...this.pieces.values()].map((p) => p.piece);
    const near = all.filter(isNear);
    const close = near.map((p) => `${p.x},${p.z}`).join();
    // (Far off, a few pieces' things at a time: handing them all over at each new one held the picture up.)
    this.fresh.some ||= changed;
    if (close === this.close && (!this.fresh.some || v.now - this.fresh.at < 600)) return;
    this.fresh = { some: false, at: v.now };
    this.close = close;
    this.shadow2.at = [];
    for (const kind of KINDS) this.fill(this.things[kind], near.map((p) => p.things[kind]));
    for (const kind of TALL) {
      this.fill(this.rough[kind]!.far, all.filter((p) => !isNear(p)).map((p) => p.things[kind]));
      this.fill(this.rough[kind]!.all, all.filter((p) => Math.hypot(p.x - v.round.x, p.z - v.round.z) < FAR_REACH + 60).map((p) => p.things[kind]));
    }
  }

  /** The trunks and rocks near a place, to bump into: where, how wide. */
  near(x: number, z: number): { x: number; z: number; r: number }[] {
    const out: { x: number; z: number; r: number }[] = [];
    for (const { piece } of this.pieces.values()) {
      if (Math.abs(piece.x + PIECE / 2 - x) > PIECE / 2 + 3 || Math.abs(piece.z + PIECE / 2 - z) > PIECE / 2 + 3) continue;
      for (const kind of ['fir', 'fir2', 'tree', 'tree2', 'rock', 'rock2', 'stump'] as const) {
        const l = piece.things[kind];
        for (let i = 0; i < l.length; i += THING)
          if (Math.hypot(l[i]! - x, l[i + 2]! - z) < 3 && (!kind.startsWith('rock') || l[i + 3]! > 0.5)) out.push({ x: l[i]!, z: l[i + 2]!, r: (kind === 'rock' ? 0.5 : kind === 'rock2' ? 0.36 : kind === 'stump' ? 0.4 : 0.032) * l[i + 3]! });
      }
    }
    return out;
  }

  private tints(u: Made['u'], { leaf, leaf2, rock, tuft, moss, bark }: Colors) {
    if (u.u_tints) this.gl.uniform3fv(u.u_tints, [...leaf, ...leaf2, ...rock, ...tuft, ...moss, ...bark]);
  }
  private many(t: Things | undefined) {
    if (!t?.count) return;
    this.gl.bindVertexArray(t.vao);
    this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, t.corners, t.count);
  }

  private all([still, person]: readonly [Made, Made], see: number[], v: TrialView, ground: boolean, near = false) {
    const gl = this.gl;
    if (ground) {
      gl.useProgram(this.grass.p);
      gl.uniformMatrix4fv(this.grass.u.u_see!, false, see);
      this.turf.draw(near ? 42 : undefined);
    }
    gl.useProgram(still.p);
    gl.uniformMatrix4fv(still.u.u_see!, false, see);
    this.tints(still.u, v.colors);
    if (still.u.u_eyeAt) gl.uniform3f(still.u.u_eyeAt, v.eye.x, v.eye.y, v.eye.z);
    gl.uniform1i(still.u.u_kind!, 1);
    for (const kind of KINDS) {
      const small = !TALL.includes(kind) && kind !== 'log' && kind !== 'stump';
      if (small && !ground && kind !== 'fern') continue;
      gl.uniform1f(still.u.u_small!, small ? SMALL : 0);
      this.many(this.things[kind]);
    }
    gl.uniform1f(still.u.u_small!, 0);
    if (ground && !near) for (const kind of TALL) this.many(this.rough[kind]!.far);
    gl.uniform1i(still.u.u_kind!, 3);
    gl.bindVertexArray(this.built.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.built.count);
    if (ground) {
      gl.uniform1i(still.u.u_kind!, 0);
      for (const { ground: g } of this.pieces.values()) {
        gl.bindVertexArray(g.vao);
        gl.drawElements(gl.TRIANGLES, g.count, gl.UNSIGNED_SHORT, 0);
      }
    }
    if (ground && !near) {
      gl.uniform1i(still.u.u_kind!, 5);
      gl.bindVertexArray(this.farTrees.vao);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, this.farTrees.corners, this.farTrees.count);
      gl.uniform1i(still.u.u_kind!, 4);
      gl.bindVertexArray(this.far.solid.vao);
      gl.drawElements(gl.TRIANGLES, this.far.solid.count, gl.UNSIGNED_INT, 0);
    }
    if (v.model && v.skin && !(ground && v.eyes)) {
      gl.useProgram(person.p);
      gl.uniformMatrix4fv(person.u.u_see!, false, see);
      gl.uniform2f(person.u.u_from!, v.aside, v.from);
      gl.uniform4fv(person.u.u_bones!, v.skin);
      drawModel(gl, v.model);
    }
    gl.bindVertexArray(null);
  }

  draw(v: TrialView) {
    const gl = this.gl;
    const [w, h] = [Math.round(v.width * v.dpr), Math.round(v.height * v.dpr)];
    if (this.canvas.width !== w || this.canvas.height !== h) Object.assign(this.canvas, { width: w, height: h });
    this.prepare(v);
    this.prepareFar(v.round);
    this.sky.prepare(v.sky, v.now);
    gl.disable(gl.BLEND);
    // The sun's: what is round whoever walks, in steps of a texel so that its edges hold still.
    const reach = 30 + (v.up > 0.5 ? 60 * v.up : 0) + 190 * v.map;
    const back = v.light.from;
    const shines = Math.max(...v.light.direct) > 0.004;
    const flat = Math.hypot(back[0]!, back[2]!);
    const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
    const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
    const ahead = 14 * Math.max(0, 1 - v.up);
    const at = [v.round.x - ahead * Math.sin(v.eye.yaw), v.round.y, v.round.z - ahead * Math.cos(v.eye.yaw)];
    const along = (a: readonly number[]) => a[0]! * at[0]! + a[1]! * at[1]! + a[2]! * at[2]!;
    const seenBy = (reach: number, texels: number, deep: number) => {
      const texel = (2 * reach) / texels;
      const held = (a: readonly number[]) => Math.round(along(a) / texel) * texel;
      return [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / deep, 0]), -held(right) / reach, -held(top) / reach, along(back) / deep, 1];
    };
    const sunsee = seenBy(reach, SHADOWS, 150);
    const far = Math.max(FAR_REACH, reach * 1.5);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadow.fbo);
    gl.viewport(0, 0, SHADOWS, SHADOWS);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1.2, 2);
    if (shines) this.all(this.depth, sunsee, v, false);
    // (The far ones only once one has gone some way, or the sun has.)
    const s2 = this.shadow2;
    if (s2.at.length === 0 || Math.hypot(...at.map((c, i) => c - s2.at[i]!)) > 9 || back.some((c, i) => c !== s2.at[3 + i]) || far !== s2.at[6]) {
      s2.at = [...at, ...back, far];
      s2.see = seenBy(far, FAR_SHADOWS, 420);
      gl.bindFramebuffer(gl.FRAMEBUFFER, s2.fbo);
      gl.viewport(0, 0, FAR_SHADOWS, FAR_SHADOWS);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      const { p: prog, u } = this.depth[0];
      gl.useProgram(prog);
      gl.uniformMatrix4fv(u.u_see!, false, s2.see);
      gl.uniform1i(u.u_kind!, 1);
      gl.uniform1f(u.u_small!, 0);
      if (shines) for (const kind of TALL) this.many(this.rough[kind]!.all);
    }
    gl.disable(gl.POLYGON_OFFSET_FILL);
    // The eye: level or looking down, turned.
    const { eye } = v;
    const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
    const shape = (near: number, far: number) => [(2 * v.focal) / v.width, 0, 0, 0, 0, (2 * v.focal) / v.height, 0, 0, 0, -(1 - 2 * eye.level), -(far + near) / (far - near), -1, 0, 0, (-2 * far * near) / (far - near), 0];
    const [sa, ca] = [Math.sin(eye.yaw), Math.cos(eye.yaw)];
    const axes = [[ca, 0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]];
    const turn = [...[0, 1, 2].flatMap((i) => [...axes.map((a) => a[i]!), 0]), ...axes.map((a) => -(a[0]! * eye.x + a[1]! * eye.y + a[2]! * eye.z)), 1];
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    this.turf.prepare(eye, { x: -sa, z: -ca });
    const gone = (v.now / 1000) % 100000;
    for (const { p: prog, u } of [...this.main, this.grass]) {
      gl.useProgram(prog);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.shadow.tex);
      gl.uniform1i(u.u_shadow!, 0);
      gl.activeTexture(gl.TEXTURE3);
      gl.bindTexture(gl.TEXTURE_2D, s2.tex);
      gl.uniform1i(u.u_shadow2!, 3);
      gl.activeTexture(gl.TEXTURE0);
      gl.uniformMatrix4fv(u.u_sunsee2!, false, s2.see);
      gl.uniformMatrix4fv(u.u_sunsee!, false, sunsee);
      gl.uniform3fv(u.u_direct!, v.light.direct);
      gl.uniform3fv(u.u_ambient!, v.light.ambient);
      gl.uniform3fv(u.u_sun!, back);
      gl.uniform4f(u.u_wash!, ...v.light.wash.color, v.light.wash.amount);
      gl.uniform3f(u.u_clouds!, v.clouds.cover, gone * v.clouds.wind[0], gone * v.clouds.wind[1]);
      if (u.u_floor) gl.uniform3fv(u.u_floor, v.colors.floor);
      if (u.u_wind) gl.uniform4f(u.u_wind, ...v.wind, gone);
      this.sky.setSky({ p: prog, u }, v.sky);
      if (u.u_leaf) gl.uniform3fv(u.u_leaf, v.colors.leaf);
      if (u.u_rock) gl.uniform3fv(u.u_rock, v.colors.rock);
      if (u.u_snow) gl.uniform3f(u.u_snow, 0.93, 0.95, 0.97);
      gl.uniform3fv(u.u_grass!, v.colors.grass);
      gl.uniform3fv(u.u_soil!, v.colors.soil);
      gl.uniform3f(u.u_eye!, eye.x, eye.y, eye.z);
      if (u.u_eyeAt) gl.uniform3f(u.u_eyeAt, eye.x, eye.y, eye.z);
      if (u.u_whoAt) gl.uniform3f(u.u_whoAt, v.who.x, v.who.y, v.who.z);
    }
    if (v.close) {
      // (In two halves of the depth: what is within 42 m, then the rest, or far ranges would show through nearer ones.)
      gl.depthRange(0, 0.5);
      this.all(this.main, times(shape(0.08, 42), turn), v, true, true);
      gl.depthRange(0.5, 1);
      this.all(this.main, times(shape(40, 70_000), turn), v, true);
      gl.depthRange(0, 1);
    } else this.all(this.main, times(shape(0.5, 70_000), turn), v, true);
    // (From the window to the ways of the sky: right, up, ahead.)
    const [wx, wy] = [v.width / 2 / v.focal, v.height / 2 / v.focal];
    const column = (a: readonly number[], k: number) => [a[0]! * k, a[1]! * k, -a[2]! * k];
    const ahead3 = axes[2]!.map((b, i) => -b - axes[1]![i]! * wy * (1 - 2 * eye.level));
    this.sky.draw(v.sky, [...column(axes[0]!, wx), ...column(axes[1]!, wy), ...column(ahead3, 1)]);
  }

  dispose() {
    for (const { ground } of this.pieces.values()) {
      this.gl.deleteVertexArray(ground.vao);
      ground.buffers.forEach((b) => this.gl.deleteBuffer(b));
    }
    this.pieces.clear();
  }
}
