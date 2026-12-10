// The unstable vortex bursting out of the gate (the owner's request, 2026-12-07), drawn by the graphics card (WebGL2 only):
// a layer of the scene's canvas in front of the gate, among the characters by its depth. When and how far it comes is
// lib/vortex.ts's; here its look, after the owner's clip of the show seen from the ramp: a round burst coming at whoever
// looks, in metres and in the ground's perspective (lib/gl3d.ts). It goes forward as a flux, not as one shape pushed along
// (the owner): puffs that come up between one another all over its front, swell over the others and are passed by the next
// (lib/vortex.ts `placePuffs`), over a plain body that fills the gaps; tufts at their edges; four flat tones, broken
// by fine streaks the way they go. It shines by its own light, as the event horizon does, so nothing shows through it (the owner's
// rule): white where it is deep, bluer at its edges, its small waves catching the light inside as
// the open event horizon's do. No splash is thrown off it, and it does not turn (the owner). Under the sea, bubbles rise from it. Drawn only while there is something of it: the
// rest of the time the layer is one pixel. Its programs, and the event horizon's, are made ready one by one once
// the scene has been there for a while, or at once as the gate stirs; and drawn with once, unseen (`warm`): on Windows the browsers
// compile a shader of two colours again the first time it is drawn with, which froze the first vortex for 0.3 s as it burst out.
import { BENT, BLUEST, DEEP_WATER, NOISE, SLOPED } from './eventHorizon.ts';
import type { Veil } from './gateLight.ts';
import { HORIZON_RADIUS } from './gateShine.ts';
import { EYE_GLSL, Samples, freeMesh, setEye, uploadMesh, type Buffers } from './gl3d.ts';
import { BLUR_SOURCES, Blur } from './glBlur.ts';
import { HAZE, HORIZON_SOURCES } from './glHorizon.ts';
import { Ahead, ZERO_GLSL, requestProgram, type Program, type ProgramRef, type Sources } from './glProgram.ts';
import { releaseSurface, surfaceFor, type Rect, type Surface } from './glSurface.ts';
import { BOILS, CAP, baseAt, placeBoils, NARROWS, PUFFS, PUFF_FLOATS, ROUGH, WHEN, fluxAt, hazeAt, inSea, joinedAt, lastOf, leant, meltAt, ownOf, placePuffs, puffsOf, radiusAt, reachAt, roomiest, smearAt, tornAt, turbulentAt, widthAt, type Own, type Puff, type Vortex, type VortexParams } from './vortex.ts';
import { scaleAt, type Eye } from './character/ground.ts';
import { orderOf } from './character/glPerson.ts';

/** Its body's skin, rings from its tip to its foot, half of them on its head; a puff's. */
const BODY = [52, 72] as const;
const PUFF = [18, 40] as const;
/** Where it is seen from all round, smaller and with foam over it. */
const LIGHT_PUFF = [12, 28] as const;
/** The tufts of its spray. */
const TUFTS_OF_SPRAY = 1500;
const BUBBLES = 900;
/** At most this many pixels are drawn; fewer on a phone (its three pixels a px, on a card many times slower). */
const MOST_PIXELS = 1_700_000;
const MOST_ON_A_PHONE = 900_000;
/** Its programs are made ready from this long after the scene is made, ms, this far apart (all at once if the gate stirs before). */
const PREPARED = 8000;
const APART = 1500;
/** How far its outline is blurred at the most, of the disc's width. */
export const EDGE = 0.05;
/** An iris closing on it: it is gone in this long, ms. */
const CUT = 250;
/** How deep its puffs' tufts are, of their radius, at the most frayed; and how far their lumps and tufts stand out, m. */
const TUFTS = 0.55;
const RAGGED = 0.4;

/** Its sources seen another way, from anywhere (src/tuner/camera/gateWorld.ts): GLSL that has `seen(vec3)`; what its corners and its pixels have more; the eye's place; GLSL for `o` after it. */
/** (`foot`: the event horizon's own colour at a place before it, `xy` from its middle, m.) */
export type VortexElsewhere = { eye: string; vs: string; round: string; fs: string; at: string; foot: string; last: string };
// Its body, behind its puffs, and its puffs: one program for both (two took twice as long to make ready, the same colours twice).
const vsOf = (w?: VortexElsewhere) => `#version 300 es
precision highp float;
// Its body: from its tip (0) to its foot (1); a puff: from its top to under its edge; round it, in turns.
layout(location = 0) in vec2 a_st;
// A puff's: lib/vortex.ts placePuffs.
layout(location = 1) in vec4 a_ball;
layout(location = 2) in vec4 a_way;
uniform bool u_puffs;
// How much its puffs are one mass (the owner's request: each stood out, more so as it moved); how small the shades over it are.
uniform vec2 u_merge;
uniform float u_reach;
// How far its flux has come, m.
uniform float u_flux;
// Its head's radius, its neck's.
uniform vec4 u_shape;
// Where its tip leans (m), its whole length, its own number.
uniform vec4 u_lean;
uniform float u_centre;
// Its head's length now.
uniform float u_cap;
// How frayed; how far it has boiled, dragged back in.
uniform vec2 u_tufts;
// Its base: its radius on the event horizon, how far out it goes on widening into it, m, how it curves.
uniform vec3 u_base;
// How uneven it is, m; how far its foam has run, m; its spray: whether this is it (its time then, s), how far it goes, m.
uniform vec2 u_uneven;
uniform vec2 u_shell;
// The tongues its front is torn into: how long, m, how close, how far they splay, how far down its body they begin; their clock.
uniform vec4 u_spikes;
uniform float u_spiked;
// The crests on its sides: how high, m, how close, how far they lean forward (less than 0: back), how ragged.
uniform vec4 u_sides;
// Where along it they end, m from the event horizon.
uniform float u_sidesEnd;
// 0: torn tongues, 1: sharp spikes.
uniform float u_sharp;
${ZERO_GLSL}
${w?.eye ?? EYE_GLSL}
out vec3 v_at;
// The way it faces: as the smooth dome, and as it is.
out vec3 v_dome;
out vec3 v_out;
// Where its foam is taken from: one mass, running along it. A tuft of its spray: where on it, how far through its life, its number.
out vec3 v_foam;
out vec4 v_tuft;
// How far up a tongue it is.
out float v_spike;
// How far up a crest.
out float v_side;
// Where its streaks and its clumps are taken from; how far it stands out, and how much is streaks.
out vec3 v_streaks;
out vec3 v_clumps;
out vec2 v_in;
${NOISE}
${w ? `${BENT}uniform vec3 u_bent;` : ''}
// Rounded lumps with soft creases between them, of two sizes.
float swollen(vec3 q) {
  float d = noise(q) - 0.5;
  return min(1.0, 2.6 * sqrt(d * d + 0.004));
}
float lumps(vec3 p) {
  vec3 q = p * vec3(1.1, 1.7, 1.5) + a_way.z * 60.0 + u_tufts.y * vec3(0.5, -0.4, 1.0);
  float sum = 0.0;
  float a = 0.75;
  for (int i = 0; i < 3 + u_zero; i++) {
    sum += a * swollen(q);
    q = q * 2.3 + 4.7;
    a = i == 0 ? 0.25 : 0.14;
  }
  return sum;
}
// What all of it shares, at a place of it (from its axis, the way out from there, how far behind its tip): its streaks, its clumps,
// how much is streaks. One pattern over it all, running out with its flux.
vec3 streaksAt(vec2 round, float far) {
  return vec3(round * 5.5, 1.15 * (far - u_flux)) + u_lean.w * 31.0;
}
vec3 clumpsAt(vec2 across, float back) {
  // (Over its front no streaks, which all ran to its tip, only clumps, without a middle: the owner's note. Sucked back, they change
  // as they go: not the same ones coming back.)
  return u_merge.y * vec3(across * 1.5 + u_tufts.y * vec2(0.9, -0.7), 1.5 * back - u_flux) + u_lean.w * 13.0;
}
float streaked(float far) {
  return smoothstep(2.2, 3.4, far);
}
// A smooth round head and what follows it (st: as a_st).
void body(vec2 st) {
  float turn = st.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float back;
  float r;
  vec3 n;
  if (st.x < 0.5) {
    float phi = st.x * 3.14159265;
    back = u_cap * (1.0 - cos(phi));
    r = u_shape.x * sin(phi);
    n = normalize(vec3(round * sin(phi) / u_shape.x, cos(phi) / u_cap));
  } else {
    // (Closer rings towards its foot.)
    float down = 2.0 - 2.0 * st.x;
    back = u_cap + (1.0 - down * down) * max(0.0, u_reach - u_cap);
    r = mix(u_shape.x, u_shape.y, smoothstep(0.0, ${NARROWS.toFixed(2)}, back - u_cap));
    n = vec3(round, 0.0);
  }
  // What is not out of the gate yet stays flat on it.
  float z = u_reach - back;
  if (z < 0.0) {
    back = u_reach;
    z = 0.0;
    r = u_reach < u_cap ? u_shape.x * sqrt(max(0.0, 1.0 - pow(1.0 - u_reach / u_cap, 2.0))) : r;
  }
  // It is the event horizon's own water drawn out: it widens into it.
  float flat_ = 1.0 - min(1.0, z / u_base.y);
  if (flat_ > 0.0 && u_base.x > r) {
${w ? `    // (Rounded over until it lies flat on it: no edge where they meet.)
    float e = min(0.9999, pow(flat_, u_base.z));
    float more = (u_base.x - r) * (1.0 - sqrt(1.0 - e));
    n = normalize(n + vec3(0.0, 0.0, 0.5 * (u_base.x - r) * u_base.z * e / max(flat_, 0.05) / sqrt(1.0 - e) / u_base.y));` : `    float more = (u_base.x - r) * pow(flat_, u_base.z);
    n = normalize(n + vec3(0.0, 0.0, more * u_base.z / max(flat_, 0.05) / u_base.y));`}
    r += more;
  }
  v_dome = n;
  v_out = n;
  float far = length(vec2(r, back));
  v_streaks = streaksAt(round, far);
  v_clumps = clumpsAt(round * r, back);
  v_in = vec2(0.62, streaked(far));
  v_at = vec3(round * r + u_lean.xy * pow(max(0.0, z) / u_lean.z, 1.4) + vec2(0.0, u_centre), z);
}
// Each a swollen cap facing out of the head, drawn out the way it goes.
void puff() {
  float turn = a_st.y * 6.2831853;
  float tilt = a_st.x * 1.95;
  // The way it goes, across it, out of the head.
  vec3 l = vec3(sin(tilt) * cos(turn), sin(tilt) * sin(turn), cos(tilt));
  vec2 round = vec2(cos(a_way.x), sin(a_way.x));
  vec3 n = vec3(round * sin(a_way.y), cos(a_way.y));
  vec3 t = vec3(round * cos(a_way.y), -sin(a_way.y));
  mat3 frame = mat3(t, cross(n, t), n);
  // (Here, then a little along each way: how it slopes.)
  float h = 0.0;
  vec3 g = vec3(0.0);
  for (int i = 0; i < 4 + u_zero; i++) {
    vec3 way = vec3(i == 1, i == 2, i == 3);
    float there = lumps(l + 0.06 * way);
    if (i == 0) h = there;
    else g += (there - h) * way;
  }
  g *= 0.24 / 0.06;
  // Tufts round its edge, longer behind it.
  float edge = smoothstep(0.35, 0.95, sin(tilt));
  float tuft = noise(vec3(l.xy * 7.0, 2.0) + a_way.z * 23.0) - 0.5 + 0.7 * (noise(vec3(l.xy * 15.0, 7.0) + a_way.z * 41.0) - 0.5);
  vec3 p = l * (1.0 + 0.24 * (h - 0.4) + u_tufts.x * tuft * edge) * vec3(1.15, 1.0, 1.0);
  v_dome = n;
  v_out = frame * normalize(l - (g - dot(g, l) * l));
  v_streaks = vec3(p.x * 0.75, p.y * 4.2, p.z * 1.2) * a_ball.w + a_way.z * 31.0 + u_tufts.y * vec3(0.4, 0.3, 1.1);
  v_clumps = p * a_ball.w * 1.5 + a_way.z * 13.0 + u_tufts.y * vec3(-0.6, 0.5, 0.9);
  v_in = vec2(l.z * (0.85 + 0.35 * h) + 0.16 * a_way.w, smoothstep(0.75, 1.4, a_way.y));
  v_at = a_ball.xyz + frame * p * a_ball.w;
  v_at.z = max(v_at.z, 0.0);
  if (u_merge.x > 0.0) {
    // One mass: the shades of the whole run on from one puff to the next (less merged, each a little apart), lit as the dome is there.
    vec2 across = v_at.xy - u_lean.xy * pow(v_at.z / u_lean.z, 1.4);
    float back = u_reach - v_at.z;
    float far = length(vec2(length(across), back));
    float loose = 1.0 - u_merge.x;
    vec3 apart = 2.4 * loose * loose * (fract(a_way.z * vec3(7.1, 13.7, 29.3)) - 0.5);
    v_streaks = streaksAt(across / max(length(across), 0.05), far) + apart;
    v_clumps = clumpsAt(across, back) + apart;
    vec3 whole = normalize(vec3(across / (u_shape.x * u_shape.x), max(0.0, 1.0 - max(0.0, back) / u_cap) / u_cap) + vec3(0.0, 0.0, 0.001));
    v_dome = normalize(mix(v_dome, whole, u_merge.x));
    v_out = normalize(mix(v_out, whole, u_merge.x));
    v_in = mix(v_in, vec2(0.62, streaked(far)), u_merge.x);
  }
  v_at.y += u_centre;
}
${w?.vs ?? ''}
// Swollen here, narrower there, all of it alike; not its base, held by the ring.
void shaped() {
  vec2 off = v_at.xy - vec2(0.0, u_centre);
  if (u_uneven.x > 0.0) {
    float there = smoothstep(0.3, 2.2, v_at.z);
    vec3 q = vec3(off * 0.42, 0.55 * (v_at.z - 0.6 * u_uneven.y)) + u_lean.w * 47.0;
    off *= 1.0 + u_uneven.x * there * (0.75 * (noise(q) - 0.5) + 0.35 * (noise(q * 2.3 + 5.0) - 0.5));
    off += u_uneven.x * there * 0.5 * (vec2(noise(vec3(0.0, 3.0, q.z)), noise(vec3(7.0, 0.0, q.z))) - 0.5);
  }
  v_foam = vec3(off, v_at.z - u_uneven.y) + u_lean.w * 19.0;
  v_side = 0.0;
  if (u_sides.x > 0.0) {
    // Foam thrown up in crests along it, after the owner's picture of the show: in groups, small ones on the big ones, running with the rest of it.
    float there = smoothstep(0.1, 0.8, (u_reach - v_at.z) / u_cap) * smoothstep(0.9, 2.4, v_at.z) * (1.0 - smoothstep(u_sidesEnd - 0.5, u_sidesEnd, v_at.z));
    if (there > 0.0) {
      vec3 q = v_foam * vec3(1.0, 1.0, 0.8) * 1.3 * u_sides.y;
      float group = smoothstep(0.34, 0.66, noise(q * 0.55 + 3.0));
      float crest = smoothstep(0.42, 0.78, noise(q * 1.25 + 9.0));
      float small = smoothstep(0.4, 0.8, noise(q * 2.9 + 17.0));
      v_side = there * (0.2 + 0.8 * group) * (0.6 * crest + (0.2 + 0.3 * crest) * small);
      vec3 up = vec3(normalize(off + 1e-4), u_sides.z) * v_side * u_sides.x;
      off += up.xy;
      v_at.z += up.z;
      // (Foam up there too, not what is below stretched over it.)
      v_foam += up;
    }
  }
  v_spike = 0.0;
  if (u_spikes.x > 0.0) {
    float far = u_reach - v_at.z;
    float there = 1.0 - smoothstep(0.35 * u_cap + u_spikes.w, u_cap + 1.6 * u_spikes.w, far);
    if (there > 0.0) {
      // Its front torn into tongues of water thrown forward, after the owner's clip: broad ones, smaller ones out of them, each as long as what is behind it on the way it goes.
      vec3 q = vec3(off * 0.62 * u_spikes.y, u_spiked) + u_lean.w * 71.0;
      float broad = smoothstep(0.4, 0.82, noise(q));
      float small = smoothstep(0.38, 0.85, noise(q * vec3(2.3, 2.3, 1.6) + 5.0));
      float fine = smoothstep(0.35, 0.85, noise(q * vec3(5.2, 5.2, 2.4) + 11.0));
      v_spike = there * (0.5 * broad + (0.12 + 0.5 * broad) * small + (0.05 + 0.3 * small) * fine);
      vec3 way = normalize(vec3(u_spikes.z * off / max(0.4, u_shape.x), 1.0));
      if (u_sharp > 0.0) {
        // Cones scattered over it, each its own height, as sharp seen from any side.
        vec3 n = normalize(v_dome);
        vec3 p = v_foam * 1.5 * u_spikes.y;
        float high = 0.0;
        for (int i = 0; i < 27 + u_zero; i++) {
          vec3 c = floor(p) + vec3(i % 3, (i / 3) % 3, i / 9) - 1.0;
          vec3 r = 0.5 + 0.5 * hash3(c + 0.5);
          vec3 d = c + r - p;
          float along = dot(d, n);
          float cone = max(0.0, 1.0 - length(d - n * along) / (0.38 + 0.3 * r.y)) * (1.0 - smoothstep(0.35, 0.75, abs(along)));
          high = max(high, pow(cone, 1.25) * (0.35 + 0.65 * r.x));
        }
        v_spike = mix(v_spike, 0.6 * there * high, u_sharp);
        way = normalize(mix(way, normalize(n + vec3(0.0, 0.0, 0.3)), u_sharp));
      }
      off += way.xy * v_spike * u_spikes.x;
      v_at.z += way.z * v_spike * u_spikes.x;
      v_foam += way * v_spike * u_spikes.x * (1.0 - 0.6 * u_sharp);
    }
  }
  v_at.xy = off + vec2(0.0, u_centre);
  v_at.z = max(v_at.z, 0.0);
${w ? `  // (Its foot lies on the event horizon as that is bent.)
  float low = 1.0 - min(1.0, v_at.z / max(0.05, u_base.y));
  v_at.z += bentAt(min(1.0, length(off) / ${HORIZON_RADIUS.toFixed(4)}), u_bent) * ${HORIZON_RADIUS.toFixed(4)} * low * low;` : ''}
}
float chance(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
// A tuft of its spray: thrown off somewhere on it, swelling as it is left behind, gone; then another elsewhere. It turns to the eye.
void tuft() {
  float i = a_st.x;
  float t = u_shell.x * (1.1 + 0.9 * chance(vec2(i, 3.0))) + chance(vec2(i, 7.0));
  float life = fract(t);
  float which = floor(t) + u_lean.w * 91.0;
  float from = chance(vec2(i, which + 11.0));
  float big = chance(vec2(i + 0.5, which + 23.0));
  body(vec2(from < 0.3 ? 0.15 + from * 1.16 : 0.5 + 0.48 * sqrt((from - 0.3) / 0.7), chance(vec2(i, which + 37.0))));
  shaped();
  vec3 n = normalize(v_out);
  float far = u_shell.y * (0.3 + 0.9 * big) * (0.25 + 0.75 * life) * smoothstep(0.2, 1.4, v_at.z);
  float wide = (0.14 + 0.95 * u_shell.y * (0.35 + 0.65 * big)) * (0.7 + 0.4 * life) * smoothstep(0.9, 2.2, v_at.z);
  // (Never off it: it has no splash, only frayed edges.)
  v_at += n * 0.35 * far - vec3(0.0, 0.0, 0.4 * far);
  vec3 to = normalize(${w?.at ?? 'vec3(0.0, u_eye)'} - v_at);
  vec3 right = normalize(cross(vec3(0.0, 1.0, 0.0), to) + vec3(1e-4, 0.0, 0.0));
  v_tuft = vec4(float(gl_VertexID & 1) * 2.0 - 1.0, float((gl_VertexID >> 1) & 1) * 2.0 - 1.0, life, chance(vec2(i, which + 53.0)));
  v_at += (right * v_tuft.x + cross(to, right) * v_tuft.y) * wide;
  v_at.z = max(v_at.z, 0.01);
}
void main() {
  v_tuft = vec4(0.0);
  if (u_shell.x > 0.0) tuft();
  else {
    if (u_puffs) puff();
    else body(a_st);
    shaped();
  }
${w?.round ?? ''}
  gl_Position = seen(v_at);
}`;

const fsOf = (w?: VortexElsewhere) => `#version 300 es
precision highp float;
in vec3 v_at;
in vec3 v_dome;
in vec3 v_out;
in vec3 v_foam;
in vec4 v_tuft;
in float v_spike;
in float v_side;
uniform vec4 u_sides;
uniform float u_torn;
// Drawn twice (its hundreds of layers, each shaded where none of it showed, froze a graphics card: the owner's, 2026-12-09): 0, only which of them shows at each place; 1, the colours of that one alone.
uniform int u_pass;
in vec3 v_streaks;
in vec3 v_clumps;
in vec2 v_in;
${w?.fs ?? 'uniform vec2 u_eye;'}
uniform float u_centre;
// Its streaks, how blue it is, how frayed.
uniform vec3 u_look;
// How deep its puffs stand out; how detailed it is; how much has dissolved; how much it is still the white disc.
uniform vec4 u_deep;
// How white the disc is that it comes out of.
uniform float u_white;
// How far from the event horizon it breaks up into it, m.
uniform float u_melts;
// Its foam: how deep the blue between its billows, how small they are, how much of it is blue, its relief.
uniform vec4 u_foam;
// Its spray: whether this is it, how far it goes; how thick, how fine.
uniform vec2 u_shell;
uniform vec2 u_spray;
// How steel grey it is, how pale its top and its front are, how soft, how much of this look it has in the 2D game.
uniform vec4 u_steel;
// How far it is on its way back, 0 to 1: its foam drawn out into streaks.
uniform float u_back;
// Its small waves: how many of them glint, how small they are.
uniform vec2 u_fine;
uniform vec4 u_veil;
${ZERO_GLSL}
layout(location = 0) out vec4 cover;
layout(location = 1) out vec4 o;
${NOISE}
${SLOPED}
${w ? `${DEEP_WATER}// The disc behind it, as it is drawn (lib/glHorizon.ts).
uniform vec4 u_behind;
uniform vec2 u_behindClock;
uniform vec2 u_over;
uniform vec3 u_bent;
${BENT}` : ''}
// Heaped billows, creased between them, of four sizes: 0 in a crease, about 1 on top.
float billow(vec3 q) {
  // (Curled a little, never in rows.)
  q += 0.2 * vec3(noise(q * 0.7 + 1.7), noise(q * 0.7 + 8.3), noise(q * 0.7 + 4.9));
  float sum = 0.0;
  float a = 0.43;
  for (int i = 0; i < 4 + u_zero; i++) {
    sum += a * min(1.0, 3.4 * abs(noise(q) - 0.5));
    q = vec3(0.8 * q.x + 0.6 * q.z, q.y, 0.8 * q.z - 0.6 * q.x) * 2.13 + 3.7;
    a *= 0.64;
  }
  return sum;
}
// Its foam there: billows, or on its way back streaks, the one fading into the other (stretched into it, all of it shot outwards).
float foamAt(vec3 q) {
  float a = u_back < 1.0 ? billow(q) : 0.0;
  if (u_back <= 0.0) return a;
  float b = billow(q * vec3(1.0, 1.0, 0.36) + 23.0);
  // (As strong half way.)
  return 0.5 + (mix(a, b, u_back) - 0.5) * (1.0 + 0.4 * 4.0 * u_back * (1.0 - u_back));
}
void main() {
  vec3 n = normalize(v_out);
  vec3 dome = normalize(v_dome);
  vec3 from = ${w?.at ?? 'vec3(0.0, u_eye)'};
  vec3 eye = normalize(from - v_at);
  // How much of the look of a cloud it has: all of it where it is seen from all round, the same from every side; in the 2D game, seen from in front alone, as much as is set.
  float aside = ${w ? '1.0' : 'u_steel.w'};
  float foamy = aside * u_foam.x;
  vec3 foam = v_foam * vec3(1.0, 1.0, 0.9) * 1.25 * u_foam.y;
  float turned = 1.0 - abs(dot(n, eye));
  // Whole there, as nearly everywhere on it: nothing more to work out.
  bool tuft = u_shell.x > 0.0;
${w ? `  // How far over the event horizon, as that is bent.
  float above = v_at.z - bentAt(min(1.0, length(v_at.xy - vec2(0.0, u_centre)) / ${HORIZON_RADIUS.toFixed(4)}), u_bent) * ${HORIZON_RADIUS.toFixed(4)};` : ''}
  bool frays = u_shell.y > 0.0 && aside > 0.0 && turned > 0.93 - 0.06 - 0.45 * min(1.0, u_shell.y * 2.0);
  // (Along its outline alone: torn where it faces the eye, what is behind showed through.)
  float outline = smoothstep(0.4, 0.75, turned);
  bool tears = outline > 0.0 && ((u_torn > 0.0 && v_spike > 0.05) || (u_sides.w > 0.0 && v_side > 0.05));
  bool melts = u_melts > 0.0 && ${w ? 'above < 0.1' : 'v_at.z < 4.6 * u_melts'};
${w ? '  // (Its far side: never seen.)\n  if (!tuft && dot(n, eye) < -0.3) discard;' : ''}
  if (u_pass == 0 && !tuft && !frays && !tears && !melts && u_deep.z <= 0.0 && (u_look.z <= 0.0 || turned < mix(1.3, 0.82, u_look.z) - 0.05 - 1.3 * u_look.z)) {
    cover = vec4(1.0);
    o = vec4(0.0);
    return;
  }
  // (Nothing of a tuft there, whatever its foam.)
  float come = smoothstep(0.0, 0.2, v_tuft.z) * (1.0 - v_tuft.z * v_tuft.z);
  float thin = -0.2 - 1.05 * length(v_tuft.xy) - 0.75 * (1.0 - come) + 0.6 * (u_spray.x - 0.5);
  if (tuft && thin < -1.58) discard;
  bool grain = u_pass == 1 || (!tuft && (melts || u_deep.z > 0.0 || u_look.z > 0.0));
  // Fine streaks, the way it goes.
  float fine = 0.0;
  float a = 0.5;
  vec3 q = v_streaks;
  if (grain) for (int i = 0; i < 3 + u_zero; i++) {
    fine += a * (noise(q) - 0.5);
    q = q * 2.15 + 3.1;
    a *= 0.7;
  }
  float clumps = 0.0;
  a = 0.62;
  q = v_clumps;
  if (grain) for (int i = 0; i < 3 + u_zero; i++) {
    clumps += a * (noise(q) - 0.5);
    q = q * 2.35 + 5.0;
    a *= 0.65;
  }
  fine = mix(clumps, fine, 0.9 * v_in.y);
  float fade = 1.0;
  float whole = u_look.z > 0.0 ? 1.0 - smoothstep(-0.05, 0.05, turned - mix(1.3, 0.82, u_look.z) + 1.3 * u_look.z * fine) : 1.0;
  // (Into flakes, its edges first.)
  if (u_pass == 0 && u_deep.z > 0.0) whole *= smoothstep(-0.05, 0.05, 1.1 * clumps + 0.7 * fine - 0.5 * (1.0 - abs(dot(dome, eye))) + 1.05 - 1.9 * u_deep.z);
  // Its foot goes over into the event horizon flake by flake.
  if (u_melts > 0.0) {
    if (u_pass == 0) whole *= mix(smoothstep(-0.08, 0.08, v_at.z / u_melts - 0.45 + 1.3 * clumps + 0.5 * fine), 1.0, aside);
    // (Seen from all round, it is the disc's own colours there: only its very rim, lying on it, fades.)
    fade = ${w ? 'smoothstep(0.0, 0.1, above)' : 'mix(1.0, smoothstep(0.0, 3.4 * u_melts, v_at.z + 1.1 * u_melts * clumps), aside)'};
  }
  if (u_shell.x > 0.0) {
    // Ragged, thinning out as it goes.
    foam = vec3(v_tuft.x * 0.55 * u_spray.y, v_tuft.y * 0.95 * u_spray.y, v_tuft.w * 61.0 + 0.5 * v_tuft.z);
    if (u_pass == 0) whole = smoothstep(-0.24, 0.24, 1.35 * billow(foam) + thin) * aside;
  } else if (u_pass == 0 && frays) {
    // Its own edges frayed as they turn away.
    whole *= mix(1.0, 1.0 - smoothstep(-0.06, 0.06, turned - 0.93 + 0.9 * min(1.0, u_shell.y * 2.0) * (0.5 - foamAt(foam * 1.5 * u_spray.y + 11.0))), aside);
  }
  // A tongue, a crest frays towards its tip.
  if (u_pass == 0 && tears && !tuft) whole *= smoothstep(-0.1, 0.1, billow(foam * vec3(1.7, 1.7, 1.2) + 31.0) + 0.75 - outline * max(u_torn * (0.35 + 1.1 * v_spike) * step(0.05, v_spike), u_sides.w * (0.35 + 1.2 * v_side) * step(0.05, v_side)));
  if (u_pass == 0) {
    if (whole < 0.02 || fade < 0.004) discard;
    cover = vec4(0.0, 0.0, 0.0, whole);
    o = vec4(0.0);
    return;
  }
  // By its own light, whitest where the eye looks deep into it: as the dome it is, then as its puffs, blue where they come out from
  // between the others.
  float light = 0.43 + 0.28 * dot(dome, eye) + u_deep.x * (0.3 * dot(n - dome, eye) + 0.9 * (min(v_in.x, 1.05) - 0.81));
  light += 0.72 * u_look.x * fine;
  // Its fine water, the event horizon's own (the owner's request): small waves of three sizes, how they tilt, how high they are.
  float detail = u_deep.y * (1.0 - u_deep.w * u_deep.w);
  vec3 tilt = vec3(0.0);
  float high = 0.0;
  a = 1.0;
  q = v_clumps * 2.6 * u_fine.y;
  for (int i = 0; i < 3 + u_zero; i++) {
    vec4 s = sloped(q);
    tilt += a * s.xyz;
    high += a * s.w;
    q = vec3(0.8 * q.x + 0.6 * q.y, 0.8 * q.y - 0.6 * q.x, q.z) * 2.15 + 7.7;
    a *= 0.72;
  }
  light += detail * (0.52 * high - 0.13);
  // Whether it is before the white disc, or past it.
  vec2 behind = from.xy + (v_at.xy - from.xy) * from.z / ${w ? 'max(0.001, from.z - v_at.z)' : '(from.z - v_at.z)'} - vec2(0.0, u_centre);
  float disc = 1.0 - smoothstep(-0.02, 0.02, length(behind) - ${HORIZON_RADIUS.toFixed(3)});
  // It is the disc stretching out: as white at first, its own shades coming with the way it goes, its edges lost in the disc last.
  float far = 1.0 - abs(dot(dome, eye));
  light += u_deep.w * u_deep.w * 0.75 + 0.9 * u_deep.w * disc * smoothstep(0.15, 0.8, far);
  float f = max(0.012, 0.75 * fwidth(light));
  float blue = mix(-0.22, 0.26, u_look.y);
  // Its tones, the bluest first: flat patches, or melting into one another the more detailed it is.
  f += 0.055 * detail;
  vec3 c = mix(vec3(0.45, 0.62, 0.83), vec3(0.36, 0.51, 0.76), min(1.0, detail));
  c = mix(c, vec3(0.63, 0.77, 0.92), smoothstep(-f, f, light - blue - 0.18));
  c = mix(c, vec3(0.82, 0.89, 0.97), smoothstep(-f, f, light - blue - 0.38));
  c = mix(c, mix(vec3(0.97, 0.985, 1.0), ${BLUEST}, (1.0 - u_white) * u_deep.w), smoothstep(-f, f, light - blue - 0.60));
  if (detail > 0.0) {
    // The light is inside it: as on the open surface, its waves catch it where they tilt just so, all over where it faces the eye,
    // only their steep sides further round.
    vec3 round = dome - eye * dot(dome, eye);
    vec3 off = tilt - eye * dot(tilt, eye) - 1.5 * round;
    float d = length(off) / (0.8 * max(0.05, u_fine.x));
    float soft = min(0.6, fwidth(d));
    c = mix(c, vec3(0.72, 0.84, 0.97), 0.6 * min(1.0, detail) * (1.0 - smoothstep(1.0, 1.5 + soft, d)) * step(c.r, 0.72));
    c = mix(c, vec3(0.97, 0.99, 1.0), min(1.0, detail) * (1.0 - smoothstep(0.85 - 0.5 * soft, 1.0 + 0.5 * soft, d)));
  }
  if (foamy > 0.0) {
    // Its billows: white on top, steel blue, a deep blue in the creases; the paler side of each towards the sky.
    float top = u_shell.x > 0.0 ? billow(foam) : foamAt(foam);
    vec3 side = normalize(vec3(0.0, 1.0, 0.0) + 0.5 * eye);
    float relief = (u_shell.x > 0.0 ? billow(foam + 0.16 * side) : foamAt(foam + 0.16 * side)) - top;
    // Pale on top and at its front, dark below: the whole of it as one cloud.
    float cloud = u_steel.y * (0.34 * dome.y + 0.3 * max(0.0, dome.z) * (0.45 + 0.55 * smoothstep(-0.5, 0.6, dome.y)) - 0.06);
    float calm = 1.0 - 0.5 * u_steel.z * (1.0 - 0.6 * smoothstep(0.1, 0.7, max(dome.y, dome.z)));
    float h = 0.47 + calm * (top - 0.47 + 0.16 * high) - 0.9 * calm * u_foam.w * relief + 0.2 * u_foam.w * dot(n - dome, side) + cloud - 0.5 * (u_foam.z - 0.5);
    // (A tuft: as pale as it is thick, its upper side paler.)
    if (u_shell.x > 0.0) h = 0.2 + calm * 0.62 * (top - 0.1) + 0.12 * u_foam.w * v_tuft.y + cloud - 0.5 * (u_foam.z - 0.5);
    // (Still the white disc as it bursts out, and as it goes back into it.)
    h += 0.75 * u_deep.w + 0.22 * v_spike + 0.3 * v_side * min(1.0, 2.0 * u_sides.x);
    float e = max(0.045 + 0.07 * u_steel.z, 0.7 * fwidth(h));
    vec3 f_ = mix(vec3(0.1, 0.19, 0.38), vec3(0.22, 0.36, 0.6), smoothstep(-e, e, h - 0.22));
    f_ = mix(f_, vec3(0.42, 0.57, 0.79), smoothstep(-e, e, h - 0.36));
    f_ = mix(f_, vec3(0.64, 0.77, 0.92), smoothstep(-e, e, h - 0.5));
    f_ = mix(f_, vec3(0.85, 0.92, 0.985), smoothstep(-e, e, h - 0.64));
    f_ = mix(f_, vec3(0.98, 0.99, 1.0), smoothstep(-e, e, h - 0.82));
    vec3 steel = mix(vec3(0.17, 0.2, 0.3), vec3(0.29, 0.33, 0.45), smoothstep(-e, e, h - 0.22));
    steel = mix(steel, vec3(0.42, 0.48, 0.6), smoothstep(-e, e, h - 0.36));
    steel = mix(steel, vec3(0.57, 0.64, 0.73), smoothstep(-e, e, h - 0.5));
    steel = mix(steel, vec3(0.78, 0.85, 0.89), smoothstep(-e, e, h - 0.66));
    steel = mix(steel, vec3(0.96, 0.98, 0.98), smoothstep(-e, e, h - 0.86));
    f_ = mix(f_, steel, u_steel.x);
${w ? '' : `    // (At its foot, the mist it leaves there.)
    float foot = 1.0 - smoothstep(0.2, 2.6, v_at.z - 0.8 * (top - 0.5));
    f_ = mix(f_, mix(mix(vec3(0.3, 0.45, 0.76), vec3(0.5, 0.66, 0.9), smoothstep(0.1, 0.5, h)), vec3(0.8, 0.89, 0.985), smoothstep(0.45, 0.85, h)), 0.9 * foot);
`}    c = mix(c, f_, min(1.0, foamy));
${w ? `    // It is the event horizon drawn out: at its foot its very water, going on up the column, then foam, patch by patch.
    float drawn = 1.0 - smoothstep(0.0, 1.0, (above - 0.08) / max(0.05, 6.5 * u_melts) - 0.9 * (top - 0.45) * smoothstep(0.1, 0.8, above));
    if (u_melts > 0.0 && drawn > 0.0) {
      vec3 there = vec3(v_at.xy - vec2(0.0, u_centre), v_at.z) / ${HORIZON_RADIUS.toFixed(4)};
      vec3 water = deepWater(there, length(fwidth(there)), u_behindClock.x, u_behindClock.y, u_behind.y, u_behind.z, u_behind.w, u_over, mix(${BLUEST}, vec3(0.97, 0.99, 1.0), u_white));
      // (As far as the disc is deep water yet: else its picture.)
      float deep = smoothstep(0.0, 1.0, 1.7 * u_behind.x - 0.7 * (1.0 - min(1.0, length(there.xy))));
      c = mix(c, deep < 1.0 ? mix(${w.foot.replace('xy', '(v_at.xy - vec2(0.0, u_centre))')}, water, deep) : water, drawn);
    }` : ''}
  }
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.1, 0.14, 0.2), u_veil.a);
${w?.last ?? '  cover = vec4(0.0, 0.0, 0.0, whole);\n  o = vec4(min(c, vec3(1.0)), 1.0) * fade;'}
}`;
export const vortexSources = (w?: VortexElsewhere): Sources => [vsOf(w), fsOf(w)];
const OWN = vortexSources();

// Under the sea: the bubbles it leaves, rising.
/** `eye`: GLSL that has `seen(vec3)` and `u_view`, in place of the game's eye. */
const bubbleVs = (eye = EYE_GLSL) => `#version 300 es
precision highp float;
uniform float u_ms;
uniform vec4 u_shape;
uniform vec4 u_lean;
uniform float u_centre;
// When an iris cut it off, ms.
uniform float u_cut;
// When it bursts out, when it is fully out, when it is back in, ms.
uniform vec3 u_when;
${eye}
out vec2 v_corner;
vec4 hash(float i, float s) {
  vec4 p = fract(vec4(i + s * 91.7) * vec4(0.1031, 0.1030, 0.0973, 0.1099));
  p += dot(p, p.wzxy + 33.33);
  return fract((p.xxyz + p.yzzw) * p.zywx);
}
void main() {
  vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  v_corner = corner;
  vec4 a = hash(float(gl_InstanceID), u_lean.w);
  vec4 b = hash(float(gl_InstanceID), u_lean.w + 1.0);
  float born = mix(u_when.x + 40.0, u_when.z - 200.0, a.x);
  float t = (u_ms - born) / 1000.0;
  float life = mix(0.9, 2.9, b.y);
  gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
  if (t < 0.0 || t > life || born > u_cut) return;
  // Off its head, where it was then.
  float turn = a.y * 6.2831853;
  vec2 round = vec2(cos(turn), sin(turn));
  float out_ = clamp((born - u_when.x) / (u_when.y - u_when.x), 0.0, 1.0);
  float back = mix(0.5, 2.6, a.z);
  float z = max(0.05, 0.95 * u_lean.z * (1.0 - (1.0 - out_) * (1.0 - out_)) - back);
  float r = u_shape.x * (back < ${CAP.toFixed(2)} ? sqrt(1.0 - pow(1.0 - back / ${CAP.toFixed(2)}, 2.0)) : 1.0);
  float slowed = (1.0 - exp(-4.0 * t)) / 4.0;
  vec3 at = vec3(round * r + u_lean.xy * pow(z / u_lean.z, 1.4) + vec2(0.0, u_centre), z) + vec3(round * 0.7 * a.w, 0.5 * b.x) * slowed;
  at.y += mix(0.5, 1.2, b.z) * (t - slowed);
  at.x += 0.06 * sin(t * 7.0 + a.y * 40.0) * b.z;
  float size = mix(0.025, 0.11, b.z * b.z) * smoothstep(0.0, 0.2, t) * smoothstep(0.0, 0.15, life - t);
  vec4 p = seen(at);
  gl_Position = vec4(p.xy + corner * size * u_view.xy, p.zw);
}`;

const BUBBLE_FS = `#version 300 es
precision highp float;
in vec2 v_corner;
uniform vec4 u_veil;
layout(location = 0) out vec4 cover;
layout(location = 1) out vec4 o;
void main() {
  // Its rim, and the light on its upper side.
  float r = length(v_corner);
  float f = fwidth(r);
  float rim = smoothstep(0.62 - f, 0.62 + f, r);
  float glint = 1.0 - smoothstep(0.2, 0.2 + f, length(v_corner - vec2(-0.28, 0.3)));
  vec3 c = mix(vec3(0.62, 0.82, 0.95), vec3(0.95, 0.99, 1.0), max(glint, rim));
  float a = (1.0 - smoothstep(1.0 - f, 1.0, r)) * max(max(rim, glint), 0.28);
  if (a < 0.02) discard;
  if (u_veil.a > 0.0) c = mix(c, u_veil.rgb + vec3(0.1, 0.14, 0.2), u_veil.a);
  cover = vec4(0.0, 0.0, 0.0, a);
  o = vec4(c, 1.0);
}`;

export const bubbleSources = (eye?: string): Sources => [bubbleVs(eye), BUBBLE_FS];
const OWN_BUBBLES = bubbleSources();
/** Its bubbles under the sea (its program in use, its shape set): `cut`, when an iris cut it off, ms. */
export function drawBubbles(gl: WebGL2RenderingContext, { u }: Pick<Program, 'u'>, ms: number, cut = 1e6) {
  gl.uniform1f(u.u_ms!, ms);
  gl.uniform1f(u.u_cut!, cut);
  gl.uniform3f(u.u_when!, WHEN.burst, WHEN.full, WHEN.flat);
  gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, BUBBLES);
}

/** A skin's corners (its tip to its foot, round it) and triangles. */
export function skin([rings, round]: readonly [number, number] = BODY): { corners: Float32Array; triangles: Uint16Array } {
  const corners = new Float32Array((rings + 1) * (round + 1) * 2);
  const triangles = new Uint16Array(rings * round * 6);
  let c = 0;
  let t = 0;
  for (let i = 0; i <= rings; i++)
    for (let j = 0; j <= round; j++) {
      corners[c++] = i / rings;
      corners[c++] = j / round;
      if (i === rings || j === round) continue;
      const at = i * (round + 1) + j;
      for (const k of [at, at + 1, at + round + 1, at + 1, at + round + 2, at + round + 1]) triangles[t++] = k;
    }
  return { corners, triangles };
}

/** The layer's box, scene px: the vortex at its longest and widest, what of it is in the view. */
export function vortexBox(eye: Eye, centre: number, view: { width: number; height: number }, tuned: VortexParams): Rect {
  const p = roomiest(tuned);
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (let z = 0; z <= p.length; z += 0.2) {
    const k = leant(z, p.length);
    const r = Math.max(z < 0.5 ? p.neck : 0, radiusAt(p.length + 0.4 - z, p)) + 1.1 * p.lumps + RAGGED + tuned.foamFront * (tuned.crests + 1.8 * tuned.spiky);
    const s = scaleAt(eye, z);
    x0 = Math.min(x0, eye.cx - (k * p.lean + r) * s);
    x1 = Math.max(x1, eye.cx + (k * p.lean + r) * s);
    y0 = Math.min(y0, eye.horizon + (eye.eye - centre - k * p.lean - r) * s);
    y1 = Math.max(y1, eye.horizon + (eye.eye - centre + 0.12 * k * p.lean + r) * s);
  }
  const [x, y] = [Math.max(0, Math.floor(x0)), Math.max(0, Math.floor(y0))];
  return { x, y, w: Math.max(1, Math.min(view.width, Math.ceil(x1)) - x), h: Math.max(1, Math.min(view.height, Math.ceil(y1)) - y) };
}

export type VortexFrame = {
  /** The opening shown, and how long it has, ms; null: none. */
  vortex: Vortex | null;
  ms: number;
  eye: Eye;
  /** The gate's middle over the ground, m. */
  centre: number;
  view: { width: number; height: number };
  dpr: number;
  /** Under the sea. */
  sea: boolean;
  veil: Veil | null;
  params: VortexParams;
  /** The gate stirs: its programs are wanted soon. */
  soon: boolean;
};

/** The first `count` puffs of a list put in order, the nearest to the eye first (from the gate's middle, m). */
export function nearestFirst(places: Float32Array, count: number, [x, y, z]: readonly [number, number, number]) {
  const all = places.slice(0, count * PUFF_FLOATS);
  const off = Float32Array.from({ length: count }, (_, i) => Math.hypot(all[i * PUFF_FLOATS]! - x, all[i * PUFF_FLOATS + 1]! - y, all[i * PUFF_FLOATS + 2]! - z) - all[i * PUFF_FLOATS + 3]!);
  Array.from(off.keys()).sort((a, b) => off[a]! - off[b]!).forEach((from, i) => places.set(all.subarray(from * PUFF_FLOATS, (from + 1) * PUFF_FLOATS), i * PUFF_FLOATS));
}

/** Its body and its puffs on the card, drawn by whoever sees them (its program in use, its eye set). */
export class VortexBody {
  private body: Buffers;
  private puff: Buffers;
  private tufts: Buffers;
  private placed: WebGLBuffer;
  private readonly places = new Float32Array((PUFFS + BOILS) * PUFF_FLOATS);
  /** This opening's puffs. */
  private puffs: { at: number; all: Puff[] } | null = null;

  constructor(private gl: WebGL2RenderingContext, light = false) {
    this.body = uploadMesh(gl, skin(), [[0, 2, 0]], 2);
    this.puff = uploadMesh(gl, skin(light ? LIGHT_PUFF : PUFF), [[0, 2, 0]], 2);
    // (A square each, all its corners told its number.)
    this.tufts = uploadMesh(gl, { corners: Float32Array.from({ length: TUFTS_OF_SPRAY * 8 }, (_, i) => Math.floor(i / 8) + 1), triangles: Uint16Array.from({ length: TUFTS_OF_SPRAY * 6 }, (_, i) => 4 * Math.floor(i / 6) + [0, 1, 2, 1, 3, 2][i % 6]!) }, [[0, 2, 0]], 2);
    this.placed = gl.createBuffer()!;
    gl.bindVertexArray(this.puff.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.placed);
    gl.bufferData(gl.ARRAY_BUFFER, this.places.byteLength, gl.DYNAMIC_DRAW);
    for (const i of [0, 1]) {
      gl.enableVertexAttribArray(1 + i);
      gl.vertexAttribPointer(1 + i, 4, gl.FLOAT, false, PUFF_FLOATS * 4, i * 16);
      gl.vertexAttribDivisor(1 + i, 1);
    }
    gl.bindVertexArray(null);
  }

  /** Its shape, `k` times as wide, and where it is. */
  static shape(gl: WebGL2RenderingContext, { u }: Pick<Program, 'u'>, { shape: p, lean, seed }: Own, centre: number, k = 1) {
    gl.uniform4f(u.u_shape!, k * p.head, k * p.neck, p.lumps, 1 / p.lumpSize);
    gl.uniform4f(u.u_lean!, lean.x, lean.y, p.length, seed);
    gl.uniform1f(u.u_centre!, centre);
  }

  /** The vortex of the opening `at`, `ms` into it, out so far (m); `white`: how white the disc is; `aside`: seen from all round, its spray with it, from `eye`. */
  draw(program: Pick<Program, 'u'>, own: Own, centre: number, at: number, ms: number, reach: number, white: number, aside = false, eye?: readonly [number, number, number]) {
    const gl = this.gl;
    const { u } = program;
    const { shape: p, lean, seed } = own;
    if (this.puffs?.at !== at) this.puffs = { at, all: puffsOf({ seed }) };
    const wide = widthAt(ms, p);
    const rough = turbulentAt(ms);
    // (Its body a little inside its puffs.)
    VortexBody.shape(gl, program, own, centre, 0.94 * wide);
    gl.uniform3f(u.u_look!, p.streaks + 0.12 * rough, p.blue, p.frayed);
    gl.uniform4f(u.u_deep!, Math.min(1, 0.3 + 1.9 * (p.lumps * wide * wide + 0.8 * ROUGH * rough)), p.detail, meltAt(ms), joinedAt(ms));
    gl.uniform2f(u.u_fine!, p.sparkle, p.fineness);
    gl.uniform1f(u.u_white!, white);
    gl.uniform1f(u.u_cap!, CAP * p.headLong * wide);
    gl.uniform2f(u.u_uneven!, 0.6 * p.uneven, 3 * p.foamRun * fluxAt(ms, p));
    gl.uniform4f(u.u_foam!, p.foamDepth, p.foamSize, p.foamBlue, p.foamLight);
    gl.uniform4f(u.u_steel!, p.foamSteel, p.foamTop, p.foamSoft, p.foamFront);
    const goes = turbulentAt(ms);
    gl.uniform1f(u.u_back!, goes);
    // (In the 2D game, as much as it has of this look.)
    const torn = p.spiky * (aside ? 1 : p.foamFront) * tornAt(ms, p.spikyWhen) * Math.min(1, reach / 2);
    gl.uniform4f(u.u_spikes!, 1.8 * torn, p.spikySize, p.spikyLean, p.spikyDown);
    const crests = p.crests * (aside ? 1 : p.foamFront) * Math.min(1, reach / 2.5);
    gl.uniform4f(u.u_sides!, crests, p.crestsSize, p.crestsLean, p.crestsTorn);
    // (Leaning forward, it is their tips that end there. At 1, nothing ends them before its tip.)
    gl.uniform1f(u.u_sidesEnd!, p.crestsEnd * (reach + 0.5) - 0.6 * crests * Math.max(0, p.crestsLean) * Math.min(1, 4 * (1 - p.crestsEnd)));
    gl.uniform1f(u.u_sharp!, p.spikySharp);
    gl.uniform1f(u.u_spiked!, (0.5 * (ms - WHEN.burst)) / 1000);
    gl.uniform1f(u.u_torn!, torn > 0 ? p.spikyTorn * (1 - p.spikySharp) : 0);
    gl.uniform2f(u.u_spray!, p.sprayThick, p.sprayFine);
    // (Coming, its edges are hardly frayed; going back, all of them.)
    const spray = p.spray * Math.min(1, reach / 2.5) * (0.5 + 0.7 * goes);
    gl.uniform2f(u.u_shell!, 0, spray);
    const { r: foot, long, based } = baseAt(p, wide, reach, HORIZON_RADIUS);
    gl.uniform3f(u.u_base!, foot, long, p.baseCurve);
    gl.uniform1f(u.u_melts!, 0.6 * p.baseBlend * Math.min(1, long) * based);
    gl.uniform1f(u.u_reach!, Math.max(0.02, reach - 0.08));
    gl.uniform1f(u.u_flux!, 3 * p.flow * fluxAt(ms, p));
    gl.uniform2f(u.u_merge!, p.merge, p.patches);
    gl.uniform2f(u.u_tufts!, TUFTS * p.frayed * (1 - 0.6 * rough), (1.7 * Math.max(0, ms - WHEN.back)) / 1000);
    let count = placePuffs(this.puffs.all, { shape: p, lean }, ms, reach, this.places);
    count += placeBoils(own, ms, reach, HORIZON_RADIUS, this.places, count, aside);
    // (The nearest first: they hide the others, which are then not worked out.)
    if (eye) nearestFirst(this.places, count, [eye[0], eye[1] - centre, eye[2]]);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.placed);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, this.places, 0, count * PUFF_FLOATS);
    const layers = () => {
      gl.uniform2f(u.u_shell!, 0, spray);
      gl.uniform1i(u.u_puffs!, 1);
      gl.bindVertexArray(this.puff.vao);
      gl.drawElementsInstanced(gl.TRIANGLES, this.puff.count, gl.UNSIGNED_SHORT, 0, count);
      gl.uniform1i(u.u_puffs!, 0);
      gl.bindVertexArray(this.body.vao);
      gl.drawElements(gl.TRIANGLES, this.body.count, gl.UNSIGNED_SHORT, 0);
      // Its spray, where it is seen from all round.
      if (!aside || spray <= 0) return;
      gl.uniform2f(u.u_shell!, ms / 1000, spray);
      gl.bindVertexArray(this.tufts.vao);
      gl.drawElements(gl.TRIANGLES, this.tufts.count, gl.UNSIGNED_SHORT, 0);
    };
    // Which of its layers shows at each place, then the colours of that one alone.
    gl.uniform1i(u.u_pass!, 0);
    gl.colorMask(false, false, false, false);
    layers();
    gl.uniform1i(u.u_pass!, 1);
    gl.colorMask(true, true, true, true);
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.depthMask(false);
    gl.depthFunc(gl.EQUAL);
    layers();
    gl.depthFunc(gl.LEQUAL);
    gl.depthMask(true);
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  }

  dispose() {
    freeMesh(this.gl, this.body);
    freeMesh(this.gl, this.puff);
    freeMesh(this.gl, this.tufts);
    this.gl.deleteBuffer(this.placed);
  }
}

export class VortexRenderer {
  private gl: WebGL2RenderingContext;
  private surface: Surface;
  private ahead: Ahead;
  private program: ProgramRef | null = null;
  private warm = false;
  /** Under the sea only. */
  private bubbles: ProgramRef | null = null;
  private body: VortexBody | null = null;
  private empty: WebGLVertexArrayObject | null = null;
  private samples: Samples;
  private blur: Blur;
  private shown = false;
  /** When the iris closed on this opening's, ms into it. */
  private cut: { at: number; ms: number } | null = null;
  private readonly still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  private readonly phone = window.matchMedia('(pointer: coarse)').matches;

  static create(target: HTMLCanvasElement | Surface): VortexRenderer | null {
    const surface = surfaceFor(target);
    return surface && new VortexRenderer(surface);
  }

  private constructor(surface: Surface) {
    this.surface = surface;
    this.gl = surface.gl;
    this.samples = new Samples(this.gl, true);
    this.blur = new Blur(this.gl);
    // (On a canvas of its own, the event horizon is on another: its programs are not shared.)
    this.ahead = new Ahead(this.gl, [...(surface.order ? Object.values(HORIZON_SOURCES) : []), OWN, BLUR_SOURCES], PREPARED, APART);
  }

  private hide() {
    if (!this.shown) return;
    this.shown = false;
    this.samples.free();
    this.blur.free();
    this.surface.place(1, 1, { x: 0, y: 0, w: 1, h: 1 });
    this.clear();
  }

  private clear() {
    const gl = this.gl;
    this.surface.bind();
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }

  /** (Programs that would not compile: it never shows, the gate opens without it.) */
  draw(now: number, f: VortexFrame) {
    const gl = this.gl;
    if (gl.isContextLost() || this.still) return;
    const { vortex, ms, sea, params } = f;
    const stirs = f.soon || !!vortex;
    const ready = this.ahead.step(now, stirs);
    if (stirs && sea) this.bubbles ??= requestProgram(gl, ...OWN_BUBBLES);
    if (ready && !this.warm) this.warmUp(f);
    // (From a little before: its layer is there as it bursts out.)
    if (!vortex || ms < WHEN.flare || ms > lastOf(sea)) return this.hide();
    if (this.cut && this.cut.at !== vortex.at) this.cut = null;
    if (!vortex.clear) this.cut ??= { at: vortex.at, ms };
    // (Shut before it came: nothing comes.)
    if (this.cut && this.cut.ms < WHEN.burst) return this.hide();
    if (!this.warm) return;
    const own = inSea(ownOf(vortex.at, params), sea);
    const box = vortexBox(f.eye, f.centre, f.view, params);
    const scale = Math.min(f.dpr, Math.sqrt((this.phone ? MOST_ON_A_PHONE : MOST_PIXELS) / (box.w * box.h)));
    const w = Math.max(1, Math.round(box.w * scale));
    const h = Math.max(1, Math.round(box.h * scale));
    this.surface.place(w, h, box);
    this.shown = true;
    const reach = reachAt(ms, own.shape) * (this.cut ? Math.max(0, 1 - (ms - this.cut.ms) / CUT) : 1);
    // (Whoever it has is behind its front.)
    this.surface.order?.(orderOf({ x: 0, y: 0, z: reach }));
    if (ms <= WHEN.burst || (reach <= 0.02 && !sea)) return this.clear();
    this.paint(f, own, vortex.at, ms, reach, w, h, box);
    // Blurred as it moves (lib/glBlur.ts): nearer, it grows from where the eye looks; wider, from its own middle.
    const [nearer, wider] = smearAt(ms, own.shape, params.motion);
    const by = nearer + wider;
    const disc = 2 * HORIZON_RADIUS * scaleAt(f.eye, 0) * scale;
    const soft = HAZE * params.haze * hazeAt(ms) * disc;
    const edge = EDGE * params.edge * disc;
    const blurred = Math.abs(by) > 0.004 || soft > 0.3 || edge > 0.3 ? this.blur.target(w, h) : null;
    if (!blurred) return this.samples.end(this.surface);
    this.samples.end(blurred);
    const middle = f.eye.horizon + (f.eye.eye - f.centre) * scaleAt(f.eye, reach);
    const from = Math.abs(by) > 0.004 ? (nearer * f.eye.horizon + wider * middle) / by : middle;
    this.blur.lay(this.surface, { soft, edge, grows: [(f.eye.cx - box.x) / box.w, 1 - (from - box.y) / box.h, Math.abs(by) > 0.004 ? by : 0] });
  }

  /** All of it drawn once, a few pixels nobody sees. */
  private warmUp(f: VortexFrame) {
    if (this.program?.failed) return;
    const own = ownOf(1, f.params);
    const box = vortexBox(f.eye, f.centre, f.view, f.params);
    if (this.paint(f, own, 1, WHEN.full, reachAt(WHEN.full, own.shape), 16, 16, box)) this.warm = true;
    this.samples.end(null);
    this.samples.free();
  }

  /** The vortex of the opening `at`, `ms` into it, into its samples; whether it could be. */
  private paint(f: VortexFrame, own: Own, at: number, ms: number, reach: number, w: number, h: number, box: Rect): boolean {
    const gl = this.gl;
    this.program ??= requestProgram(gl, ...OWN);
    const program = this.program.get();
    if (!program) return false;
    this.body ??= new VortexBody(gl);
    this.empty ??= gl.createVertexArray()!;
    const v = f.veil;
    const use = (program: Program) => {
      const { u } = program;
      gl.useProgram(program.program);
      setEye(gl, program, f.eye, box);
      VortexBody.shape(gl, program, own, f.centre);
      gl.uniform4f(u.u_veil!, v ? v.color.r / 255 : 0, v ? v.color.g / 255 : 0, v ? v.color.b / 255 : 0, v ? v.amount : 0);
      return u;
    };
    this.samples.begin(w, h);
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    if (reach > 0.02) {
      use(program);
      this.body.draw(program, own, f.centre, at, ms, reach, f.params.white);
    }
    const bubbles = f.sea ? this.bubbles?.get() : null;
    if (bubbles) {
      use(bubbles);
      gl.bindVertexArray(this.empty);
      drawBubbles(gl, bubbles, ms, this.cut?.ms);
    }
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    return true;
  }

  dispose() {
    const gl = this.gl;
    if (!gl.isContextLost()) {
      this.body?.dispose();
      if (this.empty) gl.deleteVertexArray(this.empty);
      this.samples.free();
      this.blur.dispose();
    }
    releaseSurface(this.surface);
  }
}
