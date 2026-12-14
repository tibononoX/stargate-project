// Our gate, the DHD, the event horizon and the kawoosh in the free camera's world (glTrial.ts): the game's own drawing of each (lib/gate3d/glGate3d.ts,
// lib/dhd/glDhd.ts, lib/glHorizon.ts, lib/glVortex.ts), seen from anywhere, under this world's sun, shadows and air; and what they light of it.
import { GLYPHS } from '@stargate/shared';
import { DhdLights, dhdSources, dhdSymbols, keyPlaces, uploadDhd } from '../../lib/dhd/glDhd.ts';
import { dhdKeys } from '../../lib/dhd/layout.ts';
import { PART as DHD_PART } from '../../lib/dhd/mesh.ts';
import type { DhdLook } from '../../lib/dhd/look.ts';
import { dhdMesh } from '../../lib/dhd/mesh.ts';
import { toHead, toWorld } from '../../lib/dhd/place.ts';
import type { Footing } from '../../lib/character/ground.ts';
import { BENT, CALM_WATER, HORIZON_DEFAULTS, NOISE, PHASE_AT, SLOPED, TOUCHED, waveUniforms, type HorizonParams, type Wave } from '../../lib/eventHorizon.ts';
import { Bloom } from '../../lib/glBloom.ts';
import { Samples, freeMesh, uploadMesh, type Buffers } from '../../lib/gl3d.ts';
import { gateMeshes, gateSources, slidOf, uploadGate, type GatePiece } from '../../lib/gate3d/glGate3d.ts';
import { BAND, CHEVRONS, DEG, RADIUS, RAISED, RISE, frameAt, rimAt, ringAt, slopeAt, tileAt } from '../../lib/gate3d/layout.ts';
import { Lamps, litSectors } from '../../lib/gate3d/look.ts';
import { PART } from '../../lib/gate3d/mesh.ts';
import { STONE_NAMES, textureNow } from '../../lib/gate3d/texture.ts';
import { gateLights } from '../../lib/gateLight.ts';
import { lightingNow, onGate, onWorld } from '../../lib/gateLighting.ts';
import { HORIZON_RADIUS, centreOf, shineOf, shineOn, type Shine } from '../../lib/gateShine.ts';
import { Blur } from '../../lib/glBlur.ts';
import { HAZE, HorizonRenderer, wavesOf } from '../../lib/glHorizon.ts';
import type { GatePose } from '../../lib/glGate.ts';
import { ZERO_GLSL, type Sources } from '../../lib/glProgram.ts';
import { Waves, setSpill } from '../../lib/glSpill.ts';
import { EDGE, VortexBody, bubbleSources, drawBubbles, skin, vortexSources } from '../../lib/glVortex.ts';
import { FLICKER_MAX, glowColor, glowNow, publishGlow, type Rgb01 } from '../../lib/horizonGlow.ts';
import { SPILL_GAIN, SPILL_TINT } from '../../lib/gateSpill.ts';
import { SHUTS, VORTEX_DEFAULTS, WHEN, behindAt, bendAt, clearAt, hazeAt, inSea, lastOf, ownOf, reachAt, smearAt, swellAt, whirlAt, type Passage, type Vortex, type VortexParams } from '../../lib/vortex.ts';
import { backMesh, sideMesh } from '../models/gateBack.ts';
import { Picture } from './glSky360.ts';
import { PLATFORM } from '../../lib/mount.ts';
import { dhdGlyphs } from '../../lib/state.ts';
import { RAMP } from '../../lib/sgcRamp.ts';
import { AIR_SEEN_GLSL, OPEN_GLSL, SEE_GLSL, STONE_GLSL, WORLD_CORNER_GLSL } from './glsl.ts';
import { heightAt } from './land.ts';
import { FOOT_PLAIN_GLSL } from './foot.ts';
import { DHD_SPOT } from './bulges.ts';
import { LAND_SEEN_GLSL, reflects, type LandLight } from './light.ts';
import { GATE } from './planet.ts';
import { TORCH_GLSL } from './torch.ts';

type V3 = readonly [number, number, number];
export type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
/** What the gate does now: its moving parts, its lamps, its wormhole (the server's time), what touched it; the DHD's keys; how much its own lights show (the eye's adaptation). */
export type GateNow = Pick<GatePose, 'ring' | 'lockTop' | 'lockBottom'> & { /** Where it stands (none: in the ground), whether under the sea. */ footing?: Footing; sea?: boolean; /** The server's time now, ms; how the event horizon and the kawoosh look. */ ms: number; horizon: HorizonParams; look: VortexParams; lit: number; lockLit: boolean; passage: Passage | null; vortex: Vortex | null; ripples: Wave[]; dhd: Pick<DhdLook, 'keys' | 'dome'> & Partial<Pick<DhdLook, 'domeNext' | 'down'>>; exposure: number };

export const DHD_AT = { ...DHD_SPOT, y: heightAt(DHD_SPOT.x, DHD_SPOT.z) };
/** How high their ground climbs the gate and the DHD, m (foot.ts FOOT_PLAIN_GLSL footed): only at their very base (the owner, 2026-12-13: "just at its base"). */
const GATE_FOOT = '0.45';
const DHD_FOOT = '0.25';
/** How wide a corner's dirt is along the face, gate sizes (some 2 cm); how far out a wall looks for the face it stands on; how high its foot's dirt climbs it (some 1.3 cm). */
const HOLLOW = { along: '0.006', out: '0.004', foot: '0.004' } as const;
/** A piece of the gate's face, its height (gate sizes) from r0 to r1 of the middle by one of layout.ts's slopes. */
const faceOf = (at: (r: number) => number, r0: number, r1: number) => `if (r < ${r1.toFixed(4)}) return mix(${at(r0).toFixed(4)}, ${at(r1).toFixed(4)}, (r - ${r0.toFixed(4)}) / ${(r1 - r0).toFixed(4)});`;
/**
 * GLSL: how shut in a place of the gate is (0 to 1), where what the wind and the rain bring stays (foot.ts aged's `hollow`; the owner, 2026-12-13: "dirt
 * accumulates in corners"): at the foot of every wall that rises from its face (its steps, its chevrons', its symbols': a wall's foot is where the face it
 * looks onto is as high as it), and on the face along the two steps up from its symbol ring, the inner rim's and the slope's. Of its face (layout.ts):
 * `gateFace`, how high it is so far from the middle, gate sizes; none past its edges.
 */
const GATE_HOLLOW_GLSL = `
float gateFace(float r) {
  if (r < ${BAND.opening}) return -1.0;
  ${faceOf(rimAt, BAND.opening, BAND.tiles[0])}
  ${faceOf(tileAt, BAND.tiles[0], BAND.rim)}
  ${faceOf(ringAt, BAND.rim, BAND.lip)}
  ${faceOf(slopeAt, BAND.lip, BAND.scales[1])}
  ${faceOf(frameAt, BAND.scales[1], BAND.outer)}
  return -1.0;
}
float gateHollow(vec3 p, vec3 n) {
  float r = length(p.xy);
  // (Along its two steps up, on the face below them.)
  float k = (1.0 - smoothstep(0.0, ${HOLLOW.along}, abs(r - ${BAND.rim}))) * (1.0 - smoothstep(0.0, 0.002, abs(p.z - ${ringAt(BAND.rim).toFixed(4)})));
  k = max(k, (1.0 - smoothstep(0.0, ${HOLLOW.along}, abs(r - ${BAND.lip}))) * (1.0 - smoothstep(0.0, 0.002, abs(p.z - ${ringAt(BAND.lip).toFixed(4)}))));
  // (A wall's foot: the face it looks onto, a little way out, as high as it is there.)
  if (abs(n.z) < 0.6) {
    float out_ = r + dot(p.xy / max(r, 1e-4), n.xy) * ${HOLLOW.out};
    float face = gateFace(out_);
    if (face > 0.0) k = max(k, 1.0 - smoothstep(0.0, ${HOLLOW.foot}, abs(p.z - face)));
  }
  return k;
}`;
export const CENTRE = centreOf('buried', RAISED);
/** Its keys, the planet's own symbol among them. */
export const KEYS = dhdKeys(dhdGlyphs(GLYPHS, GATE));
/** How big the event horizon's picture may be, px: as it is seen, twice over. */
const SIZES = [256, 384, 512, 768, 1024, 1280, 1536] as const;
/** How much of their light blooms, as in the game (EventHorizon.tsx, glGate3d.ts, glDhd.ts). */
const BLOOMS = { horizon: 0.3, chevrons: 0.8, dhd: 0.55 } as const;
/** At most this many pixels of the kawoosh are drawn (lib/glVortex.ts). */
const MOST_PIXELS = 1_100_000;
/**
 * The event horizon's sheet: rings from its middle to the gate, points round it (bending real points is far cheaper than looking for the depth at each pixel);
 * as close as its calm water's broad waves need to stand as they are drawn, five points or more to each, at the ring too.
 */
const SHEET = [96, 448] as const;
/** The lines on its stone are drawn this near, m. */
const LINES = 90;
/** The texture units of the shadows, and of the event horizon's waves as it throws them. */
export const WAVES_UNIT = 6;

const AIR_FS = `in vec4 v_air;\nin vec4 v_shine;\nin vec3 v_world;\nuniform vec3 u_eyeAt;\n${AIR_SEEN_GLSL}`;
/** Through the air before it, as the land (glsl.ts airAt): its light `k` before the eye's curve, then what it gives off, as it is seen. */
const THROUGH = (k: string, glow: string) => `vec4(min(asSeen(${k} * v_shine.rgb + v_air.rgb) + ${glow} * (1.0 - 0.5 * v_air.a), vec3(1.0)), 1.0)`;
const FACING = `\nout vec3 v_world;\n${WORLD_CORNER_GLSL}`;

const [FACES, CUTS] = gateSources({
  eye: SEE_GLSL,
  vs: FACING,
  round: '  v_world = world;\n  round_(world);',
  fs: `${AIR_FS}
uniform vec4 u_wash;
// 1 its front, -1 its back.
uniform float u_side;
uniform vec3 u_sunTo;
${OPEN_GLSL}
${STONE_GLSL}
${LAND_SEEN_GLSL}
${TORCH_GLSL}
uniform mat4x3 u_place;
${FOOT_PLAIN_GLSL}
${GATE_HOLLOW_GLSL}`,
  // (What its years there laid on it, then its foot taken by its ground, as a rock's: foot.ts; the owner's requests, 2026-12-13.)
  light: `  float hollow_ = gateHollow(v_at, n);
  c = footed(aged(c, v_world, normalize(mat3(u_place) * vec3(n.xy, n.z * u_side)).y, ${GATE_FOOT}, hollow_), v_world, 0.0, ${GATE_FOOT}, hollow_);
  vec3 out_ = vec3(n.xy, n.z * u_side);
  // (What it reflects, lit, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  // (His flashlight's light with it, and its own lamps', on what it reflects, before the eye's curve: torch.ts; gateWorld.ts spillExposure.)
  vec3 lit = stone(v_world, u_eyeAt, reflects(c), out_, openAt(v_world, out_) * v_shine.w, sky) + reflects(c) * torchOn(v_world - u_eyeAt, out_, 0.0)
    + (part < ${PART.lamp} ? reflects(c) * (v_blue + v_orange) : vec3(0.0));
  o = ${THROUGH('lit', 'glow')};`,
  // Its lines as the stone under them: in the land's shadows and through its air. (Lit by the whole light alone, they shone on stone gone dark in
  // them: at night, as a trip ends, the moon's maps not made yet.)
  lineVs: `${FACING}\nvoid lined(vec3 world) {\n  v_world = world;\n  round_(world);\n}`,
  // (And in his flashlight's, as the stone is.)
  lineFs: `${AIR_FS}\nuniform mat4x3 u_place;\nuniform vec3 u_direct;\nuniform vec3 u_ambient;\n${OPEN_GLSL}\n${TORCH_GLSL}`,
  line: `  vec3 n_ = normalize(mat3(u_place) * vec3(0.0, 0.0, 1.0));
  float open_ = openAt(v_world, n_) * v_shine.w;
  float whole_ = dot(u_ambient + u_direct, vec3(0.2126, 0.7152, 0.0722));
  vec3 here_ = u_ambient + u_direct * open_ + torchOn(v_world - u_eyeAt, n_, 0.0);
  o.rgb = mix(o.rgb * dot(here_, vec3(0.2126, 0.7152, 0.0722)) / max(whole_, 1e-4), airSeen(v_air, v_shine.rgb), v_air.a);`,
});
/**
 * How bright the event horizon is, cd/m²: a big soft blue lamp, as bright as a daylit cloud (docs/real-sky-plan/05 phase 5). Its light on what faces it
 * pi times that times how much of the view the disc fills from there (lib/gateSpill.ts discOn, R²/d² far off): some 6,700 lux 5 m before it, 520 at
 * 20 m (none past its reach, glsl.ts GLOWS); by day a blue cast at its foot, some 6 % of the sun's light 5 m off, plain in the shade; at night a
 * bright pool the eye closes for. Before, the 2D game's: its light as much stronger as it was night, 0.2 to 1 (CameraTrial.tsx).
 */
export const HORIZON_CD = 10_000;
/** The Sun's light at the Earth, lux: what the scene's light counts in (light.ts starLight). */
const SUN_LUX = 127_000;
/**
 * The gate's lamps' strength (lib/gateShine.ts shineOf's `exposure`, which the 2D game's spill reads as its own) as the scene counts light, as open as the
 * eye is (`eye`: its exposure times its adaptation): the disc's light (lib/glSpill.ts spillAt: SPILL_GAIN times its tint times its colour times how much
 * it fills of the view, R²/d²) made HORIZON_CD times that over the Sun's lux (pi HORIZON_CD R²/d² lux, over pi as the scene counts light), its colour's own
 * brightness taken out; the kawoosh's and the chevrons' with it, in the 2D's balance.
 */
export function spillExposure(eye: number): number {
  const color = glowColor();
  const [r, g, b] = SPILL_TINT.map((t, i) => t * color[i]! * FLICKER_MAX);
  return (HORIZON_CD * eye) / (SUN_LUX * SPILL_GAIN * Math.max(1e-6, 0.2126 * r! + 0.7152 * g! + 0.0722 * b!));
}
/** A light as a mid-grey stone's colour (0.4) is seen under it through the eye's curve, over that colour (light.ts LAND_SEEN_GLSL, globeGlsl.ts asSeen). */
const GREY = reflects(0.4);
export const seenGrey = (light: number) => {
  const t = 1 - Math.exp(-GREY * light);
  return (t <= 0.0031308 ? 12.92 * t : 1.055 * t ** (1 / 2.4) - 0.055) / 0.4;
};
const DHD = dhdSources({
  vs: `uniform mat4x3 u_put;${FACING}`,
  round: '  v_world = u_put * vec4(at, 1.0);\n  round_(v_world);',
  fs: `${AIR_FS}\nuniform mat4x3 u_put;\n${LAND_SEEN_GLSL}\n${OPEN_GLSL}\n${TORCH_GLSL}\n${FOOT_PLAIN_GLSL}`,
  // (Its foot taken by its ground, as a rock's: foot.ts.)
  // (Its hollows its parts': the gaps between its keys deepest, the dish they sit in, what is under its rim.)
  tone: `  float hollow_ = v_part == ${DHD_PART.bevel} ? 0.75 : v_part == ${DHD_PART.dish} ? 0.45 : v_part == ${DHD_PART.under} ? 0.35 : 0.0;
  c = footed(aged(c, v_world, normalize(mat3(u_put) * n).y, ${DHD_FOOT}, hollow_), v_world, normalize(mat3(u_put) * n).y, ${DHD_FOOT}, hollow_);
  tone *= openAt(v_world, mat3(u_put) * n) * v_shine.w;
  // (What it reflects: docs/real-sky-plan/05 phase 2.)
  c = reflects(c);`,
  last: `  seen += c * torchOn(v_world - u_eyeAt, normalize(mat3(u_put) * n), 0.0);
  o = ${THROUGH('seen', 'glow')};`,
});
const VORTEX = vortexSources({
  eye: SEE_GLSL,
  vs: FACING,
  round: '  v_world = v_at;\n  round_(v_at);',
  fs: `${AIR_FS}
uniform sampler2D u_disc_;
vec3 discAt(vec2 at) {
  vec4 c = textureLod(u_disc_, 0.5 + 0.5 * at * min(1.0, ${(0.97 * HORIZON_RADIUS).toFixed(4)} / max(0.01, length(at))) / ${HORIZON_RADIUS.toFixed(4)}, 1.0);
  return c.rgb / max(0.05, c.a);
}`,
  at: 'u_eyeAt',
  foot: 'discAt(xy)',
  last: '  cover = vec4(0.0, 0.0, 0.0, whole);\n  o = vec4(mix(min(c, vec3(1.0)), airSeen(v_air, v_shine.rgb), 0.5 * v_air.a), 1.0) * fade;',
});
/** The event horizon's picture where it is; `u_gain` under 1: its light for the bloom. */
const DISC: Sources = [
  `#version 300 es
precision highp float;
precision highp int;
// From its middle to the ring, round it in turns.
layout(location = 0) in vec2 a_st;
uniform float u_centre;
// How it is bent; the wave over it: how far it has run, how high it is, how narrow, how fast it dies away; what comes back of it.
uniform vec3 u_bent;
uniform vec4 u_swell;
uniform float u_backwash;
// Its ripples, as lib/eventHorizon.ts has them (u_waves, TOUCHED); how high they and its waves stand.
uniform vec4 u_waves[4];
uniform float u_waveSpeed;
uniform float u_waveTurb;
uniform float u_waveLength;
uniform float u_waveStrength;
// Its calm water, as lib/eventHorizon.ts draws it (CALM_WATER): how much of it is (glHorizon.ts calmShown), its clock; its look.
uniform vec2 u_calm;
uniform float u_water;
uniform float u_curve;
uniform float u_small;
uniform float u_rings;
uniform float u_ringCount;
uniform float u_drift;
// Its whirlpool: how far its tip is, in its radius, how much of it there is, how far its tail winds, its clock.
uniform vec3 u_ripple;
uniform vec4 u_whirl;
uniform vec4 u_whirled;
${SEE_GLSL}
out vec2 v_unit;
out vec2 v_st;
out float v_lit;
// (Its depth is drawn, then its colour where that is: the same, to the last bit.)
invariant gl_Position;
${FACING}
${ZERO_GLSL}
${NOISE}
${SLOPED}${BENT}${TOUCHED}${CALM_WATER}${PHASE_AT}
float rings(float s) {
  return sin(s * 17.0 * u_swell.z) * exp(-2.6 * s * u_swell.w) * smoothstep(0.0, 0.16, s * u_swell.z);
}
// How high its wave and its ripples stand there, in its radius, and how the ripples move its water (bend); none at the ring, which holds it.
float waved(vec2 p, out vec2 bend) {
  float r = length(p);
  float high = u_swell.y > 0.0 ? 0.045 * u_swell.y * (rings(u_swell.x - r) + u_backwash * rings(u_swell.x - 2.0 + r)) : 0.0;
  // (The very ripples its picture shows, where they show: the same function.)
  float touched;
  bend = touchedAt(p, touched).xy;
  return u_ripple.x * (high + touched) * (1.0 - smoothstep(0.86, 1.0, r));
}
void main() {
  // (Its last points round it are its first, to the last bit: worked out apart, they left a crack where they meet.)
  float turn = fract(a_st.y) * 6.2831853;
  vec2 p = a_st.x * vec2(cos(turn), sin(turn));
  v_unit = 0.5 + 0.5 * p;
  // (Worked out here and a little above, for their light: one loop, so that it is compiled once.)
  float high = 0.0;
  float above = 0.0;
  vec2 bend = vec2(0.0);
  for (int k = 0; k < 2 + u_zero; k++) {
    vec2 moved;
    float h = waved(p + vec2(0.0, 0.02 * float(k)), moved);
    if (k == 0) {
      high = h;
      bend = moved;
    } else above = h;
  }
  // (Their sides that face up a little lighter, those that face down darker; its calm water's are, in its picture.)
  v_lit = u_ripple.x > 0.0 ? clamp(0.35 * (high - above) / 0.02, -0.2, 0.2) : 0.0;
  // Its calm water's waves, as they are drawn on it: the height whose slope tilts its glints, where they are (the owner's request, 2026-12-10).
  if (u_calm.x > 0.0) {
    float r = length(p);
    high += u_calm.x * calmWater(p + bend, r, p / max(r, 0.04), u_calm.y, phaseAt(p)).w * (1.0 - smoothstep(0.86, 1.0, r));
  }
  v_st = a_st;
  float out_ = 0.0;
  if (u_whirl.y > 0.0) {
    // A funnel to a point, swollen and pinched along it, its tail winding about.
    float f = 1.0 - a_st.x;
    // (Or a smooth wide cone, then a long neck.)
    float soft = u_whirled.w;
    out_ = u_whirl.x * mix(pow(f, 1.15), 0.56 * f + 0.44 * pow(f, 6.0), soft);
    float wind = 4.2 * f - 5.0 * u_whirl.w;
    p *= 1.0 + u_whirl.y * smoothstep(0.0, 0.3, f) * mix(1.0, 0.3, soft) * (0.2 * sin(10.0 * f - 4.0 * u_whirl.w) + 0.25 * f + 0.3 * (noise(vec3(p * 3.2, 5.0 * f - 1.6 * u_whirl.w)) - 0.5));
    p += u_whirl.z * f * f * vec2(cos(wind), sin(wind));
  }
  v_world = vec3(p * ${HORIZON_RADIUS.toFixed(4)} + vec2(0.0, u_centre), (bentAt(a_st.x, u_bent) + high - out_) * ${HORIZON_RADIUS.toFixed(4)});
  round_(v_world);
  gl_Position = seen(v_world);
}`,
  `#version 300 es
precision highp float;
in vec2 v_unit;
in float v_lit;
in vec2 v_st;
in vec4 v_air;
in vec4 v_shine;
${AIR_SEEN_GLSL}
uniform sampler2D u_disc_;
uniform float u_gain;
// How much of it is there: less from behind, where it is a little see-through.
uniform float u_solid;
uniform vec4 u_whirl;
// Its twist, in turns; its glints; how fast it turns; which of its two looks it has.
uniform vec4 u_whirled;
out vec4 o;
${NOISE}
// The whirlpool's water, after the owner's picture of the movie and their clip of the show: white flecks drawn out along its twist, in clusters, over a very deep
// blue; or (u_whirled.w) fine wisps curving round it, a deep indigo, darker at its neck, its tail lost in a pale mist.
vec4 whirled(vec2 st) {
  float soft = u_whirled.w;
  float f = 1.0 - st.x;
  float wide = max(0.06, st.x);
  float spun = 6.2831853 * st.y - 2.4 * u_whirled.z * u_whirl.w;
  vec2 round = vec2(cos(spun), sin(spun));
  // Where it is on it, in space, so that they are as big everywhere; the way its water goes there.
  vec3 at = vec3(round * wide, u_whirl.x * f - 0.7 * u_whirl.w) * 20.0;
  vec3 along = normalize(vec3(vec2(round.y, -round.x) * wide * 2.6 * u_whirled.x, max(0.3, u_whirl.x)));
  float flecks = 0.0;
  if (soft < 1.0) for (int i = 0; i < 4; i++) flecks += 0.25 * noise(at + along * (1.1 * float(i) - 1.65));
  flecks += 0.3 * (noise(at * 2.3 + 7.0) - 0.5);
  // Their clusters, winding with it.
  float turn = spun + 6.2831853 * u_whirled.x * f;
  float broad = 0.65 * noise(vec3(vec2(cos(turn), sin(turn)) * 1.3, 1.6 * f + 0.5 * u_whirl.w)) + 0.35 * noise(at * 0.16 + 3.0);
  float cover = 0.72 - 0.21 * u_whirled.y * smoothstep(0.32, 0.72, broad + 0.1 * st.x);
  vec3 c = vec3(0.0);
  if (soft < 1.0) {
    c = mix(vec3(0.07, 0.1, 0.21), vec3(0.18, 0.26, 0.45), smoothstep(0.35, 0.65, flecks));
    c = mix(c, vec3(0.42, 0.53, 0.8), smoothstep(cover - 0.07, cover, flecks));
    c = mix(c, vec3(0.95, 0.97, 1.0), smoothstep(cover - 0.005, cover + 0.03, flecks));
  }
  float tail = 0.0;
  float wisp = 0.5;
  if (soft > 0.0) {
    // (Long strands round it, slanting as they wind, hardly bent: more, and they were marbled.)
    float lean = 2.2 * u_whirled.x * f;
    float z = u_whirl.x * f - 0.35 * u_whirl.w + 0.16 * wide * dot(round, vec2(cos(lean), sin(lean))) + 0.03 * (noise(at * 0.14 + 11.0) - 0.5);
    wisp = 0.55 * noise(vec3(round * 3.0 * wide, 24.0 * z)) + 0.45 * noise(vec3(round * 7.5 * wide + 4.0, 66.0 * z));
    wisp = 0.5 + 1.5 * (wisp - 0.5);
    tail = smoothstep(0.68, 0.95, f + 0.35 * (broad - 0.5) + 0.25 * (wisp - 0.5));
    vec3 s = mix(vec3(0.09, 0.12, 0.33), vec3(0.2, 0.27, 0.55), smoothstep(0.2, 0.75, 0.55 * wisp + 0.45 * broad));
    s *= 1.0 - 0.4 * smoothstep(0.3, 0.7, f);
    float lit = u_whirled.y * smoothstep(0.46, 0.72, broad + 0.1 * st.x);
    s = mix(s, vec3(0.5, 0.6, 0.88), 0.75 * smoothstep(0.52, 0.85, wisp) * min(1.0, 0.3 + lit));
    s = mix(s, vec3(0.9, 0.94, 1.0), smoothstep(0.72, 0.98, wisp) * min(1.0, lit));
    s = mix(s, mix(vec3(0.45, 0.52, 0.8), vec3(0.68, 0.75, 0.94), smoothstep(0.1, 0.9, wisp)), tail);
    c = mix(c, s, soft);
  }
  return vec4(c, 1.0 - soft * smoothstep(0.84, 1.0, f + 0.06 * (wisp - 0.5)));
}
void main() {
  vec4 c = texture(u_disc_, v_unit);
  if (c.a < 0.004) discard;
  // (At the ring, still the surface it comes from.)
  if (u_whirl.y > 0.0) {
    vec4 w = whirled(v_st);
    float much = smoothstep(0.0, 0.35, u_whirl.y);
    c.rgb = mix(c.rgb, w.rgb * c.a, much * smoothstep(0.0, 0.16, 1.0 - v_st.x));
    c *= mix(1.0, w.a, much);
    if (c.a < 0.02) discard;
  }
  c.rgb = min(c.rgb * (1.0 + v_lit), vec3(c.a));
  o = vec4(mix(c.rgb, airSeen(v_air, v_shine.rgb) * c.a, 0.5 * v_air.a), c.a) * u_gain * u_solid;
}`,
];

/** The kawoosh's picture laid over the view. */
const LAY: Sources = [
  `#version 300 es
layout(location = 0) in vec2 a_unit;
out vec2 v_unit;
void main() {
  v_unit = a_unit;
  gl_Position = vec4(a_unit * 2.0 - 1.0, 0.0, 1.0);
}`,
  `#version 300 es
precision highp float;
in vec2 v_unit;
uniform sampler2D u_picture;
uniform float u_gain;
out vec4 o;
void main() { o = texture(u_picture, v_unit) * vec4(vec3(u_gain), 1.0); }`,
];

/** The event horizon's picture: drawn with nothing in its way, kept smaller copies of. */
class DiscPicture extends Picture {
  override bind() {
    super.bind();
    for (const test of [this.gl.DEPTH_TEST, this.gl.CULL_FACE, this.gl.SCISSOR_TEST]) this.gl.disable(test);
  }
  shrink() {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    const sharp = gl.getExtension('EXT_texture_filter_anisotropic');
    if (sharp) gl.texParameterf(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8);
  }
}

/** The kawoosh's picture. */
class PlumePicture extends DiscPicture {
  free() {
    if (this.width > 16) this.place(16, 16, this.box);
  }
}

/** Its front, or its back, put there. */
const placed = (way: 1 | -1, centre: number) => [1, 0, 0, 0, 1, 0, 0, 0, way, 0, centre, 0];
/** The gate's middle, so standing, m over the ground; under this, what it stands on hides it. */
export const centreFor = (footing: Footing = 'buried') => centreOf(footing, RAISED);
const lowFor = (footing: Footing = 'buried') => (footing === 'ramp' ? PLATFORM.height : footing === 'sgc' ? RAMP.top : 0);
const ownFor = (at: number, now: GateNow) => inSea(ownOf(at, now.look), !!now.sea);
const PUT = (() => {
  const at = toWorld(DHD_AT, [0, 0, 0]);
  return [...([[1, 0, 0], [0, 1, 0], [0, 0, 1]] as const).flatMap((v) => toWorld(DHD_AT, v).map((c, i) => c - at[i]!)), ...at];
})();
const sum = (c: V3) => c[0] + c[1] + c[2];

type Lit = { world: Shine; own: Shine; vortex: Vortex | null; level: number; ms: number };

export class GateWorld {
  /** Its ground's colour at its foot and the DHD's (foot.ts): the scene's, each beat (glTrial.ts); how high the land is drawn under its legs, m. */
  foot: V3 = [0.36, 0.33, 0.24];
  footHigh = 0;
  /** What its years laid on it and on the DHD, by their ground's covers: moss, lichens, a desert's dark skin; its moss's colour (foot.ts aged). */
  aged: V3 = [0, 0, 0];
  moss: V3 = [0.3, 0.36, 0.18];
  /** Their foot's and their years' uniforms, on a program of theirs; `high`: how high their ground is there, m. */
  private footOn(u: Record<string, WebGLUniformLocation | null | undefined>, high: number) {
    const gl = this.gl;
    if (u.u_foot) gl.uniform4f(u.u_foot, ...this.foot, high);
    if (u.u_aged) gl.uniform3fv(u.u_aged, this.aged);
    if (u.u_moss) gl.uniform3fv(u.u_moss, this.moss);
  }
  private gl: WebGL2RenderingContext;
  private programs: Record<'faces' | 'cuts' | 'dhd' | 'vortex' | 'disc' | 'lay' | 'bubbles', Made>;
  private pieces: Record<'sector' | 'ring' | 'side' | 'back', GatePiece>;
  private lamps = new Lamps();
  private levels: readonly number[] = [];
  private dhd: Buffers;
  private keys = new DhdLights();
  private places = keyPlaces(KEYS);
  private symbols: WebGLTexture | null = null;
  private gone = false;
  private picture: DiscPicture;
  private horizon: HorizonRenderer | null = null;
  /** Drawn unseen until its programs are there: nothing is compiled as the gate opens. */
  private warm: HorizonRenderer | null;
  private warmed = 0;
  private size = 0;
  private waves: Waves;
  private body: VortexBody;
  /** The kawoosh's picture. */
  private samples: Samples;
  private blur: Blur;
  private plume: PlumePicture;
  private quad: WebGLVertexArrayObject;
  /** The event horizon: a sheet held by the ring, bent and rippling (the owner's request, 2026-12-09). */
  private sheet: Buffers;
  private surface: { bent: readonly [number, number, number]; swell: readonly [number, number, number, number]; backwash: number; waves: Float32Array; ripple: readonly [number, number, number]; whirl: readonly [number, number, number, number]; whirled: readonly [number, number, number, number]; calm: readonly [number, number]; params: HorizonParams } = { bent: [0, 0, 1], swell: [0, 0, 1, 1], backwash: 0, waves: new Float32Array(16), ripple: [0, 1, 1], whirl: [0, 0, 0, 0], whirled: [0, 0, 0, 0], calm: [0, 0], params: HORIZON_DEFAULTS };
  private bloom: Bloom;
  private shades: WebGLRenderbuffer;
  private shadesAt = '';
  private lit: Lit | null = null;
  private now: GateNow | null = null;
  private empty: WebGLVertexArrayObject;
  /** How many halves of the window a metre is, a metre off. */
  private scale: readonly [number, number] = [1, 1];
  private own: { vortex: Vortex; ms: number; reach: number } | null = null;

  constructor(gl: WebGL2RenderingContext, make: (sources: Sources) => Made) {
    this.gl = gl;
    this.programs = { faces: make(FACES), cuts: make(CUTS), dhd: make(DHD), vortex: make(VORTEX), disc: make(DISC), lay: make(LAY), bubbles: make(bubbleSources(`${SEE_GLSL}\nuniform vec4 u_view;`)) };
    const { sector, ring } = gateMeshes();
    this.pieces = { sector: uploadGate(gl, sector), ring: uploadGate(gl, ring), side: uploadGate(gl, sideMesh()), back: uploadGate(gl, backMesh()) };
    this.dhd = uploadDhd(gl, KEYS);
    void dhdSymbols(gl, KEYS, () => !this.gone).then((s) => (this.symbols = s));
    this.picture = new DiscPicture(gl);
    // (Quiet: it would tell the land of a gate that is not there, or speak over the real one, found open at the end of a trip.)
    this.warm = HorizonRenderer.create(new DiscPicture(gl), false, undefined, true);
    this.waves = new Waves(gl);
    this.body = new VortexBody(gl, true);
    this.samples = new Samples(gl, true);
    this.blur = new Blur(gl);
    this.plume = new PlumePicture(gl);
    this.bloom = new Bloom(gl);
    this.shades = gl.createRenderbuffer()!;
    this.empty = gl.createVertexArray()!;
    this.sheet = uploadMesh(gl, skin(SHEET), [[0, 2, 0]], 2);
    this.quad = gl.createVertexArray()!;
    gl.bindVertexArray(this.quad);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 0, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  get centre() {
    return centreFor(this.now?.footing);
  }

  /** Its programs, to be given the world's light, air and shadows. */
  get all(): Made[] {
    return Object.values(this.programs);
  }

  /** The event horizon drawn, before anything else is; `across`: how big it is seen, px. Leaves another target bound. */
  prepare(now: GateNow, beat: number, across: number) {
    this.now = now;
    const { ms, horizon: params, look } = now;
    this.levels = this.lamps.step(litSectors(now.lit, now.lockLit), beat);
    this.keys.step({ domeNext: false, down: null, over: null, ...now.dhd } as unknown as DhdLook, beat);
    if (this.warm) this.warmUp(beat);
    const { passage, vortex } = now;
    if (passage && (passage.kind === 'opening' || ms - passage.at < SHUTS.gone)) {
      this.horizon ??= HorizonRenderer.create(this.picture);
      const wanted = SIZES.findIndex((s) => s >= across * 2);
      const size = SIZES[wanted < 0 ? SIZES.length - 1 : wanted]!;
      // (Smaller only once well under it: not back and forth at each step.)
      if (size > this.size || across * 2.6 < size) this.size = size;
      const since = ms - passage.at;
      const opens = passage.kind === 'opening' && Number.isFinite(since);
      const [far, base, curve] = opens ? bendAt(since, ownFor(passage.at, now).shape, HORIZON_RADIUS, look) : [0, 0, 1];
      // (An iris in the way: no vortex, nothing drawn out.)
      const bent = [vortex?.clear || since > WHEN.flat ? far / HORIZON_RADIUS : 0, base, curve] as const;
      this.horizon?.draw(beat, { params, vortex: look, waves: now.ripples, passage, ms: since, veil: null, px: this.size, size: this.size, bent });
      const [run, high] = opens ? swellAt(since, look) : [0, 0];
      const [tip, much, clock] = opens && vortex?.clear ? whirlAt(since, look) : [0, 0, 0];
      this.surface = { whirl: [tip / HORIZON_RADIUS, much, 0.45 * look.spiralWhip * much, clock], whirled: [look.spiralTwist, look.spiralGlints, look.spiralSpin, look.spiralWater], bent, swell: [run, high * look.waves, 1 / look.waveWidth, 1 / (look.waveRings * look.waveWidth)], backwash: look.waveBack, waves: waveUniforms(opens ? wavesOf(since, beat, look, now.ripples) : now.ripples, beat), ripple: [look.rippleHigh, params.waveSpeed, params.waveLength], calm: [params.relief * (this.horizon?.calm ?? 0), this.horizon?.time ?? 0], params };
      this.picture.shrink();
    } else if (this.horizon) {
      this.horizon.dispose();
      this.horizon = null;
      this.size = 0;
    }
    // The kawoosh, while there is some of it.
    const out = vortex?.clear ? ms - vortex.at : -1;
    const reach = vortex && out > WHEN.burst && out < lastOf(!!now.sea) ? reachAt(out, ownFor(vortex.at, now).shape) : 0;
    // (Its picture is made as the gate stirs, not as it bursts out.)
    if (!passage && now.lit === 0 && !this.warm) this.plume.free();
    this.own = vortex && (reach > 0.02 || (now.sea && out > WHEN.burst && out < lastOf(true))) ? { vortex, ms: out, reach } : null;
    const color = glowColor().map((c) => c * FLICKER_MAX) as Rgb01;
    const lights = gateLights(now.lit, now.lockLit, !!passage, vortex);
    const footing = now.footing ?? 'buried';
    const world = shineOf(lights, footing, now.exposure, color, RAISED, onWorld(lightingNow()));
    const own = shineOf(lights, footing, now.exposure, color, RAISED, onGate(lightingNow()));
    this.lit = world && own ? { world, own, vortex, level: Math.min(1, glowNow() / FLICKER_MAX), ms } : null;
    if (this.lit) this.gl.disable(this.gl.DEPTH_TEST);
    const waves = this.lit ? this.waves.now(this.quad) : null;
    this.gl.activeTexture(this.gl.TEXTURE0 + WAVES_UNIT);
    this.gl.bindTexture(this.gl.TEXTURE_2D, waves);
    this.gl.activeTexture(this.gl.TEXTURE0);
  }

  private warmUp(beat: number) {
    const state = { params: HORIZON_DEFAULTS, vortex: VORTEX_DEFAULTS, waves: [], passage: { kind: 'opening' as const, at: 1 }, ms: WHEN.full, veil: null, px: 32, size: 16 };
    this.warm!.draw(beat, state);
    if (++this.warmed < 240) return;
    this.warm!.dispose();
    this.warm = null;
  }

  /** The gate's light given to a program that has GATE_GLSL (in use); `own`: on its own stone. */
  shine({ u }: Made, own = false) {
    const gl = this.gl;
    const lit = this.lit;
    if (u.u_waves) gl.uniform1i(u.u_waves, WAVES_UNIT);
    if (u.u_gate) gl.uniform1f(u.u_gate, lit ? 1 : 0);
    if (lit) setSpill(gl, { program: null as never, u }, { shine: own ? lit.own : lit.world, vortex: lit.vortex, low: lowFor(this.now?.footing) }, lit.level, lit.ms, null, 0);
  }

  /** The gate and the kawoosh, then the DHD, as the eye at `eye` sees them (`see`: its matrix, `px`: device px a metre, a metre off). */
  draw(see: readonly number[], eye: V3, px: number, w: number, h: number, light: LandLight, dhd = true) {
    const now = this.now;
    if (!now) return;
    const gl = this.gl;
    const { faces, cuts } = this.programs;
    const { texture, palette, front, back } = textureNow();
    const { numbers: t } = texture;
    const slid = slidOf(now);
    const whole = light.ambient.map((a, i) => a + light.direct[i]!);
    const strong = Math.min(1, sum(light.direct) / Math.max(1e-4, whole[0]! + whole[1]! + whole[2]!) / 0.44);
    const each = (u: Made['u'], piece: GatePiece, lay: (p: GatePiece) => void, top = false) => {
      for (let i = 0; i < CHEVRONS; i++) {
        const a = (i * 2 * Math.PI) / CHEVRONS;
        gl.uniform2f(u.u_turn!, Math.cos(a), Math.sin(a));
        gl.uniform2f(u.u_slid!, top && i === 0 ? slid[0] : 0, top && i === 0 ? slid[1] : 0);
        if (u.u_sector) gl.uniform1f(u.u_sector, piece === this.pieces.back ? i + 20 : i);
        if (u.u_lit) gl.uniform1f(u.u_lit, piece === this.pieces.back ? 0 : (this.levels[i] ?? 0) * (piece === this.pieces.side ? 0.5 : 1));
        lay(piece);
      }
    };
    const ring = (u: Made['u'], lay: (p: GatePiece) => void) => {
      gl.uniform2f(u.u_turn!, Math.cos(now.ring * DEG), Math.sin(now.ring * DEG));
      gl.uniform2f(u.u_slid!, 0, 0);
      if (u.u_sector) gl.uniform1f(u.u_sector, -1);
      if (u.u_lit) gl.uniform1f(u.u_lit, 0);
      lay(this.pieces.ring);
    };
    const solid = (p: GatePiece) => {
      gl.bindVertexArray(p.faces.vao);
      gl.drawElements(gl.TRIANGLES, p.faces.count, gl.UNSIGNED_SHORT, 0);
    };
    const cut = (p: GatePiece) => {
      gl.bindVertexArray(p.lines.vao);
      gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, p.lines.count);
    };
    /** The sky's light on its stone, from high up on this side: what its lip and its chevrons shade. */
    const from = [-0.196, 0.784, 0.588];
    const u = faces.u;
    gl.useProgram(faces.p);
    gl.uniformMatrix4fv(u.u_see!, false, see);
    this.shine(faces, true);
    gl.uniform1f(u.u_own!, this.lit ? 1 : 0);
    gl.uniform3fv(u.u_from!, from);
    gl.uniform2f(u.u_relief!, t.relief, 0.24);
    gl.uniform2f(u.u_glass!, lightingNow().glass, lightingNow().bloom);
    gl.uniform3fv(u.u_stone!, palette);
    gl.uniform3f(u.u_patina!, t.patina, t.patinaSize, t.panels);
    gl.uniform2f(u.u_mottle!, t.mottle, (RADIUS * 100) / t.mottleSize);
    gl.uniform1f(u.u_lights!, 0);
    gl.uniform1f(u.u_down!, -slid[0]);
    gl.uniform2f(u.u_swung!, 1, 0);
    gl.uniform1f(u.u_back!, -(RISE.inside + 0.001));
    const side = (way: 1 | -1) => {
      gl.uniformMatrix4x3fv(u.u_place!, false, placed(way, this.centre));
      // (Its ground, at its foot: the gate's own, 0 m high.)
      this.footOn(u, this.footHigh);
      gl.uniform1f(u.u_side!, way);
      gl.uniform1i(u.u_first!, way > 0 ? 0 : STONE_NAMES.length);
      gl.uniform3fv(u.u_patch!, way > 0 ? front.patches : back.patches);
    };
    side(1);
    each(u, this.pieces.sector, solid, true);
    each(u, this.pieces.side, solid);
    ring(u, solid);
    side(-1);
    each(u, this.pieces.back, solid);
    if (Math.hypot(eye[0], eye[1] - this.centre, eye[2]) < LINES) {
      const l = cuts.u;
      gl.useProgram(cuts.p);
      gl.uniformMatrix4fv(l.u_see!, false, see);
      gl.uniform3fv(l.u_from!, from);
      gl.uniform4f(l.u_cut!, t.cutsDark, t.cutsWide, t.cutsLit, t.worn);
      gl.uniform2f(l.u_size!, w, h);
      gl.uniform1f(l.u_px!, RADIUS * px);
      gl.enable(gl.BLEND);
      gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ZERO, gl.ONE);
      gl.depthMask(false);
      // (Each side's worn edges as bright as that side is.)
      const start = (way: 1 | -1) => {
        const faced = strong * Math.min(1, Math.max(0, (light.from[2]! * way + 0.1) / 0.3));
        gl.uniformMatrix4x3fv(l.u_place!, false, placed(way, this.centre));
        // (Its worn edges drawn by the 2D's gate as their colour times this: the light through the eye's curve, as a mid-grey stone's, the same at the
        // light it is counted by: docs/real-sky-plan/05 phase 2.)
        gl.uniform3fv(l.u_light!, whole.map((c) => seenGrey(c * (1 - 0.22 * (strong - faced)))));
        gl.uniform3fv(l.u_worn!, way > 0 ? front.worn : back.worn);
      };
      if (eye[2] > -0.5) {
        start(1);
        each(l, this.pieces.sector, cut, true);
        ring(l, cut);
      }
      start(1);
      each(l, this.pieces.side, cut);
      if (eye[2] < 0.5) {
        start(-1);
        each(l, this.pieces.back, cut);
      }
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
    if (dhd) this.drawDhd(see, eye, light, strong, whole, false);
    gl.bindVertexArray(null);
  }

  /** Who stands there has its light as the game's characters have (lib/character/glPerson.ts). */
  /**
   * The event horizon's light where the eye is, on what faces it (pi HORIZON_CD times R² / (R² + d²), as the disc fills the view), on half of the land in
   * view, as a share of the Sun's light, by colour: what the eye's meter takes of it (glSky360.ts lampLight), the eye closing for it. None unlit.
   */
  poolAt(eye: V3): V3 {
    const lit = this.lit;
    if (!lit?.world.horizon) return [0, 0, 0];
    const d2 = eye[0] * eye[0] + (eye[1] - this.centre) ** 2 + eye[2] * eye[2];
    const k = (((Math.PI * HORIZON_CD * HORIZON_RADIUS * HORIZON_RADIUS) / (HORIZON_RADIUS * HORIZON_RADIUS + d2)) * lit.level * 0.5) / SUN_LUX;
    const color = glowColor();
    const tint = SPILL_TINT.map((t, i) => t * color[i]!);
    const lum = Math.max(1e-6, 0.2126 * tint[0]! + 0.7152 * tint[1]! + 0.0722 * tint[2]!);
    return tint.map((c) => (c / lum) * k) as unknown as V3;
  }

  glows(who: { x: number; y: number; z: number }) {
    return shineOn(this.lit?.world ?? null, who, this.lit?.level ?? 0, this.lit?.ms);
  }

  /** How see-through the event horizon is, seen from there: from behind only, coming as one walks round to its back. */
  from(eye: V3) {
    this.eye = eye;
    const back = -eye[2] / Math.max(0.5, Math.hypot(eye[0], eye[1] - this.centre, eye[2]));
    const { now } = this;
    this.clear = now?.passage ? now.horizon.seeThrough * Math.min(1, Math.max(0, back * 5)) * clearAt(now.passage.kind, now.ms - now.passage.at, now.look, !!now.sea) : 0;
  }
  private clear = 0;
  private eye: V3 = [0, 0, 0];

  /** The kawoosh over the view (`px`: device px a metre, a metre off), its outline blurred as the game's is (lib/glVortex.ts); `hide` draws what may stand before it, its depth alone; `across`: how big the disc is seen, px. */
  vortex(see: readonly number[], w: number, h: number, px: number, across: number, hide: () => void) {
    const gl = this.gl;
    this.scale = [(2 * px) / w, (2 * px) / h];
    const first = this.warmed < 3;
    if (!this.own && !first) return;
    // (Right up against it, all its layers fill the view: drawn smaller there.)
    const k = Math.min(1, Math.sqrt(MOST_PIXELS / (w * h))) * Math.min(1, Math.max(0.45, 1.3 - 0.75 * Math.max(0, across / h - 0.4)));
    const [pw, ph] = first ? [16, 16] : [Math.round(w * k), Math.round(h * k)];
    this.samples.begin(pw, ph);
    if (this.own) {
      gl.colorMask(false, false, false, false);
      hide();
      gl.enable(gl.POLYGON_OFFSET_FILL);
      gl.polygonOffset(2, 8);
      this.disc(see, 1, true);
      gl.disable(gl.POLYGON_OFFSET_FILL);
      gl.colorMask(true, true, true, true);
    }
    this.drawVortex(this.programs.vortex, see);
    const look = this.now!.look;
    const own = this.own;
    const seen = Math.min(across, h * 1.5) * k;
    const soft = own ? HAZE * look.haze * hazeAt(own.ms) * seen : 0;
    const edge = EDGE * look.edge * seen;
    const [nearer, wider] = own ? smearAt(own.ms, ownFor(own.vortex.at, this.now!).shape, look.motion) : [0, 0];
    this.plume.place(pw, ph, { x: 0, y: 0, w, h });
    const blurred = soft > 0.3 || edge > 0.3 || Math.abs(nearer + wider) > 0.004 ? this.blur.target(pw, ph) : null;
    this.samples.end(blurred ?? this.plume);
    if (blurred) {
      // (It grows from the middle of its head, where that is seen.)
      const at = own ? [0, this.centre, own.reach, 1] : [0, 0, 0, 1];
      const [x, y, , d] = [0, 1, 2, 3].map((i) => at.reduce((s, v, j) => s + v * see[j * 4 + i]!, 0)) as [number, number, number, number];
      this.blur.lay(this.plume, { soft, edge, grows: d > 0.3 ? [0.5 + (0.5 * x) / d, 0.5 + (0.5 * y) / d, nearer + wider] : [0.5, 0.5, 0] });
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, w, h);
    if (own) this.lay(1);
    gl.enable(gl.DEPTH_TEST);
  }

  private lay(gain: number) {
    const gl = this.gl;
    const { p, u } = this.programs.lay;
    gl.useProgram(p);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.plume.tex);
    gl.uniform1i(u.u_picture!, 0);
    gl.uniform1f(u.u_gain!, gain);
    gl.disable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.quad);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.disable(gl.BLEND);
  }

  private drawVortex(made: Made, see: readonly number[]) {
    const gl = this.gl;
    // (Once at first, nowhere: the card's own compiling is done by then.)
    const v = this.own ?? (this.warmed < 3 ? { vortex: { at: 1, clear: true }, ms: WHEN.full, reach: 1 } : null);
    if (!v) return;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, this.own ? see : new Array<number>(16).fill(0));
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.picture.tex);
    gl.uniform1i(made.u.u_disc_!, 0);
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    const shape = ownFor(v.vortex.at, this.now!);
    const { look } = this.now!;
    const behind = behindAt(v.ms, shape.shape, HORIZON_RADIUS, look);
    gl.uniform4f(made.u.u_behind!, behind.water, behind.base, look.behindMist, look.behindSpread);
    gl.uniform2f(made.u.u_over!, ...behind.over);
    gl.uniform3f(made.u.u_bent!, ...this.surface.bent);
    gl.uniform2f(made.u.u_behindClock!, behind.clock, shape.seed);
    if (v.reach > 0.02) this.body.draw(made, shape, this.centre, v.vortex.at, v.ms, v.reach, this.now!.look.white, true, this.eye);
    if (this.own && this.now!.sea) {
      const { bubbles } = this.programs;
      gl.useProgram(bubbles.p);
      gl.uniformMatrix4fv(bubbles.u.u_see!, false, see);
      gl.uniform4f(bubbles.u.u_view!, this.scale[0], this.scale[1], 0, 0);
      VortexBody.shape(gl, bubbles, shape, this.centre);
      gl.bindVertexArray(this.empty);
      drawBubbles(gl, bubbles, v.ms);
    }
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
  }

  private drawDhd(see: readonly number[], eye: V3, light: LandLight, strong: number, whole: readonly number[], lights: boolean) {
    if (!this.symbols) return;
    const gl = this.gl;
    const { p, u } = this.programs.dhd;
    const [cols, at] = [PUT, PUT.slice(9)];
    const put = [0, 1, 2, 3].flatMap((i) => [...cols.slice(i * 3, i * 3 + 3), i === 3 ? 1 : 0]);
    gl.useProgram(p);
    gl.uniformMatrix4fv(u.u_view!, false, Array.from({ length: 16 }, (_, i) => [0, 1, 2, 3].reduce((s, k) => s + see[k * 4 + (i % 4)]! * put[(i >> 2) * 4 + k]!, 0)));
    gl.uniformMatrix4x3fv(u.u_put!, false, PUT);
    this.footOn(u, DHD_AT.y);
    gl.uniform3fv(u.u_eye!, toHead(DHD_AT, [eye[0] - at[0]!, eye[1] - at[1]!, eye[2] - at[2]!]));
    gl.uniform4fv(u.u_keys!, this.keys.keys);
    gl.uniform4fv(u.u_place!, this.places);
    gl.uniform4fv(u.u_dome!, this.keys.dome);
    // (As the characters are lit, dark bronze a little more: lib/dhd/look.ts standingLight.)
    const open: V3 = [0.2 * Math.sin(DHD_AT.turn), 1, 0.2 * Math.cos(DHD_AT.turn)];
    const way = open.map((c, i) => c * (1 - strong) + light.from[i]! * 1.6 * strong) as [number, number, number];
    const long = Math.hypot(...way);
    const low = 0.76 - 0.14 * strong;
    gl.uniform3fv(u.u_from!, toHead(DHD_AT, way.map((c) => c / long) as [number, number, number]));
    gl.uniform3fv(u.u_light!, whole.map((c) => c * 1.3));
    // (Its shade the sky's light, blue as the air makes it: docs/real-sky-plan/05 phase 2; the 2D's was a share of all the light, tinted by hand.)
    // (Its shade the sky's light and the sunlit ground's, half of it, as its faces turn on the whole: light.ts groundLight.)
    gl.uniform3fv(u.u_shade!, light.ambient.map((c, i) => (c + 0.5 * (light.ground?.[i] ?? 0)) * 1.2));
    const [glow] = shineOn(this.lit?.world ?? null, { x: DHD_AT.x, y: 0, z: DHD_AT.z }, this.lit?.level ?? 0, this.lit?.ms);
    gl.uniform3fv(u.u_horizon!, glow.color.map((c) => c * 1.8));
    gl.uniform3fv(u.u_shine!, toHead(DHD_AT, glow.from));
    gl.uniform1f(u.u_lights!, lights ? 1 : 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.symbols);
    gl.uniform1i(u.u_symbols!, 0);
    gl.bindVertexArray(this.dhd.vao);
    const { dial, solid } = dhdMesh(KEYS);
    const [a, b] = lights ? dial : [0, solid];
    gl.drawElements(gl.TRIANGLES, b - a, gl.UNSIGNED_SHORT, a * 2);
  }

  /** The event horizon, over all that is behind it; `gain`: its light alone, for the bloom; `depth`: its place alone. */
  disc(see: readonly number[], gain = 1, depth = false) {
    if (!this.horizon) return;
    const solid = 1 - this.clear;
    const gl = this.gl;
    const { p, u } = this.programs.disc;
    gl.useProgram(p);
    gl.uniformMatrix4fv(u.u_see!, false, see);
    gl.uniform1f(u.u_gain!, gain);
    gl.uniform1f(u.u_solid!, solid);
    gl.uniform1f(u.u_centre!, this.centre);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.picture.tex);
    gl.uniform1i(u.u_disc_!, 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(depth);
    const s = this.surface;
    gl.uniform3f(u.u_bent!, ...s.bent);
    gl.uniform4f(u.u_swell!, ...s.swell);
    gl.uniform1f(u.u_backwash!, s.backwash);
    gl.uniform4fv(u.u_waves!, s.waves);
    gl.uniform3f(u.u_ripple!, ...s.ripple);
    gl.uniform4f(u.u_whirl!, ...s.whirl);
    gl.uniform4f(u.u_whirled!, ...s.whirled);
    gl.uniform2f(u.u_calm!, ...s.calm);
    for (const key of ['waveSpeed', 'waveTurb', 'waveLength', 'waveStrength', 'water', 'curve', 'small', 'rings', 'ringCount', 'drift'] as const) gl.uniform1f(u[`u_${key}`] ?? null, s.params[key]);
    // (A whirlpool has a near side and a far one.)
    if (s.whirl[1] > 0) gl.depthMask(true);
    gl.bindVertexArray(this.sheet.vao);
    const draw = () => gl.drawElements(gl.TRIANGLES, this.sheet.count, gl.UNSIGNED_SHORT, 0);
    if (!depth && s.calm[0] > 0 && s.whirl[1] <= 0) {
      // Its waves fold over one another, seen aslant: its depth first, then its colour only where it is the nearest, one layer of it at each
      // pixel (two, seen through from behind, made dark lines along their edges).
      gl.colorMask(false, false, false, false);
      gl.depthMask(true);
      draw();
      gl.colorMask(true, true, true, true);
      gl.depthMask(false);
      const was = gl.getParameter(gl.DEPTH_FUNC) as number;
      gl.depthFunc(gl.LEQUAL);
      draw();
      gl.depthFunc(was);
    } else draw();
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }

  /** Whether anything of it shines by itself. */
  get shines() {
    return !!this.horizon || this.levels.some((v) => v > 0) || this.keys.keys.some((v, i) => i % 4 < 2 && v > 0) || this.keys.dome.some((v, i) => i < 2 && v > 0);
  }

  /** Its lights spread over what is round them, as in the game (lib/glBloom.ts); `hide` draws what may stand before them, its depth alone. */
  spread(see: readonly number[], eye: V3, light: LandLight, w: number, h: number, hide: () => void, dhd = true) {
    const gl = this.gl;
    const size = this.bloom.begin(w, h);
    gl.bindRenderbuffer(gl.RENDERBUFFER, this.shades);
    if (this.shadesAt !== `${size.w} ${size.h}`) {
      this.shadesAt = `${size.w} ${size.h}`;
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, size.w, size.h);
    }
    gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, this.shades);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    gl.colorMask(false, false, false, false);
    hide();
    gl.colorMask(true, true, true, true);
    // (What shines is drawn at the same depth as what it is part of.)
    gl.depthFunc(gl.LEQUAL);
    gl.enable(gl.POLYGON_OFFSET_FILL);
    gl.polygonOffset(-2, -4);
    this.disc(see, BLOOMS.horizon);
    gl.enable(gl.BLEND);
    const { faces } = this.programs;
    const weigh = (k: number) => {
      gl.blendColor(k, k, k, k);
      gl.blendFunc(gl.CONSTANT_COLOR, gl.ZERO);
    };
    if (this.levels.some((v) => v > 0)) {
      weigh(BLOOMS.chevrons);
      const u = faces.u;
      gl.useProgram(faces.p);
      gl.uniformMatrix4fv(u.u_see!, false, see);
      gl.uniformMatrix4x3fv(u.u_place!, false, placed(1, this.centre));
      gl.uniform1i(u.u_first!, 0);
      gl.uniform1f(u.u_lights!, 1);
      const slid = slidOf(this.now!);
      this.levels.forEach((v, i) => {
        if (v <= 0) return;
        const a = (i * 2 * Math.PI) / CHEVRONS;
        gl.uniform2f(u.u_turn!, Math.cos(a), Math.sin(a));
        gl.uniform2f(u.u_slid!, i === 0 ? slid[0] : 0, i === 0 ? slid[1] : 0);
        gl.uniform1f(u.u_lit!, v);
        gl.bindVertexArray(this.pieces.sector.faces.vao);
        gl.drawElements(gl.TRIANGLES, this.pieces.sector.faces.count, gl.UNSIGNED_SHORT, 0);
      });
    }
    weigh(BLOOMS.dhd);
    const whole = light.ambient.map((a, i) => a + light.direct[i]!);
    if (dhd) this.drawDhd(see, eye, light, 0, whole, true);
    gl.disable(gl.POLYGON_OFFSET_FILL);
    // (Last: it hides the lamps behind it.)
    if (this.own) this.lay(BLOOMS.horizon);
    gl.disable(gl.BLEND);
    gl.disable(gl.DEPTH_TEST);
    this.bloom.finish(null, w, h, 1);
    gl.disable(gl.BLEND);
    gl.enable(gl.DEPTH_TEST);
  }

  dispose() {
    this.gone = true;
    this.horizon?.dispose();
    this.warm?.dispose();
    this.bloom.dispose();
    this.waves.dispose();
    freeMesh(this.gl, this.sheet);
    this.body.dispose();
    this.samples.free();
    this.blur.dispose();
    publishGlow(null);
  }
}
