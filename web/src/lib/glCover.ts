// The patches of soil, the water and the snow on the near ground, as the graphics card draws them (lib/groundCover.ts has
// what and where; lib/glGround.ts draws them among its passes): one shader each over the ground's box, reading its relief
// from a small texture. The water's is drawn as it moves; the soil's and the snow's once into a texture, again when the
// snow or the light on them changes.
import { SOAKED, SOILS } from './groundCover.ts';
import { ZERO_GLSL } from './glProgram.ts';

/** The ground's perspective (lib/puddles.ts), its clip, its relief, and the noises both take. */
const GROUND_GLSL = `
uniform sampler2D u_clipTex;
uniform vec4 u_clipBox;
uniform highp sampler2D u_field;
// The relief's grid: its corner, its steps (px); how many points across and down (none: no relief).
uniform vec4 u_grid;
uniform vec2 u_cells;
// The ground's far edge, its depth down the screen, the view's middle (px), its seed.
uniform vec4 u_plane;

float clipAt(vec2 p) {
  vec2 uv = vec2((p.x - u_clipBox.x) / u_clipBox.z, 1.0 - (p.y - u_clipBox.y) / u_clipBox.w);
  return uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0 ? 0.0 : textureLod(u_clipTex, uv, 0.0).r;
}
// Where a point of the screen is on the ground (across, away: px at its far edge), how big things are there, how flat.
vec4 ground(vec2 p) {
  float n = clamp((p.y - u_plane.x) / u_plane.y, 0.0, 1.0);
  float m = 1.0 + 1.2 * n;
  return vec4((p.x - u_plane.z) / m, -9.615 * u_plane.y * log((1.0 + 2.5 * n) / m), m, 0.08 + 0.2 * n);
}
float hash2(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
float vnoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), f.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), f.x), f.y);
}`;

// Patches of moss, lichen, silt, bare earth: where a noise as wide as they are is low, their edges frayed by clods and
// tufts; flat colours, as all the scene's drawing (the owner's rule: "keep some coherent art style", nothing photographic).
export const FS_SOIL = `#version 300 es
precision highp float;
in vec2 v_pos;
${ZERO_GLSL}
${GROUND_GLSL}
uniform int u_count;
uniform vec4 u_soil[${SOILS}];
uniform vec2 u_cutAt[${SOILS}];
out vec4 o;

void main() {
  float cut = clipAt(v_pos);
  if (cut <= 0.0) discard;
  vec4 g = ground(v_pos);
  vec2 q = g.xy + 3.1 * u_plane.w;
  // (Far off the clods are thinner than a pixel.)
  float near = clamp(12.0 * g.z * g.w / 2.5 - 0.35, 0.0, 1.0);
  float clods = mix(0.5, 0.65 * vnoise(q / 12.0) + 0.35 * vnoise(q / 5.2 + 11.0), near) - 0.5;
  vec4 sum = vec4(0.0);
  for (int i = 0; i < ${SOILS} + u_zero; i++) {
    if (i >= u_count) break;
    vec2 s = u_cutAt[i];
    vec2 p = q / (3.4 * s.x) + 31.7 * float(i + 1);
    float n = 0.68 * vnoise(p) + 0.32 * vnoise(p * 2.6 + 5.0) + 0.3 * clods;
    float a = u_soil[i].a * smoothstep(0.03, -0.012, n - s.y);
    sum = vec4(u_soil[i].rgb, 1.0) * a + sum * (1.0 - a);
  }
  o = sum * cut;
}`;

export const FS_WATER = `#version 300 es
precision highp float;
in vec2 v_pos;
${GROUND_GLSL}
// What lies beyond it (lib/glCompositor.ts's mirror), the scene it covers (px), its texels a px (0: no mirror); the
// screen's px a px of the scene.
uniform sampler2D u_mirror;
uniform vec4 u_mirrorOf;
// Its level, the line things are mirrored about (px); its rings, how ruffled it is.
uniform vec4 u_water;
// The rings' moment, how far its ripples have gone (right, away), how frozen it is.
uniform vec4 u_time;
uniform vec3 u_bed;
uniform vec3 u_sky;
uniform vec3 u_frost;
// How much of its soaked shores shows (none once the wind has blown it away).
uniform float u_shore;
out vec4 o;

// The relief, smoothed (a cubic B-spline over its grid, in four reads).
float relief(vec2 p) {
  vec2 st = (p - u_grid.xy) / u_grid.zw;
  vec2 i = floor(st);
  vec2 f = st - i;
  vec2 f2 = f * f;
  vec2 f3 = f2 * f;
  vec2 w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  vec2 w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  vec2 w3 = f3 / 6.0;
  vec2 g0 = w0 + w1;
  vec2 g1 = 1.0 - g0;
  vec2 a = (i - 0.5 + w1 / g0) / u_cells;
  vec2 b = (i + 1.5 + w3 / g1) / u_cells;
  return g0.y * (g0.x * textureLod(u_field, a, 0.0).r + g1.x * textureLod(u_field, vec2(b.x, a.y), 0.0).r) + g1.y * (g0.x * textureLod(u_field, vec2(a.x, b.y), 0.0).r + g1.x * textureLod(u_field, b, 0.0).r);
}
// The rings of the drops that land on it, one to a cell now and then: thin lines, fading as they open.
float rings(vec2 q) {
  vec2 id = floor(q);
  float k = u_time.x + hash2(id + 3.7);
  float life = fract(k);
  vec2 key = id + 0.61 * mod(floor(k), 89.0);
  if (hash2(key) >= u_water.z) return 0.0;
  float r = length(q - id - 0.35 - 0.3 * vec2(hash2(key + 5.1), hash2(key + 9.7)));
  return smoothstep(0.05, 0.022, abs(r - 0.04 - 0.3 * life)) * (1.0 - life);
}
vec3 mirrored(vec2 p, float lod) {
  return textureLod(u_mirror, vec2(p.x / u_mirrorOf.x, 1.0 - clamp(p.y / u_mirrorOf.y, 0.002, 0.998)), lod).rgb;
}
// Its plain colour there: that height of what it mirrors alone, from wide about.
vec3 wide(vec2 p) {
  return 0.25 * (mirrored(p - vec2(260.0, 0.0), 4.6) + mirrored(p - vec2(85.0, 0.0), 4.6) + mirrored(p + vec2(85.0, 0.0), 4.6) + mirrored(p + vec2(260.0, 0.0), 4.6));
}
// Its ripples, as the sea's (lib/glSea.ts): low strokes, flat, pointed at both ends, in rows that bow, one to a place now
// and then; each comes, drifts with the wind and goes. How much of one is here, its own number, where its middle is (px
// across at the ground's far edge).
vec3 ripple(float rows, float x, float broad, float tall, float share, float salt) {
  float row = floor(rows);
  float off = 9.0 * hash2(vec2(row, salt)) - 0.5 * u_time.y * 58.0 / broad;
  float at = x / broad + off;
  vec2 id = vec2(floor(at), row + salt);
  float life = 0.42 * u_time.x * (0.7 + 0.6 * hash2(id)) + 7.0 * hash2(id + 3.1);
  vec2 key = id + vec2(0.371 * mod(floor(life), 61.0), 0.0);
  if (hash2(key + 1.7) >= share) return vec3(0.0);
  life = fract(life);
  float grown = smoothstep(0.0, 0.35, life) * smoothstep(1.0, 0.65, life);
  float own = hash2(key + 7.7);
  float dx = (at - id.x - 0.5) / ((0.24 + 0.24 * hash2(key + 4.4)) * (0.4 + 0.6 * grown));
  float d = (0.2 + 0.24 * hash2(key + 2.9)) * grown * (1.0 - dx * dx) - abs(rows - row - 0.5);
  return vec3(clamp(d * tall * u_mirrorOf.w + 0.5, 0.0, 1.0) * step(abs(dx), 1.0), own, (id.x + 0.5 - off) * broad);
}

void main() {
  float deep = u_water.x - relief(v_pos);
  float edge = max(fwidth(deep), 0.0001);
  float cut = clipAt(v_pos);
  if (cut <= 0.0 || deep < -${SOAKED.toFixed(2)}) discard;
  vec4 g = ground(v_pos);
  float n = (g.z - 1.0) / 1.2;
  // Rows across it, a few px high far off, taller near.
  float tall = 2.6 + 8.0 * n;
  float rows = 0.125 * u_plane.y * log(1.0 + 3.08 * n);
  // (None of its rows runs straight across the view.)
  float bowed = rows + 2.4 * (vnoise(vec2(v_pos.x / 340.0, 3.0)) - 0.5);
  // What it mirrors: hung under the line where it stands. A mirror in a dead calm; a light air sways it; in a breeze only
  // its ripples still show it, in dashes, the sky's plain colour between them; the gusts' paws pass over it.
  float rough = u_water.w > 0.004 ? min(1.0, u_water.w * (0.5 + vnoise(g.xy / vec2(260.0, 190.0) - 0.35 * u_time.yz))) : 0.0;
  vec2 at = vec2(v_pos.x, 2.0 * u_water.y - v_pos.y);
  bool mirrors = u_mirrorOf.z > 0.0;
  vec3 plain = mirrors ? wide(at) : u_sky;
  vec3 seen = plain;
  if (mirrors && rough < 0.46) {
    vec2 sways = vec2(vnoise(vec2(g.x / 120.0 - 0.6 * u_time.y, 0.8 * bowed + 0.7 * u_time.z)), vnoise(vec2(g.x / 150.0 - 0.4 * u_time.y + 31.0, 0.45 * bowed + 0.5 * u_time.z))) - 0.5;
    seen = mix(mirrored(at + sqrt(rough) * tall * vec2(1.5, 2.2) * sways, min(1.0, 6.0 * rough)), plain, smoothstep(0.1, 0.46, rough));
  }
  // The lower one looks across it the more it mirrors; at one's feet its bed shows; a plain band along its shore.
  float shine = mix(0.93, 0.6, sqrt(clamp(n, 0.0, 1.0)));
  vec3 bed = u_bed * 0.72;
  vec3 c = mix(bed, seen, shine * (1.0 - 0.3 * smoothstep(0.034, 0.034 - 1.5 * edge, deep)));
  if (rough > 0.004) {
    float away = 0.45 * u_time.z;
    vec3 r = ripple(0.62 * bowed + 0.7 * away + 17.0, g.x, 104.0, tall / 0.62, 0.9 * smoothstep(0.08, 0.55, rough), 3.0);
    if (r.x < 0.01) r = ripple(0.9 * bowed + away, g.x, 62.0, tall / 0.9, 0.95 * sqrt(rough), 44.0);
    if (r.x < 0.01) r = ripple(1.15 * bowed + 1.2 * away + 5.0, g.x, 40.0, tall / 1.15, 0.9 * sqrt(rough), 85.0);
    if (r.x > 0.0) {
      // Each leans one way: towards the eye, it shows what is higher up, and more of its bed; away, what is lower.
      bool to = r.y < 0.55;
      float lift = mix(6.0, 90.0, rough * sqrt(rough)) * (0.4 + 1.2 * fract(7.0 * r.y)) * (to ? -1.0 : 0.6);
      vec3 its = mirrors ? mirrored(vec2(u_plane.z + r.z * g.z, min(at.y + lift, u_water.y - 2.0)), mix(1.8, 3.4, rough)) : u_sky;
      c = mix(c, to ? mix(bed, its, shine * 0.8) * 0.96 : mix(bed, its, mix(shine, 1.0, 0.3)) * 1.06, (0.75 + 0.2 * rough) * r.x);
    }
  }
  if (u_water.z > 0.001) c = mix(c, plain * 1.2 + 0.06, 0.6 * max(rings(g.xy / 30.0), rings(g.xy / 21.0 + 17.3)));
  // Ice: white and dull, from the shores in (the shallows freeze first and thaw last), its edge uneven; whitest along
  // the shore.
  if (u_time.w > 0.0) {
    float inwards = deep / (deep + 0.08) + 0.16 * (vnoise(g.xy / 26.0) - 0.5) + 0.06 * (vnoise(g.xy / 9.0 + 4.0) - 0.5);
    float line = 1.25 * u_time.w - 0.12;
    float soft = max(1.5 * fwidth(inwards), 0.02);
    c = mix(c, u_frost, smoothstep(line + soft, line - soft, inwards) * mix(0.84, 0.56, smoothstep(0.3, 0.6, inwards)));
  }
  // The soil soaked dark along the shore.
  float soaked = 0.42 * u_shore * smoothstep(-${SOAKED.toFixed(2)}, -${(SOAKED * 0.8).toFixed(3)}, deep);
  float inside = clamp(deep / edge + 0.5, 0.0, 1.0);
  // (Its grain, under a step of colour: a dim sky's slow shades would show in bands.)
  c += (hash2(gl_FragCoord.xy) - 0.5) / 255.0;
  o = mix(vec4(u_bed, 1.0) * soaked, vec4(c, 1.0), inside) * cut;
}`;

// The water as a hurricane blows it away: a low mist streaming off it, faint (the owner's), as the spray a downpour
// raises over the far ground (lib/glGround.ts FS_DROPS), torn into billows racing downwind, thinner the farther it goes.
export const FS_MIST = `#version 300 es
precision highp float;
in vec2 v_pos;
${GROUND_GLSL}
// Where it is (lib/groundCover.ts mistField): over the water, carried off; its box.
uniform sampler2D u_from;
uniform vec4 u_over;
// How much rises, how much is carried off; how far the wind has gone (px at the ground's far edge), its way.
uniform vec4 u_blow;
uniform vec3 u_color;
out vec4 o;

void main() {
  float near = 1.0 + 1.2 * clamp((v_pos.y - u_plane.x) / u_plane.y, 0.0, 1.0);
  vec2 q = vec2(u_blow.w * (v_pos.x - u_plane.z) / near - u_blow.z, (v_pos.y - u_plane.x) / near);
  // Billows drawn out along the wind, the finer ones passing the others; its edges as ragged.
  float big = vnoise(q / vec2(150.0, 46.0));
  float fine = vnoise((q - vec2(0.35 * u_blow.z, 0.0)) / vec2(58.0, 22.0) + 7.3);
  vec2 ragged = near * vec2(70.0 * (fine - 0.5), 46.0 * (big - 0.5) + 14.0 * (fine - 0.5));
  vec2 m = texture(u_from, (v_pos + ragged - u_over.xy) / u_over.zw).rg;
  float body = max(u_blow.x * m.r, 0.8 * u_blow.y * m.g);
  if (body < 0.015) discard;
  o = vec4(u_color, 1.0) * 0.32 * min(1.0, 1.2 * body) * smoothstep(0.55 - 0.45 * body, 1.2 - 0.4 * body, 0.6 * big + 0.4 * fine + 0.15);
}`;

export const FS_SNOW = `#version 300 es
precision highp float;
in vec2 v_pos;
${ZERO_GLSL}
${GROUND_GLSL}
// How much lies (as its threshold), how much its relief shows, its glints, how much of the ground it hides.
uniform vec4 u_amount;
uniform vec2 u_sun;
uniform vec3 u_lit;
uniform vec3 u_shade;
out vec4 o;

float relief(vec2 p) {
  return u_cells.x > 0.5 ? clamp(textureLod(u_field, ((p - u_grid.xy) / u_grid.zw + 0.5) / u_cells, 0.0).g, -0.9, 0.42) : 0.0;
}
// Clods, tufts, gravel: two sizes.
float clods(vec2 q) {
  float sum = 0.0;
  float k = 0.62;
  for (int i = 0; i < 2 + u_zero; i++) {
    sum += k * vnoise(q);
    q = q * 2.3 + 19.1;
    k *= 0.62;
  }
  return sum;
}
// How much snow a place takes before it is covered: the hollows first, then the flats, between the clods.
float bare(vec2 p) {
  vec4 g = ground(p);
  vec2 q = g.xy + u_plane.w;
  float near = clamp(13.0 * g.z * g.w / 2.5 - 0.35, 0.0, 1.0);
  float patches = 0.62 * vnoise(q / vec2(96.0, 70.0)) + 0.38 * vnoise(q / vec2(38.0, 30.0) + 7.0);
  return 0.5 + 0.36 * relief(p) + 0.66 * (patches - 0.5) + mix(0.12, 0.56, near) * (clods(q / 13.0) - 0.5);
}
float lies(vec2 p) { return smoothstep(-0.05, 0.05, u_amount.x - bare(p)); }
// The snow's own rolls: the ground's, softened, and the wind's.
float rolls(vec2 p) {
  vec2 q = ground(p).xy + u_plane.w;
  return 0.6 * relief(p) + 0.75 * vnoise(q / vec2(150.0, 110.0)) + 0.3 * vnoise(q / vec2(52.0, 40.0) + 3.0);
}

void main() {
  float cut = clipAt(v_pos);
  if (cut <= 0.0) discard;
  vec4 g = ground(v_pos);
  // A step towards the sun on the ground, on the screen.
  vec2 to = vec2(u_sun.x, -u_sun.y * g.w) * g.z;
  float here = lies(v_pos);
  float ahead = lies(v_pos + 6.0 * to);
  float behind = lies(v_pos - 6.0 * to);
  // Two flat tones: the snow's own, and its shade where it leans away from the sun and along its edges that do.
  float leans = u_amount.y * (rolls(v_pos - 24.0 * to) - rolls(v_pos + 24.0 * to));
  float soft = max(0.7 * fwidth(leans), 0.004);
  float shaded = max(smoothstep(-0.2 + soft, -0.2 - soft, leans), 0.8 * max(0.0, ahead - behind) * min(1.0, 1.6 * u_amount.y));
  vec3 c = mix(u_lit, u_shade, 0.62 * shaded);
  c = mix(c, vec3(1.0), u_amount.z * step(0.9978, hash2(floor(v_pos / 1.5))) * (1.0 - shaded) * smoothstep(1.2, 1.9, g.z) * 0.8);
  float a = here * u_amount.w;
  // Its edges have some thickness: their shadow on the ground beyond them.
  float shadow = 0.3 * u_amount.y * u_amount.w * max(0.0, ahead - here);
  o = vec4(c * a, a + shadow * (1.0 - a)) * cut;
}`;

// Hailstones lying on the ground: rows of places down it, as tall as the ground's perspective makes them, each a stone
// once enough has fallen (it shrinks away as it melts); a stone a disc, its underside in its own shade. In the hollows
// and where many lie, a drift of them under the loose ones.
export const FS_HAIL = `#version 300 es
precision highp float;
in vec2 v_pos;
${ZERO_GLSL}
${GROUND_GLSL}
// How much lies, a stone's size, the screen's px a px of the scene.
uniform vec3 u_hail;
uniform vec3 u_lit;
uniform vec3 u_shade;
out vec4 o;

float relief(vec2 p) {
  return u_cells.x > 0.5 ? clamp(textureLod(u_field, ((p - u_grid.xy) / u_grid.zw + 0.5) / u_cells, 0.0).g, -0.9, 0.5) : 0.0;
}

void main() {
  float cut = clipAt(v_pos);
  if (cut <= 0.0) discard;
  vec4 g = ground(v_pos);
  float n = (g.z - 1.0) / 1.2;
  vec2 q = g.xy + u_plane.w;
  // How much has gathered here: the low places first.
  float here = u_hail.x * (1.0 - 0.75 * relief(v_pos) + 0.9 * (vnoise(q / vec2(70.0, 52.0)) - 0.5) + 0.5 * (vnoise(q / vec2(24.0, 19.0) + 5.0) - 0.5));
  vec4 c = vec4(0.0);
  // A drift: whole, its edge as rough as its stones.
  float rough = 0.6 * vnoise(q / 9.0) + 0.4 * vnoise(q / 4.1 + 13.0);
  float drift = smoothstep(0.62, 0.78, here + 0.34 * (rough - 0.5));
  c = vec4(mix(u_shade, u_lit, 0.35 + 0.5 * rough), 1.0) * 0.92 * drift;
  for (int i = 0; i < 3 + u_zero; i++) {
    float k = 1.0 - 0.17 * float(i);
    // (Their rows bow a little, each kind its own way: no lines of stones across the view. A row's places are all as
    // big as at its middle.)
    float bow = (2.0 + float(i)) * (vnoise(vec2(v_pos.x / 160.0, 31.0 * float(i) + u_plane.w)) - 0.5);
    float far = 0.125 * u_plane.y / k;
    float rows = far * log(1.0 + 3.08 * n) + bow;
    float row = floor(rows);
    float tall = k * (2.6 + 2.6 * (exp(max(0.0, row + 0.5 - bow) / far) - 1.0));
    float wide = 2.1 * tall;
    float x = (v_pos.x - u_plane.z) / wide + 9.0 * hash2(vec2(row, 5.0 * float(i) + u_plane.w));
    vec2 id = vec2(floor(x), row + 61.0 * float(i));
    // (Far off more of them stand in each px of ground.)
    float grown = smoothstep(0.0, 0.14, here * (1.15 - 0.35 * n) - 0.03 - 0.2 * float(i) - 0.9 * hash2(id));
    if (grown <= 0.0) continue;
    // (Each comes as it lands and shrinks as it melts.)
    float r = tall * u_hail.y * (0.16 + 0.13 * hash2(id + 7.1)) * (0.25 + 0.75 * grown);
    vec2 e = vec2((x - id.x - 0.5 - 0.68 * (hash2(id + 3.3) - 0.5)) * wide, (rows - row - 0.5 - 0.34 * (hash2(id + 9.4) - 0.5)) * tall);
    float a = clamp((r - length(e)) * u_hail.z + 0.5, 0.0, 1.0) * min(1.0, 2.2 * r * u_hail.z) * min(1.0, 3.0 * grown);
    float under = smoothstep(-0.1 * r, 0.6 * r, e.y + 0.35 * e.x) * min(1.0, 0.45 * r * u_hail.z);
    c = vec4(mix(u_lit, u_shade, 0.8 * under), 1.0) * a + c * (1.0 - a);
  }
  o = c * cut;
}`;

/**
 * FS_SNOW's threshold when `amount` lies: a fifth of the ground covered at a fifth, half of it at a third, all of it from
 * four fifths on (its `bare` is spread about evenly between 0.25 and 0.8); and how much of the ground a thin cover hides.
 */
export const snowThreshold = (amount: number) => 0.24 + 0.78 * amount - 0.16 * Math.exp(-amount / 0.03) + 0.5 * Math.max(0, amount - 0.7);
export const snowHides = (amount: number) => Math.min(1, 0.62 + 1.3 * amount);
