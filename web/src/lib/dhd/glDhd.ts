// The DHD drawn by the graphics card (docs/DHD_PLAN.md; WebGL2 only): a layer of the scene's canvas, the gate's dark stone, a little browner
// (the owner's request, 2026-12-08), in flat, crisp tones, of the same grain; arcs engraved in the dish, straight-cut patches hardly apart on the keys (never marbled, never coloured, the
// owner's rules), raised symbols. Its lights bloom with the scene's (lib/glBloom.ts), as in the owner's picture of them: a dialled key's
// edge a thin line of copper, its symbol pale and warm, the rest of it as it was; the next one to press the same in blue; the
// dome red-orange round a yellow heart, its light on what is round it. Drawn again only when something of it changes: a key going down, a light coming
// up, the hour.
import { SPANGLE_GLSL, Samples, freeMesh, uploadMesh, type Buffers } from '../gl3d.ts';
import { RING_GLSL } from '../gate3d/shade.ts';
import { requestProgram, type ProgramRef, type Sources } from '../glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from '../glSurface.ts';
import { HEAD, KEY_PRESS, MAX_KEYS, OVAL, type DhdKey } from './layout.ts';
import type { DhdLook } from './look.ts';
import { DHD_CORNER, DOME, LEAN, PART, STANDS, dhdMesh } from './mesh.ts';
import { eyeOfPose, poseMatrix, type Pose } from './pose.ts';
import { ATLAS, symbolOf, symbolPicture } from './symbols.ts';

/** How much its lights give off for the bloom. */
const BLOOM = 0.55;

/** Straight up, in the head's frame: it leans. */
const UP = `vec3(0.0, ${Math.cos(LEAN).toFixed(5)}, ${(-Math.sin(LEAN)).toFixed(5)})`;
/** How high the lamp in the dome is, m. */
const DOME_LAMP = 0.163;
/** Its shadow goes this far, m, fading from the first. */
const CAST = [1.6, 3.4] as const;

/** Its sources lit another way (src/tuner/camera/gateWorld.ts): what its corners and its pixels have more, and GLSL for its tone before its light, and for `o` after it. */
export type DhdElsewhere = { vs: string; round: string; fs: string; tone: string; last: string };
const vsOf = (w?: DhdElsewhere) => `#version 300 es
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_out;
layout(location = 2) in vec2 a_part;
uniform mat4 u_view;
// Each key: its orange light, its blue one, how far down it is, whether the keyboard is on it.
uniform vec4 u_keys[${MAX_KEYS}];
// 1: its shadow, each place of it sent along the sun's light to the ground.
uniform float u_cast;
uniform vec3 u_sun;
out vec3 v_at;
out vec3 v_out;
flat out int v_part;
flat out int v_key;
${w?.vs ?? ''}
void main() {
  vec3 at = a_at;
  v_part = int(a_part.x + 0.5);
  v_key = int(a_part.y + (a_part.y < 0.0 ? -0.5 : 0.5));
  if (v_key >= 0 && v_part != ${PART.leg}) at.y -= ${KEY_PRESS.toFixed(4)} * u_keys[v_key].z;
  if (u_cast > 0.5) {
    vec3 up = ${UP};
    at -= u_sun * (dot(at, up) + ${STANDS.toFixed(3)}) / max(0.05, dot(u_sun, up));
  }
  v_at = at;
  v_out = a_out;
${w?.round ?? ''}
  gl_Position = u_view * vec4(at, 1.0);
}`;

const fsOf = (w?: DhdElsewhere) => `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_out;
flat in int v_part;
flat in int v_key;
uniform vec4 u_keys[${MAX_KEYS}];
// Each key's place: its middle's angle, half of what it takes, its ring's inner and outer edge.
uniform vec4 u_place[${MAX_KEYS}];
uniform sampler2D u_symbols;
uniform vec3 u_eye;
// The way to the light; the hour's light, and the shaded side's.
uniform vec3 u_from;
uniform vec3 u_light;
uniform vec3 u_shade;
// The open gate's light, and the way to it.
uniform vec3 u_horizon;
uniform vec3 u_shine;
// The air before it: its colour, how much. Its shadow: its colour, how dark. The ground under it: how dark.
uniform vec4 u_veil;
uniform vec4 u_shadow;
uniform float u_under;
uniform float u_cast;
uniform vec3 u_sun;
// Our own gate, whose shadow may be there already: from here to the world; how high its middle is, its opening filled, whether it is there.
uniform mat3 u_world;
uniform vec3 u_stands;
uniform vec3 u_ring;
// The dome: waiting for its press, lit, the keyboard on it, the blue of the next thing to press.
uniform vec4 u_dome;
uniform float u_lights;
out vec4 o;

const vec3 UP = ${UP};
const vec3 ORANGE = vec3(1.0, 0.44, 0.12);
const vec3 BLUE = vec3(0.35, 0.74, 1.0);
// What a lit line or symbol is itself, and its edge seen from the side: ORANGE and BLUE are the light round it.
const vec3 PEACH = vec3(1.0, 0.82, 0.57);
const vec3 COPPER = vec3(0.74, 0.39, 0.22);
const vec3 ICE = vec3(0.68, 0.9, 1.0);
// The lamp in the dome: where, m.
const vec3 LAMP = vec3(0.0, ${DOME_LAMP.toFixed(3)}, 0.0);

float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
// A line's cover: so far from its middle, half as wide.
float line(float far, float half_) { float f = max(fwidth(far), 1e-5); return 1.0 - smoothstep(half_ - 0.5 * f, half_ + 0.5 * f, abs(far)); }
float past(float v, float edge) { float f = max(fwidth(v), 1e-5); return smoothstep(edge - 0.5 * f, edge + 0.5 * f, v); }
${SPANGLE_GLSL}
// The stone's grain, the gate's: patches of 2 cm, laid on what looks this way from above, from the side or from in front.
float grain(vec3 n) {
  vec3 a = abs(n);
  vec2 q = (a.y > max(a.x, a.z) ? v_at.xz : a.x > a.z ? v_at.zy : v_at.xy) * 50.0;
  float w = length(fwidth(q));
  return 1.0 + 0.08 * (spangle(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
}
${RING_GLSL}
// The engraved arcs: circles that cross the dish.
float arc(vec2 p, vec2 c, float r) { return line(length(p - c) - r, 0.0017); }
${w?.fs ?? ''}

void main() {
  if (u_cast > 0.5) {
    float k = u_shadow.a * (1.0 - smoothstep(${CAST[0].toFixed(1)}, ${CAST[1].toFixed(1)}, length(v_at + UP * ${STANDS.toFixed(3)})));
    k *= 1.0 - u_ring.z * ring(v_at * u_world + u_stands, vec4(u_sun * u_world, 0.005), u_ring.xy);
    o = vec4(u_shadow.rgb * k, k);
    return;
  }
  if (v_part == ${PART.floor}) {
    // The base's shade on the ground, none towards its edge (v_out: how far out, across and deep).
    vec3 away = vec3(v_out.x, 0.0, dot(v_out, vec3(0.0, ${Math.sin(LEAN).toFixed(5)}, ${Math.cos(LEAN).toFixed(5)})));
    float near = 1.0 - smoothstep(0.55, 1.0, length(away));
    o = vec4(0.0, 0.0, 0.0, u_under * near);
    return;
  }
  // (The dome's own roundness, not its triangles': a light's edge on it shows them.)
  vec3 n = normalize(v_part == ${PART.dome} ? vec3(v_at.x, (v_at.y - ${DOME.base.toFixed(3)}) * ${((HEAD.dome / DOME.rise) ** 2).toFixed(4)}, v_at.z) : v_out);
  vec3 eye = normalize(u_eye - v_at);
  float lit = dot(n, u_from);
  float shine = dot(n, normalize(u_from + eye));
  vec2 p = v_at.xz;
  vec3 c;
  // What it is made of, the light's own highlights on it aside.
  vec3 body = vec3(-1.0);
  // Its own light, and what of it spreads.
  vec3 glow = vec3(0.0);
  vec3 halo = vec3(0.0);
  // How much of the light side's tone.
  float tone = past(lit, 0.42);
  float grained = grain(n);

  if (v_part == ${PART.key} || v_part == ${PART.bevel}) {
    vec4 k = u_keys[v_key];
    vec4 place = u_place[v_key];
    float seed = float(v_key) * 3.7 + 1.0;
    float s = sin(place.x);
    float co = cos(place.x);
    vec2 outward = vec2(-s, co);
    vec2 right = vec2(co, s);
    float middle = 0.5 * (place.z + place.w);
    vec2 q = vec2(dot(p, right), middle - dot(p, outward));
    // The patina: one key hardly unlike the next, up to three straight-cut patches, as faint.
    c = mix(vec3(0.238, 0.219, 0.201), vec3(0.262, 0.24, 0.219), hash(seed)) * grained;
    float f = 0.5 * (fwidth(q.x) + fwidth(q.y));
    for (int i = 0; i < 3; i++) {
      float h = seed + float(i) * 11.3;
      float a = hash(h + 0.1) * 6.2832;
      float side = dot(q, vec2(cos(a), sin(a)));
      float which = hash(h + 0.3);
      vec3 patch_ = which < 0.36 ? vec3(0.93, 0.94, 0.955) : which < 0.64 ? vec3(0.965, 0.95, 0.94) : vec3(1.06, 1.05, 1.03);
      c *= mix(vec3(1.0), patch_, smoothstep(-f, f, side - 0.012 - 0.03 * hash(h + 0.5)));
    }
    if (v_part == ${PART.bevel}) {
      c = mix(vec3(0.097, 0.09, 0.084), vec3(0.519, 0.467, 0.412), smoothstep(0.3, 0.95, lit));
      c *= 1.0 - max(k.x, k.y);
      glow = mix(COPPER, PEACH, 0.35 * past(lit, 0.6)) * k.x + mix(BLUE * 0.8, ICE, 0.35 * past(lit, 0.6)) * k.y;
      halo = 0.35 * (ORANGE * k.x + BLUE * k.y);
    } else {
      // Its edge: how far inside it.
      float r = length(p);
      float da = abs(atan(dot(p, right), dot(p, outward)));
      float edge = min(min(place.w - r, r - place.z), r * sin(max(0.0, place.y - da))) - 0.006;
      float on = max(k.x, k.y);
      // (Lit, a thin line, but never too thin to show.)
      float frame = 1.0 - past(edge, mix(0.0052, max(0.0024, 1.5 * fwidth(edge)), on));
      // Its symbol, upright for whoever faces it from its side; its shadow under it, crisp.
      float size = v_key >= 0 && place.w > 0.3 ? 0.081 : 0.054;
      vec2 cell = vec2(float(v_key % ${ATLAS.across}), float(v_key / ${ATLAS.across}));
      vec2 uv = vec2(q.x, -q.y - (place.w > 0.3 ? 0.0 : 0.005)) / size + 0.5;
      vec2 grid = vec2(${ATLAS.across}.0, ${ATLAS.down}.0);
      vec2 low = vec2(dot(u_from.xz, right), -dot(u_from.xz, outward));
      vec2 under = uv + vec2(low.x, -low.y) * 0.036;
      vec2 at = (cell + clamp(uv, 0.02, 0.98)) / grid;
      vec2 atUnder = (cell + clamp(under, 0.02, 0.98)) / grid;
      float ink = smoothstep(0.3, 0.7, texture(u_symbols, at).r);
      float dark = smoothstep(0.3, 0.7, texture(u_symbols, atUnder).r);
      c *= 1.0 + 0.07 * hash(seed + 5.0);
      c = mix(c, c * 1.45 + 0.03, k.w);
      c = mix(c, vec3(0.06, 0.05, 0.05), 0.75 * dark * (1.0 - 0.8 * on));
      c = mix(c, mix(vec3(0.709, 0.662, 0.581), vec3(0.868, 0.838, 0.769), k.w), ink);
      c = mix(c, c * 1.5, 0.6 * frame * (1.0 - ink));
      float bright = max(ink, frame);
      c = mix(c, vec3(0.0), bright * on);
      glow = bright * (mix(mix(COPPER, PEACH, 0.62), PEACH, ink) * k.x + mix(mix(BLUE, ICE, 0.4), ICE, ink) * k.y);
      halo = mix(0.6 * bright, 1.0, ink) * (ORANGE * k.x + BLUE * k.y);
    }
    tone = 1.0;
  } else if (v_part == ${PART.dish}) {
    c = vec3(0.184, 0.168, 0.156) * grained;
    float lines = max(max(arc(p, vec2(-0.575, -0.03), 0.085), arc(p, vec2(-0.3, 0.62), 0.6)), max(arc(p, vec2(-0.98, 0.42), 0.56), arc(p, vec2(-0.2, -0.95), 0.62)));
    lines = max(lines, max(max(arc(p, vec2(0.18, 0.78), 0.82), arc(p, vec2(1.22, 0.62), 0.86)), max(arc(p, vec2(0.31, 0.02), 0.215), arc(p, vec2(0.9, -0.5), 0.6))));
    c = mix(c, vec3(0.573, 0.522, 0.449), 0.8 * lines);
    // The shade the dial and the rim make on it.
    float r = length(p);
    c *= 1.0 - 0.45 * (1.0 - past(r, 0.438));
    tone = past(lit, 0.7);
    // Its edge behind, under the arms: the rim's foot going on, its small cuts with it.
    float edge = dot(normalize(p), n.xz);
    if (edge > 0.25 && v_at.y < 0.002) {
      vec2 oval = p / vec2(${OVAL.rim.across.toFixed(3)}, p.y > 0.0 ? ${OVAL.rim.front.toFixed(3)} : ${OVAL.rim.back.toFixed(3)});
      float round_ = atan(-oval.x, oval.y) * 22.0;
      float cut = max(line(fract(round_) - 0.5, 0.11), line(fract(round_ * 0.5 + 0.25) - 0.5, 0.05) * past(-n.y, 0.35));
      float fine = 1.0 - smoothstep(0.25, 0.6, fwidth(round_));
      c = mix(vec3(0.214, 0.195, 0.18) * grained, vec3(0.088, 0.082, 0.076), past(-v_at.y, 0.014) * (0.35 + 0.5 * cut * fine));
      c = mix(c, vec3(0.088, 0.082, 0.076), 0.8 * line(v_at.y + 0.014, 0.0022));
      tone = past(lit, 0.5);
    }
  } else if (v_part == ${PART.rim}) {
    c = vec3(0.214, 0.195, 0.18) * grained;
    // Strokes cut across it, in pairs, a little aslant.
    vec2 oval = p / vec2(${OVAL.rim.across.toFixed(3)}, p.y > 0.0 ? ${OVAL.rim.front.toFixed(3)} : ${OVAL.rim.back.toFixed(3)});
    float at0 = 0.55 * (atan(-oval.x, oval.y) + 0.16 * dot(normalize(p), n.xz));
    float strokes = max(max(line(at0 + 0.1, 0.0016), line(at0 + 0.14, 0.0016)), max(line(at0 + 0.21, 0.0016), line(at0 - 0.17, 0.0016)));
    strokes = max(strokes, max(max(line(at0 - 0.23, 0.0016), line(at0 - 0.86, 0.0016)), max(line(at0 + 0.84, 0.0016), line(at0 + 0.9, 0.0016))));
    c = mix(c, vec3(0.484, 0.437, 0.377), 0.6 * strokes);
    tone = past(lit, 0.5);
    body = c;
    // The light along its top: one crisp band, a narrower one in it.
    c = mix(c, vec3(0.365, 0.331, 0.298), past(shine, 0.94));
    c = mix(c, vec3(0.654, 0.607, 0.543), past(shine, 0.985));
    // The small pattern round its foot: a band of close-set cuts, outside and below.
    float outside = dot(normalize(p), n.xz);
    // (It fades out as the rim lifts off the dish: the arms are smooth, as on the owner's photographs.)
    float foot = 1.0 - smoothstep(1.35, 1.95, abs(atan(-oval.x, oval.y)));
    float low = past(outside, 0.0) * (1.0 - past(n.y, 0.02)) * foot;
    float round_ = atan(-oval.x, oval.y) * 22.0;
    float cut = max(line(fract(round_) - 0.5, 0.11), line(fract(round_ * 0.5 + 0.25) - 0.5, 0.05) * past(-n.y, 0.35));
    float fine = 1.0 - smoothstep(0.25, 0.6, fwidth(round_));
    c = mix(c, vec3(0.088, 0.082, 0.076), low * (0.35 + 0.5 * cut * fine));
    c = mix(c, vec3(0.088, 0.082, 0.076), 0.8 * line(n.y - 0.02, 0.03) * past(outside, 0.0) * foot);
  } else if (v_part == ${PART.leg}) {
    c = vec3(0.188, 0.17, 0.157);
    // Curves engraved round it: where leaning planes cut it, its own.
    float id = float(v_key);
    float tall = -dot(v_at, UP);
    vec3 flat_ = v_at + UP * tall;
    float way = hash(id + 0.2) * 6.2832;
    float lean1 = dot(flat_.xz, vec2(cos(way), sin(way)));
    float lean2 = dot(flat_.xz, vec2(sin(way * 1.7), cos(way * 1.7)));
    float lines = max(line(tall - ${(STANDS * 0.72).toFixed(3)} + 1.5 * lean1 - 0.1 * hash(id), 0.0024), line(tall - ${(STANDS * 0.58).toFixed(3)} - 1.9 * lean2, 0.0024));
    lines = max(lines, line(tall - ${(STANDS * 0.8).toFixed(3)} - 0.9 * lean2 + 0.06, 0.0024));
    c = mix(c, vec3(0.26, 0.234, 0.211), past(lit, 0.55)) * grained;
    c = mix(c, vec3(0.607, 0.551, 0.47), 0.75 * lines);
    // Under the dish's shadow, a crisp edge to it.
    c *= 1.0 - 0.42 * (1.0 - past(tall + 0.12 * flat_.x, ${(STANDS * 0.5).toFixed(3)}));
    c *= 1.0 - 0.45 * past(tall, ${(STANDS - 0.012).toFixed(3)});
    tone = past(lit, 0.2);
  } else if (v_part == ${PART.core}) {
    float tall = -dot(v_at, UP);
    c = mix(vec3(0.049, 0.046, 0.043), vec3(0.106, 0.097, 0.091), line(fract(tall * 26.0) - 0.5, 0.18));
  } else if (v_part == ${PART.under}) {
    c = vec3(0.053, 0.05, 0.047);
  } else if (v_part == ${PART.dial}) {
    // Its top nearly black between the keys, a lighter edge, dark walls.
    c = n.y > 0.97 ? vec3(0.05, 0.048, 0.047) : n.y > 0.3 ? vec3(0.237, 0.218, 0.197) : vec3(0.076, 0.072, 0.069);
    tone = 1.0;
  } else if (v_part == ${PART.collar}) {
    // The pleats: nearly black, each with a side to the light (with the light behind it, to the open sky: never one flat black).
    c = mix(vec3(0.041, 0.039, 0.038), vec3(0.133, 0.123, 0.116), step(0.26, max(lit, 0.6 * dot(n, vec3(-0.696, 0.398, 0.597)))));
    c = mix(c, vec3(0.247, 0.228, 0.208), step(0.5, lit));
    c = mix(c, vec3(0.369, 0.339, 0.307), step(0.86, lit));
    tone = 1.0;
  } else if (v_part == ${PART.band}) {
    // The band and its teeth, a dark line where the dome goes in; lit by the dome, blue when it is the next thing to press.
    c = mix(vec3(0.045, 0.042, 0.04), vec3(0.354, 0.329, 0.301), past(length(p), ${(0.1163).toFixed(4)}));
    tone = 1.0;
    glow = 0.85 * BLUE * u_dome.w;
    halo = 0.4 * glow;
  } else {
    // The dome: red stone, a band of light and the window's shine on it; lit, red-orange round the lamp in it, seen through it.
    float up = clamp(n.y, 0.0, 1.0);
    c = mix(vec3(0.243, 0.079, 0.066), vec3(0.373, 0.122, 0.096), past(lit, 0.45));
    c = mix(c, vec3(0.464, 0.167, 0.128), past(lit, 0.88));
    c = mix(c, vec3(0.8, 0.545, 0.478), 0.75 * past(shine, 0.9935));
    c *= 1.0 + 0.2 * u_dome.z;
    float off = length(cross(LAMP - v_at, eye)) / ${HEAD.dome.toFixed(3)};
    vec3 ember = mix(vec3(0.4, 0.05, 0.018), vec3(0.72, 0.17, 0.04), 1.0 - smoothstep(0.1, 0.75, off));
    vec3 fire = mix(vec3(1.0, 0.27, 0.11), vec3(1.0, 0.8, 0.24), 1.0 - smoothstep(0.36, 0.74, off));
    fire = mix(fire, vec3(1.0, 0.98, 0.7), 1.0 - smoothstep(0.24, 0.54, off));
    fire *= mix(0.86, 1.0, smoothstep(0.0, 0.3, up));
    glow = mix(ember * u_dome.x * 0.7, fire, u_dome.y);
    halo = mix(ember * u_dome.x * 0.25, vec3(0.42, 0.13, 0.03), u_dome.y);
    c *= 1.0 - max(0.55 * u_dome.x, u_dome.y);
    // The open gate in it, at the back.
    glow += vec3(0.6, 0.6, 0.95) * min(1.0, 7.0 * u_horizon.b) * smoothstep(0.9, 0.975, dot(reflect(-eye, n), normalize(u_shine - vec3(0.0, 0.5, 0.0))));
    glow += BLUE * u_dome.w * (1.0 - past(up, 0.3));
  }

  if (u_lights > 0.5) {
    o = vec4(halo * (1.0 - 0.5 * u_veil.a), 1.0);
    return;
  }
${w?.tone ?? ''}
  vec3 seen = c * mix(u_shade, u_light, tone);
  // The open gate's light: a wide disc's, soft round every shape, and its sheen on the bronze where that mirrors it (the far keys; hardly any:
  // a blue key is the next one to press).
  if (body.r < 0.0) body = c;
  seen += u_horizon * (2.4 * body * smoothstep(-0.3, 1.0, dot(n, u_shine)) + (v_part == ${PART.dome} ? 0.0 : 0.7) * (0.25 + body) * smoothstep(0.66, 0.98, dot(reflect(-eye, n), u_shine)));
  // The lit dome's light on what is round it, less and less.
  if (v_part != ${PART.dome}) {
    vec3 way = LAMP + vec3(0.0, 0.05, 0.0) - v_at;
    seen += (c + 0.012) * vec3(1.0, 0.41, 0.09) * (0.12 * u_dome.x + u_dome.y) * exp(-max(0.0, length(way) - 0.1) * 8.0) * max(0.0, 0.35 + dot(n, normalize(way)));
  }
  // (Its lights come through the air better than it does.)
  o = vec4(min(mix(seen, u_veil.rgb, u_veil.a) + glow * (1.0 - 0.5 * u_veil.a), vec3(1.0)), 1.0);
${w?.last ?? ''}
}`;
export const dhdSources = (w?: DhdElsewhere): Sources => [vsOf(w), fsOf(w)];
const OWN = dhdSources();

/** How long a light takes to come up and to go, and a key to go down and come back, ms. */
const PACE = { up: 130, down: 420, press: 60, back: 170 } as const;
/** A key seen lit by someone else's press still goes down, for this long, ms. */
const PRESSED = 130;

/** The keys' and the dome's lights on their way to what the look asks. */
export class DhdLights {
  /** Four numbers a key: orange, blue, down, the keyboard on it. */
  readonly keys: Float32Array;
  /** Waiting, lit, the keyboard on it, next. */
  readonly dome = new Float32Array(4);
  private pressed: Float64Array;
  private was: DhdLook | null = null;
  private at = -1;

  constructor(keys = MAX_KEYS) {
    this.keys = new Float32Array(keys * 4);
    this.pressed = new Float64Array(keys).fill(-Infinity);
  }

  /** Brings them on to `now`; whether anything moved. */
  step(look: DhdLook, now: number): boolean {
    const ms = this.at < 0 ? Infinity : Math.max(0, now - this.at);
    this.at = now;
    let moved = false;
    const go = (list: Float32Array, i: number, to: number, up: number, down: number) => {
      const from = list[i]!;
      if (from === to) return;
      const step = ms / (to > from ? up : down);
      list[i] = Math.abs(to - from) <= step ? to : from + Math.sign(to - from) * step;
      moved = true;
    };
    look.keys.forEach((k, i) => {
      // (Not the keys already lit when one comes.)
      if (k === 'active' && this.was && this.was.keys.length === look.keys.length && this.was.keys[i] !== 'active') this.pressed[i] = now;
      go(this.keys, 4 * i, k === 'active' ? 1 : 0, PACE.up, PACE.down);
      go(this.keys, 4 * i + 1, k === 'next' ? 1 : 0, PACE.up, PACE.up);
      go(this.keys, 4 * i + 2, look.down === i || now - this.pressed[i]! < PRESSED ? 1 : 0, PACE.press, PACE.back);
      go(this.keys, 4 * i + 3, look.over === i ? 1 : 0, PACE.press, PACE.press);
    });
    go(this.dome, 0, look.dome === 'armed' ? 1 : 0, PACE.down, PACE.down);
    go(this.dome, 1, look.dome === 'lit' ? 1 : 0, PACE.up * 2, PACE.down * 2);
    go(this.dome, 2, look.over === 'dome' ? 1 : 0, PACE.press, PACE.press);
    go(this.dome, 3, look.domeNext ? 1 : 0, PACE.up, PACE.up);
    this.was = look;
    return moved;
  }
}

/** The keys' symbols on the card, once drawn (null: no longer wanted). */
export async function dhdSymbols(gl: WebGL2RenderingContext, keys: readonly DhdKey[], wanted: () => boolean): Promise<WebGLTexture | null> {
  const picture = await symbolPicture(keys.map(symbolOf));
  if (!wanted() || gl.isContextLost()) return null;
  const symbols = gl.createTexture()!;
  gl.activeTexture(gl.TEXTURE0);
  gl.bindTexture(gl.TEXTURE_2D, symbols);
  const flipped = gl.getParameter(gl.UNPACK_FLIP_Y_WEBGL) as boolean;
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, gl.RED, gl.UNSIGNED_BYTE, picture);
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, flipped);
  gl.generateMipmap(gl.TEXTURE_2D);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  const sharp = gl.getExtension('EXT_texture_filter_anisotropic');
  if (sharp) gl.texParameterf(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 4);
  return symbols;
}

/** Each key's place: its middle's angle, half of what it takes, its ring's inner and outer edge. */
export function keyPlaces(keys: readonly DhdKey[]): Float32Array {
  const places = new Float32Array(MAX_KEYS * 4);
  keys.forEach((k, i) => places.set([k.angle, k.half, HEAD[k.ring].r0, HEAD[k.ring].r1], 4 * i));
  return places;
}
/** It on the card. */
export const uploadDhd = (gl: WebGL2RenderingContext, keys: readonly DhdKey[]): Buffers => uploadMesh(gl, dhdMesh(keys), [[0, 3, 0], [1, 3, 3], [2, 2, 6]], DHD_CORNER);

export class DhdRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ref: ProgramRef;
  private samples: Samples;
  private mesh: Buffers | null = null;
  private symbols: WebGLTexture | null = null;
  private places: Float32Array = new Float32Array(MAX_KEYS * 4);
  private lights = new DhdLights();
  private keys: readonly DhdKey[] | null = null;
  private drawn = '';
  private gone = false;
  private hidden = false;
  /** It has been drawn, its symbols with it. */
  shown = false;

  static create(target: HTMLCanvasElement | Surface): DhdRenderer | null {
    const surface = surfaceFor(target);
    return surface && new DhdRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl);
    this.ref = requestProgram(this.gl, ...OWN);
  }

  get failed() {
    return this.ref.failed;
  }

  /** The keys it has: its shape and their symbols made again when they change. */
  prepare(keys: readonly DhdKey[]) {
    if (keys === this.keys) return;
    this.keys = keys;
    this.drawn = '';
    freeMesh(this.gl, this.mesh);
    this.mesh = uploadDhd(this.gl, keys);
    this.places = keyPlaces(keys);
    this.lights = new DhdLights();
    void dhdSymbols(this.gl, keys, () => !this.gone && keys === this.keys).then((symbols) => {
      if (!symbols) return;
      if (this.symbols) this.gl.deleteTexture(this.symbols);
      this.symbols = symbols;
      this.drawn = '';
    });
  }

  /** Not shown (it is drawn again when it is). */
  hide() {
    if (this.hidden) return;
    this.hidden = true;
    this.drawn = '';
    this.surface.gain?.(0);
    this.samples.free();
  }

  /**
   * Draws it in this pose, in this box (px), if that, its light or its lamps changed (once its program and its symbols are there): all of it, or its
   * dial alone, its keys and its dome (the dialling panel, the owner's request, 2026-12-08).
   */
  draw(keys: readonly DhdKey[], { pose, box }: { pose: Pose; box: Rect }, dpr: number, look: DhdLook, now: number, alone = false) {
    this.prepare(keys);
    const moving = this.lights.step(look, now);
    const { light } = look;
    const key = [...pose.at, pose.focal, pose.far, ...pose.turned, box.x, box.y, box.w, box.h, dpr, ...Object.values(light).flat()].join();
    if (!moving && key === this.drawn) {
      this.samples.free();
      return;
    }
    const gl = this.gl;
    const program = this.ref.get();
    if (!program || !this.symbols || !this.mesh || gl.isContextLost()) return;
    this.drawn = key;
    const { dial, solid } = dhdMesh(keys);
    const w = Math.max(1, Math.round(box.w * dpr));
    const h = Math.max(1, Math.round(box.h * dpr));
    this.surface.place(w, h, box);
    this.samples.begin(w, h);
    gl.useProgram(program.program);
    const u = program.u;
    gl.uniformMatrix4fv(u.u_view!, false, poseMatrix(pose, box));
    gl.uniform3fv(u.u_eye!, [...eyeOfPose(pose)]);
    gl.uniform4fv(u.u_keys!, this.lights.keys);
    gl.uniform4fv(u.u_place!, this.places);
    gl.uniform4fv(u.u_dome!, this.lights.dome);
    gl.uniform3fv(u.u_from!, light.from);
    gl.uniform3fv(u.u_light!, light.light);
    gl.uniform3fv(u.u_shade!, light.shade);
    gl.uniform3fv(u.u_horizon!, light.horizon);
    gl.uniform3fv(u.u_shine!, light.shine);
    gl.uniform4fv(u.u_veil!, light.veil);
    gl.uniform3fv(u.u_sun!, light.sun);
    gl.uniform4fv(u.u_shadow!, light.shadow);
    gl.uniform1f(u.u_under!, light.under);
    if (light.ring.length) {
      gl.uniformMatrix3fv(u.u_world!, false, light.ring.slice(0, 9));
      gl.uniform3fv(u.u_stands!, light.ring.slice(9, 12));
    }
    gl.uniform3f(u.u_ring!, light.ring[12] ?? 0, light.ring[13] ?? 0, light.ring.length ? 1 : 0);
    gl.uniform1f(u.u_cast!, 0);
    gl.uniform1f(u.u_lights!, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.symbols);
    gl.uniform1i(u.u_symbols!, 0);
    gl.bindVertexArray(this.mesh.vao);
    const corners = (from: number, to: number) => gl.drawElements(gl.TRIANGLES, to - from, gl.UNSIGNED_SHORT, from * 2);
    // The ground first: the shade under it, its shadow (where two parts of it fall on the same place, no darker); then it, over them.
    gl.disable(gl.DEPTH_TEST);
    if (!alone) corners(solid, this.mesh.count);
    if (!alone && light.shadow[3] > 0.01) {
      gl.enable(gl.BLEND);
      gl.blendEquation(gl.MAX);
      gl.uniform1f(u.u_cast!, 1);
      corners(0, solid);
      gl.uniform1f(u.u_cast!, 0);
      gl.blendEquation(gl.FUNC_ADD);
      gl.disable(gl.BLEND);
    }
    gl.enable(gl.DEPTH_TEST);
    if (alone) corners(...dial);
    else corners(0, solid);
    this.samples.end(this.surface);
    this.shown = true;
    if (this.hidden) this.surface.gain?.(1);
    this.hidden = false;
    const lights = this.surface.lights?.();
    if (!lights) return;
    // Its lamps alone, all on the dial (nothing of it stands before them but what is drawn after).
    const lit = this.lights.keys.some((v, i) => i % 4 < 2 && v > 0) || this.lights.dome.some((v, i) => i !== 2 && v > 0);
    lights.lit = lit;
    lights.weight = BLOOM;
    if (!lit) return;
    lights.bind();
    gl.disable(gl.BLEND);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.useProgram(program.program);
    gl.uniform1f(u.u_lights!, 1);
    gl.bindTexture(gl.TEXTURE_2D, this.symbols);
    gl.bindVertexArray(this.mesh.vao);
    corners(...dial);
    gl.bindVertexArray(null);
  }

  dispose() {
    this.gone = true;
    freeMesh(this.gl, this.mesh);
    if (this.symbols) this.gl.deleteTexture(this.symbols);
    this.samples.free();
    releaseSurface(this.surface);
  }
}
