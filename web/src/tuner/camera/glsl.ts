// What the trial's shaders share (glTrial.ts, gateWorld.ts): the air before a place, the clouds' shadow, what stands in the light's way, the stone's light,
// and the gate's own lights, as the game has them (lib/glSpill.ts), here at their place in the world.
import { SPILL_GLSL } from '../../lib/glSpill.ts';
import { SKY_GLSL } from './glSky360.ts';
import { TURF_GLSL } from './turf.ts';
import { look } from './look.ts';
import { RADIUS } from './globe.ts';

export const SHADOWS = 4096;
export const FAR_SHADOWS = 2048;
/** The shadow map of whoever walks, px. */
export const OWN_SHADOWS = 1024;
/** How far the gate's light goes, m. */
export const GLOWS = 100;
/**
 * The land's own shadow (docs/PLANET_TERRAIN_PLAN.md phase 7: hills and ranges shading the land and what stands on it, the sun low): its map, px
 * (some 39 m a texel at the 40 km round one it reaches by default, Graphics: detail.ts `shadow`); how far a place is looked up from itself, along its
 * way up, m: no land shading itself.
 */
export const LAND_SHADOWS = 2048;
const LAND_LIFT = 30;
/**
 * GLSL, once a shader (guarded): how much of the sun the land leaves at a place, rel from the eye (m, the chart's axes, as the terrain is drawn), n its
 * way up there (`u_landSee`: from there to the land's map, glTrial.ts each beat). `read`: its four depths round the place, compared with its own.
 */
const landShadow = (guard: string, sampler: string, read: (at: string) => string) => `
#ifndef ${guard}
#define ${guard}
${sampler}
uniform mat4 u_landSee;
uniform float u_landShaded;
float landOpen(vec3 rel, vec3 n) {
  if (u_landShaded < 0.5) return 1.0;
  vec3 q = (u_landSee * vec4(rel + n * ${LAND_LIFT}.0, 1.0)).xyz * 0.5 + 0.5;
  float inside = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) return 1.0;
  float sum = 0.0;
  for (int i = 0; i < 4; i++) sum += 0.25 * ${read(`q.xy + (vec2(float(i & 1), float(i >> 1)) - 0.5) / ${LAND_SHADOWS}.0`)};
  return mix(1.0, sum, inside);
}
#endif
`;
/** A fragment shader's: its shadow sampler, each depth's comparison smoothed between texels (the far land's). */
export const LAND_SHADOW_GLSL = landShadow('LAND_SHADOW_GLSL_', 'uniform highp sampler2DShadow u_landMap;', (at) => `textureLod(u_landMap, vec3(${at}, q.z - 0.0002), 0.0)`);
/**
 * A vertex shader's (what stands, at its vertices: round_): the same map read as plain depths through a binding of its own that compares nothing
 * (glTrial.ts LAND_DEPTH_UNIT), compared here: a shadow sampler in a vertex shader does not compile for Direct3D, ANGLE losing the context.
 */
export const LAND_SHADOW_VS_GLSL = landShadow('LAND_SHADOW_VS_GLSL_', 'uniform highp sampler2D u_landDepth;', (at) => `step(q.z - 0.0002, textureLod(u_landDepth, ${at}, 0.0).r)`);

/** The air before a place, the sun's glare in it, the clouds' shadow there (`u_clouds`: how much of the sky they cover, how far the wind has taken them, m). After TURF_GLSL. */
export const ROUND_GLSL = `
uniform vec3 u_sunTo;
uniform vec3 u_clouds;
${SKY_GLSL}
// The planet's air between the eye and a place (docs/REAL_SKY_PLAN.md phases 3 and 4; glSky360.ts setSky): its gas (its ozone with it), its dust and its haze,
// each thinning out by its own scale height (m), what each takes of the light a metre at the gate's ground, the eye's height over it (m).
uniform vec3 u_hazeHigh;
uniform vec3 u_hazeGas;
uniform vec3 u_hazeDust;
uniform vec3 u_hazeHaze;
uniform float u_hazeEye;
// What is behind it, how much of that: all the air along the way, as thick as it is at each height (Beer's law, the way straight from the eye's
// height to the place's over the planet's round: its fall over so far undone); the mist low in the valleys (mist: as much as there is of it).
vec4 airAt(vec3 at, vec3 way, float off, float mist) {
  vec3 behind = skyAlong(normalize(vec3(way.x, max(0.015, way.y * 0.5), -way.z)));
  float h0 = max(-2000.0, u_hazeEye);
  float h1 = max(-2000.0, at.y + off * off / ${(2 * RADIUS).toFixed(1)});
  vec3 e0 = exp(-h0 / u_hazeHigh);
  vec3 thick = abs(h1 - h0) < 1.0 ? e0 : u_hazeHigh * (e0 - exp(-h1 / u_hazeHigh)) / (h1 - h0);
  vec3 through = exp(-(u_hazeGas * thick.x + u_hazeDust * thick.y + u_hazeHaze * thick.z) * off);
  float low = mist * exp(-max(0.0, at.y + 110.0) / 120.0);
  float lost = 1.0 - dot(through, vec3(0.2126, 0.7152, 0.0722)) * exp(-max(0.0, off - 220.0) * low / 4200.0);
  return vec4(behind, min(0.985, lost));
}
vec3 shineAt(vec3 way, float off) { return asSeen(glareAt(vec3(way.x, way.y, -way.z)) * (0.35 + 0.65 * (1.0 - exp(-off / 260.0)))); }
// (q: the planet's point there, a step from the eye's: look.ts.)
float cloudsAt(vec3 q, vec3 at) {
  if (u_clouds.x <= 0.02) return 1.0;
  vec2 by = u_sunTo.xz / max(u_sunTo.y, 0.15) * max(0.0, 900.0 - at.y) - u_clouds.yz;
  vec3 up = q + u_eyeAxes * vec3(by.x, 0.0, by.y);
  float cloud = ${look('clouds', 'up')} * 0.65 + ${look('clouds2', 'up')} * 0.35;
  return 1.0 - 0.72 * smoothstep(-0.07, 0.07, cloud - 0.78 + 0.5 * u_clouds.x);
}`;

/** The same at a corner, for all that is small enough: they hardly change over it. */
export const CORNER_GLSL = `
${LAND_SHADOW_VS_GLSL}
out vec4 v_air;
out vec4 v_shine;
void round_(vec3 at) {
  vec3 way = at - u_eyeAt;
  float off = length(way);
  way /= max(off, 0.001);
  v_air = airAt(at, way, off, 1.0);
  v_shine = vec4(shineAt(way, off), cloudsAt(qAt(at.xz), at) * landOpen(at - u_eyeAt, vec3(0.0, 1.0, 0.0)));
}`;

/** The gate's lights at a place facing `n` (`u_gate` 0: it is dark, nothing is worked out). */
export const GATE_GLSL = `
uniform float u_gate;
// Whoever walks: where their feet are.
uniform vec3 u_stands;
${SPILL_GLSL}
// How much of the event horizon whoever walks hides from there: its light is broad, their shadow softer and fainter the farther it falls.
float hidden(vec3 at) {
  vec3 to = vec3(0.0, u_disc.w, 0.0) - at;
  vec2 far = u_stands.xz - at.xz;
  if (at.y - u_stands.y > 0.5 && length(far) < 0.6) return 0.0;
  float k = clamp(dot(far, to.xz) / max(dot(to.xz, to.xz), 0.01), 0.0, 1.0);
  float off = length(far - to.xz * k);
  float soft = 0.05 + length(to.xz) * k * 2.6 / max(length(u_stands.xz), 2.0);
  float high = at.y + to.y * k - u_stands.y;
  return min(0.85, 0.3 / (0.2 + soft)) * (1.0 - smoothstep(0.24 - soft, 0.24 + soft, off)) * (1.0 - smoothstep(1.75 - soft, 1.75 + soft, high)) * step(-0.5, high);
}
void gateOn(vec3 at, vec3 n, out vec3 blue, out vec3 orange) {
  blue = vec3(0.0);
  orange = vec3(0.0);
  float off = length(at);
  if (u_gate < 0.5 || off > ${GLOWS}.0) return;
  spillAt(at, n, blue, orange);
  blue *= 1.0 - hidden(at);
  blue *= 1.0 - smoothstep(${(GLOWS * 0.6).toFixed(1)}, ${GLOWS}.0, off);
}`;
/** The same at a corner: once `v_out` is known. */
export const GATE_CORNER_GLSL = `${GATE_GLSL}
out vec3 v_blue;
out vec3 v_orange;`;

/** What stands in the light's way: finely near, coarsely further off; whoever walks has a map of their own (the others are kept from beat to beat). */
export const OPEN_GLSL = `
precision highp sampler2DShadow;
// (Not u_map: the planet's map is, in the terrain's shader: globeGlsl.ts.)
uniform sampler2DShadow u_sunMap;
uniform sampler2DShadow u_sunMap2;
uniform sampler2DShadow u_sunMap3;
// Whether its maps were made this beat (none from 3,000 m up, glTrial.ts BARE: one left from before, or none yet, shadowed all the land).
uniform float u_shaded;
uniform mat4 u_sunsee;
uniform mat4 u_sunsee2;
uniform mat4 u_sunsee3;
float shadowAt(sampler2DShadow map, vec3 q, float texel, float bias) {
  float sum = 0.0;
  for (int i = 0; i < 4; i++) sum += 0.25 * textureLod(map, vec3(q.xy + (vec2(float(i & 1), float(i >> 1)) - 0.5) * texel, q.z - bias), 0.0);
  return sum;
}
float openAt(vec3 at, vec3 n) {
  float open_ = 1.0;
  if (u_shaded < 0.5) return open_;
  vec3 q = (u_sunsee * vec4(at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  float in1 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in1 < 1.0) {
    vec3 q2 = (u_sunsee2 * vec4(at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
    float in2 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) open_ = mix(1.0, shadowAt(u_sunMap2, q2, 1.0 / ${FAR_SHADOWS}.0, 0.0012), in2);
  }
  if (in1 > 0.0) open_ = mix(open_, shadowAt(u_sunMap, q, 1.0 / ${SHADOWS}.0, 0.00012), in1);
  vec3 q3 = (u_sunsee3 * vec4(at + n * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (all(greaterThan(q3, vec3(0.01))) && all(lessThan(q3, vec3(0.99)))) open_ = min(open_, shadowAt(u_sunMap3, q3, 1.0 / ${OWN_SHADOWS}.0, 0.0003));
  return open_;
}`;

/** `edge(v, w)`: past 0, crisp; our gate and the DHD, as the game lights them (lib/gate3d/look.ts): in the sun by how they face it; in the shade by the open sky, which still shows every relief (`sky`: how much of it is there). */
export const STONE_GLSL = `
uniform vec3 u_direct;
uniform vec3 u_ambient;
float edge(float v, float w) { float e = max(fwidth(v), w); return smoothstep(-e, e, v); }
vec3 stone(vec3 at, vec3 eye, vec3 c, vec3 n, float open_, float sky_) {
  vec3 whole = u_ambient + u_direct;
  vec3 to = normalize(vec3(eye.x - at.x, 0.0, eye.z - at.z));
  vec3 sky = normalize(to * 0.6 + vec3(-0.2 * to.z, 0.8, 0.2 * to.x));
  float shade = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  float sun = clamp(1.0 + 1.0 * (dot(n, u_sunTo) - 0.62), 0.55, 1.4);
  float strong = clamp(dot(u_direct, vec3(1.0)) / max(dot(whole, vec3(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  vec3 shaded = whole * mix(vec3(1.0), vec3(0.77, 0.79, 0.84), strong) * shade * sky_;
  // (Grazed by the sun it has the sky's light still: never darker than in the shade.)
  return c * mix(shaded, max(shaded, whole * 1.08 * sun), strong * open_ * edge(dot(n, u_sunTo) - 0.04, 0.02));
}`;

/** GLSL of a vertex shader seen from anywhere, in the world's metres. */
export const SEE_GLSL = `
uniform mat4 u_see;
vec4 seen(vec3 at) { return u_see * vec4(at, 1.0); }`;
export const WORLD_CORNER_GLSL = `uniform vec3 u_eyeAt;\n${TURF_GLSL}${ROUND_GLSL}${CORNER_GLSL}`;
