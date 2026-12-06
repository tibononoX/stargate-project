// The sea as the graphics card draws it (lib/sea.ts has its waves and its colours; lib/glGround.ts draws it among its
// passes): one shader over the band from its horizon to as far as its waves run up the sand. Each pixel is a line of
// sight over level water, seen from a low eye: the waves are laid from the far ones to the near, each hiding the water
// behind it, its face down to its foot; between them the water, the ripples' strokes on it, the foam they leave. Where
// each wave is in a column of the view is worked out once a column (the vertex shader's: its strips, SEA_STRIP px wide),
// not for each pixel: most of its cost.
// Flat tones with crisp edges, as all the scene's drawing; foam in patches that break up, never in lines (the owner's
// rule: nothing marbled).
import { LAMPS, WAVES } from './sea.ts';
import { ZERO_GLSL } from './glProgram.ts';

/** How wide a column of it is, px. */
export const SEA_STRIP = 3;

const COMMON_GLSL = `
${ZERO_GLSL}
// The view's middle and the horizon (px), px per radian, a full-size screen's px.
uniform vec4 u_view;
// The view's width (px), the sand's slope under water, how fast the waves run in (m/s²), the eye over the water (m).
uniform vec4 u_sea;
// Each wave, the farthest first: the s it has left to reach the edge, its height as it breaks (m), where it breaks first
// (m across), its own number.
uniform vec4 u_wave[${WAVES}];
uniform highp int u_count;
// How rough it is, the open sea's share of foam, how long a wave's water is on the sand (s), the moment (s).
uniform vec4 u_state;
// How far the wind has carried its ripples across (m), the gusts' roughness more, the storm's surge (px), how far the sand is wet (px).
uniform vec4 u_air;
// How much its ripples lean (their slopes' mean square, Cox and Munk); how much later its waves come across the view (s a
// metre); how high the sun is, 0 low to 1.
uniform vec3 u_lean;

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
}
`;

/** Its strips, two corners a column from its left (no buffer: their numbers alone), and what is known of each column. */
export const VS_SEA = `#version 300 es
precision highp float;
uniform vec4 u_box;
uniform vec4 u_rect;
uniform float u_strips;
// The still water's edge across the view, px under the horizon.
uniform sampler2D u_coast;
${COMMON_GLSL}
out vec2 v_pos;
// Each wave in this column, four to a vector, the farthest first: its crest (px under the horizon; never under a nearer
// one's, which would hide it) and its foot, how far it is on its way to breaking (over 1: broken), the s it has left here.
out vec4 v_top[2];
out vec4 v_foot[2];
out vec4 v_ripe[2];
out vec4 v_left[2];
// The last two waves' water on the sand: how far up it is (px), how thick the foam along its edge (px).
out vec4 v_swash;
// The water's edge (px under the horizon), how far over it the sand is wet (px); how the strokes' rows bow here.
out vec4 v_shore;

// A ragged edge, 0 to 1: lumps of every size from several metres down, boiling as time goes.
float boils(float x, float own) {
  float t = u_state.w;
  return 0.46 * vnoise(vec2(0.29 * x + own, 0.35 * t)) + 0.32 * vnoise(vec2(0.97 * x, own + 0.8 * t)) + 0.22 * vnoise(vec2(2.9 * x - own, 5.0 + 1.3 * t));
}
// Lobes side by side, 0 where two meet to up to 1 at each one's middle, no two as wide or as long.
float lobes(float x, float own) {
  x += 2.2 * vnoise(vec2(0.37 * x, own)) + 0.5 * vnoise(vec2(1.3 * x, own + 9.0));
  float f = fract(x) - 0.5;
  return (0.2 + 0.8 * hash2(vec2(floor(x), own + 0.5))) * (1.0 - 4.0 * f * f);
}

void main() {
  v_pos = u_rect.xy + vec2(float(gl_VertexID / 2) / u_strips, float(gl_VertexID % 2)) * u_rect.zw;
  vec2 p = (v_pos - u_box.xy) / u_box.zw * 2.0 - 1.0;
  gl_Position = vec4(p.x, -p.y, 0.0, 1.0);
  float k = u_view.w;
  float F = u_view.z;
  float E = u_sea.w;
  float pace = u_sea.z;
  float side = (v_pos.x - u_view.x) / F;
  float edge = textureLod(u_coast, vec2(v_pos.x / u_sea.x, 0.5), 0.0).r + u_air.z;
  float shore = F * E / edge;
  float along = shore * side;
  v_shore = vec4(edge, u_air.w * (0.62 + 0.5 * vnoise(vec2(along * 0.21, 2.0))), 2.6 * vec2(vnoise(vec2(v_pos.x / (340.0 * k), 3.0)), vnoise(vec2(v_pos.x / (340.0 * k), 40.0))) - 1.3);
  v_swash = vec4(0.0);
  int ashore = 0;
  vec4 wave[${WAVES}];
  for (int i = 0; i < ${WAVES} + u_zero; i++) {
    // (None: below all there is to see.)
    wave[i] = vec4(1e5, 2e5, 0.0, -99.0);
    if (i >= u_count) continue;
    vec4 w = u_wave[i];
    float left = w.x;
    if (left > 0.05) {
      // Its crest bends a little on its way, and is higher here than there: it breaks first where it is highest.
      float about = (shore + pace * left * left) * side;
      left = max(0.06, left + (1.5 * (vnoise(vec2(about / 24.0 + w.w, w.w)) - 0.5) + u_lean.y * about) * min(1.0, left / 6.0));
      float from = pace * left * left;
      float far = shore + from;
      float across = far * side;
      float h = w.y * (1.0 - 0.6 * smoothstep(8.0, 80.0, abs(across - w.z))) * (0.68 + 0.46 * vnoise(vec2(across / 15.0 + 3.0 * w.w, w.w + 2.0)) + 0.18 * vnoise(vec2(across / 5.0, w.w + 6.0)));
      float q = h / (0.78 * u_sea.y * max(from, 0.2));
      float now = q < 1.0 ? h * sqrt(sqrt(q)) : max(h / q, 0.2 * h);
      // A foaming crest is lumpy, its foot ragged.
      float lumpy = smoothstep(0.96, 1.3, q);
      float lumps = lumpy * (boils(across, w.w) - 0.5);
      float crest = 0.72 * now * (1.0 + 0.75 * lumps);
      wave[i] = vec4(F * (E - crest) / far, F * (E + 0.16 * now) / max(far - now * (mix(11.0, 1.7, smoothstep(0.2, 1.0, q)) - 1.6 * lumps), 0.82 * shore), q, left);
    } else {
      wave[i].w = left;
      // On the sand: up fast, back slowly, in lobes.
      float u = -left / u_state.z;
      if (u < 1.0 && ashore < 2) {
        float up = u < 0.36 ? 1.0 - (1.0 - u / 0.36) * (1.0 - u / 0.36) : 1.0 - ((u - 0.36) / 0.64) * ((u - 0.36) / 0.64);
        float reach = k * min(30.0, 5.0 + 10.0 * sqrt(w.y)) * up * (0.3 + 0.36 * lobes(along / 4.4 + w.w, w.w) + 0.1 * vnoise(vec2(along * 0.9, w.w + 2.0)) + 0.34 * vnoise(vec2(along / 9.0 + w.w, 4.0)));
        // Its edge is foam as it runs up, in pieces as it drains back.
        float fringe = 0.55 * vnoise(vec2(along * 0.55, w.w + 3.0)) + 0.45 * vnoise(vec2(along * 1.9, w.w + 9.0));
        float line = k * (0.8 + 7.0 * (1.0 - u)) * max(0.0, 1.9 * fringe - mix(0.2, 1.75, smoothstep(0.2, 0.85, u))) * smoothstep(0.0, 4.0 * k, reach);
        if (ashore == 0) v_swash.xy = vec2(reach, line);
        else v_swash.zw = vec2(reach, line);
        ashore++;
      }
    }
  }
  for (int i = ${WAVES} - 2; i >= 0; i--) wave[i].x = min(wave[i].x, wave[i + 1].x);
  v_top = vec4[2](vec4(wave[0].x, wave[1].x, wave[2].x, wave[3].x), vec4(wave[4].x, wave[5].x, wave[6].x, wave[7].x));
  v_foot = vec4[2](vec4(wave[0].y, wave[1].y, wave[2].y, wave[3].y), vec4(wave[4].y, wave[5].y, wave[6].y, wave[7].y));
  v_ripe = vec4[2](vec4(wave[0].z, wave[1].z, wave[2].z, wave[3].z), vec4(wave[4].z, wave[5].z, wave[6].z, wave[7].z));
  v_left = vec4[2](vec4(wave[0].w, wave[1].w, wave[2].w, wave[3].w), vec4(wave[4].w, wave[5].w, wave[6].w, wave[7].w));
}`;

export const FS_SEA = `#version 300 es
precision highp float;
in vec2 v_pos;
in vec4 v_top[2];
in vec4 v_foot[2];
in vec4 v_ripe[2];
in vec4 v_left[2];
in vec4 v_swash;
in vec4 v_shore;
${COMMON_GLSL}
// What it mirrors (lib/glCompositor.ts's mirror: the sky as drawn), the scene it covers (px), its texels a px (0: no mirror); the
// screen's px a px of the scene.
uniform sampler2D u_mirror;
uniform vec4 u_mirrorOf;
// The land on its horizon, as drawn (its islands, its headlands): u_land px of the scene over the horizon, 0 none.
uniform sampler2D u_isles;
uniform float u_land;
uniform vec3 u_deep;
uniform vec3 u_shallow;
uniform vec3 u_sky;
uniform vec3 u_foam;
uniform vec3 u_shade;
uniform vec3 u_sand;
// How much the far water fades into the sky, the fog over it, the flash on it, how frozen it is.
uniform vec4 u_far;
uniform vec3 u_fog;
// The lights over it: where (px across), how high (rad), how bright, its disc's radius (px).
uniform vec4 u_lamp[${LAMPS}];
uniform vec3 u_lampColor[${LAMPS}];
uniform int u_lamps;
// The share of its places a raindrop is pocking now.
uniform float u_rain;
out vec4 o;

// The sky as drawn, \`up\` px over the horizon at \`x\`.
vec3 skyAt(float x, float up, float lod) {
  if (u_mirrorOf.z <= 0.0) return u_sky;
  vec2 uv = vec2(x / u_mirrorOf.x, 1.0 - clamp((u_view.y - max(up, 2.0)) / u_mirrorOf.y, 0.002, 0.998));
  return textureLod(u_mirror, uv, lod).rgb;
}
// The same noises four at a time: one after the other, or in loops, they took several times longer to compile or to draw.
vec4 hash4(vec4 x, vec4 y) {
  x = fract(0.1031 * x);
  y = fract(0.1031 * y);
  vec4 d = x * (x + y + 66.66) + y * (x + 33.33);
  return fract((x + y + 2.0 * d) * (x + d));
}
vec4 noise4(vec4 x, vec4 y) {
  vec4 i = floor(x);
  vec4 j = floor(y);
  vec4 f = x - i;
  vec4 g = y - j;
  f = f * f * (3.0 - 2.0 * f);
  g = g * g * (3.0 - 2.0 * g);
  return mix(mix(hash4(i, j), hash4(i + 1.0, j), f), mix(hash4(i, j + 1.0), hash4(i + 1.0, j + 1.0), f), g);
}
// Strokes: low, flat, pointed at both ends, one to a place now and then; each comes, drifts with the wind and goes. Four
// kinds at once: how much of one is here, and its own number. A row is so tall at the horizon and grows so much down the
// view (px), a place in it so wide the same way; their beat is how fast they come and go. (Their rows bow: none runs
// straight across the view. A row's places are all as big as at its middle.)
void strokes(float y, vec4 share, vec4 tall, vec4 grows, vec4 wide, vec4 widens, vec4 beat, vec4 salt, out vec4 here, out vec4 own) {
  float k = u_view.w;
  vec4 bow = v_shore.zwzw;
  vec4 rows = log(1.0 + (grows * y) / (tall * k)) / grows + bow;
  vec4 row = floor(rows);
  vec4 at = max(vec4(0.0), exp((row + 0.5 - bow) * grows) - 1.0) * tall / grows;
  vec4 x = (v_pos.x - u_view.x - u_air.x * at * k / u_sea.w) / ((wide + widens * at) * k) + 17.0 * hash4(row, salt);
  vec4 id = floor(x);
  vec4 life = u_state.w * beat * (0.7 + 0.6 * hash4(id, row + salt)) + 7.0 * hash4(id + 3.1, row + salt);
  vec4 key = id + 0.371 * mod(floor(life), 61.0);
  vec4 line = row + salt;
  life = fract(life);
  own = hash4(key + 7.7, line + 7.7);
  vec4 grown = smoothstep(0.0, 0.35, life) * smoothstep(1.0, 0.6, life);
  vec4 dx = (x - id - 0.5 - 0.1 * (own - 0.5)) / ((0.18 + 0.26 * hash4(key + 4.4, line + 4.4)) * (0.4 + 0.6 * grown));
  vec4 d = (0.1 + 0.2 * hash4(key + 2.9, line + 2.9)) * grown * (1.0 - dx * dx) - abs(rows - row - 0.5);
  here = clamp(d * (tall + grows * at) * k * u_mirrorOf.w + 0.5, 0.0, 1.0) * step(abs(dx), vec4(1.0)) * vec4(lessThan(hash4(key + 1.7, line + 1.7), share));
}

// The nth wave here: its crest, its foot, how ripe it is, the s it has left (a loop over them took a second to compile).
vec4 waveAt(float n) {
  vec4 a = vec4(lessThan(abs(vec4(0.0, 1.0, 2.0, 3.0) - n), vec4(0.5)));
  vec4 b = vec4(lessThan(abs(vec4(4.0, 5.0, 6.0, 7.0) - n), vec4(0.5)));
  return vec4(dot(v_top[0], a) + dot(v_top[1], b), dot(v_foot[0], a) + dot(v_foot[1], b), dot(v_ripe[0], a) + dot(v_ripe[1], b), dot(v_left[0], a) + dot(v_left[1], b));
}

void main() {
  float k = u_view.w;
  float px = u_mirrorOf.w;
  float F = u_view.z;
  float E = u_sea.w;
  float pace = u_sea.z;
  float y = v_pos.y - u_view.y;
  float side = (v_pos.x - u_view.x) / F;
  float edge = v_shore.x;
  float over = y - edge;
  float t = u_state.w;

  // The wave seen here: the nearest whose crest is over this pixel; and the one that passed here last.
  float nth = dot(vec4(lessThan(v_top[0], vec4(y + 0.5 / px))), vec4(1.0)) + dot(vec4(lessThan(v_top[1], vec4(y + 0.5 / px))), vec4(1.0));
  vec4 wave = nth < 0.5 ? vec4(1e5, 2e5, 0.0, 0.0) : waveAt(nth - 1.0);
  float own = u_wave[int(max(0.0, nth - 1.0))].w;
  vec4 last = nth > ${WAVES}.0 - 0.5 || int(nth) >= u_count ? vec4(0.0, 0.0, 0.0, -99.0) : waveAt(nth);
  float big = u_wave[int(min(nth, ${WAVES}.0 - 1.0))].y;
  float cov = clamp((y - wave.x) * px + 0.5, 0.0, 1.0);
  if (cov <= 0.0 && y < -0.5 / px) discard;
  // (Over the water and the sand it wets, nothing.)
  float run = max(v_swash.x, v_swash.z);
  if (over > max(run, v_shore.y) + 3.0 * k) discard;

  // The place seen on the level water: how far (m), across, from its edge.
  float shore = F * E / edge;
  float level = max(y, 0.4 * k);
  float D = F * E / level;
  float X = D * side;
  float s = D - shore;
  float near = clamp(y / (150.0 * k), 0.0, 1.0);

  // The wave seen here: how far down its face; where, how high, how far it spills.
  float tall = wave.y - wave.x;
  float v = (y - wave.x) / max(tall, 0.5);
  bool onFace = cov > 0.0 && v < 1.0;
  float q = wave.z;
  float from = pace * wave.w * wave.w;
  float across = (shore + from) * side;
  float h = 0.78 * u_sea.y * q * max(from, 0.2);
  float high = q < 1.0 ? h * sqrt(sqrt(q)) : max(h / q, 0.2 * h);
  float spill = onFace ? smoothstep(0.94, 1.45, q) : 0.0;
  // The foam the last one left behind it: how much, how long since, how high it was.
  float lies = 0.0, size = 0.0, since = 0.0;
  if (last.w > -98.0 && s > 0.0) {
    float broke = last.w > 0.05 ? last.z * max(pace * last.w * last.w, 0.2) : big / (0.78 * u_sea.y);
    since = max(0.0, sqrt(s / pace) - last.w);
    size = 0.78 * u_sea.y * broke;
    lies = smoothstep(1.06, 0.8, s / max(broke, 0.1)) * exp(-since / 3.4) * min(1.0, 0.5 + 0.45 * size);
  }
  // (Laid out by the column more than by the metre: seen aslant at the sides of the view, round patches would lean over.)
  vec2 laid = vec2(side * (shore + 0.3 * s), s + 1.3 * size * sin(1.1 * since));
  vec2 churns = vec2(across * 1.15 + own, v * high * 1.9 - 0.9 * t);
  float edge_ = across * 1.2;
  // Its noise, four at a time: the wind's paws on it, its ripples' groups, the foam's patches; their grain, a face's two
  // tones, its foam's shade; that foam's edge.
  vec4 n = noise4(vec4((X - 1.4 * u_air.x) / vec2(60.0, 17.0), laid.x / vec2(3.1, 1.05) + vec2(11.0, 3.0)), vec4(D / vec2(45.0, 14.0) + vec2(0.0, 7.0), laid.y / vec2(1.5, 0.55) + vec2(11.0, 3.0)));
  vec4 m = vec4(0.5);
  if (lies > 0.02 || onFace) m = noise4(vec4(laid.x / 0.42 + 29.0, across * 0.45 + own, churns.x, churns.x * 2.6 + 7.0), vec4(laid.y / 0.24 + 29.0, 7.0, churns.y, churns.y * 1.6 + 7.0));
  vec3 l = vec3(0.5);
  if (spill > 0.0) l = noise4(vec4(0.29 * edge_ + own + 4.0, 0.97 * edge_, 2.9 * edge_ - own - 4.0, 0.0), vec4(0.35 * t, own + 4.0 + 0.8 * t, 5.0 + 1.3 * t, 0.0)).xyz;
  float paws = n.x;

  // What it mirrors: the sky, cut in slices that slide past each other as the wind ruffles it, duller as it blows more.
  float rough = clamp(u_state.x * (0.72 + 0.56 * paws) + u_air.y * smoothstep(0.45, 0.9, paws), 0.0, 1.0);
  float lifted = mix(y, mix(8.0 * k + 0.32 * y, 30.0 * k + 0.8 * y, u_lean.z), smoothstep(0.0, 0.7, rough));
  // (Its plain colour: that height of the sky alone, from wide about.)
  vec3 plain = 0.25 * (skyAt(v_pos.x - 260.0 * k, lifted, 4.6) + skyAt(v_pos.x - 85.0 * k, lifted, 4.6) + skyAt(v_pos.x + 85.0 * k, lifted, 4.6) + skyAt(v_pos.x + 260.0 * k, lifted, 4.6));
  vec3 seen = plain;
  float isle = u_land - y / (1.0 + 0.3 * rough);
  if (rough < 0.42 || isle > 0.0) {
    float slice = floor(24.0 * log(1.0 + 0.02 * level / k));
    float slid = hash2(vec2(slice, 1.7));
    float shift = k * pow(rough, 0.7) * mix(6.0, 60.0, near) * (slid - 0.5 + 0.5 * sin(6.28 * slid + 0.8 * t));
    float piece = hash2(vec2(floor((v_pos.x + shift) / (k * mix(40.0, 130.0, near)) + 7.0 * slid), slice + 40.0));
    if (piece > smoothstep(0.02, 0.42, rough)) seen = skyAt(v_pos.x + shift, lifted, 0.5);
    // The land on its horizon, upside down under it: whole in a calm, in dashes as the wind ruffles it, gone in a strong one.
    if (isle > 0.0) {
      float keeps = 1.0 - pow(rough, 2.8);
      float gaps = vnoise(vec2((v_pos.x + shift) / (k * mix(22.0, 64.0, near)), 3.7 * slice + 0.25 * t));
      vec4 land = textureLod(u_isles, vec2((v_pos.x + shift) / u_sea.x, 1.0 - isle / u_land), 0.0);
      seen = mix(seen, seen * (1.0 - land.a) + 0.94 * land.rgb, (0.55 + 0.4 * keeps) * clamp((mix(0.04, 0.97, keeps) - gaps) * 12.0 + 0.5, 0.0, 1.0));
    }
  }
  vec3 low = skyAt(v_pos.x, 3.0 * k + 0.2 * y, 3.5);
  vec3 above = skyAt(v_pos.x, k * mix(60.0, 120.0, near), 5.0);
  vec3 body = mix(u_shallow, u_deep, 1.0 - exp(-max(0.0, u_sea.y * s) / 1.9));
  // The lower one looks across it the more it mirrors; its ripples lean towards the eye, and show the sky higher up and
  // its own colour (more of that by day, when the sun lights it up).
  float shine = mix(0.97, mix(0.7, 0.46, u_lean.z), sqrt(near)) * (1.0 - mix(0.14, 0.38, u_lean.z) * rough);
  vec3 c = mix(body, seen, shine);
  bool rippled = rough > 0.02 && y > 0.0;
  // The sun's and the moons' light on it: glints where a ripple leans just so to send it to the eye.
  float lit = 0.0;
  vec3 of = vec3(0.0);
  for (int i = 0; i < ${LAMPS}; i++) {
    if (i >= u_lamps) break;
    vec4 l = u_lamp[i];
    float under = max(y, 0.0) / F;
    float turn = max(0.0, abs(v_pos.x - l.x) - 0.7 * l.w) / F;
    vec2 lean = vec2(turn, 0.5 * (under * under - l.y * l.y - turn * turn)) / (under + l.y);
    float p = l.z * exp(-dot(lean, lean) / u_lean.x);
    if (p > lit) {
      lit = p;
      of = u_lampColor[i];
    }
  }
  // Its strokes: its ripples, big and small, in groups with calm lanes between them, closer as it blows more; its whitecaps,
  // or where there are none the rain's pocks; the lights' glints.
  float group = rippled ? smoothstep(0.62 - 0.6 * rough, 0.95 - 0.35 * rough, 0.65 * paws + 0.35 * n.y) : 0.0;
  bool caps = u_state.y > 0.0015;
  float pocks = y > 4.0 * k ? (caps ? min(0.8, 9.0 * u_state.y) : u_rain) : 0.0;
  vec4 share = y > -0.5 ? vec4(0.8 * rough * group, 0.85 * pow(rough, 0.6) * group, pocks, min(0.97, 2.2 * lit)) : vec4(0.0);
  vec4 st = vec4(0.0);
  vec4 its = vec4(0.0);
  if (dot(share, vec4(1.0)) > 0.004) {
    vec4 cap = caps ? vec4(2.6, 0.06, 20.0, 0.95) : vec4(1.7, 0.028, 3.0, 0.11);
    strokes(level, share, vec4(3.4, 2.0, cap.x, 1.25), vec4(0.085, 0.05, cap.y, 0.018), vec4(34.0, 18.0, cap.z, 4.0), vec4(0.95, 0.7, cap.w, 0.16), vec4(0.35, 0.5, caps ? 0.45 : 2.6, 1.6), vec4(3.0, 44.0, 85.0, 167.0), st, its);
  }

  bool small = st.x < 0.01;
  vec3 tone = (small ? its.y : its.x) < 0.6 ? mix(c, mix(body * 0.8, above, 0.3), 0.72) : mix(c, mix(body, low, 0.9), 0.75);
  c = mix(c, tone, (small ? st.y : st.x) * (0.22 + 0.62 * rough) * smoothstep(1.0 * k, 26.0 * k, y));
  // The foam left behind: patches that break up, swaying with the water.
  float foamy = 0.0;
  if (lies > 0.02) {
    // (Crisp to a pixel's worth of them.)
    float crisp = max(0.2 * D / (level * px), 0.003);
    foamy = smoothstep(-crisp, crisp, 0.72 * lies + 0.16 - dot(vec3(n.zw, m.x), vec3(0.5, 0.32, 0.18))) * smoothstep(0.02, 0.1, lies);
    c = mix(c, u_foam, (0.55 + 0.4 * lies) * foamy);
  }
  // Whitecaps where the wind breaks the open sea's own waves; the rain pocks it white.
  c = mix(c, caps ? mix(u_shade, u_foam, 0.4 + 0.6 * its.z) : mix(c, u_foam, 0.5), st.z * (caps ? 0.9 * smoothstep(0.0, 8.0 * k, y) : smoothstep(6.0 * k, 50.0 * k, y)));

  // The wave seen here: its face in two tones, the crest catching the sky, the foam spilling down it as it breaks.
  if (cov > 0.0) {
    vec3 behind = mix(c, u_foam, smoothstep(1.0, 1.3, q) * 0.85);
    vec3 w = c;
    if (onFace) {
      float steep = smoothstep(0.1, 1.0, q);
      // (More of the sky in it under a low sun, or it stands out blue in a red evening.)
      float mirrors = mix(0.46, 0.21, u_lean.z);
      vec3 thin = mix(u_shallow * 1.12, above, mirrors);
      vec3 thick = mix(mix(u_deep, u_shallow, 0.35 * steep) * 0.74, above * mix(0.8, 1.0, u_lean.z), mirrors);
      w = mix(c, mix(thin, thick, clamp((v - 0.28 - 0.16 * m.y) * tall * px + 0.5, 0.0, 1.0)), (0.22 + 0.78 * steep) * smoothstep(1.0, 0.8, v) * mix(smoothstep(0.0, 0.25, v), 1.0, smoothstep(3.0 * k, 9.0 * k, tall)));
      w = mix(w, mix(low, vec3(1.0), 0.1), 0.7 * (1.0 - smoothstep(0.4 * k, 1.8 * k, v * tall)) * steep * smoothstep(5.0 * k, 16.0 * k, tall));
      if (spill > 0.0) {
        float down = spill * (0.56 + dot(l, vec3(0.46, 0.32, 0.22))) - 0.06;
        // Its own shade under its lumps, thicker towards its foot.
        float shaded = v + 1.1 * (0.74 * m.z + 0.26 * m.w - 0.5);
        w = mix(w, mix(u_foam, u_shade, 0.75 * smoothstep(0.6, 0.66, shaded)), clamp((down - v) * tall * px + 0.5, 0.0, 1.0));
      }
    }
    c = mix(behind, w, cov);
  }
  // The glints, whiter where most of the light comes back.
  c = mix(c, min(vec3(1.0), mix(of * 1.04, vec3(dot(of, vec3(0.34)) * 1.12), 0.5 * smoothstep(0.4, 1.0, lit))), 0.92 * st.w * (1.0 - 0.8 * foamy));

  // Ice: floes, more and more of them as it freezes, dark leads between them until they close.
  if (u_far.w > 0.0 && y > -0.5) {
    vec2 g = vec2(side * (shore + 0.55 * max(s, 0.0)), max(s, 0.0)) / vec2(5.2, 4.1) + 40.0;
    vec2 cell = floor(g);
    float first = 9.0, second = 9.0, floe = 0.0;
    for (int i = 0; i < 9 + u_zero; i++) {
      vec2 at_ = cell + vec2(float(i % 3), float(i / 3)) - 1.0;
      vec2 to = at_ + 0.1 + 0.8 * vec2(hash2(at_ + 3.3), hash2(at_ + 8.1)) - g;
      float far = dot(to, to);
      if (far < first) {
        second = first;
        first = far;
        floe = hash2(at_ + 5.7);
      } else if (far < second) second = far;
    }
    float gap = sqrt(second) - sqrt(first);
    float closed = smoothstep(0.9, 1.0, u_far.w);
    // (Far off the leads are thinner than a pixel.)
    float lead = mix(0.17, 0.02, closed) - gap;
    float wide = max(fwidth(gap), 0.01);
    float solid = mix(1.0 - smoothstep(-wide, wide, lead), 0.85 + 0.15 * closed, smoothstep(0.25, 0.9, wide));
    float there = smoothstep(0.0, 0.12, 1.12 * u_far.w - floe);
    c = mix(c, mix(u_foam, u_shade, 0.1 + 0.3 * floe), solid * there);
  }

  // Towards the sand it thins to a film, its water running up it and back; the sand it has left is dark and shines.
  float alpha = max(cov, clamp(y * px + 0.5, 0.0, 1.0));
  if (over > -16.0 * k) {
    // (Wet sand mirrors the sky, most of all a low sun's.)
    vec3 wet = mix(u_sand * 0.56, mix(low, plain, 0.5), mix(0.55, 0.26, u_lean.z));
    vec3 thin = mix(mix(u_sand * 0.8, u_shallow, 0.42), plain, mix(0.7, 0.26, u_lean.z));
    vec3 film = mix(c, thin, 0.9 * smoothstep(-16.0 * k, 3.0 * k, over) * (1.0 - 0.9 * foamy) * (onFace ? 0.0 : 1.0));
    // The foam along each one's edge.
    vec2 inside = clamp((v_swash.xz - over) * px + 0.5, 0.0, 1.0) * clamp((over - v_swash.xz + v_swash.yw) * px + 0.5, 0.0, 1.0) * clamp(v_swash.yw * px, 0.0, 1.0);
    film = mix(film, u_foam, 0.95 * max(inside.x, inside.y));
    // The sand it has wetted, drying from above.
    float damp = 0.82 * smoothstep(1.5 * k, -2.5 * k, over - v_shore.y);
    float water = clamp(0.5 - (over - run) * px, 0.0, 1.0);
    vec4 all = mix(vec4(wet, 1.0) * damp, vec4(film, 1.0), water);
    c = all.a > 0.0 ? all.rgb / all.a : vec3(0.0);
    alpha *= all.a;
  }

  // The far water fades into the sky; a flash lights it; the fog, thicker the farther.
  c = mix(c, low, u_far.x * exp(-max(y, 0.0) / (9.0 * k)) * (1.0 - step(y, -0.5)));
  c += u_far.z * shine * vec3(0.5, 0.53, 0.6) * (1.0 - c);
  c = mix(c, u_fog, u_far.y * (1.0 - exp(-D / 120.0)));
  o = vec4(c, 1.0) * alpha;
}`;
