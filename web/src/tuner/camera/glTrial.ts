// The rising camera's trial, drawn (CameraTrial.tsx): the land, what stands on it, our gate, the DHD and the character under one camera, with one
// depth and one sun's shadows, in flat tones as the game's 3D things. The far land (far.ts) and the whole sky (glSky360.ts)
// round them. Rough: a trial.
import { MODEL_GLSL, SKIN_GLSL, drawModel } from '../../lib/character/glPerson.ts';
import type { Footing } from '../../lib/character/ground.ts';
import type { Model } from '../../lib/character/rig/model.ts';
import { DHD_CORNER, PART as DHD, dhdMesh } from '../../lib/dhd/mesh.ts';
import { toWorld } from '../../lib/dhd/place.ts';
import { gateMeshes } from '../../lib/gate3d/glGate3d.ts';
import { CHEVRONS, RADIUS } from '../../lib/gate3d/layout.ts';
import { CORNER, PART, type Mesh } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, textureNow } from '../../lib/gate3d/texture.ts';
import { HORIZON_RADIUS } from '../../lib/gateShine.ts';
import { backMesh, sideMesh } from '../models/gateBack.ts';
import { STAND_GLSL, standMesh } from './stands.ts';
import { CENTRE, DHD_AT, GateWorld, KEYS, centreFor, type GateNow, type Made } from './gateWorld.ts';
import { CORNER_GLSL, FAR_SHADOWS, GATE_CORNER_GLSL, GATE_GLSL, GLOWS, OPEN_GLSL, OWN_SHADOWS, ROUND_GLSL, SHADOWS, STONE_GLSL, WORLD_CORNER_GLSL } from './glsl.ts';
import { isSeen, planesOf, type Plane } from './cull.ts';
import { FarLand, HIDDEN, RINGS, SECTORS, TILE, farTriangles, sectorSees, tilesRound, treesOf } from './far.ts';
import { SKY_GLSL, Sky360, type SkyNow } from './glSky360.ts';
import { PIECE, THING, groundOfPiece, pieceAt, type Piece } from './land.ts';
import type { LandLight } from './light.ts';
import { heldTo } from './pieces.ts';
import { KINDS, TALL, farMesh, thingMesh, type Kind } from './things.ts';
import { TURF_GLSL, Turf, grassVs } from './turf.ts';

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
  gate: GateNow;
  /** No world round it, only these colours: up, level, and under (the event horizon's tool). */
  plain?: readonly [V3, V3, V3] | null;
  now: number;
  colors: Colors;
};

/** How far the second, coarser shadows go, m. */
const FAR_REACH = 170;
/** The shadow of whoever walks: how far round them it goes, and how far on it falls, m. */
const OWN_REACH = 1.7;
const OWN_DEEP = 60;
const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;`;
/** What is drawn, each by a program of its own: the ground, things on it, whoever walks, the gate and the DHD, the far land, its trees, the grass. */
const KIND = { ground: 0, thing: 1, person: 2, stone: 3, far: 4, farTree: 5, grass: 6 } as const;
type Drawn = keyof typeof KIND;
/** GLSL: a far tree's light, the same all over each of its faces. */
const FAR_TREE_GLSL = `
  float facing = dot(n, u_sunTo);
  float lit = (0.55 * smoothstep(-0.012, 0.012, facing - 0.02) + 0.45 * smoothstep(-0.012, 0.012, facing - 0.42)) * min(1.6, 0.85 / max(u_sunTo.y, 0.4));
  vec3 light = u_ambient * (0.92 + 0.14 * n.y) + u_direct * lit * v_shine.w + u_direct * u_grass * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * v_shine.w);
  v_color = mix(mix(c * light, u_wash.rgb, u_wash.a), v_air.rgb, v_air.a);
  v_color = 1.0 - (1.0 - min(v_color, vec3(1.0))) * (1.0 - v_shine.rgb);`;
const FS_FAR_TREE = `#version 300 es
precision highp float;
in vec3 v_color;
out vec4 o;
void main() { o = vec4(v_color, 1.0); }`;
/** `depth`: for the shadows, only where it is. */
const vs = (kind: number, depth = false) => `${HEAD}
const int u_kind = ${kind};
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec3 a_color;
// A thing: where, how big; its turn, how light.
layout(location = 3) in vec4 a_place;
layout(location = 4) in vec2 a_how;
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
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${depth || kind !== KIND.thing ? '' : GATE_CORNER_GLSL}
${kind === KIND.farTree ? 'uniform vec3 u_direct;\nuniform vec3 u_ambient;\nuniform vec3 u_grass;\nuniform vec4 u_wash;' : ''}
void main() {
  vec3 at = a_at;
  vec3 n = a_out;
  vec3 c = a_color;
  v_thin = 0.0;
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
${depth ? '' : '  round_(at);'}${kind === KIND.farTree ? FAR_TREE_GLSL : ''}${!depth && kind === KIND.thing ? '  gateOn(at, n, v_blue, v_orange);' : ''}
  // (The planet's curve.)
  vec2 away = at.xz - u_eyeAt.xz;
  vec3 seen = at - vec3(0.0, u_kind == 4 ? dot(away, away) / 12742000.0 : 0.0, 0.0);
  gl_Position = u_see * vec4(seen, 1.0);
}`;
const person = (depth = false) => `${HEAD}
${MODEL_GLSL}
${SKIN_GLSL}
uniform vec2 u_from;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out vec4 v_paint;
out vec2 v_look;
${depth ? '' : WORLD_CORNER_GLSL}
void main() {
  v_at = skinned(vec4(a_at, 1.0)) - vec3(u_from.x, 0.0, u_from.y);
  v_out = skinned(vec4(a_out, 0.0));
  v_color = a_color;
  v_paint = a_paint;
  v_look = a_look;
${depth ? '' : '  round_(v_at);'}
  gl_Position = u_see * vec4(v_at, 1.0);
}`;
const fs = (kind: number) => `${HEAD}
const int v_kind = ${kind};
in vec3 v_at;
in vec3 v_out;
in vec3 v_color;
${kind === KIND.thing || kind === KIND.grass ? 'in float v_thin;' : 'const float v_thin = 0.0;'}
${kind === KIND.person ? 'in vec4 v_paint;\nin vec2 v_look;' : 'const vec4 v_paint = vec4(0.0);\nconst vec2 v_look = vec2(0.0);'}
${kind === KIND.far ? '' : 'in vec4 v_air;\nin vec4 v_shine;'}
${kind === KIND.far ? '' : OPEN_GLSL}
uniform vec4 u_wash;
uniform vec3 u_floor;
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
uniform vec3 u_grass;
uniform vec3 u_soil;
uniform vec3 u_eyeAt;
out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${TURF_GLSL}
${ROUND_GLSL}
${STONE_GLSL}
${kind === KIND.far || kind === KIND.person ? '' : GATE_GLSL}
${kind === KIND.person ? '// The gate\'s light on them: the way to it, how far round them it reaches; its colour.\nuniform vec4 u_glowFrom[2];\nuniform vec3 u_glow[2];' : 'const vec4 u_glowFrom[2] = vec4[2](vec4(0.0), vec4(0.0));\nconst vec3 u_glow[2] = vec3[2](vec3(0.0), vec3(0.0));'}
${kind === KIND.far || kind === KIND.ground || kind === KIND.stone || kind === KIND.person ? '' : 'in vec3 v_blue;\nin vec3 v_orange;'}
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
// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
vec3 person(vec3 n, vec3 eye, vec3 all, float open_) {
  vec3 own = mix(v_paint.rgb, v_color, tone(v_paint.w - 0.5, 0.002));
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(all, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 from = normalize(mix(vec3(0.0, 1.0, 0.0) + 0.25 * vec3(eye.x, 0.0, eye.z), u_sunTo * 1.6, strong));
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
  vec3 grey = mix(own, vec3(dot(own, vec3(0.3, 0.6, 0.1)) + 0.05), 0.5);
  vec3 glow = grey * u_glow[0] * (0.2 + 1.7 * tone(dot(n, u_glowFrom[0].xyz) - 0.5 * dark + u_glowFrom[0].w, 0.002)) + grey * u_glow[1] * (0.14 + 1.2 * tone(dot(n, u_glowFrom[1].xyz) - 0.5 * dark + u_glowFrom[1].w, 0.002));
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all * glint * 0.6 + glow;
}
void main() {
  vec3 n = normalize(v_out);
  vec3 c = v_color;
  float off = length(u_eyeAt - v_at);
  float px = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  vec3 way = normalize(v_at - u_eyeAt);
  float facing = dot(n, u_sunTo);
  // Level ground has the light as it is; what is turned to a low sun more of it.
  float level = max(u_sunTo.y, 0.3);
  float lit = v_kind == 0 || v_kind == 6 ? min(1.7, max(0.0, facing) / level) : v_kind == 4 ? (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45)) : (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
  float sky = v_kind == 1 || v_kind == 5 ? 0.92 + 0.14 * n.y : 1.0;
  if (v_kind == 0) {
    float wood = 0.0;
    if (off < 235.0) c = nearGround(v_at.xz, 1.0 - n.y, px, wood);
    if (off > 130.0) c = mix(c, farLand(n, off), smoothstep(130.0, 235.0, off));
    sky *= 1.0 - 0.28 * wood;
  } else if (v_kind == 4) c = farLand(n, off);
  else if (v_kind == 6) sky = 0.84 + 0.2 * v_thin;
  // What stands in the way of the light; the clouds.
  float open_ = ${kind === KIND.far ? '1.0' : 'openAt(v_at, n)'};
  open_ *= ${kind === KIND.far ? 'cloudsAt(v_at)' : 'v_shine.w'};
  vec3 light = u_ambient * sky + u_direct * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  float through = max(dot(way, u_sunTo), 0.0);
  light += u_direct * open_ * v_thin * 0.75 * through * through * through * vec3(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  light += u_direct * u_grass * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  vec3 own_ = c;
  if (v_kind == 3) c = stone(v_at, u_eyeAt, c, n, open_, 1.0);
  else if (v_kind == 2) c = person(n, -way, u_ambient + u_direct, open_);
  else c *= light;
  c = mix(c, u_wash.rgb, u_wash.a * (v_kind == 0 || v_kind == 6 ? 0.45 : v_kind == 4 || v_kind == 5 ? 1.0 : 0.6));
${kind === KIND.far || kind === KIND.person ? '' : `  // The gate's own light: the event horizon's waves thrown over it.
  if (u_gate > 0.5 && length(v_at) < ${GLOWS}.0) {
${kind === KIND.ground || kind === KIND.stone ? '    vec3 v_blue;\n    vec3 v_orange;\n    gateOn(v_at, n, v_blue, v_orange);' : ''}
    c += spilled(min(own_, vec3(1.0)), v_blue * shimmer(v_at), v_orange);
  }`}
  // The air between: it fades into the sky behind it; towards the sun, that air shines too.
${kind === KIND.far ? '  vec4 v_air = airAt(v_at, way, off);\n  vec4 v_shine = vec4(shineAt(way, off), 1.0);' : ''}
  c = mix(c, v_air.rgb, v_air.a);
  o = vec4(1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - v_shine.rgb), 1.0);
}`;
const FS_DEPTH = `#version 300 es
precision lowp float;
void main() {}`;

function asked(gl: WebGL2RenderingContext, vertex: string, fragment: string): WebGLProgram {
  const p = gl.createProgram()!;
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]] as const) {
    const s = gl.createShader(type)!;
    gl.shaderSource(s, source);
    gl.compileShader(s);
    gl.attachShader(p, s);
  }
  gl.linkProgram(p);
  return p;
}
function ready(gl: WebGL2RenderingContext, p: WebGLProgram): Made {
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`camera trial: ${gl.getProgramInfoLog(p)} ${gl.getAttachedShaders(p)!.map((s) => gl.getShaderInfoLog(s)).join()}`);
  const names = Array.from({ length: gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS) as number }, (_, i) => gl.getActiveUniform(p, i)!.name.replace('[0]', ''));
  return { p, u: Object.fromEntries(names.map((n) => [n, gl.getUniformLocation(p, n)!])) };
}
const program = (gl: WebGL2RenderingContext, vertex: string, fragment: string) => ready(gl, asked(gl, vertex, fragment));

/** A far tree: two cones, no more. */
function farTree(sides: number): Float32Array {
  const out: number[] = [];
  for (const [y0, y1, r] of [[0.08, 0.72, 0.22], [0.42, 1, 0.15]] as const)
    for (let i = 0; i < sides; i++) {
      const [a, b] = [(i / sides) * 2 * Math.PI, ((i + 1) / sides) * 2 * Math.PI];
      const n = [Math.cos((a + b) / 2) * 0.94, 0.34, Math.sin((a + b) / 2) * 0.94];
      for (const p of [[Math.cos(a) * r, y0, Math.sin(a) * r], [Math.cos(b) * r, y0, Math.sin(b) * r], [0, y1, 0]]) out.push(...p, ...n, 0, 0, 0);
    }
  return new Float32Array(out);
}

/** Drawn in full this near, m (to a piece's middle). */
const NEAR = 80;
/** All that shines of the gate, the DHD and the kawoosh at its longest are this near the gate's middle, m. */
const SHINES = 16;
/** Small things are gone this far off, m. */
const SMALL = 50;

type Shadow = { tex: WebGLTexture; fbo: WebGLFramebuffer };
type Solid = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
type Things = Solid & { places: WebGLBuffer; many: number };
type Many = Partial<Record<Kind, Things>>;

const DHD_COLORS: Record<number, V3> = { [DHD.key]: [0.27, 0.25, 0.225], [DHD.bevel]: [0.4, 0.36, 0.32], [DHD.dome]: [0.36, 0.07, 0.05], [DHD.rim]: [0.3, 0.28, 0.26] };
/** Our gate and the DHD where they stand: place, way out, colour. */
function built(): { mesh: Float32Array; gate: number } {
  const out: number[] = [];
  const { palette } = textureNow();
  const middle = CENTRE;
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
  const gate = out.length / 9;
  const dhd = dhdMesh(KEYS);
  const foot = toWorld(DHD_AT, [0, 0, 0]);
  for (const t of dhd.triangles.subarray(0, dhd.solid)) {
    const v = dhd.corners.subarray(t * DHD_CORNER, t * DHD_CORNER + DHD_CORNER);
    const way = toWorld(DHD_AT, [v[3]!, v[4]!, v[5]!]);
    out.push(...toWorld(DHD_AT, [v[0]!, v[1]!, v[2]!]), way[0] - foot[0], way[1] - foot[1], way[2] - foot[2], ...(DHD_COLORS[Math.round(v[6]!)] ?? [0.2, 0.185, 0.17]).map((c) => c * 1.08));
  }
  return { mesh: new Float32Array(out), gate };
}

/** Two matrices as one, by columns: `b` first. */
const times = (a: readonly number[], b: readonly number[]) => Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((t, k) => t + a[k * 4 + (i % 4)]! * b[(i >> 2) * 4 + k]!, 0));

/** Corners told once, however many faces share them. */
function shared(mesh: Float32Array): { corners: Float32Array; triangles: Uint16Array } {
  const seen = new Map<string, number>();
  const corners: number[] = [];
  const triangles = new Uint16Array(mesh.length / 9);
  for (let i = 0; i < triangles.length; i++) {
    const v = mesh.subarray(i * 9, i * 9 + 9);
    const key = v.join();
    let at = seen.get(key);
    if (at === undefined) {
      seen.set(key, (at = corners.length / 9));
      corners.push(...v);
    }
    triangles[i] = at;
  }
  return { corners: new Float32Array(corners), triangles };
}

type Ball = { x: number; y: number; z: number; r: number };
/** A piece of land, and the ball that holds its ground and its trees. */
type Held = Ball & { piece: Piece; ground: Solid };
/** When the eye is close to things, the depth is in two halves: what is within this, m, and what is beyond that. */
const HALVES = [42, 40] as const;
const SMALLS: readonly Kind[] = KINDS.filter((k) => !TALL.includes(k) && k !== 'log' && k !== 'stump');
const CASTS: readonly Kind[] = KINDS.filter((k) => !SMALLS.includes(k) || k === 'fern');
/** Where the gate and the DHD are. */
const STONES: Ball = { x: -1, y: 3, z: 1.5, r: 9.5 };

export class TrialRenderer {
  private gl: WebGL2RenderingContext;
  private canvas: HTMLCanvasElement;
  private main: Record<Drawn, Made>;
  private depth: Record<'thing' | 'stone' | 'person' | 'grass', Made>;
  private built: Solid;
  /** How many of its corners are the gate's. */
  private ofGate: number;
  /** What it may stand on. */
  private stands: Partial<Record<Footing, Solid>> = {};
  private backdrop: Made;
  private pieces = new Map<string, Held>();
  /** The same, the nearest first. */
  private sorted: Held[] = [];
  /** What stands near, in full; further off, roughly; what the near and the far shadows are made of. */
  private things: Many = {};
  private rough: Many = {};
  /** The same for the depth's second half: handed over anew each beat, one for the two would be. */
  private things2: Many = {};
  private rough2: Many = {};
  private casts: Many = {};
  private casts2: Many = {};
  /** Which pieces' things those hold now. */
  private holds = new Map<Many, string>();
  /** The pieces each has things of, in their order, and where each piece's end. */
  private ends = new Map<Many, { from: readonly Held[]; ends: Partial<Record<Kind, number[]>> }>();
  private scratch = new Float32Array(1 << 16);
  private turf: Turf;
  /** The near shadows and the far ones, kept until something of them changes; whoever walks. */
  private shadow: Shadow & { key: readonly number[]; see: number[] };
  private shadow2: Shadow & { key: readonly number[]; see: number[] };
  private shadow3: Shadow & { see: number[] };
  /** Goes up as the land held changes. */
  private changes = 0;
  private begun = false;
  private footing: Footing = 'buried';
  /** Its DHD is there. */
  private dialled = true;
  /** All the near land there should be is made. */
  private whole = false;
  /** And all that may cast a near shadow (put down somewhere else, it takes a few beats). */
  private close = false;
  private sky: Sky360;
  private gate: GateWorld;
  /** The pieces the eye saw last. */
  private shown: readonly Held[] = [];
  private far: { land: FarLand | null; solid: Solid; at: { x: number; z: number } | null };
  private tiles = new Map<string, Ball & { places: WebGLBuffer; count: number }>();
  private farTrees: readonly Solid[];

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    const gl = canvas.getContext('webgl2', { antialias: true, alpha: false, powerPreference: 'high-performance' });
    if (!gl) throw new Error('This browser has no WebGL2.');
    this.gl = gl;
    const sources: Record<Drawn, readonly [string, string]> = {
      ground: [vs(KIND.ground), fs(KIND.ground)],
      thing: [vs(KIND.thing), fs(KIND.thing)],
      person: [person(), fs(KIND.person)],
      stone: [vs(KIND.stone), fs(KIND.stone)],
      far: [vs(KIND.far), fs(KIND.far)],
      farTree: [vs(KIND.farTree), FS_FAR_TREE],
      grass: [`${HEAD}${grassVs(`${ROUND_GLSL}${CORNER_GLSL}${GATE_CORNER_GLSL}`)}`, fs(KIND.grass)],
    };
    // (All asked for, then read: the browser compiles them side by side.)
    const wanted = Object.entries(sources).map(([k, [v, f]]) => [k, asked(gl, v, f)] as const);
    const shades = Object.entries({ thing: vs(KIND.thing, true), stone: vs(KIND.stone, true), person: person(true), grass: `${HEAD}${grassVs(null)}` }).map(([k, v]) => [k, asked(gl, v, FS_DEPTH)] as const);
    const { mesh, gate } = built();
    this.built = this.solid(mesh, 9);
    this.ofGate = gate;
    this.backdrop = program(gl, ...STAND_GLSL);
    for (const kind of KINDS) this.things[kind] = this.instanced(thingMesh(kind));
    for (const kind of KINDS) this.things2[kind] = this.again(this.things[kind]!);
    for (const kind of CASTS) this.casts[kind] = this.again(this.things[kind]!);
    for (const kind of TALL) {
      this.rough[kind] = this.instanced(farMesh(kind));
      this.rough2[kind] = this.again(this.rough[kind]!);
      this.casts2[kind] = this.again(this.rough[kind]!);
    }
    this.turf = new Turf(gl);
    this.farTrees = [6, 4].map((sides) => this.solid(farTree(sides), 9));
    this.far = { land: null, solid: this.solid(new Float32Array(6), 6, farTriangles()), at: null };
    this.shadow = { ...this.shadowMap(SHADOWS), key: [], see: [] };
    this.shadow2 = { ...this.shadowMap(FAR_SHADOWS), key: [], see: [] };
    this.shadow3 = { ...this.shadowMap(OWN_SHADOWS), see: [] };
    this.main = Object.fromEntries(wanted.map(([k, p]) => [k, ready(gl, p)])) as typeof this.main;
    this.depth = Object.fromEntries(shades.map(([k, p]) => [k, ready(gl, p)])) as typeof this.depth;
    this.sky = new Sky360(gl, program);
    this.gate = new GateWorld(gl, ([v, f]) => program(gl, v, f));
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

  private corners(size: 6 | 9) {
    const gl = this.gl;
    for (let i = 0; i < size / 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, size * 4, i * 12);
    }
  }
  private places() {
    const gl = this.gl;
    for (const [at, n, from] of [[3, 4, 0], [4, 2, 4]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, n, gl.FLOAT, false, THING * 4, from * 4);
      gl.vertexAttribDivisor(at, 1);
    }
  }
  private solid(data: Float32Array, size: 6 | 9, triangles?: Uint16Array | Uint32Array): Solid {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    const buffers = [gl.createBuffer()!];
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    this.corners(size);
    if (triangles) {
      buffers.push(gl.createBuffer()!);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    }
    gl.bindVertexArray(null);
    return { vao, buffers, count: triangles?.length ?? data.length / size };
  }
  /** A mesh drawn in many places at once. */
  private instanced(mesh: Float32Array): Things {
    const { corners, triangles } = shared(mesh);
    return this.placed(this.solid(corners, 9, triangles));
  }
  /** The same mesh, in places of its own. */
  private again({ buffers, count }: Things): Things {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffers[0]!);
    this.corners(9);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buffers[1]!);
    return this.placed({ vao, buffers, count });
  }
  private placed(s: Solid): Things {
    const gl = this.gl;
    const places = gl.createBuffer()!;
    gl.bindVertexArray(s.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, places);
    this.places();
    gl.bindVertexArray(null);
    return { ...s, places, many: 0 };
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
    for (const [tx, tz] of this.tiles.size ? missing.slice(0, gone > 150 ? 5 : 1) : missing) {
      const trees = treesOf(tx, tz);
      const places = gl.createBuffer()!;
      gl.bindBuffer(gl.ARRAY_BUFFER, places);
      gl.bufferData(gl.ARRAY_BUFFER, trees, gl.STATIC_DRAW);
      this.tiles.set(`${tx},${tz}`, { ...ballOf(trees, THING, (tx + 0.5) * TILE, (tz + 0.5) * TILE, TILE), places, count: trees.length / THING });
    }
    if (this.tiles.size > wanted.length + 40) {
      const keep = new Set(wanted.map((w) => w.join()));
      for (const [key, tile] of this.tiles) {
        if (keep.has(key)) continue;
        gl.deleteBuffer(tile.places);
        this.tiles.delete(key);
      }
    }
  }

  /** The land round whoever walks made ahead of them, a piece or two a beat, the nearest first; what is far behind let go. */
  private prepare(v: TrialView) {
    const gl = this.gl;
    const wanted = heldTo(v.round);
    const until = performance.now() + 2;
    let made = 0;
    this.whole = true;
    for (const [px, pz] of wanted) {
      const key = `${px},${pz}`;
      if (this.pieces.has(key)) continue;
      if (this.begun && made > 0 && performance.now() > until) {
        this.whole = false;
        break;
      }
      made++;
      const piece = pieceAt(px, pz);
      const { corners, triangles } = groundOfPiece(piece);
      this.pieces.set(key, { ...ballOf(corners, 6, piece.x + PIECE / 2, piece.z + PIECE / 2, PIECE), piece, ground: this.solid(corners, 6, triangles) });
    }
    this.begun = true;
    this.close = wanted.slice(0, 60).every((w) => this.pieces.has(w.join()));
    if (this.pieces.size > wanted.length + 60) {
      const keep = new Set(wanted.map((w) => w.join()));
      for (const [key, { ground }] of this.pieces) {
        if (keep.has(key)) continue;
        gl.deleteVertexArray(ground.vao);
        ground.buffers.forEach((b) => gl.deleteBuffer(b));
        this.pieces.delete(key);
        made++;
      }
    }
    if (made) this.changes++;
    const off = (p: Held) => Math.hypot(p.x - v.eye.x, p.z - v.eye.z);
    this.sorted = [...this.pieces.values()].map((p) => [off(p), p] as const).sort((a, b) => a[0] - b[0]).map(([, p]) => p);
  }

  /** What these pieces hold of these kinds, handed to the card: only when they aren't the ones it has. */
  private fill(into: Many, kinds: readonly Kind[], from: readonly Held[]) {
    const key = from.map((p) => `${p.piece.x},${p.piece.z}`).join(' ');
    if (this.holds.get(into) === key) return;
    this.holds.set(into, key);
    const ends: Partial<Record<Kind, number[]>> = {};
    this.ends.set(into, { from, ends });
    const gl = this.gl;
    for (const kind of kinds) {
      const t = into[kind]!;
      const long = from.reduce((n, p) => n + p.piece.things[kind].length, 0);
      t.many = long / THING;
      let end = 0;
      ends[kind] = from.map((p) => (end += p.piece.things[kind].length / THING));
      if (long === 0) continue;
      if (long > this.scratch.length) this.scratch = new Float32Array(long * 2);
      let at = 0;
      for (const { piece } of from) {
        this.scratch.set(piece.things[kind], at);
        at += piece.things[kind].length;
      }
      gl.bindBuffer(gl.ARRAY_BUFFER, t.places);
      gl.bufferData(gl.ARRAY_BUFFER, this.scratch, gl.DYNAMIC_DRAW, 0, long);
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

  /** How many of the pieces it has things of, the nearest first, to have all that is within `reach` of the eye, m. */
  private upTo(of: Many, eye: { x: number; y: number; z: number }, reach: number): number {
    return (this.ends.get(of)?.from ?? []).reduce((last, p, i) => (Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z) - p.r < reach ? i + 1 : last), 0);
  }
  /** The things of a kind; of its first `pieces` alone. */
  private some(of: Many, kind: Kind, pieces: number) {
    const [t, many] = [of[kind], pieces > 0 ? (this.ends.get(of)?.ends[kind]?.[pieces - 1] ?? 0) : 0];
    if (!t || many === 0) return;
    this.gl.bindVertexArray(t.vao);
    this.gl.drawElementsInstanced(this.gl.TRIANGLES, t.count, this.gl.UNSIGNED_SHORT, 0, many);
  }
  private many(t: Things | undefined) {
    if (!t?.many) return;
    this.gl.bindVertexArray(t.vao);
    this.gl.drawElementsInstanced(this.gl.TRIANGLES, t.count, this.gl.UNSIGNED_SHORT, 0, t.many);
  }
  private use({ p, u }: Made, see: readonly number[]): Made['u'] {
    this.gl.useProgram(p);
    this.gl.uniformMatrix4fv(u.u_see!, false, see);
    return u;
  }
  private person(made: Made, see: readonly number[], v: TrialView) {
    if (!v.model || !v.skin) return;
    const u = this.use(made, see);
    this.gl.uniform2f(u.u_from!, v.aside, v.from);
    this.gl.uniform4fv(u.u_bones!, v.skin);
    if (u.u_glow) {
      const glows = this.gate.glows(v.who);
      this.gl.uniform4fv(u.u_glowFrom!, glows.flatMap((l) => [...l.from, l.round]));
      this.gl.uniform3fv(u.u_glow, glows.flatMap((l) => l.color));
    }
    drawModel(this.gl, v.model);
  }
  private stones(made: Made, see: readonly number[]) {
    const { gl } = this;
    const up = this.gate.centre - CENTRE;
    this.use(made, up ? times(see, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, up, 0, 1]) : see);
    gl.bindVertexArray(this.built.vao);
    gl.drawArrays(gl.TRIANGLES, 0, this.ofGate);
    this.use(made, see);
    if (this.dialled) gl.drawArrays(gl.TRIANGLES, this.ofGate, this.built.count - this.ofGate);
    this.stand(made, see);
  }
  /** The platform or the ramp, where it stands on one. */
  private stand(made: Made, see: readonly number[]) {
    const footing = this.footing;
    if (footing !== 'ramp' && footing !== 'sgc') return;
    const s = (this.stands[footing] ??= this.solid(standMesh(footing), 9));
    this.use(made, see);
    this.gl.bindVertexArray(s.vao);
    this.gl.drawArrays(this.gl.TRIANGLES, 0, s.count);
  }

  /** What the eye sees, the nearest first; `within`, `beyond`: only what is so near, or farther, m. */
  private all(see: readonly number[], planes: readonly Plane[], v: TrialView, within = Infinity, beyond = 0) {
    const gl = this.gl;
    const { eye } = v;
    const off = (p: Ball) => Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z);
    const isIn = (p: Ball) => off(p) - p.r < within && off(p) + p.r > beyond && isSeen(planes, p.x, p.y, p.z, p.r);
    const shown = this.sorted.filter(isIn);
    if (beyond === 0) this.shown = shown;
    if (!v.eyes && beyond < 12) this.person(this.main.person, see, v);
    if (isIn(STONES)) this.gate.draw(see, [eye.x, eye.y, eye.z], v.focal * v.dpr, this.canvas.width, this.canvas.height, v.light, this.dialled);
    if (isIn(STONES)) this.stand(this.main.stone, see);
    if (v.plain) return;
    const isNear = (p: Held) => Math.hypot(p.x - v.round.x, p.z - v.round.z) < NEAR;
    const things = this.use(this.main.thing, see);
    const [full, rough] = beyond > 0 ? [this.things2, this.rough2] : [this.things, this.rough];
    this.fill(full, KINDS, shown.filter(isNear));
    // (The small ones that are gone by there: not drawn at all.)
    const small = this.upTo(full, eye, SMALL);
    for (const kind of KINDS) {
      gl.uniform1f(things.u_small!, SMALLS.includes(kind) ? SMALL : 0);
      if (SMALLS.includes(kind)) this.some(full, kind, small);
      else this.many(full[kind]);
    }
    gl.uniform1f(things.u_small!, 0);
    this.fill(rough, TALL, shown.filter((p) => !isNear(p)));
    for (const kind of TALL) this.many(rough[kind]);
    this.use(this.main.grass, see);
    this.turf.draw(within, beyond);
    this.use(this.main.ground, see);
    for (const { ground } of shown) {
      gl.bindVertexArray(ground.vao);
      gl.drawElements(gl.TRIANGLES, ground.count, gl.UNSIGNED_SHORT, 0);
    }
    if (within < Infinity) return;
    this.use(this.main.farTree, see);
    // (None nearer than 225 m: the near ones stand there.)
    for (const tile of [...this.tiles.values()].filter((t) => isIn(t) && Math.hypot(t.x - v.who.x, t.z - v.who.z) + t.r > 225).sort((a, b) => off(a) - off(b))) {
      const mesh = this.farTrees[off(tile) < 900 ? 0 : 1]!;
      gl.bindVertexArray(mesh.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, tile.places);
      this.places();
      gl.drawArraysInstanced(gl.TRIANGLES, 0, mesh.count, tile.count);
    }
    this.use(this.main.far, see);
    gl.bindVertexArray(this.far.solid.vao);
    const each = this.far.solid.count / SECTORS;
    // (Under the near land it shows only until that is made.)
    const { at } = this.far;
    const under = at && this.whole && Math.hypot(at.x - v.round.x, at.z - v.round.z) < 80 ? (HIDDEN * each) / (RINGS - 1) : 0;
    if (at) for (let s = 0; s < SECTORS; s++) if (sectorSees(s, at.x, at.z, planes)) gl.drawElements(gl.TRIANGLES, each - under, gl.UNSIGNED_INT, (s * each + under) * 4);
    gl.bindVertexArray(null);
  }

  /** What stands in the light's way. Near and far, drawn again only once one has gone some way, or the sun has, or the land there is new; whoever walks, each beat. */
  private shade(v: TrialView, back: readonly number[]) {
    const gl = this.gl;
    const flat = Math.hypot(back[0]!, back[2]!);
    const right = flat > 1e-3 ? [back[2]! / flat, 0, -back[0]! / flat] : [1, 0, 0];
    const top = [back[1]! * right[2]!, back[2]! * right[0]! - back[0]! * right[2]!, -back[1]! * right[0]!];
    const dot = (a: readonly number[], b: readonly number[]) => a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!;
    const seenBy = (at: readonly number[], reach: number, texels: number, deep: number) => {
      const texel = (2 * reach) / texels;
      const held = (a: readonly number[]) => Math.round(dot(a, at) / texel) * texel;
      return [...[0, 1, 2].flatMap((i) => [right[i]! / reach, top[i]! / reach, -back[i]! / deep, 0]), -held(right) / reach, -held(top) / reach, dot(back, at) / deep, 1];
    };
    const into = (s: Shadow, size: number) => {
      gl.bindFramebuffer(gl.FRAMEBUFFER, s.fbo);
      gl.viewport(0, 0, size, size);
      gl.clear(gl.DEPTH_BUFFER_BIT);
    };
    /** Whether a piece may cast a shadow on what is so far round a place, or stand there. */
    const casts = (p: Ball, at: readonly number[], to: number, deep: number) => {
      const d = [p.x - at[0]!, p.y - at[1]!, p.z - at[2]!];
      return Math.abs(dot(d, right)) < to + p.r && Math.abs(dot(d, top)) < to + p.r && Math.abs(dot(d, back)) < deep + p.r;
    };
    const isOld = (key: readonly number[], at: readonly number[], by: number, rest: readonly number[]) => key.length === 0 || Math.hypot(at[0]! - key[0]!, at[1]! - key[1]!, at[2]! - key[2]!) > by || rest.some((c, i) => c !== key[3 + i]);
    const shines = Math.max(...v.light.direct) > 0.004 ? 1 : 0;
    const reach = 30 + (v.up > 0.5 ? 60 * v.up : 0) + 190 * v.map;
    const ahead = 14 * Math.max(0, 1 - v.up);
    const near = [v.round.x - ahead * Math.sin(v.eye.yaw), v.round.y, v.round.z - ahead * Math.cos(v.eye.yaw)];
    const spare = reach * 0.1;
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(1.2, 2);
    const [s1, s2, s3] = [this.shadow, this.shadow2, this.shadow3];
    // (The far ones wait until all the land is made.)
    const stage = (v.plain ? 10 : 0) + ['buried', 'ramp', 'sgc', 'floor'].indexOf(this.footing);
    const rest = [...back, reach, shines, this.close ? 1 : 0, stage];
    const drawn = isOld(s1.key, near, spare, rest);
    if (drawn) {
      s1.key = [...near, ...rest];
      s1.see = seenBy(near, reach + spare, SHADOWS, 150);
      into(s1, SHADOWS);
      if (shines) {
        this.fill(this.casts, CASTS, this.sorted.filter((p) => casts(p, near, reach + spare, 150)));
        const u = this.use(this.depth.thing, s1.see);
        gl.uniform3f(u.u_eyeAt!, v.round.x, v.round.y, v.round.z);
        for (const kind of CASTS) {
          gl.uniform1f(u.u_small!, SMALLS.includes(kind) ? SMALL : 0);
          this.many(this.casts[kind]);
        }
        this.stones(this.depth.stone, s1.see);
      }
    }
    const far = Math.max(FAR_REACH, reach * 1.5);
    const round = [v.round.x, v.round.y, v.round.z];
    const rest2 = [...back, far, shines, v.plain ? 1 : 0];
    // (Never both at one beat, but at first.)
    if (s2.key.length === 0 || (!drawn && this.whole && isOld(s2.key, round, 9, rest2))) {
      s2.key = [...round, ...rest2];
      s2.see = seenBy(round, far, FAR_SHADOWS, 420);
      into(s2, FAR_SHADOWS);
      if (shines) {
        this.fill(this.casts2, TALL, this.sorted.filter((p) => casts(p, round, far, 420)));
        const u = this.use(this.depth.thing, s2.see);
        gl.uniform1f(u.u_small!, 0);
        for (const kind of TALL) this.many(this.casts2[kind]);
      }
    }
    s3.see = seenBy([v.who.x, v.who.y + 1, v.who.z], OWN_REACH, OWN_SHADOWS, OWN_DEEP);
    into(s3, OWN_SHADOWS);
    if (shines) this.person(this.depth.person, s3.see, v);
    gl.disable(gl.POLYGON_OFFSET_FILL);
  }

  draw(v: TrialView) {
    const gl = this.gl;
    const [w, h] = [Math.round(v.width * v.dpr), Math.round(v.height * v.dpr)];
    if (this.canvas.width !== w || this.canvas.height !== h) Object.assign(this.canvas, { width: w, height: h });
    this.footing = v.gate.footing ?? 'buried';
    this.dialled = !v.plain && this.footing !== 'sgc';
    const centre = centreFor(this.footing);
    this.prepare(v);
    if (v.plain) this.sorted = [];
    this.prepareFar(v.round);
    // The eye: level or looking down, turned.
    const { eye } = v;
    const [c, s] = [Math.cos(eye.pitch), Math.sin(eye.pitch)];
    const shape = (near: number, far: number) => [(2 * v.focal) / v.width, 0, 0, 0, 0, (2 * v.focal) / v.height, 0, 0, 0, -(1 - 2 * eye.level), -(far + near) / (far - near), -1, 0, 0, (-2 * far * near) / (far - near), 0];
    const [sa, ca] = [Math.sin(eye.yaw), Math.cos(eye.yaw)];
    const axes = [[ca, 0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]];
    const turn = [...[0, 1, 2].flatMap((i) => [...axes.map((a) => a[i]!), 0]), ...axes.map((a) => -(a[0]! * eye.x + a[1]! * eye.y + a[2]! * eye.z)), 1];
    // (From the window to the ways of the sky: right, up, ahead.)
    const [wx, wy] = [v.width / 2 / v.focal, v.height / 2 / v.focal];
    const column = (a: readonly number[], k: number) => [a[0]! * k, a[1]! * k, -a[2]! * k];
    const ahead3 = axes[2]!.map((b, i) => -b - axes[1]![i]! * wy * (1 - 2 * eye.level));
    const way = [...column(axes[0]!, wx), ...column(axes[1]!, wy), ...column(ahead3, 1)];
    this.sky.prepare(v.sky, v.now, way);
    const toGate = Math.max(1.2, Math.hypot(eye.x, eye.y - centre, eye.z) - 1);
    const disc = { ...STONES, x: 0, y: centre, z: 0, r: HORIZON_RADIUS + 6 };
    const seesDisc = isSeen(planesOf(times(shape(0.08, 70_000), turn)), disc.x, disc.y, disc.z, disc.r);
    this.gate.prepare(v.gate, v.now, seesDisc ? (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate : 0);
    this.gate.from([eye.x, eye.y, eye.z]);
    gl.disable(gl.BLEND);
    const back = v.light.from;
    this.shade(v, back);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const gone = (v.now / 1000) % 100000;
    const shadows = [this.shadow, this.shadow2, this.shadow3];
    shadows.forEach(({ tex }, i) => {
      gl.activeTexture(gl.TEXTURE3 + i);
      gl.bindTexture(gl.TEXTURE_2D, tex);
    });
    gl.activeTexture(gl.TEXTURE0);
    const { leaf, leaf2, rock, tuft, moss, bark, grass, soil, floor } = v.colors;
    const threes = {
      u_direct: v.light.direct,
      u_ambient: v.light.ambient,
      u_sunTo: back,
      u_clouds: [v.clouds.cover, gone * v.clouds.wind[0], gone * v.clouds.wind[1]],
      u_tints: [...leaf, ...leaf2, ...rock, ...tuft, ...moss, ...bark],
      u_leaf: leaf,
      u_rock: rock,
      u_snow: [0.93, 0.95, 0.97],
      u_grass: grass,
      u_soil: soil,
      u_floor: floor,
      u_eyeAt: [eye.x, eye.y, eye.z],
      u_whoAt: [v.who.x, v.who.y, v.who.z],
      u_stands: [v.who.x, v.who.y, v.who.z],
    };
    for (const made of [...Object.values(this.main), this.depth.grass, ...this.gate.all]) {
      const { p, u } = made;
      gl.useProgram(p);
      shadows.forEach(({ see }, i) => {
        const n = i ? i + 1 : '';
        if (u[`u_map${n}`]) gl.uniform1i(u[`u_map${n}`]!, 3 + i);
        if (u[`u_sunsee${n}`]) gl.uniformMatrix4fv(u[`u_sunsee${n}`]!, false, see);
      });
      for (const [name, value] of Object.entries(threes)) if (u[name]) gl.uniform3fv(u[name], value);
      if (u.u_wash) gl.uniform4f(u.u_wash, ...v.light.wash.color, v.light.wash.amount);
      if (u.u_wind) gl.uniform4f(u.u_wind, ...v.wind, gone);
      if (u.u_gate) this.gate.shine(made);
      this.sky.setSky(made, v.sky);
    }
    const see = times(shape(0.5, 70_000), turn);
    const planes = planesOf(see);
    this.turf.prepare(eye, planes);
    if (v.close) {
      // (In two halves of the depth, or far ranges would show through nearer ones. What is 42 m ahead is farther off at the window's sides.)
      const [near, far] = [times(shape(0.08, HALVES[0]), turn), times(shape(HALVES[1], 70_000), turn)];
      gl.depthRange(0, 0.5);
      this.all(near, planes, v, HALVES[0] * Math.hypot(1, wx, 2 * wy));
      gl.depthRange(0.5, 1);
      this.all(far, planes, v, Infinity, HALVES[1]);
      gl.depthRange(0, 1);
      this.sky.draw(v.sky, way);
      gl.depthRange(0.5, 1);
      if (seesDisc) this.gate.disc(far);
      gl.depthRange(0, 0.5);
      if (seesDisc) this.gate.disc(near);
      gl.depthRange(0, 1);
    } else {
      this.all(see, planes, v);
      if (v.plain) {
        gl.useProgram(this.backdrop.p);
        gl.uniformMatrix3fv(this.backdrop.u.u_way!, false, way);
        gl.uniform3fv(this.backdrop.u.u_colors!, v.plain.flat());
        gl.bindVertexArray(null);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      } else this.sky.draw(v.sky, way);
      if (seesDisc) this.gate.disc(see);
    }
    const one = v.close ? times(shape(0.08, 900), turn) : see;
    /** What may stand before the gate's lights, its depth alone: nothing that is farther off than all of them. */
    const reach = toGate + 1 + SHINES;
    const hide = (grass: boolean) => {
      if (!v.eyes) this.person(this.depth.person, one, v);
      this.stones(this.depth.stone, one);
      if (v.plain) return;
      for (const p of this.shown) {
        if (Math.hypot(p.x - eye.x, p.y - eye.y, p.z - eye.z) - p.r > reach) continue;
        gl.bindVertexArray(p.ground.vao);
        gl.drawElements(gl.TRIANGLES, p.ground.count, gl.UNSIGNED_SHORT, 0);
      }
      const u = this.use(this.depth.thing, one);
      gl.uniform1f(u.u_small!, 0);
      const [full, rough] = [this.things, this.rough].map((of) => this.upTo(of, eye, reach)) as [number, number];
      for (const kind of CASTS) this.some(this.things, kind, full);
      for (const kind of TALL) this.some(this.rough, kind, rough);
      if (!grass) return;
      this.use(this.depth.grass, one);
      this.turf.draw(reach);
    };
    this.gate.vortex(one, w, h, v.focal * v.dpr, (2 * HORIZON_RADIUS * v.focal * v.dpr) / toGate, () => hide(true));
    // What shines spreads, hidden by what stands before it.
    if (!this.gate.shines || toGate > GLOWS * 2 || !isSeen(planes, STONES.x, STONES.y, STONES.z, STONES.r + 4)) return;
    this.gate.spread(one, [eye.x, eye.y, eye.z], v.light, w, h, () => hide(false), this.dialled);
  }

  dispose() {
    this.gate.dispose();
    for (const { ground } of this.pieces.values()) {
      this.gl.deleteVertexArray(ground.vao);
      ground.buffers.forEach((b) => this.gl.deleteBuffer(b));
    }
    this.pieces.clear();
  }
}

/** The ball round a square of land, so wide, whose places (x, y, z first, `step` numbers each) are these; up to the tops of its trees. */
function ballOf(places: Float32Array, step: number, x: number, z: number, side: number): Ball {
  let [low, high] = [Infinity, -Infinity];
  for (let i = 1; i < places.length; i += step) [low, high] = [Math.min(low, places[i]!), Math.max(high, places[i]!)];
  if (low > high) return { x, y: 0, z, r: side };
  high += 13;
  return { x, y: (low + high) / 2, z, r: Math.hypot(side * 0.75, (high - low) / 2) };
}
