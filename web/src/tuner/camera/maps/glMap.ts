// Play in 3D's copy of the game's star system map on the graphics card (lib/glMap.ts: the 2D game is a game of its own, the owner's rule of
// 2026-12-13, and keeps its own): the same, but a gate's world shows its real ground (ground.ts, the owner's request, 2026-12-13), its cube's
// colours laid on its ball by the axes it turns about, in place of its patches, caps and clouds; and so do its system's other rocky planets, each a world of
// our own generation (docs/real-sky-plan/08 phase 2).
// The star system map on the graphics card (WebGL2; lib/starMap.ts lays it out, lib/starMapLooks.ts says what each body
// looks like, features/StarMap.tsx drives it). Flat tones and crisp edges, as the game's sky draws its bodies: each body
// is one quad facing the eye, its ball, its air's rim and its rings worked out per pixel, lit from where its star really
// is (with a close pair, from both), in its planet's shadow when it goes behind it. Drawn farthest first, each star with
// the light round it, then the orbits as lines, hidden behind what stands in front of them (by depth), each brighter
// just behind its body: the way it goes. A black hole's disc is bent by its pull as light is (Beloborodov's formula: the
// far side lifted over the shadow), from any side. A frame is drawn only when something moved. Six small programs,
// compiled aside (lib/glProgram.ts). The lines are worked out here, pure (tested: test/starMap.test.ts).
import { orbitAt, seededRandom, sub3, dot3, cross3, unit3, type Vec3 } from '@stargate/shared';
import type { Ground } from './ground.ts';
import { earthPicture } from '../../../lib/earthMap.ts';
import { GalaxyLayer, type GalaxyFrame } from '../../../lib/glGalaxy.ts';
import { requestProgram, resolveAll, ZERO_GLSL, type Program, type ProgramRef } from '../../../lib/glProgram.ts';
import { drawnDistance, drawnSize, project, viewOf, type MapLayout, type Shown, type View } from '../../../lib/starMap.ts';
import { heatColor, type C3, type StarLook, type WorldLook } from '../../../lib/starMapLooks.ts';

/** What a frame is drawn from. */
export type MapFrame = {
  /** px, and device pixels a px. */
  width: number;
  height: number;
  dpr: number;
  view: View;
  /** How far the camera is from what it looks at (scene units). */
  distance: number;
  layout: MapLayout;
  truth: number;
  /** Every body's place in the scene, how it shows, what it looks like, in the layout's order. */
  places: Vec3[];
  shown: Shown[];
  looks: (StarLook | WorldLook)[];
  colors: C3[];
  /** And where it really is (AU), which way its pole and its prime meridian point. */
  real: Vec3[];
  axes: Vec3[];
  facings: Vec3[];
  /** The stars that light the rest: their places in the list, their share of the light, its colour. */
  lights: { index: number; color: C3 }[];
  /** How far round its orbit each body is (radians from its nearest point). */
  angles: number[];
  /** How much of its sun the gate's world's giant hides (0 to 1). */
  eclipse: number;
  zone: number;
  selected: number;
  hover: number;
  /** The gate's world, and what the mark round it goes round (its giant, while the world itself is too small to see). */
  gate: number;
  /** Seconds, for what turns on its own (a pulsar's beams). */
  seconds: number;
  seed: number;
  /** How much of it shows as the galaxy's map opens into it (lib/galaxyMap.ts `diveAt`; 1 unless given): its planets and their orbits, its stars, the sky round it. */
  appear?: number;
  star?: number;
  sky?: number;
  /** A plain diagram (the world panel's still picture): every world lit from its star's side of the screen, most of its face showing; no shadows, no moons' orbits. */
  plain?: boolean;
};

const HEAD = `#version 300 es
precision highp float;
precision highp int;
`;

const NOISE = `${ZERO_GLSL}
float hash3(ivec3 p) {
  uint h = uint(p.x) * 374761393u + uint(p.y) * 668265263u + uint(p.z) * 1440662683u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return float((h ^ (h >> 16u)) & 65535u) / 65535.0;
}
vec4 corners(uvec4 h) {
  h = (h ^ (h >> 13u)) * 1274126177u;
  return vec4((h ^ (h >> 16u)) & 65535u) / 65535.0;
}
float vnoise(vec3 p) {
  ivec3 i = ivec3(floor(p));
  vec3 f = fract(p);
  f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  // hash3 at the eight corners, four at a time.
  uvec4 h = uint(i.x) * 374761393u + uint(i.y) * 668265263u + uint(i.z) * 1440662683u + uvec4(0u, 668265263u, 1440662683u, 2108927946u);
  vec4 x = mix(corners(h), corners(h + 374761393u), f.x);
  vec2 y = mix(x.xz, x.yw, f.y);
  return mix(y.x, y.y, f.z);
}
// Four octaves: a mean of 0.5, spread by 0.123 (overOf's figures).
float fbm(vec3 p) {
  float sum = 0.0;
  float a = 0.5;
  for (int k = 0; k < 4 + u_zero; k++) {
    sum += a * vnoise(p);
    p = p * 2.03 + 17.3;
    a *= 0.5;
  }
  return sum / 0.9375;
}
`;

/** The smallest steps of the screen's colours, hidden under a grain of as much. */
const DITHER = `float grain(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))) - 0.5; }
`;

const VS_FULL = `${HEAD}
layout(location = 0) in vec2 a_unit;
out vec2 v_unit;
void main() {
  v_unit = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.999999, 1.0);
}`;

// Space: nearly black, a little blue, a faint broad band of far light across it (a smooth one).
const FS_SPACE = `${HEAD}${DITHER}
in vec2 v_unit;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_back;
uniform vec4 u_lens;
uniform vec3 u_band;
uniform float u_show;
out vec4 o;
void main() {
  vec2 px = vec2(v_unit.x * u_lens.z, (1.0 - v_unit.y) * u_lens.w) - u_lens.xy;
  vec2 q = px / (0.5 * u_lens.w / 0.30934);
  vec3 d = normalize(u_right * q.x - u_up * q.y - u_back);
  float g = dot(d, u_band);
  float band = exp(-g * g * 14.0) * u_show;
  float edge = length((v_unit - 0.5) * vec2(1.0, 0.8));
  vec3 c = mix(vec3(11.0, 13.0, 21.0), vec3(5.0, 6.0, 10.0), smoothstep(0.15, 0.75, edge)) + vec3(6.0, 7.0, 13.0) * band;
  o = vec4((c + grain(gl_FragCoord.xy)) / 255.0, 1.0);
}`;

const VS_POINTS = `${HEAD}
layout(location = 0) in vec4 a_star;
layout(location = 1) in vec4 a_color;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_back;
uniform vec4 u_lens;
uniform float u_dpr;
uniform float u_show;
out vec4 v_color;
out float v_size;
void main() {
  float z = -dot(a_star.xyz, u_back);
  float f = 0.5 * u_lens.w / 0.30934;
  vec2 px = u_lens.xy + vec2(dot(a_star.xyz, u_right), -dot(a_star.xyz, u_up)) * f / max(z, 1e-3);
  v_color = vec4(a_color.rgb, a_color.a * u_show);
  v_size = a_star.w * u_dpr + 1.0;
  gl_PointSize = v_size;
  gl_Position = z > 0.05 ? vec4(px / u_lens.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.99999, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;

const FS_POINTS = `${HEAD}
in vec4 v_color;
in float v_size;
out vec4 o;
void main() {
  float d = length(gl_PointCoord - 0.5) * v_size;
  float a = clamp(0.5 * v_size - d, 0.0, 1.0) * v_color.a;
  o = vec4(v_color.rgb * a, a);
}`;

// A quad round a body: u_quad its middle (px) and half its width (px), u_depth its depth.
const VS_BODY = `${HEAD}
layout(location = 0) in vec2 a_unit;
uniform vec4 u_quad;
uniform vec4 u_lens;
uniform float u_depth;
out vec2 v_q;
void main() {
  vec2 c = a_unit * 2.0 - 1.0;
  v_q = c * u_quad.z / u_quad.w;
  vec2 px = u_quad.xy + vec2(c.x, -c.y) * u_quad.z;
  gl_Position = vec4(px / u_lens.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0), u_depth, 1.0);
}`;

const FS_STAR = `${HEAD}${NOISE}${DITHER}
in vec2 v_q;
uniform float u_px;
uniform float u_detail;
uniform float u_show;
uniform mat3 u_frame;
uniform vec3 u_core;
uniform vec3 u_limb;
uniform vec4 u_glow;
uniform float u_reach;
uniform vec4 u_face;
out vec4 o;
// Soft round patches: three noises turned apart, so no grid shows.
float cells(vec3 s) {
  vec3 a = mat3(0.36, 0.48, -0.8, -0.8, 0.6, 0.0, 0.48, 0.64, 0.6) * s;
  vec3 b = mat3(0.6, 0.0, 0.8, 0.48, 0.8, -0.36, -0.64, 0.6, 0.48) * s;
  float sum = 0.0;
  for (int k = 0; k < 3 + u_zero; k++) sum += vnoise(k == 0 ? a * 2.6 + u_face.w : k == 1 ? b * 3.1 + u_face.w * 1.7 : (a + b) * 1.9 - u_face.w);
  return sum / 3.0;
}
void main() {
  float len = length(v_q);
  float cover = clamp((1.0 - len) / u_px + 0.5, 0.0, 1.0);
  vec3 face = vec3(0.0);
  if (cover > 0.0) {
    vec2 p = v_q * min(1.0, 0.999 / max(len, 1e-4));
    vec3 s = u_frame * vec3(p, sqrt(1.0 - dot(p, p)));
    face = mix(u_core, u_limb, pow(min(len, 1.0), 3.0));
    float e = 0.012 + u_px * 2.0;
    // A swollen star's great cells, a brown dwarf's straight bands: one tone over another.
    if (u_face.y > 0.0) face = mix(face, mix(u_core, vec3(1.0, 0.94, 0.8), 0.4), u_face.y * u_detail * smoothstep(0.4, 0.66, cells(s)));
    if (u_face.z > 0.0) face = mix(face, u_core * 1.25 + 0.04, u_detail * 0.7 * smoothstep(0.5 - e, 0.5 + e, vnoise(vec3(0.5, s.z * 4.5 + u_face.w, 0.5))));
    // A cool star's spots, in pairs along its turn on both sides of its equator, each darker in its heart: the stormier it
    // is, the more there are, the bigger and the nearer its poles.
    if (u_face.x > 0.0) {
      float w = u_px / max(sqrt(1.0 - dot(p, p)), 0.25);
      float dark = 0.0;
      for (int k = 0; k < 14 + u_zero; k++) {
        ivec3 h = ivec3((k / 2) * 5, int(u_face.w), 11);
        if (hash3(h) > 0.18 + 0.82 * u_face.x) continue;
        float second = float(k & 1);
        float a = hash3(h + ivec3(1, 0, 0)) * 6.2831853;
        float z = (0.1 + (0.32 + 0.5 * u_face.x) * hash3(h + ivec3(2, 0, 0))) * (hash3(h + ivec3(3, 0, 0)) < 0.5 ? -1.0 : 1.0);
        float rad = (0.026 + 0.085 * u_face.x) * (0.55 + 0.9 * hash3(h + ivec3(4, 0, 0))) * (1.0 - 0.38 * second);
        z *= 1.0 + 0.14 * second;
        a += second * (2.1 * rad + 0.05) / sqrt(1.0 - z * z);
        float x = length(s - vec3(sqrt(1.0 - z * z) * vec2(cos(a), sin(a)), z));
        x += rad * 0.5 * (vnoise(s * 0.9 / rad + float(k)) - 0.5);
        dark = max(dark, 0.42 * clamp((rad - x) / w + 0.5, 0.0, 1.0) + 0.43 * clamp((rad * 0.5 - x) / w + 0.5, 0.0, 1.0));
      }
      face = mix(face, u_limb * vec3(0.62, 0.47, 0.42), dark * u_detail);
    }
  }
  float x = max(0.0, len - 1.0);
  float fade = 1.0 - clamp(x / u_reach, 0.0, 1.0);
  float g = u_glow.w * (0.6 * exp(-x / 0.14) + 0.4 * exp(-x / (0.34 * u_reach))) * fade * fade;
  vec3 light = u_glow.rgb * g * (1.0 - cover);
  light += light * grain(gl_FragCoord.xy) * 0.04 + step(0.002, g) * grain(gl_FragCoord.xy) / 255.0;
  if (cover <= 0.0 && g <= 0.0) discard;
  o = vec4(face * cover + max(light, 0.0), cover) * u_show;
}`;

// A black hole, v_q in its shadow's radii: 2.598 of its own (its horizon's), where light circles it.
const FS_HOLE = `${HEAD}${NOISE}
in vec2 v_q;
uniform float u_px;
uniform float u_show;
uniform vec3 u_axis;
uniform vec3 u_hot;
uniform vec3 u_mid;
uniform vec3 u_cool;
uniform vec4 u_disc;
uniform float u_solid;
out vec4 o;
void main() {
  vec3 axis = u_axis.z < 0.0 ? -u_axis : u_axis;
  float turn = u_axis.z < 0.0 ? -1.0 : 1.0;
  float b = length(v_q) * 2.598;
  float w = u_px * 2.598;
  vec2 e = v_q / max(length(v_q), 1e-5);
  float ci = max(axis.z, 0.02);
  // Where the light at this place came from on the disc: its direction from the hole, against ours (psi), then how far
  // out, its path bent by the hole's pull.
  float up = dot(e, axis.xy);
  float k = inversesqrt(ci * ci + up * up);
  float cosPsi = -up * k;
  float s2 = max(1e-5, ci * ci * k * k);
  float q = (1.0 - cosPsi) * (1.0 - cosPsi);
  float r = (sqrt(q * q + 4.0 * s2 * b * b) - q) / (2.0 * s2);
  float fw = max(fwidth(r), 1e-4);
  float inner = u_disc.x;
  float outer = u_disc.y;
  float on = u_disc.w * clamp((r - inner) / fw + 0.5, 0.0, 1.0) * (1.0 - smoothstep(outer * 0.55, outer, r));
  float t = clamp((r - inner) / (outer - inner), 0.0, 1.0);
  // The side coming towards us hotter and brighter, the side going away redder and dimmer.
  float toward = sqrt(s2) * (e.y * axis.x - e.x * axis.y) * turn;
  float beam = clamp(pow(1.0 - 0.62 * inversesqrt(max(r, inner) / inner) * toward, -2.2), 0.5, 1.9);
  t = clamp(t + (beam > 1.0 ? 0.2 * (1.0 - beam) : 0.62 * (1.0 - beam)), 0.0, 1.0);
  vec3 heat = mix(mix(u_hot, u_mid, smoothstep(0.0, 0.32, t)), u_cool, smoothstep(0.3, 1.0, t));
  // Streaks along its orbits (rings, never wavy).
  float streak = 0.84 + 0.26 * vnoise(vec3(0.5, r * 3.1 + u_disc.z, 0.5)) * (1.0 - clamp(fw * 2.0, 0.0, 1.0));
  vec4 disc = vec4(min(heat * streak * mix(0.72, 1.06, smoothstep(0.5, 1.5, beam)), vec3(1.0)), 1.0) * on;
  // The ring of light that circled it, thin round the shadow.
  float ring = clamp((0.5 * max(0.16, w * 1.2) - abs(b - 2.66)) / w + 0.5, 0.0, 1.0) * mix(0.42, 0.85, u_disc.w);
  vec4 c = vec4(mix(u_mid, u_hot, 0.6) * ring, ring);
  float dark = clamp((2.6 - b) / w + 0.5, 0.0, 1.0);
  c = c + vec4(0.0, 0.0, 0.0, dark) * (1.0 - c.a);
  c = disc + c * (1.0 - disc.a);
  if (c.a <= max(0.003, 0.5 * u_solid)) discard;
  o = c * u_show;
}`;

const MAX_BANDS = 14;
const MAX_RINGLETS = 8;
/** A gate's world's ground come while it is seen fades in over so long, ms: never a jump. */
const GROUND_FADE = 800;

const FS_WORLD = `${HEAD}${NOISE}
in vec2 v_q;
uniform float u_px;
uniform float u_detail;
uniform float u_show;
uniform mat3 u_frame;
uniform vec3 u_sun[2];
uniform vec3 u_light[2];
uniform int u_mode;
uniform vec3 u_ground;
uniform vec3 u_second;
uniform vec3 u_sea;
uniform vec3 u_cap;
uniform vec3 u_cloud;
uniform vec4 u_over;
uniform vec4 u_grain;
uniform float u_craters;
uniform vec4 u_air;
uniform int u_bands;
uniform vec4 u_band[${MAX_BANDS}];
uniform vec4 u_spot;
uniform vec3 u_spotColor;
uniform int u_ringlets;
uniform vec4 u_ringlet[${MAX_RINGLETS}];
uniform vec3 u_ringColor;
uniform vec3 u_pole;
uniform vec4 u_shadow;
uniform float u_mapped;
uniform sampler2D u_map;
/** How much of a gate's world's real ground shows, over its own look: 1 once it is there, from 0 as it comes while it is seen. */
uniform float u_cubed;
/** Its depth alone, where its ball is: the orbits behind its air and its rings still show through them. */
uniform float u_solidOnly;
uniform samplerCube u_cube;
uniform mat3 u_groundFrame;
out vec4 o;

vec4 over(vec4 top, vec4 under) { return top + under * (1.0 - top.a); }
float inside(float d, float w) { return clamp(d / max(w, 1e-5) + 0.5, 0.0, 1.0); }

// How much of a light at L reaches the point n of it: hardly any in its planet's shadow (in its own proportions).
float unshaded(vec3 n, vec3 L) {
  if (u_shadow.w <= 0.0) return 1.0;
  vec3 c = u_shadow.xyz - n;
  float b = dot(c, L);
  if (b <= 0.0) return 1.0;
  return mix(0.16, 1.0, smoothstep(u_shadow.w * 0.985, u_shadow.w * 1.015 + 0.2, sqrt(max(0.0, dot(c, c) - b * b))));
}

// The rings rho radii out (w: a pixel there): how dense, how bright; one finer than a pixel as much fainter.
vec2 ringAt(float rho, float w) {
  vec2 r = vec2(0.0);
  for (int i = 0; i < u_ringlets; i++) {
    vec4 k = u_ringlet[i];
    float a = k.z * inside(min(rho - k.x, k.y - rho), w) * min(1.0, (k.y - k.x) / w);
    r = a > r.x ? vec2(a, k.w) : r;
  }
  return r;
}

vec3 ground(vec3 s, float w, out float molten) {
  float id = u_grain.w;
  // Its patches, what is molten, its sea and its clouds: in one loop, the noise compiled once for the four.
  vec4 f = vec4(0.0);
  for (int k = 0; k < 4 + u_zero; k++) {
    if ((k == 1 && u_over.w >= 1.0) || (k == 2 && u_over.y <= 0.0) || (k == 3 && u_over.z >= 1.0)) continue;
    vec3 p = k == 0 ? s * u_grain.x + id * vec3(0.17, 0.31, 0.53)
      : k == 1 ? s * 3.4 + id * 0.37
      : k == 2 ? s * 1.35 + id * vec3(0.41, 0.23, 0.19)
      : vec3(s.xy * 1.5, s.z * 4.4) + id * vec3(0.29, 0.11, 0.47);
    f += fbm(p) * vec4(equal(ivec4(k), ivec4(0, 1, 2, 3)));
  }
  float n = f.x;
  float e = max(w * u_grain.x * 0.8, 0.004);
  vec3 c = mix(u_ground, u_second, u_detail * smoothstep(u_over.x - e, u_over.x + e, n));
  if (u_craters > 0.0) {
    // A few craters, each its own size: a darker floor, its rim a thin paler line.
    for (int k = 0; k < 11 + u_zero; k++) {
      ivec3 h = ivec3(k * 7, int(id), 3);
      float z = hash3(h) * 2.0 - 1.0;
      float a = hash3(h + ivec3(1, 0, 0)) * 6.2831853;
      float size = hash3(h + ivec3(2, 0, 0));
      float rad = 0.05 + 0.21 * size * size;
      float x = length(s - vec3(sqrt(1.0 - z * z) * vec2(cos(a), sin(a)), z));
      float k2 = u_craters * u_detail;
      c *= 1.0 - 0.17 * k2 * inside(rad - x, w);
      c = mix(c, c * 1.16 + 0.03, 0.8 * k2 * inside(0.012 + 0.05 * rad - abs(x - rad), w));
    }
  }
  molten = u_over.w < 1.0 ? smoothstep(u_over.w - 0.02, u_over.w + 0.02, f.y) : 0.0;
  if (u_over.y > 0.0) {
    float sea = 1.0 - smoothstep(u_over.y - e, u_over.y + e, f.z);
    c = mix(c, u_sea, sea);
    molten *= 1.0 - sea;
  }
  if (u_mapped > -5.0) {
    // Earth: its own land, its coasts broken up a little.
    vec3 j = vec3(-0.5);
    for (int k = 0; k < 3 + u_zero; k++) j += vnoise(s * 11.0 + (k == 0 ? 0.0 : k == 1 ? 7.7 : 15.1)) * vec3(equal(ivec3(k), ivec3(0, 1, 2)));
    j = normalize(s + 0.05 * j);
    vec3 m = textureLod(u_map, vec2(atan(j.y, j.x) / 6.2831853 + 0.5 + u_mapped, asin(clamp(j.z, -1.0, 1.0)) / 3.14159265 + 0.5), 0.0).rgb;
    vec3 cut = smoothstep(vec3(0.5 - 12.0 * w), vec3(0.5 + 12.0 * w), m);
    c = mix(u_sea, mix(mix(u_ground, u_second, cut.g), u_cap, cut.b), cut.r);
  }
  // A gate's world: its real ground (ground.ts), its caps and its clouds its own (over its own look while it fades in).
  if (u_cubed >= 1.0) return texture(u_cube, u_groundFrame * s).rgb;
  float lat = s.z + 0.07 * (n - 0.5);
  c = mix(c, u_cap, max(inside(lat - u_grain.y, w), inside(-lat - u_grain.z, w)));
  if (u_over.z < 1.0) {
    // Clouds in streaks along its turn.
    c = mix(c, u_cloud, 0.92 * smoothstep(u_over.z - e * 2.0, u_over.z + e * 2.0, f.w));
  }
  return u_cubed > 0.0 ? mix(c, texture(u_cube, u_groundFrame * s).rgb, u_cubed) : c;
}

void main() {
  float len = length(v_q);
  if (u_solidOnly > 0.5) {
    if (len > 1.0) discard;
    o = vec4(0.0);
    return;
  }
  float cover = inside(1.0 - len, u_px);
  vec2 p = v_q * min(1.0, 0.9995 / max(len, 1e-4));
  float z = sqrt(max(1e-4, 1.0 - dot(p, p)));
  vec3 n = vec3(p, z);
  vec3 s = u_frame * n;
  // (Their change from pixel to pixel taken here, outside any branch.)
  float fwLat = max(fwidth(s.z), 1e-5);
  vec2 sp = vec2(atan(s.y, s.x) * sqrt(max(0.0, 1.0 - s.z * s.z)), s.z - u_spot.x) / max(u_spot.zy, vec2(1e-3));
  float spot = dot(sp, sp) - 1.0;
  float fwSpot = min(fwidth(spot), 4.0);
  float nz = abs(u_pole.z) < 0.03 ? (u_pole.z < 0.0 ? -0.03 : 0.03) : u_pole.z;
  vec3 q = vec3(v_q, -dot(v_q, u_pole.xy) / nz);
  float rho = length(q);
  float fwRho = fwidth(rho);
  // Where the light that reaches here crossed the rings' plane.
  vec2 crossing = -vec2(dot(n, u_pole)) / vec2(abs(dot(u_sun[0], u_pole)) < 0.02 ? 0.02 : dot(u_sun[0], u_pole), abs(dot(u_sun[1], u_pole)) < 0.02 ? 0.02 : dot(u_sun[1], u_pole));
  vec2 shade = vec2(length(n + u_sun[0] * crossing.x), length(n + u_sun[1] * crossing.y));
  vec2 fwShade = clamp(fwidth(shade), 0.004, 1.0);

  vec4 body = vec4(0.0);
  vec3 lit = vec3(0.0);
  if (cover > 0.0) {
    vec3 face = u_ground;
    float molten = 0.0;
    if (u_mode == 0) face = ground(s, u_px / max(z, 0.2), molten);
    else if (u_mode == 1) {
      for (int i = 0; i < u_bands; i++) face = mix(face, u_band[i].rgb, inside(s.z - u_band[i].a, fwLat));
      face = mix(face, u_spotColor, 0.9 * u_spot.w * inside(-spot, fwSpot));
    } else face = mix(u_ground, u_second, 0.8 * u_detail * smoothstep(0.46, 0.54, vnoise(vec3(0.5, s.z * 3.2 + u_grain.w, 0.5))));
    for (int i = 0; i < 2; i++) {
      float d = dot(n, u_sun[i]);
      float day = smoothstep(-0.04, 0.1, d) * (0.76 + 0.24 * max(d, 0.0));
      // The rings' shadow across it.
      if (u_ringlets > 0 && day > 0.0 && crossing[i] > 0.0) day *= 1.0 - 0.72 * ringAt(shade[i], fwShade[i]).x;
      lit += u_light[i] * day * unshaded(n, u_sun[i]);
    }
    float bright = max(lit.r, max(lit.g, lit.b));
    // Its night side: dark, never lost against the sky, a cold grey of its own tone.
    vec3 c = face * lit + (face * 0.1 + vec3(0.032, 0.038, 0.058)) * (1.0 - min(bright, 1.0));
    c += vec3(1.0, 0.36, 0.08) * molten * (1.0 - 0.75 * min(bright, 1.0)) * 0.9;
    if (u_mode > 0) c *= mix(0.7, 1.0, pow(z, 0.5));
    c = mix(c, u_air.rgb * min(lit, vec3(1.0)), u_air.w > 0.0 ? 0.6 * pow(1.0 - z, 2.6) : 0.0);
    body = vec4(c, 1.0) * cover;
  }
  if (u_air.w > 0.0 && cover < 1.0) {
    // The air over its edge, where its star lights it.
    vec3 m = vec3(v_q / max(len, 1e-4), 0.0);
    vec3 a = vec3(0.0);
    for (int i = 0; i < 2; i++) a += u_light[i] * smoothstep(-0.25, 0.45, dot(m, u_sun[i])) * unshaded(m, u_sun[i]);
    float g = exp(-max(0.0, len - 1.0) / u_air.w) * smoothstep(6.0, 3.0, (len - 1.0) / u_air.w) * (1.0 - cover);
    body += vec4(u_air.rgb * a * 0.8 * g, 0.5 * g * max(a.r, max(a.g, a.b)));
  }
  vec4 c = body;
  if (u_ringlets > 0) {
    vec2 ring = ringAt(rho, max(fwRho, 1e-4));
    vec3 l = vec3(0.0);
    for (int i = 0; i < 2; i++) {
      // Lit but where its planet's shadow lies on them.
      float b = dot(q, u_sun[i]);
      l += u_light[i] * (b < 0.0 ? smoothstep(0.97, 1.03, length(q - u_sun[i] * b)) : 1.0);
    }
    vec4 r = vec4(u_ringColor * ring.y * (0.06 + 0.94 * min(l, vec3(1.0))), 1.0) * ring.x;
    bool near = len > 1.0 || q.z > z;
    c = near ? over(r, body) : over(body, r);
  }
  if (c.a <= 0.003 && max(c.r, max(c.g, c.b)) <= 0.003) discard;
  o = c * u_show;
}`;

const VS_LINE = `${HEAD}
layout(location = 0) in vec4 a_at;
layout(location = 1) in vec4 a_color;
layout(location = 2) in vec2 a_kind;
uniform vec4 u_lens;
out vec4 v_color;
out vec3 v_line;
void main() {
  v_color = a_color;
  v_line = vec3(a_at.w, a_kind);
  gl_Position = vec4(a_at.xy / u_lens.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0), a_at.z, 1.0);
}`;

// A line's pixel: crisp (its half width, px), or a soft beam of light (added).
const FS_LINE = `${HEAD}
in vec4 v_color;
in vec3 v_line;
uniform float u_dpr;
uniform float u_show;
out vec4 o;
void main() {
  float d = abs(v_line.x);
  bool soft = v_line.z > 0.5;
  float a = u_show * v_color.a * (soft ? exp(-3.0 * d * d / (v_line.y * v_line.y)) : clamp((v_line.y - d) * u_dpr + 0.5, 0.0, 1.0));
  o = vec4(v_color.rgb * a, soft ? 0.0 : a);
}`;

// ------------------------------------------------------------------------------------------ the lines

/** A vertex: x, y (px), depth, how far from the line's middle (px); its colour; its half width (px), soft or not. */
export const VERTEX = 10;
/** The depth a body or a line point is drawn at, `near` the nearest the camera sees. */
export const depthOf = (depth: number, near: number) => 1 - (2 * near) / Math.max(near, depth);

export type LinePoint = { x: number; y: number; z: number; color: C3; alpha: number; half: number; ok: boolean };

/** Ribbons of triangles along lines of points, for one buffer; kept from frame to frame, so none is made anew. */
export class Ribbons {
  private room = new Float32Array(VERTEX * 6 * 1024);
  private at = 0;

  clear(): this {
    this.at = 0;
    return this;
  }

  /** What it holds, as the buffer takes it. */
  get data(): Float32Array {
    return this.room.subarray(0, this.at);
  }

  get count(): number {
    return this.at / VERTEX;
  }

  private vertex(p: LinePoint, ex: number, ey: number, off: number, half: number, soft: number) {
    if (this.at + VERTEX > this.room.length) {
      const more = new Float32Array(this.room.length * 2);
      more.set(this.room);
      this.room = more;
    }
    const d = this.room;
    const i = this.at;
    d[i] = p.x + ex * off;
    d[i + 1] = p.y + ey * off;
    d[i + 2] = p.z;
    d[i + 3] = off;
    d[i + 4] = p.color[0];
    d[i + 5] = p.color[1];
    d[i + 6] = p.color[2];
    d[i + 7] = p.alpha;
    d[i + 8] = half;
    d[i + 9] = soft;
    this.at = i + VERTEX;
  }

  /** A line through `points`, its ends left open; `soft`: a beam of light. Points not `ok` (behind the eye) break it. */
  line(points: readonly LinePoint[], soft = false) {
    const n = points.length;
    const kind = soft ? 1 : 0;
    const past = soft ? 0 : 1;
    let before: [number, number] | null = null;
    // Square to the line at a point: between its two neighbours (a smooth line's corners are slight).
    const edge = (i: number): [number, number] => {
      const p = points[i]!;
      const a = i > 0 && points[i - 1]!.ok ? points[i - 1]! : p;
      const b = i < n - 1 && points[i + 1]!.ok ? points[i + 1]! : p;
      const dx = b.x - a.x;
      const dy = b.y - a.y;
      const l = Math.sqrt(dx * dx + dy * dy) || 1;
      return [-dy / l, dx / l];
    };
    for (let i = 1; i < n; i++) {
      const a = points[i - 1]!;
      const b = points[i]!;
      if (!a.ok || !b.ok || (a.alpha <= 0.002 && b.alpha <= 0.002)) {
        before = null;
        continue;
      }
      const [ax, ay]: [number, number] = before ?? edge(i - 1);
      before = edge(i);
      const [bx, by] = before;
      const wa = a.half + past;
      const wb = b.half + past;
      this.vertex(a, ax, ay, -wa, a.half, kind);
      this.vertex(a, ax, ay, wa, a.half, kind);
      this.vertex(b, bx, by, -wb, b.half, kind);
      this.vertex(b, bx, by, -wb, b.half, kind);
      this.vertex(a, ax, ay, wa, a.half, kind);
      this.vertex(b, bx, by, wb, b.half, kind);
    }
  }

  /** A filled band between two lines of as many points, in one colour. */
  band(inner: readonly LinePoint[], outer: readonly LinePoint[]) {
    for (let i = 1; i < inner.length; i++) {
      const [a, b, c, d] = [inner[i - 1]!, outer[i - 1]!, inner[i]!, outer[i]!];
      if (!a.ok || !b.ok || !c.ok || !d.ok) continue;
      for (const p of [a, b, c, c, b, d]) this.vertex(p, 0, 0, 0, 9, 0);
    }
  }
}

export const ORANGE: C3 = [231 / 255, 109 / 255, 46 / 255];
const ORBIT: C3 = [0.56, 0.63, 0.76];
const DIM_ORANGE = ORANGE.map((v, i) => v + (ORBIT[i]! - v) * 0.25) as C3;
const ZONE: C3 = [0.36, 0.78, 0.6];

/**
 * A body's orbit as a line: finest by where the camera looks (so it stays round however near), its trail bright just
 * behind the body and fading round, none of it over the body itself.
 */
export function orbitLine(frame: MapFrame, index: number, look: { color: C3; /** Its colour far behind the body. */ rest?: C3; base: number; trail: number; half: number }, near: number): LinePoint[] {
  const { layout, places, view, truth, shown } = frame;
  const rest = look.rest ?? ORBIT;
  const it = layout.items[index]!;
  const orbit = it.body.orbit!;
  const middle: Vec3 = it.parent >= 0 ? places[it.parent]! : [0, 0, 0];
  const at = frame.angles[index]!;
  // Where the camera looks, round this orbit (its own body when it looks at the middle).
  const target: Vec3 = sub3([view.eye[0] - view.back[0] * frame.distance, view.eye[1] - view.back[1] * frame.distance, view.eye[2] - view.back[2] * frame.distance], middle);
  const x = dot3(target, orbit.p);
  const y = dot3(target, orbit.q);
  const size = drawnDistance(it, layout, orbit.distance, truth);
  const fine = Math.hypot(x, y) > size * 0.25 ? Math.atan2(y, x) : at;
  const px = size * (shown[it.parent >= 0 ? it.parent : 0]?.scale ?? 1);
  const half = Math.round(Math.min(110, Math.max(24, Math.sqrt(Math.max(1, px)) * 3.4)));
  const me = shown[index]!;
  const circle = orbit.e < 1e-6;
  const round = circle ? size / orbit.distance : 0;
  const out: LinePoint[] = [];
  for (let k = -half; k <= half; k++) {
    const t = k / half;
    const a = fine + Math.sign(t) * Math.PI * Math.pow(Math.abs(t), 1.7);
    const rel = orbitAt(orbit, a);
    const r = circle ? round : drawnDistance(it, layout, Math.hypot(rel[0], rel[1], rel[2]), truth) / Math.hypot(rel[0], rel[1], rel[2]);
    const p = project(view, [middle[0] + rel[0] * r, middle[1] + rel[1] * r, middle[2] + rel[2] * r]);
    // How far behind the body it is, round its orbit.
    const behind = (((at - a) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
    const trail = look.trail * Math.exp(-behind / 0.85);
    const off = Math.hypot(p.x - me.x, p.y - me.y) - me.r;
    const clear = p.depth > near && Math.abs(p.x - view.cx) < 60 * view.width;
    const share = look.trail > 0 ? trail / look.trail : 0;
    out.push({
      x: p.x,
      y: p.y,
      z: depthOf(p.depth, near),
      color: share < 0.02 ? rest : [rest[0] + (look.color[0] - rest[0]) * share, rest[1] + (look.color[1] - rest[1]) * share, rest[2] + (look.color[2] - rest[2]) * share],
      alpha: (look.base + trail) * Math.min(1, Math.max(0, (off - 0.5) / 4)),
      half: look.half,
      ok: clear,
    });
  }
  return out;
}

/** The nearest the camera sees, for a camera `distance` from what it looks at. */
export const nearOf = (distance: number) => distance * 0.02;

type Spot = { x: number; y: number; r: number };
/** The mark of what is picked or pointed at. */
export const PICKED: C3 = [0.92, 0.95, 1];

/** A thin ring round a body, `gap` px off it; how big it is. */
export function ringMark(marks: Ribbons, s: Spot, gap: number, color: C3, alpha: number, half: number): number {
  const r = s.r + gap;
  const n = Math.round(Math.min(96, 24 + r));
  marks.line(Array.from({ length: n + 1 }, (_, k) => ({ x: s.x + r * Math.cos((k / n) * 2 * Math.PI), y: s.y + r * Math.sin((k / n) * 2 * Math.PI), z: -1, color, alpha, half, ok: true })));
  return r;
}

/** The small gate round where we are: a ring and its nine chevrons, pointing in, as the gate's. */
export function gateMark(marks: Ribbons, s: Spot, small: boolean, show = 1) {
  const wide = (small ? 2.6 : 3.4) + 0.035 * s.r;
  const r = ringMark(marks, s, (small ? 3.6 : 4.6) + 0.05 * s.r, ORANGE, 0.95 * show, small ? 0.65 : 0.8);
  if (s.r > 26) ringMark(marks, s, r - s.r + wide, ORANGE, 0.5 * show * Math.min(1, (s.r - 26) / 20), 0.5);
  for (let k = 0; k < 9; k++) {
    const a = -Math.PI / 2 + (k * 2 * Math.PI) / 9;
    const tip = r - 0.3 * wide;
    const foot = r + wide;
    const open = (0.72 * wide) / foot;
    const at = (radius: number, angle: number): LinePoint => ({ x: s.x + radius * Math.cos(angle), y: s.y + radius * Math.sin(angle), z: -1, color: [1, 0.72, 0.5], alpha: 0.95 * show, half: 0.4 + 0.07 * wide, ok: true });
    marks.line([at(foot, a - open), at(tip, a)]);
    marks.line([at(tip, a), at(foot, a + open)]);
  }
}

/** Every line of a frame: those hidden by what stands in front of them, then the marks over everything. */
export function mapLines(frame: MapFrame, scene = new Ribbons(), marks = new Ribbons()): { scene: Ribbons; marks: Ribbons } {
  const { layout, shown, view, looks, colors } = frame;
  const near = nearOf(frame.distance);
  scene.clear();
  marks.clear();
  const fine = frame.width < 520 ? 0.5 : 0.62;
  // Where water could be liquid: a faint band between two fine lines.
  if (frame.zone > 0 && layout.zone) {
    const edge = (au: number, alpha: number): LinePoint[] =>
      Array.from({ length: 121 }, (_, k) => {
        const a = (k / 120) * 2 * Math.PI;
        const r = layout.radial(au) * Math.pow((au * layout.scale) / layout.radial(au), frame.truth);
        const p = project(view, [r * Math.cos(a), r * Math.sin(a), 0]);
        return { x: p.x, y: p.y, z: depthOf(p.depth, near), color: ZONE, alpha: alpha * frame.zone, half: 0.5, ok: p.depth > near };
      });
    const [from, to] = layout.zone;
    scene.band(edge(from, 0.085), edge(to, 0.085));
    scene.line(edge(from, 0.32));
    scene.line(edge(to, 0.32));
  }
  const home = layout.items[frame.gate]!.parent;
  layout.items.forEach((it, i) => {
    const orbit = it.body.orbit;
    if (!orbit || !Number.isFinite(orbit.hours) || (it.body.star && shown[i]!.show < 1)) return;
    const s = shown[i]!;
    if ((s.show <= 0.02 || frame.plain) && it.parent >= 0) return;
    const chosen = i === frame.selected || i === frame.hover;
    // The gate's world's way round, its giant's with it, in the game's orange.
    const own = i === frame.gate || i === home;
    const color = own ? ORANGE : colors[i]!;
    const star = !!it.body.star;
    const moon = it.parent >= 0;
    const base = (star ? 0.1 : moon ? 0.2 : 0.23) + (chosen ? 0.22 : 0);
    const line = orbitLine(frame, i, { color, rest: own ? DIM_ORANGE : ORBIT, base: own ? base + 0.06 : base, trail: star ? 0.2 : own ? 0.75 : 0.5, half: fine + (own ? 0.18 : 0) }, near);
    if (moon) for (const p of line) p.alpha *= s.show;
    scene.line(line);
  });
  layout.items.forEach((it, i) => {
    if (it.body.star) starLines(frame, i, looks[i] as StarLook, scene, near);
  });
  // The marks: a small gate round the gate's world; a thin ring round what is picked or pointed at.
  const seen = shown[frame.gate]!.show > 0.5 ? frame.gate : home >= 0 ? home : frame.gate;
  if (shown[seen]!.depth > near && shown[seen]!.r < 0.3 * Math.min(view.width, view.height)) {
    gateMark(marks, shown[seen]!, frame.width < 520);
  }
  for (const i of [frame.hover, frame.selected]) {
    if (i < 0 || i === seen || shown[i]!.depth <= near) continue;
    // (Gone once it is big: there is no mistaking it.)
    const there = Math.min(1, Math.max(0, i === frame.selected ? (28 - shown[i]!.r) / 10 : (52 - shown[i]!.r) / 20));
    if (there > 0) ringMark(marks, shown[i]!, 4.5, PICKED, there * (i === frame.selected ? 0.85 : 0.5), 0.6);
  }
  return { scene, marks };
}

/** A pulsar's two beams, sweeping round; a magnetar's field, arched from pole to pole. */
function starLines(frame: MapFrame, index: number, look: StarLook, out: Ribbons, near: number) {
  const star = frame.layout.items[index]!.body.star!;
  if (star.kind !== 'pulsar' && star.kind !== 'magnetar') return;
  const { view, layout, truth } = frame;
  const at = frame.places[index]!;
  const axis = frame.axes[index]!;
  const p = unit3(cross3([axis[1], axis[2], axis[0]], axis));
  const q = cross3(axis, p);
  const size = Math.max(drawnSize(layout.items[index]!, layout, truth), 4 / frame.shown[index]!.scale);
  const place = (a: number, b: number, c: number): Vec3 => [at[0] + axis[0] * a + p[0] * b + q[0] * c, at[1] + axis[1] * a + p[1] * b + q[1] * c, at[2] + axis[2] * a + p[2] * b + q[2] * c];
  const point = (v: Vec3, color: C3, alpha: number, half: number): LinePoint => {
    const s = project(view, v);
    return { x: s.x, y: s.y, z: depthOf(s.depth, near), color, alpha, half, ok: s.depth > near };
  };
  if (star.kind === 'magnetar') {
    for (let k = 0; k < 12; k++) {
      const turn = (Math.floor(k / 2) / 6) * 2 * Math.PI + look.seed;
      // A dipole's line, from its surface to its surface: as far out as the square of the sine of the angle from its pole.
      const wide = k % 2 ? 2.1 : 3.2;
      const from = Math.asin(Math.sqrt(1 / wide));
      out.line(
        Array.from({ length: 33 }, (_, i) => {
          const a = from + ((Math.PI - 2 * from) * i) / 32;
          const r = size * wide * Math.sin(a) ** 2;
          return point(place(r * Math.cos(a), r * Math.sin(a) * Math.cos(turn), r * Math.sin(a) * Math.sin(turn)), [0.66, 0.6, 1], 0.4 * Math.min(1, (r / size - 1) * 3), 0.5);
        }),
      );
    }
  }
  // Its beams lean from its axis and sweep round with it (slowed: a real one turns in a blink).
  const period = Math.min(9, Math.max(2.4, (star.spin ?? 1) * 20));
  const a = ((frame.seconds % period) / period) * 2 * Math.PI;
  const lean = 0.5;
  const long = size * 22;
  const px = long * frame.shown[index]!.scale;
  for (const side of [1, -1]) {
    out.line(
      Array.from({ length: 13 }, (_, i) => {
        const t = i / 12;
        const r = side * long * t;
        return point(place(r * Math.cos(lean), r * Math.sin(lean) * Math.cos(a), r * Math.sin(lean) * Math.sin(a)), [0.66, 0.82, 1], 0.62 * (1 - t) ** 1.4, 1.5 + px * 0.075 * t);
      }),
      true,
    );
  }
}

/** Whether a star whose beams sweep round on their own is in the picture. */
export const sweeps = (frame: MapFrame) =>
  frame.looks.some((l, i) => {
    if (!('kind' in l) || (l.kind !== 'pulsar' && l.kind !== 'magnetar')) return false;
    const s = frame.shown[i]!;
    const reach = s.r * 20;
    return s.show > 0 && s.x + reach > 0 && s.x - reach < frame.width && s.y + reach > 0 && s.y - reach < frame.height;
  });

/** The threshold a share of the noise (0 to 1) lies over (its spread: FS's fbm). */
export function overOf(share: number): number {
  if (share <= 0.001) return 2;
  if (share >= 0.999) return -1;
  // The normal law's quantile (Acklam's middle, good to a hundredth where it is used).
  const p = 1 - share;
  const q = p < 0.5 ? p : 1 - p;
  const t = Math.sqrt(-2 * Math.log(q));
  const z = t - (2.30753 + 0.27061 * t) / (1 + 0.99229 * t + 0.04481 * t * t);
  return 0.5 + 0.123 * (p < 0.5 ? -z : z);
}

// ------------------------------------------------------------------------------------------ the renderer

const STARS = 6000;

/** The far stars: their directions, sizes, colours: more of them along the band. */
function farStars(seed: number, band: Vec3): Float32Array {
  const random = seededRandom(seed, 950);
  const out = new Float32Array(STARS * 8);
  for (let i = 0; i < STARS; i++) {
    let d: Vec3 = [0, 0, 1];
    for (let tries = 0; tries < 6; tries++) {
      const z = random() * 2 - 1;
      const a = random() * 2 * Math.PI;
      const s = Math.sqrt(1 - z * z);
      d = [s * Math.cos(a), s * Math.sin(a), z];
      if (i % 5 < 2 || Math.exp(-(dot3(d, band) ** 2) * 14) > random()) break;
    }
    // Most are faint and fine, a few bright (the first drawn: a small map draws fewer).
    const bright = i < STARS / 25 ? 0.25 + 0.75 * random() ** 2 : 0;
    const c = heatColor(2800 + 9000 * random() ** 2);
    out.set([d[0], d[1], d[2], bright ? 1 + 1.1 * bright : 0.6 + 0.5 * random(), 0.5 + (0.5 * c.r) / 255, 0.5 + (0.5 * c.g) / 255, 0.5 + (0.5 * c.b) / 255, bright ? 0.5 + 0.5 * bright : 0.14 + 0.42 * random() ** 1.5], i * 8);
  }
  return out;
}

const bandOf = (seed: number): Vec3 => {
  const random = seededRandom(seed, 951);
  const a = random() * 2 * Math.PI;
  return unit3([Math.cos(a) * 0.75, Math.sin(a) * 0.75, 0.66]);
};

/** Its programs' sources, for making one ready ahead (lib/mapRenderers.ts). */
export const MAP_PROGRAMS: readonly (readonly [string, string])[] = [[VS_FULL, FS_SPACE], [VS_POINTS, FS_POINTS], [VS_BODY, FS_STAR], [VS_LINE, FS_LINE], [VS_BODY, FS_WORLD], [VS_BODY, FS_HOLE]];

export class MapRenderer {
  readonly canvas: HTMLCanvasElement;
  private gl: WebGL2RenderingContext;
  private refs!: Record<'space' | 'points' | 'star' | 'hole' | 'world' | 'line', ProgramRef>;
  private programs: Record<'space' | 'points' | 'star' | 'hole' | 'world' | 'line', Program> | null = null;
  private quad!: WebGLVertexArrayObject;
  private far!: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer; seed: number };
  private lines!: { vao: WebGLVertexArrayObject; buffer: WebGLBuffer };
  private scene = new Ribbons();
  private marks = new Ribbons();
  /** Earth's land, made the first time it is drawn; nothing till then (a world's own patches need none). */
  private earth: { texture: WebGLTexture; made: boolean } | null = null;
  /**
   * The grounds it shows (`setGround`: the gate's world's, when its map shows a world whose ground has been made; `setGrounds`: its other planets', by their
   * places in the layout), each on the graphics card, sent once; since when each shows.
   */
  private cubes = new Map<Ground, { texture: WebGLTexture; from: number | null }>();
  private wanted: Ground | null = null;
  private others = new Map<number, Ground>();
  /** When each body was last drawn in its own look (its ground not there yet), by its place in the layout. */
  private without = new Map<number, number>();
  /** The galaxy, made the first time it is drawn (or ahead: `prepareGalaxy`). */
  private galaxy: GalaxyLayer | null = null;
  private lost = false;

  /** A renderer on the canvas, or null without WebGL2. */
  static create(canvas: HTMLCanvasElement): MapRenderer | null {
    const gl = MapRenderer.context(canvas);
    return gl && new MapRenderer(canvas, gl);
  }

  /** The context it draws with. */
  static context(canvas: HTMLCanvasElement): WebGL2RenderingContext | null {
    const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: true, stencil: false, preserveDrawingBuffer: false });
    return gl && !gl.isContextLost() ? gl : null;
  }

  /** Whether another map can have it: its context there, its programs sound. */
  get usable(): boolean {
    return !this.lost && !this.failed;
  }

  private constructor(canvas: HTMLCanvasElement, gl: WebGL2RenderingContext) {
    this.canvas = canvas;
    this.gl = gl;
    canvas.addEventListener('webglcontextlost', this.onLost);
    canvas.addEventListener('webglcontextrestored', this.onRestored);
    this.init();
  }

  private onLost = (e: Event) => {
    e.preventDefault();
    this.lost = true;
    this.programs = null;
    this.galaxy = null;
    // (Its grounds' pictures went with its context: sent again once it is back.)
    this.cubes.clear();
  };

  private onRestored = () => {
    this.lost = false;
    this.init();
  };

  private init() {
    const gl = this.gl;
    this.refs = {
      space: requestProgram(gl, VS_FULL, FS_SPACE),
      points: requestProgram(gl, VS_POINTS, FS_POINTS),
      star: requestProgram(gl, VS_BODY, FS_STAR),
      hole: requestProgram(gl, VS_BODY, FS_HOLE),
      world: requestProgram(gl, VS_BODY, FS_WORLD),
      line: requestProgram(gl, VS_LINE, FS_LINE),
    };
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    const far = gl.createVertexArray()!;
    const farBuffer = gl.createBuffer()!;
    gl.bindVertexArray(far);
    gl.bindBuffer(gl.ARRAY_BUFFER, farBuffer);
    for (const at of [0, 1]) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, 4, gl.FLOAT, false, 32, at * 16);
    }
    this.far = { vao: far, buffer: farBuffer, seed: NaN };
    const lines = gl.createVertexArray()!;
    const lineBuffer = gl.createBuffer()!;
    gl.bindVertexArray(lines);
    gl.bindBuffer(gl.ARRAY_BUFFER, lineBuffer);
    for (const [at, size, offset] of [[0, 4, 0], [1, 4, 16], [2, 2, 32]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, size, gl.FLOAT, false, VERTEX * 4, offset);
    }
    this.lines = { vao: lines, buffer: lineBuffer };
    gl.bindVertexArray(null);
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.earth = { texture, made: false };
  }

  /** The ground of the gate's world it shows (null: its own look). */
  setGround(g: Ground | null) {
    this.wanted = g;
  }
  /** The grounds of its other planets it shows, by their places in the layout (none: their own looks). */
  setGrounds(others: Map<number, Ground>) {
    this.others = others;
  }
  /** That ground sent to the graphics card now, before it is drawn (renderers.ts: the next map's, made ready ahead). */
  warmGround(g: Ground) {
    if (this.lost) return;
    this.wanted = g;
    this.cubeOf(g);
  }
  /** A ground still fading in (`GROUND_FADE`): to be drawn again. */
  get fading(): boolean {
    const now = performance.now();
    for (const c of this.cubes.values()) if (c.from != null && now - c.from < GROUND_FADE) return true;
    return false;
  }
  /** How much of a body's ground shows: all of it if it was there before it was seen; else from nothing as it came, while it was seen in its own look. */
  private groundShown(i: number, c: { from: number | null }): number {
    if (c.from === null) c.from = performance.now() - (this.without.get(i) ?? -Infinity) < 500 ? performance.now() : -Infinity;
    const k = Math.min(1, Math.max(0, (performance.now() - c.from) / GROUND_FADE));
    return k * k * (3 - 2 * k);
  }
  /** The grounds no longer shown taken off the graphics card. */
  private keepCubes() {
    const kept = new Set([this.wanted, ...this.others.values()]);
    for (const [g, c] of this.cubes)
      if (!kept.has(g)) {
        this.gl.deleteTexture(c.texture);
        this.cubes.delete(g);
      }
  }
  /** A ground on the graphics card, sent once. */
  private cubeOf(g: Ground): { texture: WebGLTexture; from: number | null } {
    const had = this.cubes.get(g);
    if (had) return had;
    const gl = this.gl;
    const texture = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, texture);
    const levels = g.faces[0]!.length;
    for (let f = 0; f < 6; f++)
      for (let level = 0; level < levels; level++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, level, gl.RGBA8, g.side >> level, g.side >> level, 0, gl.RGBA, gl.UNSIGNED_BYTE, g.faces[f]![level]!);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MAX_LEVEL, levels - 1);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MIN_FILTER, levels > 1 ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_CUBE_MAP, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.activeTexture(gl.TEXTURE0);
    const made = { texture, from: null };
    this.cubes.set(g, made);
    return made;
  }

  /** One of its programs will never be ready (lib/glProgram.ts said why). */
  get failed(): boolean {
    return Object.values(this.refs).some((r) => r.failed) || !!this.galaxy?.failed;
  }

  /** Whether it can draw yet: its programs compiled, its context there. */
  get ready(): boolean {
    if (this.lost) return false;
    this.programs ??= resolveAll(this.refs).programs;
    return this.programs !== null;
  }

  /** The galaxy made ready; false: not yet. */
  prepareGalaxy(): boolean {
    if (!this.ready) return false;
    this.galaxy ??= new GalaxyLayer(this.gl);
    return this.galaxy.prepare();
  }

  /** The galaxy drawn once, a few pixels nobody sees: the graphics card's own first time with it done before it is opened. */
  warmGalaxy() {
    const view = viewOf({ target: [0, 0, 0], yaw: 0, pitch: 1, distance: 2000 }, 8, 8);
    const spot = { x: 4, y: 4, r: 1 };
    this.drawGalaxy({ width: 8, height: 8, dpr: 1, view, target: [0, 0, 0], distance: 2000, show: 1, marks: [{ ...spot, halo: 2, color: PICKED, alpha: 1, hollow: false }] }, new Ribbons(), new Ribbons());
  }

  /** Draws the galaxy, with the ways between its systems; `system`: over the system it opens into. False: nothing drawn (not ready yet). */
  drawGalaxy(frame: GalaxyFrame, ways: Ribbons, marks: Ribbons, system: MapFrame | null = null): boolean {
    if (!this.prepareGalaxy()) return false;
    if (system) this.draw(system);
    else this.backdrop({ ...frame, seed: 0, sky: 0 });
    this.galaxy!.draw(frame, () => this.ribbons(frame, ways, null, 1));
    this.ribbons(frame, marks, null, 1);
    return true;
  }

  /** The canvas at the picture's size, space over all of it, and its far stars. */
  private backdrop({ view, width, height, dpr, seed, sky = 1 }: Pick<MapFrame, 'view' | 'width' | 'height' | 'dpr' | 'seed' | 'sky'>) {
    const gl = this.gl;
    const { space, points } = this.programs!;
    const W = Math.max(1, Math.round(width * dpr));
    const H = Math.max(1, Math.round(height * dpr));
    if (this.canvas.width !== W) this.canvas.width = W;
    if (this.canvas.height !== H) this.canvas.height = H;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, W, H);
    const lens = (p: Program) => gl.uniform4f(p.u.u_lens!, view.cx, view.cy, width, height);
    const axes = (p: Program) => {
      gl.uniform3fv(p.u.u_right!, view.right);
      gl.uniform3fv(p.u.u_up!, view.up);
      gl.uniform3fv(p.u.u_back!, view.back);
    };
    const band = bandOf(seed);

    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.clearDepth(1);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    gl.disable(gl.BLEND);
    gl.useProgram(space.program);
    gl.bindVertexArray(this.quad);
    lens(space);
    axes(space);
    gl.uniform3fv(space.u.u_band!, band);
    gl.uniform1f(space.u.u_show!, sky);
    gl.depthMask(false);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);

    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    if (sky <= 0) return;
    gl.useProgram(points.program);
    gl.bindVertexArray(this.far.vao);
    if (this.far.seed !== seed) {
      gl.bindBuffer(gl.ARRAY_BUFFER, this.far.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, farStars(seed, band), gl.STATIC_DRAW);
      this.far.seed = seed;
    }
    lens(points);
    axes(points);
    gl.uniform1f(points.u.u_dpr!, dpr);
    gl.uniform1f(points.u.u_show!, sky);
    gl.drawArrays(gl.POINTS, 0, Math.round(STARS * Math.min(1, Math.max(0.2, (width * height) / 800_000))));
  }

  /** Lines drawn over the picture: those something may hide (`scene`), then those over everything. */
  private ribbons({ view, width, height, dpr }: Pick<MapFrame, 'view' | 'width' | 'height' | 'dpr'>, scene: Ribbons, marks: Ribbons | null, show: number) {
    const gl = this.gl;
    const { line } = this.programs!;
    gl.useProgram(line.program);
    gl.bindVertexArray(this.lines.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.lines.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, scene.data.byteLength + (marks?.data.byteLength ?? 0), gl.DYNAMIC_DRAW);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, scene.data);
    if (marks) gl.bufferSubData(gl.ARRAY_BUFFER, scene.data.byteLength, marks.data);
    gl.uniform4f(line.u.u_lens!, view.cx, view.cy, width, height);
    gl.uniform1f(line.u.u_dpr!, dpr);
    gl.uniform1f(line.u.u_show!, show);
    gl.depthMask(false);
    gl.depthFunc(gl.LEQUAL);
    gl.drawArrays(gl.TRIANGLES, 0, scene.count);
    gl.disable(gl.DEPTH_TEST);
    if (marks) gl.drawArrays(gl.TRIANGLES, scene.count, marks.count);
    gl.bindVertexArray(null);
  }

  /** Draws a frame; false: nothing drawn (not ready yet). */
  draw(frame: MapFrame): boolean {
    if (!this.ready) return false;
    const gl = this.gl;
    const { star, hole, world } = this.programs!;
    const { view, width, height, dpr, layout, shown, appear = 1 } = frame;
    const near = nearOf(frame.distance);
    const lens = (p: Program) => gl.uniform4f(p.u.u_lens!, view.cx, view.cy, width, height);
    this.keepCubes();
    this.backdrop(frame);

    // The bodies, farthest first, each hiding what is behind it and keeping its depth for the lines.
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.ALWAYS);
    gl.bindVertexArray(this.quad);
    gl.bindTexture(gl.TEXTURE_2D, this.earth!.texture);
    const order = layout.items.map((_, i) => i).sort((a, b) => shown[b]!.depth - shown[a]!.depth);
    const inView = (v: Vec3): Vec3 => [dot3(v, view.right), dot3(v, view.up), dot3(v, view.back)];
    for (const i of order) {
      const s = shown[i]!;
      const look = frame.looks[i]!;
      const isStar = 'kind' in look;
      const show = s.show * (isStar ? (frame.star ?? 1) : appear);
      if (s.depth <= near || show <= 0.01) continue;
      const isHole = isStar && look.kind === 'black hole';
      const p = isHole ? hole : isStar ? star : world;
      const w = isStar ? null : (look as WorldLook);
      const reach = isHole ? 4.5 : isStar ? 1 + (look as StarLook).reach : Math.max(1 + 6 * w!.height, w!.rings ? w!.rings.outer * 1.02 : 0);
      const half = s.r * reach + 2;
      if (s.x + half < 0 || s.x - half > width || s.y + half < 0 || s.y - half > height) continue;
      gl.useProgram(p.program);
      lens(p);
      gl.uniform4f(p.u.u_quad!, s.x, s.y, half, s.r);
      gl.uniform1f(p.u.u_depth!, depthOf(s.depth, near));
      gl.uniform1f(p.u.u_px!, 1 / (s.r * dpr));
      gl.uniform1f(p.u.u_show!, show);
      // Its axes as seen: its prime meridian, east, its north.
      const axis = frame.axes[i]!;
      const x = frame.facings[i]!;
      const X = inView(x);
      const Y = inView(cross3(axis, x));
      const Z = inView(axis);
      const detail = Math.min(1, Math.max(0, (s.r - 4) / 9));
      // (The light round a star, a black hole's faint edge, hide no line: what is solid keeps its depth, drawn again for that.)
      // (Its colours first, no depth: its air and its rings let what is behind them show. Then the depth of what is solid alone.)
      gl.depthMask(false);
      if (p.u.u_detail) gl.uniform1f(p.u.u_detail, detail);
      if (p.u.u_frame) gl.uniformMatrix3fv(p.u.u_frame, false, [X[0], Y[0], Z[0], X[1], Y[1], Z[1], X[2], Y[2], Z[2]]);
      if (isHole) this.hole(hole, look as StarLook, Z);
      else if (isStar) this.star(star, look as StarLook);
      else this.world(world, frame, i, w!, Z, inView);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      if (show > 0.5) {
        gl.depthMask(true);
        gl.colorMask(false, false, false, false);
        if (isHole) gl.uniform1f(hole.u.u_solid!, 1);
        else if (isStar) gl.uniform4f(star.u.u_glow!, 0, 0, 0, 0);
        else gl.uniform1f(world.u.u_solidOnly!, 1);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        if (!isStar && !isHole) gl.uniform1f(world.u.u_solidOnly!, 0);
        gl.colorMask(true, true, true, true);
      }
    }

    const { scene, marks } = mapLines(frame, this.scene, this.marks);
    this.ribbons(frame, scene, marks, appear);
    return true;
  }

  private star(p: Program, look: StarLook) {
    const gl = this.gl;
    gl.uniform3fv(p.u.u_core!, look.core);
    gl.uniform3fv(p.u.u_limb!, look.limb);
    gl.uniform4f(p.u.u_glow!, look.glow[0], look.glow[1], look.glow[2], look.shine);
    gl.uniform1f(p.u.u_reach!, look.reach);
    gl.uniform4f(p.u.u_face!, look.spots, look.cells, look.bands, look.seed);
  }

  private hole(p: Program, look: StarLook, axis: Vec3) {
    const gl = this.gl;
    const d = look.disc;
    gl.uniform3fv(p.u.u_axis!, axis);
    gl.uniform3fv(p.u.u_hot!, d?.hot ?? [0.9, 0.94, 1]);
    gl.uniform3fv(p.u.u_mid!, d?.mid ?? [0.62, 0.7, 0.86]);
    gl.uniform3fv(p.u.u_cool!, d?.cool ?? [0, 0, 0]);
    gl.uniform4f(p.u.u_disc!, 3, 11, look.seed, d ? 1 : 0);
    gl.uniform1f(p.u.u_solid!, 0);
  }

  private world(p: Program, frame: MapFrame, i: number, look: WorldLook, pole: Vec3, inView: (v: Vec3) => Vec3) {
    const gl = this.gl;
    const at = frame.real[i]!;
    const suns: number[] = [];
    const lights: number[] = [];
    for (let k = 0; k < 2; k++) {
      const l = frame.lights[k];
      let d = l ? inView(unit3(sub3(frame.real[l.index]!, at))) : ([0, 0, 1] as Vec3);
      if (frame.plain) d = unit3([d[0], d[1], 0.8 * Math.hypot(d[0], d[1]) + 1e-6]);
      suns.push(...d);
      const dim = i === frame.gate ? 1 - 0.94 * frame.eclipse : 1;
      lights.push(...(l ? l.color.map((c) => c * dim) : [0, 0, 0]));
    }
    gl.uniform3fv(p.u.u_sun!, suns);
    gl.uniform3fv(p.u.u_light!, lights);
    gl.uniform1i(p.u.u_mode!, look.mode === 'ground' ? 0 : look.mode === 'bands' ? 1 : 2);
    gl.uniform3fv(p.u.u_ground!, look.ground);
    gl.uniform3fv(p.u.u_second!, look.second);
    gl.uniform3fv(p.u.u_sea!, look.sea);
    gl.uniform3fv(p.u.u_cap!, look.cap);
    gl.uniform3fv(p.u.u_cloud!, look.cloud);
    // (The seas lie under their threshold, the rest over theirs.)
    gl.uniform4f(p.u.u_over!, overOf(look.patches), look.seas > 0 ? overOf(1 - look.seas) : 0, look.clouds > 0 ? overOf(look.clouds) : 1, look.lava > 0 ? overOf(look.lava) : 1);
    gl.uniform4f(p.u.u_grain!, look.grain, look.caps[0] >= 1 ? 2 : look.caps[0], look.caps[1] >= 1 ? 2 : look.caps[1], look.seed);
    gl.uniform1f(p.u.u_craters!, frame.shown[i]!.r > 9 ? look.craters : 0);
    if (look.earth !== null && !this.earth!.made) {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 720, 360, 0, gl.RGBA, gl.UNSIGNED_BYTE, earthPicture(720, 360));
      this.earth!.made = true;
    }
    // (How far round from Greenwich it faces, in turns; far below: not Earth.)
    gl.uniform1f(p.u.u_mapped!, look.earth === null ? -10 : look.earth / 360);
    // (Its ground, if it has one: the gate's world's, or another planet's of the system, a world of ours.)
    const g = i === frame.gate ? this.wanted : (this.others.get(i) ?? null);
    const cube = g && this.cubeOf(g);
    if (!cube) this.without.set(i, performance.now());
    gl.uniform1f(p.u.u_cubed!, cube ? this.groundShown(i, cube) : 0);
    if (cube) {
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_CUBE_MAP, cube.texture);
      gl.activeTexture(gl.TEXTURE0);
      gl.uniform1i(p.u.u_cube!, 1);
      gl.uniformMatrix3fv(p.u.u_groundFrame!, false, g.frame);
    }
    gl.uniform4f(p.u.u_air!, look.air[0], look.air[1], look.air[2], look.height > 0 ? Math.max(look.height, 0.55 / frame.shown[i]!.r) : 0);
    const bands = look.bands.slice(0, MAX_BANDS);
    gl.uniform1i(p.u.u_bands!, bands.length);
    if (bands.length) gl.uniform4fv(p.u.u_band!, bands.flatMap((b) => [...b.color, b.from]));
    const spot = look.spot;
    gl.uniform4f(p.u.u_spot!, spot?.lat ?? 0, spot?.h ?? 0.1, spot?.w ?? 0.1, spot ? 1 : 0);
    gl.uniform3fv(p.u.u_spotColor!, spot?.color ?? [0, 0, 0]);
    const rings = look.rings;
    gl.uniform1i(p.u.u_ringlets!, rings ? rings.ringlets.length : 0);
    if (rings) {
      const span = rings.outer - rings.inner;
      gl.uniform4fv(p.u.u_ringlet!, rings.ringlets.flatMap((r) => [rings.inner + span * r.from, rings.inner + span * r.to, r.opacity, r.shade]));
      gl.uniform3fv(p.u.u_ringColor!, rings.color);
    }
    gl.uniform3fv(p.u.u_pole!, pole);
    // Its planet's shadow, in true proportions (the gate's world's eclipses are its sky's: `eclipse`; none on its own moons,
    // which its sky shows lit: shared bodies.ts `inShadow`).
    const it = frame.layout.items[i]!;
    if (it.parent >= 0 && i !== frame.gate && it.parent !== frame.gate && !frame.plain) {
      const c = inView(sub3(frame.real[it.parent]!, at));
      gl.uniform4f(p.u.u_shadow!, c[0] / it.real, c[1] / it.real, c[2] / it.real, frame.layout.items[it.parent]!.real / it.real);
    } else gl.uniform4f(p.u.u_shadow!, 0, 0, 0, 0);
  }

  dispose() {
    this.canvas.removeEventListener('webglcontextlost', this.onLost);
    this.canvas.removeEventListener('webglcontextrestored', this.onRestored);
    this.lost = true;
    this.gl.getExtension('WEBGL_lose_context')?.loseContext();
  }
}
