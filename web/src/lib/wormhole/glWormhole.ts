// The wormhole from inside, drawn (the owner's request, 2026-12-12, after a clip of "The Ark of Truth"; docs/WORMHOLE_PLAN.md): a tube of cloud one sees the stars
// through, bands of light running in its wall, its own far part seen winding away outside it. WebGL2, with nothing of the page: in a worker as well as in it
// (tuner/camera/voyage.ts), so that it goes on smoothly while a world loads.
// The wall is the tube's own surface, three of them one in the other, their clouds read round it and along it (clouds.ts), drawn out along it as a camera's
// exposure would. What it shows is light, added up, then exposed like film: the clip's colours, measured over 138 of its pictures, are all one light,
// (0.10, 0.45, 1.00), more or less of it, over a faint teal haze, to within a few of 255.
import { requestProgram, resolveAll, type Program, type ProgramRef } from '../glProgram.ts';
import { CLOUDS, cloudsOf } from './clouds.ts';
import { SLIT_FS, SLIT_VS, STARS_LIT, STREAM } from './slit.ts';
import { BANDS, type TripView, type WormholeParams } from './trip.ts';
import { RINGS, ROWS } from './tunnel.ts';

/** Round the tube, in its drawn mesh. */
const ROUND = 48;
/** Its walls, one in the other: how wide, how much of the whole each is, where in the clouds it is read. */
const WALLS = [
  { wide: 1.22, much: 0.5, at: [0.13, 0.71, 0.37], slow: 0.86 },
  { wide: 1, much: 1, at: [0, 0, 0], slow: 1 },
  { wide: 0.84, much: 0.34, at: [0.52, 0.29, 0.81], slow: 1.1 },
] as const;
/** The light's own dashes as one steps in; the specks rushing past one all the way. */
const STREAKS = 12_000;
const SPECKS = 1100;
const STARS = 6000;
/** Of them, so many are far clouds and clusters passing by. */
const FAR_CLOUDS = 16;
/** The stars' box round the eye: half its side, radii. */
const BOX = 70;
/** The wall is soft: drawn at so much of the view's resolution, at most so many pixels across. */
const SOFT = { scale: 0.6, most: 1280 } as const;

const HEAD = `#version 300 es
precision highp float;
precision highp int;
`;
const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));

/** The tube's rings (tunnel.ts ringsOf), read at any distance ahead; a place seen by the eye; how it is laid on the screen. */
const RINGS_GLSL = `uniform highp sampler2D u_rings;
// The eye's right, up, ahead; the view's half width and half height at a distance of 1.
uniform mat3 u_eye;
uniform vec2 u_wide;
float numberAt(float far) { return clamp(log(max((far - ${f(RINGS.from)}) / ${f(RINGS.wide)} + 1.0, 1e-4)) / ${f(RINGS.k)}, 0.0, ${f(RINGS.many - 1.001)}); }
vec3 ringAt(float i, int row) {
  int a = int(i);
  return mix(texelFetch(u_rings, ivec2(a, row), 0).xyz, texelFetch(u_rings, ivec2(a + 1, row), 0).xyz, fract(i));
}
// (As the eye has it: right, up, ahead.)
vec3 seenAt(vec3 p) { return vec3(dot(p, u_eye[0]), dot(p, u_eye[1]), dot(p, u_eye[2])); }
vec4 laid(vec3 q) { return vec4(q.xy / u_wide, 0.0, q.z); }
`;

const TUBE_VS = `${HEAD}
${RINGS_GLSL}
layout(location = 0) in vec2 a_at;
uniform float u_shell;
uniform float u_left;
// How wide and how high it is, across the view and up it (were the eye not leaning: the tube doesn't), of its radius.
uniform vec2 u_flat;
uniform vec3 u_across;
uniform vec3 u_upright;
out vec3 v_rel;
out vec3 v_out;
out vec2 v_round;
out float v_far;
// How much this is the light closing its end, not its wall.
out float v_end;
void main() {
  // (Nothing of it past its end, closed there.)
  float on = ${f(RINGS.from)} + ${f(RINGS.wide)} * (exp(${f(RINGS.k)} * a_at.x) - 1.0);
  float far = min(on, u_left);
  float i = numberAt(far);
  float turn = a_at.y * 6.28318530718;
  v_round = vec2(cos(turn), sin(turn));
  v_out = normalize(ringAt(i, 1) * v_round.x + ringAt(i, 2) * v_round.y);
  v_end = clamp((on - u_left) / 1.5, 0.0, 1.0);
  vec3 skin = v_out + u_across * (dot(v_out, u_across) * (u_flat.x - 1.0)) + u_upright * (dot(v_out, u_upright) * (u_flat.y - 1.0));
  v_rel = ringAt(i, 0) + skin * u_shell * (1.0 - v_end);
  v_far = far;
  gl_Position = laid(seenAt(v_rel));
}`;

const TUBE_FS = `${HEAD}
uniform highp sampler3D u_clouds;
uniform float u_gone;
uniform float u_drawn;
uniform float u_left;
uniform vec3 u_shift;
uniform float u_slow;
uniform float u_much;
uniform float u_glow;
uniform float u_thick;
uniform float u_ribs;
uniform vec3 u_bands[${BANDS}];
in vec3 v_rel;
in vec3 v_out;
in vec2 v_round;
in float v_far;
in float v_end;
out vec4 o;
const int TAPS = 5;
const vec3 SLANT_X = vec3(0.7290, 0.5560, -0.3993);
const vec3 SLANT_Y = vec3(-0.6845, 0.5922, -0.4252);
const vec3 SLANT_Z = vec3(0.0000, 0.5833, 0.8123);
uniform float u_light;
uniform float u_seen;
// Its mouth: how far ahead, how bright its rim; how much of it is only a band above and one below, which way round it above is, how wide they are, how bright, how pale.
uniform float u_edge;
uniform float u_rim;
uniform float u_open;
uniform vec2 u_top;
uniform vec3 u_band;
void main() {
  vec2 round_ = normalize(v_round);
  // What a pixel covers of it, along and round: its clouds are read no finer, and drawn out along it by the speed.
  float along = fwidth(v_far);
  float about = length(fwidth(v_round));
  float drawn = max(u_drawn, 1.3 * along);
  float on = v_far + u_gone * u_slow;
  // (The circle they are read on lies aslant in their cube: along its sides it showed four corners.)
  float a = 0.5;
  float b = a * u_ribs;
  vec3 across = (SLANT_X * round_.x + SLANT_Y * round_.y) * a;
  float lod = log2(max(0.5, ${f(CLOUDS)} * max(a * about, b * drawn / float(TAPS))));
  vec4 n = vec4(0.0);
  vec4 fine = vec4(0.0);
  for (int k = 0; k < TAPS; k++) {
    float s = on + (float(k) / float(TAPS - 1) - 0.5) * drawn;
    n += textureLod(u_clouds, across + SLANT_Z * (s * b) + u_shift, lod);
    fine += textureLod(u_clouds, across.yzx * 2.7 + SLANT_Z.zxy * (s * b * 2.1) + u_shift.zxy, lod + 1.2);
  }
  n /= float(TAPS);
  fine /= float(TAPS);
  // Near the eye, drawn out by the speed, it is all fine streaks along it: read as such, far finer round it than along it.
  float stretch = 0.42 / (1.0 + 0.8 * max(0.0, u_drawn - 0.3));
  vec4 streaks = textureLod(u_clouds, across * 3.0 + SLANT_Z * (on * stretch) + u_shift.yzx, log2(max(0.5, ${f(CLOUDS)} * max(3.0 * a * about, stretch * along))));
  float fast = clamp(smoothstep(6.5, 0.8, v_far) * (0.45 + u_drawn), 0.0, 0.85);
  float body = mix(0.50 * n.r + 0.34 * fine.g + 0.16 * fine.a, 0.46 * n.r + 0.42 * streaks.r + 0.12 * streaks.a, fast);
  // (Hazier near the eye, where it goes by too fast to be seen.)
  float cloud = smoothstep(mix(0.36, 0.24, fast), mix(0.66, 0.84, fast), body);
  // (No cloud on the light that closes its end: read towards one point, they would cut it in slices.)
  float closed = smoothstep(0.0, 0.22, v_end);
  cloud = mix(cloud, 0.8, closed);
  // The bands above and below are the same clouds, but drawn out along the way far more than round it: fans from the middle of the view, torn at their edges.
  float fan = 0.0;
  float rag = n.b;
  if (u_open > 0.0) {
    float go = on * 0.085;
    float lodf = log2(max(0.5, ${f(CLOUDS)} * max(1.1 * a * about, 0.24 * along)));
    vec4 big = textureLod(u_clouds, across * 1.1 + SLANT_Z * go + u_shift.zyx, lodf);
    vec4 folds = textureLod(u_clouds, across.yzx * 2.6 + SLANT_Z.yzx * (go * 2.2) + u_shift, lodf + 1.2);
    vec4 lines = textureLod(u_clouds, across.zxy * 6.5 + SLANT_Z.zxy * (go * 2.9) + u_shift.yxz, lodf + 2.5);
    float b2 = 0.56 * big.r + 0.30 * folds.g + 0.14 * lines.a;
    fan = smoothstep(0.42, 0.70, b2);
    body = mix(body, b2, u_open);
    rag = mix(rag, big.b, u_open);
    cloud = mix(cloud, mix(fan, 0.8, closed), u_open);
  }
  // The bands of light: each has a crisp rim far from the eye, torn as the clouds are, and dies away towards it, whichever way it goes (as in the clip).
  float torn = (rag - 0.5) * 1.5 + (body - 0.5) * mix(2.4, 5.0, fast);
  float rims = 0.0;
  float tails = 0.0;
  for (int k = 0; k < ${BANDS}; k++) {
    float x = (v_far - u_bands[k].x + torn) / max(0.05, u_bands[k].y);
    rims += u_bands[k].z * exp(-x * x * (x > 0.0 ? 16.0 : 9.0));
    tails += u_bands[k].z * (x > 0.0 ? exp(-x * x * 16.0) : exp(1.45 * x));
  }
  // Its mouth: torn as the clouds are, its rim the brightest ring of all.
  float mouth = u_edge - v_far + torn * 0.5;
  rims += u_rim * 1.5 * exp(-mouth * mouth * 3.0);
  // The light at its end: on its wall from inside; little of it through it, where its last stretch is seen from outside, round a bend, and then none of the
  // end itself: it would be a disc beside the tube.
  float facing = dot(v_out, normalize(v_rel));
  float end = u_light * exp(-max(0.0, u_left - v_far) / 2.3) * mix(mix(0.12, 1.0, smoothstep(-0.3, 0.15, facing)) * (0.25 + 0.75 * u_seen), u_seen * u_seen, closed);
  float near = exp(-max(0.0, v_far) / 9.0);
  float e = u_glow * (0.22 + 0.78 * near) * (0.04 + 1.1 * cloud * cloud) + (rims * (0.7 + 3.6 * cloud) + tails * (0.05 + 2.3 * cloud * cloud)) * (1.0 - 0.5 * fast);
  // The bands above and below are lit by themselves, all along, a paler blue.
  e = mix(e, 0.6 * e + u_band.y * (0.25 + 0.75 * exp(-max(0.0, v_far) / 14.0)) * (0.02 + 1.25 * cloud * cloud), u_open);
  // (Here and there a deeper blue, as in the clip.)
  vec3 hue = mix(vec3(0.045 + 0.012 * e, 0.45, 1.00), vec3(0.12, 0.20, 1.05), 0.75 * smoothstep(0.64, 0.80, rag));
  hue = mix(hue, mix(vec3(0.42, 0.62, 1.0), vec3(0.38, 0.51, 1.0), smoothstep(0.50, 0.72, rag)), u_open * u_band.z);
  vec3 lit = e * hue + end * (0.6 + 3.4 * cloud) * vec3(0.8, 0.95, 1.0);
  // (The haze it is in, with holes where the night shows.)
  lit += vec3(0.0, 0.052, 0.034) * smoothstep(0.34, 0.62, n.b) * (1.0 - u_open);
  // Its far part, seen from outside as it winds away: a pale ribbon.
  lit += vec3(0.0, 0.062, 0.088) * (0.5 + cloud) * smoothstep(14.0, 38.0, v_far) * smoothstep(0.0, 55.0, u_left - v_far) * smoothstep(230.0, 80.0, v_far) * (1.0 - u_open);
  // How much of what is behind it it hides: more where one looks along it.
  float hides = u_thick * (0.22 + 0.78 * cloud) * (1.0 - 0.4 * smoothstep(20.0, 70.0, v_far));
  hides = mix(1.0 - pow(1.0 - clamp(hides, 0.0, 0.96), clamp(0.6 / max(abs(facing), 0.05), 0.6, 1.8)), 0.96 * u_seen, closed);
  // (None of it right at the eye: it would cut the view.)
  float there = u_much * smoothstep(0.05, 0.4, length(v_rel));
  // Nothing of it past its mouth; its two sides open, the more so the less cloud there is: their edges are its own.
  there *= smoothstep(-0.5, 0.5, mouth);
  float up = abs(dot(round_, u_top));
  // (The bands fray out before its end, a light of its own there, not a disc that closes it.)
  there *= mix(1.0, smoothstep(0.02, 0.0, v_end) * smoothstep(0.1, 1.0, (u_left - v_far + torn * 1.5) / min(7.0, 0.6 * u_left)), u_open);
  there *= mix(smoothstep(-0.16, 0.16, up - mix(-0.6, 1.0 - 0.21 * u_band.x, u_open) + (rag - 0.5) * 0.5 + (body - 0.5) * 0.8), 1.0, closed);
  o = vec4(lit, hides) * there;
}`;

/**
 * Fine dashes of light along the tube, all round the eye: as one steps in, running into the tunnel as one's matter does, few past its mouth; then specks rushing past one
 * all the way, as long as they go in a camera's exposure. `u_fast`: how fast they go, radii a second, the least and how much more (below 0: coming at one); `u_reach`: over
 * how long a stretch of it they go round; `u_long`: how long they are, radii, and how much longer, or (below 0) for how long they show, s.
 */
const STREAK_VS = `${HEAD}
${RINGS_GLSL}
uniform float u_time;
uniform float u_much;
uniform vec2 u_px;
uniform vec2 u_fast;
uniform float u_reach;
uniform vec2 u_long;
out vec2 v_at;
out float v_light;
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
vec3 on(float far, float r, float turn) {
  float i = numberAt(far);
  return seenAt(ringAt(i, 0) + r * (ringAt(i, 1) * cos(turn) + ringAt(i, 2) * sin(turn)));
}
void main() {
  float id = float(gl_InstanceID);
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  // (The specks along its wall: near its middle they would pile up far ahead.)
  float r = u_fast.x < 0.0 ? 0.62 + 0.35 * sqrt(hash(id + 0.5)) : 0.28 + 0.68 * sqrt(hash(id + 0.5));
  float turn = 6.2831853 * hash(id + 211.7);
  float fast = u_fast.x + u_fast.y * hash(id + 77.1);
  float far = mod(hash(id + 431.3) * u_reach + fast * u_time, u_reach) - 2.0;
  float long_ = u_long.x < 0.0 ? abs(fast) * -u_long.x : u_long.x + u_long.y * hash(id + 19.9);
  vec3 a = on(far, r, turn);
  vec3 b = on(far + long_, r, turn);
  // (Cut where it goes behind the eye.)
  float near = 0.06;
  v_light = a.z < near && b.z < near ? 0.0 : 1.0;
  if (a.z < near) a = mix(a, b, (near - a.z) / max(1e-4, b.z - a.z));
  if (b.z < near) b = mix(b, a, (near - b.z) / max(1e-4, a.z - b.z));
  vec4 p = laid(a);
  vec4 q = laid(b);
  vec2 way = (q.xy / q.w - p.xy / p.w) * u_px;
  vec2 across = length(way) > 1e-3 ? normalize(vec2(-way.y, way.x)) : vec2(0.0, 1.0);
  vec4 at = c.x < 0.5 ? p : q;
  at.xy += across * (c.y - 0.5) * 2.0 * (0.55 + 0.55 * hash(id + 5.0)) * max(1.0, u_px.y / 270.0) / u_px * at.w;
  v_at = vec2(c.x, c.y * 2.0 - 1.0);
  // (Coming at one, seen only once near: far ahead they were a sprinkle of dots in the middle of the view.)
  float seen = u_fast.x < 0.0 ? smoothstep(7.0, 3.0, far) : smoothstep(u_reach - 2.5, u_reach * 0.23, far);
  v_light *= u_much * (0.13 + 0.42 * hash(id + 61.0) * hash(id + 61.0)) * seen * smoothstep(-2.0, -0.5, far);
  gl_Position = at;
}`;
const STREAK_FS = `${HEAD}
in vec2 v_at;
in float v_light;
out vec4 o;
void main() {
  float e = v_light * smoothstep(0.0, 0.35, v_at.x) * smoothstep(1.0, 0.7, v_at.x) * (1.0 - v_at.y * v_at.y);
  o = vec4(vec3(0.50, 0.86, 1.0) * e, 0.0);
}`;

/** The stars outside, in a box that goes on round the eye, drawn out by how far they go in a camera's exposure (`u_trail`, radii); a few far clouds and clusters among them. */
const STAR_VS = `${HEAD}
uniform mat3 u_eye;
uniform vec2 u_wide;
uniform vec2 u_px;
uniform vec3 u_travelled;
uniform vec3 u_goes;
uniform float u_trail;
uniform float u_much;
uniform float u_dpr;
uniform sampler2D u_wall;
out vec2 v_at;
out vec3 v_light;
out float v_kind;
vec3 hash3(float n) { return fract(sin(vec3(n, n + 57.31, n + 113.7) * vec3(12.9898, 78.233, 37.719)) * 43758.5453); }
void main() {
  float id = float(gl_InstanceID);
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  vec3 h = hash3(id * 1.371 + 3.1);
  vec3 h2 = hash3(id * 2.117 + 41.7);
  bool cloud = gl_InstanceID < ${FAR_CLOUDS};
  vec3 p = mod(h * ${f(2 * BOX)} - u_travelled, ${f(2 * BOX)}) - ${f(BOX)};
  // (None in the tube's own way.)
  float off = length(p - u_goes * dot(p, u_goes));
  float far = length(p);
  vec3 q = vec3(dot(p, u_eye[0]), dot(p, u_eye[1]), dot(p, u_eye[2]));
  bool flares = !cloud && h2.x > 0.994;
  float bright = cloud ? 0.5 + 0.5 * h2.x : flares ? 1.5 : pow(h2.x, 9.0) * 0.9 + 0.36 + 0.3 * h2.z;
  v_light = vec3(0.0);
  v_at = c;
  v_kind = cloud ? 1.0 : flares ? 2.0 : 0.0;
  gl_Position = vec4(0.0, 0.0, 0.0, -1.0);
  if (q.z < 0.5 || off < 1.6) return;
  vec2 at = q.xy / q.z / u_wide;
  vec2 size = cloud ? vec2(1.4 + 3.2 * h2.y) / q.z / u_wide : vec2((flares ? 9.0 : 1.7 + 0.8 * h2.y) * u_dpr) / u_px;
  // (Where it was a moment before: drawn out from there.)
  vec3 w = q + u_trail * vec3(dot(u_goes, u_eye[0]), dot(u_goes, u_eye[1]), dot(u_goes, u_eye[2]));
  vec2 trail = cloud || w.z < 0.5 ? vec2(0.0) : (at - w.xy / w.z / u_wide) * 0.5;
  float long_ = length(trail * u_px);
  vec2 way = long_ > 0.01 ? normalize(trail * u_px) : vec2(1.0, 0.0);
  vec2 turned = way * c.x * (1.0 + long_ / max(1.0, size.x * u_px.x)) + vec2(-way.y, way.x) * c.y;
  gl_Position = vec4(at + trail + turned * size, 0.0, 1.0);
  float shows = u_much * bright * smoothstep(${f(BOX)}, ${f(0.6 * BOX)}, far) / (1.0 + long_ / max(1.0, size.x * u_px.x) * 0.5);
  // (As much as the wall before it lets through.)
  float hidden = textureLod(u_wall, at * 0.5 + 0.5, 2.0).a;
  shows *= 1.0 - 0.75 * hidden;
  v_light = shows * (cloud ? mix(vec3(0.34, 0.30, 0.36), vec3(0.36, 0.22, 0.14), h2.z) * 0.5 : mix(vec3(0.62, 0.85, 1.0), vec3(1.0, 0.95, 0.86), h2.z * h2.z));
}`;
const STAR_FS = `${HEAD}
in vec2 v_at;
in vec3 v_light;
in float v_kind;
out vec4 o;
void main() {
  float r = dot(v_at, v_at);
  float e = v_kind > 1.5 ? exp(-r * 60.0) + 0.25 * exp(-r * 9.0) + 0.5 * (exp(-v_at.y * v_at.y * 900.0) + exp(-v_at.x * v_at.x * 900.0)) * exp(-r * 6.0) : v_kind > 0.5 ? 0.55 * exp(-r * 4.5) + 1.6 * exp(-r * 160.0) : exp(-r * 2.6);
  // (Nothing at its square's edge.)
  o = vec4(v_light * e * smoothstep(1.0, 0.7, r), 0.0);
}`;

/** The light at the end of the two bands, seen from far: a point that grows, white, its glow round it, a few short rays (as in season 1). Between them there is no wall to hide it. */
const LIGHT_FS = `${HEAD}
uniform vec2 u_at;
uniform float u_size;
uniform float u_shape;
uniform float u_much;
in vec2 v_uv;
out vec4 o;
void main() {
  vec2 d = (v_uv * 2.0 - 1.0) * vec2(u_shape, 1.0) - u_at;
  float r = length(d) / u_size;
  float turn = atan(d.y, d.x);
  float rays = (pow(abs(cos(2.0 * turn + 0.3)), 60.0) + 0.6 * pow(abs(cos(2.0 * turn + 1.08)), 80.0)) * exp(-r * 0.75);
  float core = 8.0 * exp(-r * r * 5.0);
  float glow = 0.8 / (r * r + 0.4) + (0.10 + 0.9 * u_size) * exp(-dot(d, d) / (0.16 + 3.0 * u_size * u_size)) + 1.2 * rays;
  o = vec4((core * vec3(0.92, 0.98, 1.0) + glow * vec3(0.42, 0.68, 1.0)) * u_much, 0.0);
}`;

const FULL_VS = `${HEAD}
out vec2 v_uv;
void main() {
  v_uv = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0;
  gl_Position = vec4(v_uv * 2.0 - 1.0, 0.0, 1.0);
}`;
/** The wall's light, with what spills round it, exposed. */
const SHOWN_FS = `${HEAD}
uniform sampler2D u_wall;
uniform float u_gain;
uniform float u_flood;
uniform float u_open;
in vec2 v_uv;
out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
void main() {
  vec3 e = texture(u_wall, v_uv).rgb + 0.10 * textureLod(u_wall, v_uv, 3.0).rgb + 0.12 * textureLod(u_wall, v_uv, 5.0).rgb;
  // (The light at the end floods all of it: more light, not a white laid over it, so that it goes by cyan.)
  e = e * u_gain * (1.0 + 1.6 * u_flood) + u_flood * (0.35 + dot(textureLod(u_wall, v_uv, 6.0).rgb, vec3(0.2, 0.4, 0.4)) * u_gain) * mix(vec3(0.30, 0.85, 1.10), vec3(0.42, 0.70, 1.10), u_open);
  vec3 c = 1.0 - exp(-(e + vec3(0.0, 0.016, 0.010)));
  // (Its darkest slopes without steps.)
  o = vec4(c + (hash(gl_FragCoord.xy) - 0.5) / 255.0, 1.0);
}`;
/**
 * One's last view over it all, and the white: bleached as by too much light, then breaking up into fine dashes, what is ahead (to the right) first, each of the
 * colour of where it comes from, drawn out longer and longer until all of it is streaks (as in the clip).
 */
const PICTURE_FS = `${HEAD}
uniform sampler2D u_was;
uniform float u_has;
uniform float u_picture;
uniform float u_smear;
uniform float u_closer;
uniform float u_slid;
uniform float u_white;
uniform float u_time;
in vec2 v_uv;
out vec4 o;
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
// (Its rows from the top, as a picture's are; coming up at one.)
vec3 wasAt(vec2 at, float lod) {
  vec2 p = 0.5 + (at - 0.5) / u_closer;
  return mix(vec3(0.16, 0.36, 0.52), textureLod(u_was, vec2(p.x, 1.0 - p.y), lod).rgb, u_has);
}
// Dashes of light, in so many lines over the view: how long (of its width), how fast they run; how bright it is here, and where this one comes from.
vec2 dashIn(float x, float row, float lines, float long_, float fast) {
  float own = hash(vec2(row, lines));
  float run = x / (long_ * (0.55 + 0.9 * own)) - u_time * fast * (0.6 + 0.8 * own) + 17.0 * own;
  float cell = floor(run);
  float in_ = run - cell;
  float v = hash(vec2(cell, row + lines));
  return vec2(v * v * v * smoothstep(0.0, 0.2, in_) * smoothstep(1.0, 0.45, in_), own);
}
vec2 dashAt(vec2 at, float lines, float long_, float fast) {
  float y = at.y * lines;
  float row = floor(y);
  // (One line into the next: aslant, each would break into steps.)
  return mix(dashIn(at.x, row, lines, long_, fast), dashIn(at.x, row + 1.0, lines, long_, fast), smoothstep(0.25, 0.75, y - row));
}
void main() {
  vec3 c = vec3(0.0);
  float a = 0.0;
  if (u_picture > 0.0) {
    vec3 was = wasAt(v_uv, 0.0);
    float spill = dot(wasAt(v_uv, 5.5), vec3(0.3, 0.5, 0.2));
    float lum = dot(was, vec3(0.3, 0.5, 0.2));
    // Too much light: its brights white, a cyan glow round them, its darks a slate blue.
    vec3 hot = 1.0 - exp(-(0.20 + 2.3 * lum * lum + 0.9 * lum + 1.5 * spill * spill + 0.5 * spill) * vec3(0.55, 1.15, 1.75));
    c = hot;
    // How far it has broken up here: what is ahead goes first.
    float gone = smoothstep(0.0, 1.0, 2.1 * u_smear - 1.1 * (1.0 - v_uv.x) + 0.16 * (spill - 0.5));
    if (gone > 0.0) {
      // (The lines a little aslant, closing in ahead, the more so as the eye turns that way and leaves them to its left.)
      vec2 at = vec2(v_uv.x + u_slid, 0.6 + (v_uv.y - 0.6) * (1.0 + (0.10 + 0.9 * u_slid) * (v_uv.x + 0.4)));
      // (As long all over the view, longer and longer: were they longer here than there, their ends would draw lines across.)
      float long_ = mix(0.014, 0.13, u_smear * u_smear);
      vec2 fine = dashAt(at, 470.0, long_, 1.4);
      vec2 wide = dashAt(at, 270.0, 1.7 * long_, 0.9);
      // What they are the light of: the picture drawn out behind them.
      vec3 sum = vec3(0.0);
      for (int k = 0; k < 6; k++) sum += wasAt(vec2(at.x - gone * (0.02 + 0.30 * (float(k) + fine.y) / 6.0), at.y), 3.0 + 1.5 * gone);
      float from = dot(sum / 6.0, vec3(0.3, 0.5, 0.2));
      vec3 drawn = 1.0 - exp(-(0.20 + 1.1 * from + 1.3 * from * from) * mix(vec3(0.42, 0.95, 1.55), vec3(0.16, 0.52, 1.10), gone));
      float glints = fine.x * 1.5 + wide.x * 0.9;
      drawn *= 0.80 + 0.20 * fine.y;
      drawn += glints * (0.16 + 1.0 * from) * vec3(0.55, 0.92, 1.0);
      c = mix(c, drawn, gone);
    }
    a = u_picture;
    // (It goes as light does: its whites through cyan and blue to the dark, over the tunnel it uncovers.)
    c = 1.0 - pow(1.0 - min(c, vec3(0.985)), vec3(a * a));
  }
  o = mix(vec4(c, a), vec4(1.0), u_white);
}`;

const PROGRAMS = {
  tube: [TUBE_VS, TUBE_FS],
  streak: [STREAK_VS, STREAK_FS],
  slit: [HEAD + RINGS_GLSL + SLIT_VS, HEAD + SLIT_FS],
  star: [STAR_VS, STAR_FS],
  light: [FULL_VS, LIGHT_FS],
  shown: [FULL_VS, SHOWN_FS],
  picture: [FULL_VS, PICTURE_FS],
} as const;
/** Every program of it (the tests of the shaders' sources read them). */
export const WORMHOLE_SOURCES = Object.values(PROGRAMS);

/** The textures' units. */
const UNIT = { rings: 0, clouds: 1, wall: 2, was: 3 } as const;

export class WormholeRenderer {
  private readonly gl: WebGL2RenderingContext;
  private readonly refs: Record<keyof typeof PROGRAMS, ProgramRef>;
  private programs: Record<keyof typeof PROGRAMS, Program> | null = null;
  private readonly mesh: { vao: WebGLVertexArrayObject; count: number };
  private readonly none: WebGLVertexArrayObject;
  private readonly rings: WebGLTexture;
  private readonly clouds: WebGLTexture;
  private readonly wall: { texture: WebGLTexture; frame: WebGLFramebuffer; float: boolean; w: number; h: number };
  private was: WebGLTexture | null = null;

  constructor(canvas: HTMLCanvasElement | OffscreenCanvas) {
    const gl = canvas.getContext('webgl2', { alpha: true, premultipliedAlpha: true, antialias: false, depth: false, stencil: false, powerPreference: 'high-performance' }) as WebGL2RenderingContext | null;
    if (!gl) throw new Error('no WebGL2');
    this.gl = gl;
    const setup = (p: Program) => {
      for (const [name, unit] of [['u_rings', UNIT.rings], ['u_clouds', UNIT.clouds], ['u_wall', UNIT.wall], ['u_was', UNIT.was]] as const) if (p.u[name]) gl.uniform1i(p.u[name], unit);
    };
    this.refs = Object.fromEntries(Object.entries(PROGRAMS).map(([k, [vs, fs]]) => [k, requestProgram(gl, vs, fs, setup)])) as Record<keyof typeof PROGRAMS, ProgramRef>;
    this.mesh = this.tube();
    this.none = gl.createVertexArray();
    this.rings = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + UNIT.rings);
    gl.bindTexture(gl.TEXTURE_2D, this.rings);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, RINGS.many, ROWS);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    this.clouds = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + UNIT.clouds);
    gl.bindTexture(gl.TEXTURE_3D, this.clouds);
    gl.texStorage3D(gl.TEXTURE_3D, Math.log2(CLOUDS) + 1, gl.RGBA8, CLOUDS, CLOUDS, CLOUDS);
    gl.texSubImage3D(gl.TEXTURE_3D, 0, 0, 0, 0, CLOUDS, CLOUDS, CLOUDS, gl.RGBA, gl.UNSIGNED_BYTE, cloudsOf(1));
    gl.generateMipmap(gl.TEXTURE_3D);
    gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R]) gl.texParameteri(gl.TEXTURE_3D, side, gl.REPEAT);
    // (Light adds up past 1: halves where the card draws into them, else bytes holding so much less of it, `gain`.)
    const float = !!(gl.getExtension('EXT_color_buffer_float') ?? gl.getExtension('EXT_color_buffer_half_float'));
    this.wall = { texture: gl.createTexture(), frame: gl.createFramebuffer(), float, w: 0, h: 0 };
  }

  /** Its programs are there: it draws from then on. */
  get ready(): boolean {
    this.programs ??= resolveAll(this.refs).programs;
    return this.programs !== null;
  }
  get failed(): boolean {
    return Object.values(this.refs).some((r) => r.failed) || this.gl.isContextLost();
  }

  /** The tube's mesh: a ring's number, how far round; its far end first, so that what is nearer is laid over it. */
  private tube() {
    const { gl } = this;
    const at = new Float32Array(2 * RINGS.many * (ROUND + 1));
    for (let i = 0, o = 0; i < RINGS.many; i++) for (let j = 0; j <= ROUND; j++) at.set([i, j / ROUND], 2 * o++);
    const index = new Uint16Array(6 * (RINGS.many - 1) * ROUND);
    for (let i = RINGS.many - 2, o = 0; i >= 0; i--)
      for (let j = 0; j < ROUND; j++, o += 6) {
        const a = i * (ROUND + 1) + j;
        const b = a + ROUND + 1;
        index.set([a, b, a + 1, a + 1, b, b + 1], o);
      }
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, at, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, index, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    return { vao, count: index.length };
  }

  /** All white, whatever is ready of it: what the page shows till one's last view is there. */
  white(width: number, height: number): void {
    const { gl } = this;
    if (gl.canvas.width !== width || gl.canvas.height !== height) Object.assign(gl.canvas, { width, height });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.clearColor(1, 1, 1, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  /** One's last view, to be broken up into streaks (none: a plain blue). */
  setPicture(picture: ImageBitmap | HTMLCanvasElement | null): void {
    const { gl } = this;
    if (this.was) gl.deleteTexture(this.was);
    this.was = null;
    if (!picture) return;
    this.was = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + UNIT.was);
    gl.bindTexture(gl.TEXTURE_2D, this.was);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, picture);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.MIRRORED_REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  }

  private sized(w: number, h: number) {
    const { gl, wall } = this;
    if (wall.w === w && wall.h === h) return;
    gl.activeTexture(gl.TEXTURE0 + UNIT.wall);
    gl.deleteTexture(wall.texture);
    wall.texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, wall.texture);
    gl.texStorage2D(gl.TEXTURE_2D, Math.floor(Math.log2(Math.max(w, h))) + 1, wall.float ? gl.RGBA16F : gl.RGBA8, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.bindFramebuffer(gl.FRAMEBUFFER, wall.frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, wall.texture, 0);
    // (A card that says it draws into halves and doesn't: bytes.)
    if (wall.float && gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) {
      wall.float = false;
      [wall.w, wall.h] = [0, 0];
      this.sized(w, h);
      return;
    }
    [wall.w, wall.h] = [w, h];
  }

  /** Draws it at `width` by `height` real pixels (`dpr` of them a page's). */
  draw(view: TripView, p: WormholeParams, width: number, height: number, dpr: number): void {
    const { gl } = this;
    if (gl.canvas.width !== width || gl.canvas.height !== height) Object.assign(gl.canvas, { width, height });
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.CULL_FACE);
    gl.enable(gl.BLEND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    // (All white at its end, less and less of it: the page under it comes out of that.)
    if (view.there < 1) {
      gl.clearColor(view.there, view.there, view.there, view.there);
      gl.clear(gl.COLOR_BUFFER_BIT);
      return;
    }
    if (!this.ready) return;
    const { tube, streak, slit, star, light, shown, picture } = this.programs!;
    const scale = Math.min(SOFT.scale, SOFT.most / Math.max(width, height));
    const [w, h] = [Math.max(2, Math.round(width * scale)), Math.max(2, Math.round(height * scale))];
    this.sized(w, h);
    const tall = Math.tan((p.wide * Math.PI) / 360);
    const wide = [tall * (width / height), tall] as const;
    gl.activeTexture(gl.TEXTURE0 + UNIT.rings);
    gl.bindTexture(gl.TEXTURE_2D, this.rings);
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, RINGS.many, ROWS, gl.RGBA, gl.FLOAT, view.rings);
    gl.activeTexture(gl.TEXTURE0 + UNIT.clouds);
    gl.bindTexture(gl.TEXTURE_3D, this.clouds);
    const gain = this.wall.float ? 1 : 4;
    // (The stars that close in, twice: into the wall's light, soft, for what spills round them, then crisp over the whole.)
    const closing = (half: readonly [number, number], much: number) => {
      gl.useProgram(slit.program);
      gl.uniformMatrix3fv(slit.u.u_eye!, false, view.eye);
      gl.uniform2f(slit.u.u_wide!, ...wide);
      gl.uniform1f(slit.u.u_since!, view.slit);
      gl.uniform1ui(slit.u.u_own!, view.which);
      gl.uniform2f(slit.u.u_px!, ...half);
      gl.uniform1f(slit.u.u_thick!, Math.max(1, (half[1] / 540) * 1.9 * p.slitThick));
      gl.uniform1f(slit.u.u_much!, much * p.slitBright);
      gl.uniform2f(slit.u.u_tilt!, Math.cos(view.lean), -Math.sin(view.lean));
      gl.uniform1f(slit.u.u_stream!, view.stream);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, STARS_LIT + (view.stream > 0 ? STREAM.many : 0));
    };
    // (The light's own dashes as one steps in; the specks rushing past.)
    const dashes = (much: number, fast: readonly [number, number], reach: number, long: readonly [number, number], many: number) => {
      gl.useProgram(streak.program);
      gl.uniformMatrix3fv(streak.u.u_eye!, false, view.eye);
      gl.uniform2f(streak.u.u_wide!, ...wide);
      gl.uniform2f(streak.u.u_px!, w / 2, h / 2);
      gl.uniform1f(streak.u.u_time!, view.time);
      gl.uniform1f(streak.u.u_much!, much);
      gl.uniform2f(streak.u.u_fast!, ...fast);
      gl.uniform1f(streak.u.u_reach!, reach);
      gl.uniform2f(streak.u.u_long!, ...long);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, many);
    };

    // The wall's light, what is far first.
    gl.activeTexture(gl.TEXTURE0 + UNIT.wall);
    gl.bindTexture(gl.TEXTURE_2D, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.wall.frame);
    gl.viewport(0, 0, w, h);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    if (view.white < 1 && view.edge > RINGS.from) {
      gl.useProgram(tube.program);
      gl.uniformMatrix3fv(tube.u.u_eye!, false, view.eye);
      gl.uniform2f(tube.u.u_wide!, ...wide);
      gl.uniform1f(tube.u.u_gone!, view.gone % 4096);
      gl.uniform1f(tube.u.u_left!, view.left);
      gl.uniform1f(tube.u.u_drawn!, view.drawn);
      gl.uniform1f(tube.u.u_light!, view.light);
      gl.uniform1f(tube.u.u_seen!, view.seen);
      gl.uniform1f(tube.u.u_glow!, p.glow);
      gl.uniform1f(tube.u.u_thick!, p.thick);
      gl.uniform1f(tube.u.u_ribs!, p.ribs);
      gl.uniform3fv(tube.u.u_bands!, view.bands);
      gl.uniform1f(tube.u.u_edge!, view.edge);
      gl.uniform1f(tube.u.u_rim!, view.rim * p.bright);
      gl.uniform1f(tube.u.u_open!, view.open);
      gl.uniform2f(tube.u.u_flat!, ...view.flat);
      gl.uniform2f(tube.u.u_top!, ...view.top);
      gl.uniform3f(tube.u.u_band!, p.bandsWide, p.bandsGlow, p.bandsPale);
      gl.uniform3fv(tube.u.u_across!, view.level.subarray(0, 3));
      gl.uniform3fv(tube.u.u_upright!, view.level.subarray(3, 6));
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.bindVertexArray(this.mesh.vao);
      for (const wall of WALLS) {
        gl.uniform1f(tube.u.u_shell!, wall.wide);
        gl.uniform1f(tube.u.u_much!, wall.much);
        gl.uniform3f(tube.u.u_shift!, wall.at[0], wall.at[1], wall.at[2]);
        gl.uniform1f(tube.u.u_slow!, wall.slow);
        gl.drawElements(gl.TRIANGLES, this.mesh.count, gl.UNSIGNED_SHORT, 0);
      }
    }
    if (view.white < 1) {
      gl.bindVertexArray(this.none);
      gl.blendFunc(gl.ONE, gl.ONE);
      if (view.slit >= 0) closing([w / 2, h / 2], 0.4 / gain);
      const [right, up, ahead] = view.end;
      if (view.light * view.open > 0.001 && ahead > 0.05) {
        gl.useProgram(light.program);
        gl.uniform2f(light.u.u_at!, right / ahead / tall, up / ahead / tall);
        gl.uniform1f(light.u.u_size!, 0.6 / (Math.max(1, view.left) * tall));
        gl.uniform1f(light.u.u_shape!, width / height);
        gl.uniform1f(light.u.u_much!, (view.light * view.open) / gain);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      }
      if (view.streaks > 0.01) dashes(view.streaks, [6, 9], 13, [0.1, 0.28], STREAKS);
      if (view.specks > 0.01) dashes(view.specks, [-1.1 * p.speed, -0.7 * p.speed], 28, [-Math.max(p.exposure, 1 / 60), 0], SPECKS);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, width, height);
    gl.activeTexture(gl.TEXTURE0 + UNIT.wall);
    gl.bindTexture(gl.TEXTURE_2D, this.wall.texture);
    gl.bindVertexArray(this.none);
    if (view.white < 1) {
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.disable(gl.BLEND);
      gl.useProgram(shown.program);
      gl.uniform1f(shown.u.u_gain!, gain);
      // (Between the bands the light's own glow does most of it.)
      gl.uniform1f(shown.u.u_flood!, view.flood * (1 - 0.7 * view.open));
      gl.uniform1f(shown.u.u_open!, view.open);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.useProgram(star.program);
      gl.uniformMatrix3fv(star.u.u_eye!, false, view.eye);
      gl.uniform2f(star.u.u_wide!, ...wide);
      gl.uniform2f(star.u.u_px!, width / 2, height / 2);
      gl.uniform3fv(star.u.u_travelled!, view.travelled);
      gl.uniform3fv(star.u.u_goes!, view.goes);
      gl.uniform1f(star.u.u_trail!, Math.max(0.35, p.speed * 0.9 * Math.max(p.exposure, 1 / 60) * (1 + view.open)));
      gl.uniform1f(star.u.u_much!, p.stars * view.night);
      gl.uniform1f(star.u.u_dpr!, dpr);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, STARS);
      if (view.slit >= 0) closing([width / 2, height / 2], 1);
    }
    if (view.picture > 0 || view.white > 0) {
      gl.activeTexture(gl.TEXTURE0 + UNIT.was);
      gl.bindTexture(gl.TEXTURE_2D, this.was);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.useProgram(picture.program);
      gl.uniform1f(picture.u.u_has!, this.was ? 1 : 0);
      gl.uniform1f(picture.u.u_picture!, view.picture);
      gl.uniform1f(picture.u.u_smear!, view.smear);
      gl.uniform1f(picture.u.u_closer!, view.closer);
      gl.uniform1f(picture.u.u_slid!, view.turned / (2 * Math.atan(wide[0])));
      gl.uniform1f(picture.u.u_white!, view.white);
      gl.uniform1f(picture.u.u_time!, view.time);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    }
    gl.bindVertexArray(null);
  }

  dispose(): void {
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
