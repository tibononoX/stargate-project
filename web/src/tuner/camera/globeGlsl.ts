// The planet as the shaders have it (globe.ts has the same land, from its map: globeMap.ts): its seas, its climates and mountains at a place, what the light of its hour is there, its clouds from above,
// its air from anywhere to anywhere. Used by the far land (glTrial.ts) and by the sky's shader, which draws all of it that is beyond (glSky360.ts): one look, one land.
// Everything in radii of the planet but where it says m. Each noise goes to its mean as it gets smaller than a pixel: nothing shimmers. After TURF_GLSL (`same`).
import { STEEP_ROCK } from './relief.ts';
import { ZERO_GLSL } from '../../lib/glProgram.ts';
import { MIST_GLSL, TABLE } from './air.ts';
import { BARE_UNDER } from './biomes.ts';
import { SEA_GLSL } from './coasts.ts';
import { CHANGING, CHOICE, COVER_GLSL, COVERS, FAR_SOFT, GRASSY, MEADOW_MEAN, N_COVERS, SNOW, STONE_MEAN, THIN, TUNDRA_SOIL, WOODED } from './cover.ts';
/** The light scattered many times: its table's side (glSky360.ts Sky360). */
export const MANY = 32;
/** So many moons light the air and the land at most, the brightest first (world.ts moonLightsOf): a world has up to three. */
export const MOONS_LIT = 3;
/** So many bodies light them at most besides the sun (world.ts bodyLightsOf): its moons, its giant, its other suns (two: a triple's). */
export const BODIES_LIT = MOONS_LIT + 3;
import { HOME, MIDS } from './globe.ts';
import { FACE, LEVELS, TILE, TILE_SIDE, WARP } from './globeMap.ts';
import { FULL, NONE, SLOTS } from './lod.ts';
import { BY_SEA_GLSL, RELIEF_GLSL } from './relief.ts';
import { COUNTRY_GOES, look } from './look.ts';
import { MARSH, NO_WATER_BY, RIBBON_FAR, TIDE } from './wetGround.ts';
import { CUT, WIDE } from './place.ts';
import { WORLD_GLSL } from './worldGlsl.ts';
import { SKY_LIGHT_GLSL } from './skyLight.ts';

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));

/**
 * The gate's own climate (globe.ts Planet `here`, land.ts `here`: the same): its summer's warmth at its ground, °C, its rain, m a year, how fast its air
 * cools with height, °C a m; and what grows by it so high over its ground (land.ts woodedAt).
 */
export const HERE_GLSL = `uniform vec4 u_here;
// The sea's height over the gate's ground, m (globe.ts Planet sea, land.ts limits.sea).
uniform float u_sea;
float summerHere(float high) { return u_here.x - u_here.z * high; }
// How far past bare rock's slope a slope is whose up is ny, so high over the gate's ground (relief.ts STEEP_ROCK: by its height over the sea, the
// planet viewer's too, system/surface.ts).
float steepOver(float ny, float high) { return ${STEEP_ROCK.ny} - ny + ${STEEP_ROCK.perM} * (high - u_sea - ${STEEP_ROCK.from}.0); }
float wetHere(float high) { return smoothstep(1.0, 2.6, u_here.y / u_here.w) * smoothstep(7.0, 10.0, summerHere(high)); }
float grassyHere(float high) { return smoothstep(0.35, 1.3, u_here.y / u_here.w) * smoothstep(3.0, 7.0, summerHere(high)); }`;
/**
 * The land's own rules as the shaders have them (globe.ts, land.ts: the same): its noises, its map read aside, its rolling land, how cut it is, its hills
 * and ranges. Shared by GLOBE_GLSL and the terrain's height maker (terrainGlsl.ts). After TURF_GLSL (`same`).
 */
/**
 * GLSL: the angles of a way, to the float (atan, sin and cos): the card's own atan was some 1e-4 off on the owner's (2026-12-10), so the land 41 km
 * from the gate was read 5.5 m short of its place, the hills a metre off what is walked on (land.ts groundAt). Each as a short series over a small
 * part (atan: its nearest quarter's, worked out here; sin and cos: up to half a radian, the builtins farther, where phase 6's sphere reads the land).
 */
export const ANGLE_GLSL = `
float atanOf(float t) {
  bool big = t > 1.0;
  if (big) t = 1.0 / t;
  float c = floor(t * 4.0 + 0.5) * 0.25;
  float u = (t - c) / (1.0 + t * c);
  float u2 = u * u;
  float a = u * (1.0 - u2 * (1.0 / 3.0 - u2 * (0.2 - u2 * (1.0 / 7.0 - u2 / 9.0))));
  a += c < 0.125 ? 0.0 : c < 0.375 ? ${Math.atan(0.25)} : c < 0.625 ? ${Math.atan(0.5)} : c < 0.875 ? ${Math.atan(0.75)} : ${Math.PI / 4};
  return big ? ${Math.PI / 2} - a : a;
}
// atan(r, y), r not under 0.
float angleOf(float r, float y) { return y > 0.0 ? atanOf(r / y) : y < 0.0 ? ${Math.PI} - atanOf(r / -y) : ${Math.PI / 2}; }
float sinOf(float x) {
  float x2 = x * x;
  return x < 0.5 ? x * (1.0 - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0 * (1.0 - x2 / 110.0))))) : sin(x);
}
float cosOf(float x) {
  float x2 = x * x;
  return x < 0.5 ? 1.0 - x2 / 2.0 * (1.0 - x2 / 12.0 * (1.0 - x2 / 30.0 * (1.0 - x2 / 56.0 * (1.0 - x2 / 90.0)))) : cos(x);
}`;
/** Its noise of whole cells and its map read a little aside (globeMap.ts aside): LAND_GLSL's, and the far land's vertices' (terrainGlsl.ts TERRAIN_VS). */
export const ASIDE_GLSL = `${WORLD_GLSL}
float one3(ivec3 i, int n) {
  uint h = (uint(i.x) * 374761393u) ^ (uint(i.y) * 668265263u) ^ (uint(i.z) * 2246822519u) ^ (uint(n) * 1274126177u);
  h = (h ^ (h >> 13)) * 1103515245u;
  return float(h ^ (h >> 16)) / 4294967296.0;
}
// (p counted from a whole cell of its lattice, c: worked out so from a place near by, p stays small, exact however far the lattice goes.)
float same3In(ivec3 c, vec3 p, int n) {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  vec3 cell = floor(p);
  ivec3 i = c + ivec3(cell);
  vec3 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(one3(i, n), one3(i + ivec3(1, 0, 0), n), one3(i + ivec3(0, 1, 0), n), one3(i + ivec3(1, 1, 0), n));
  vec4 b = vec4(one3(i + ivec3(0, 0, 1), n), one3(i + ivec3(1, 0, 1), n), one3(i + ivec3(0, 1, 1), n), one3(i + ivec3(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}
float same3(vec3 p, int n) { return same3In(ivec3(0), p, n); }
// Its map read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight (globeMap.ts aside); q in the map's frame.
vec3 asideOf(vec3 q) {
  vec3 k = q * warpK_;
  vec3 aside = vec3(same3(k, 72), same3(k + 7.0, 73), same3(k + 15.0, 74)) - 0.5;
  return normalize(q + ${f(WARP.by)} * aside);
}
`;
/** GLSL: its rolling land's sizes summed (globe.ts midAt), each read as `noise` has it: its number i, its cells a radius k. */
const midGlsl = (head: string, noise: string) => `float ${head} {
  float sum = 0.0;
  float k = midK_;
  float a = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (int i = 0; i < ${MIDS} + u_zero; i++) {
    float gone = lost(px, R_ / k);
    if (gone >= 1.0) break;
    sum += a * (${noise} - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}`;
export const LAND_GLSL = `${ZERO_GLSL}
// Its sea, m over the gate's ground (under it: less than 0); its ranges' crests against the trial's; how fast its air cools with height, °C a m.
uniform vec3 u_land;
${WORLD_GLSL}${ASIDE_GLSL}
// Turned as little as takes the way a to the way b.
vec3 carried(vec3 v, vec3 a, vec3 b) { return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v); }
// The flat land's place (m) the way d, and back.
${ANGLE_GLSL}
vec2 flatAt(vec3 d) { float r = length(d.xz); return r < 1e-7 ? vec2(0.0) : d.xz / r * angleOf(r, d.y) * R_; }
vec3 wayTo(vec2 p) { float r = length(p); return r < 0.01 ? vec3(0.0, 1.0, 0.0) : vec3(p.x / r * sinOf(r / R_), cosOf(r / R_), p.y / r * sinOf(r / R_)); }
// How much a noise of that size is smaller than a pixel.
float lost(float px, float size) { return smoothstep(0.22, 0.8, px / size); }
// The same for what tints a whole country, sooner (look.ts COUNTRY_GOES): never specks.
float blurred(float px, float size) { return smoothstep(${COUNTRY_GOES[0]}, ${COUNTRY_GOES[1]}, px / size); }
float lod(vec2 p, float size, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.5 : mix(same(p / size, n), 0.5, k); }
float ridged(vec2 p, float size, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.64 : mix(1.0 - abs(2.0 * same(p / size, n) - 1.0), 0.64, k); }
${BY_SEA_GLSL.trim()}
// Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt); over: how high over the sea the map has it there; px: a pixel there, m.
${midGlsl('midAt(vec3 d, float px, float over)', 'same3(d * k + midAt_, 60 + i)')}
// How much the way d is in the gate's country, 1 to 0 (globe.ts homeAt): by how far it is from the gate on the planet.
float homeAt(vec3 d) { return 1.0 - smoothstep(${f(HOME[0])}, ${f(HOME[1])}, R_ * angleOf(length(d.xz), d.y)); }
// How much the land the way d is cut into hills and valleys, 0 to 1 (globe.ts ruggedAt); m: its map there.
// (Where its land is read: how much of its relief it has there, by how high it stands over its sea, is kept for what reads its relief's slopes next.)
float cutBy(float noise, vec4 m) {
  byShore_ = hilled(m.x);
  return min(1.0, smoothstep(0.42, 0.68, noise) + 0.5 * smoothstep(500.0, 2000.0, m.x));
}
float ruggedAt(vec3 d, vec4 m) { return cutBy(same3(d * cutK_ + ${f(CUT.at)}, ${CUT.salt}), m); }
// The trial's own relief: its hills, uplands and massifs, of the point under a place (relief.ts: on the planet's sphere since 2026-12-10).
${RELIEF_GLSL}
`;
/**
 * GLSL: the same two of a point's step x (m, the gate's land's frame) from one whose cells the processor worked out (place.ts wideCells: u_wideCell and
 * u_wideIn), for the terrain's height maker (terrainGlsl.ts), after LAND_GLSL. Read from its way out (midAt), a place is on a grid of half a metre and
 * more on a planet this size (a 32-bit number near 1, and the noises' own cells counted in hundreds): its rolling land trembled by up to a centimetre
 * from point to point, which the big forms' slopes made the covers' borders' teeth underfoot of (2026-12-12).
 */
export const WIDE_GLSL = `
uniform ivec3 u_wideCell[${WIDE}];
uniform vec3 u_wideIn[${WIDE}];
${midGlsl('midHere(vec3 x, float px)', 'same3In(u_wideCell[i], u_wideIn[i] + x * (k / R_), 60 + i)')}
float ruggedHere(vec3 x, vec4 m) { return cutBy(same3In(u_wideCell[${WIDE - 1}], u_wideIn[${WIDE - 1}] + x / ${f(CUT.size)}, ${CUT.salt}), m); }
`;
/**
 * GLSL, once a shader (guarded): light as the eye takes it (docs/REAL_SKY_PLAN.md phase 4): its brightest colour as the 2D sky takes each of its colours
 * (1 - exp), the others kept in proportion to it, so a bright sunset stays gold and a noon sky blue where the 2D's whitens them; a little of the 2D's own
 * curve kept, more as it gets very bright, which whitens it (the sun, the moon, the sky round them). In the dark, the eye's rods take over from its cones
 * (u_adapted, glSky360.ts setSky): from some 3 cd/m² down to 0.003 the colours fade to a dim blue-grey, blues the brightest (Purkinje's shift), as the 2D's nights are.
 */
/** GLSL: what a colour reflects of the light, its sRGB made linear (IEC 61966-2-1, within 0.002 by a cubic: light.ts reflects is the exact one). */
export const REFLECTS_GLSL = `
#ifndef REFLECTS_GLSL_
#define REFLECTS_GLSL_
vec3 reflects(vec3 c) {
  c = clamp(c, 0.0, 1.0);
  return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
}
#endif
`;
export const TONE_GLSL = `
#ifndef TONE_GLSL_
#define TONE_GLSL_
// The eye: how it has adapted (1: as by day; more in the dark, less over a bright planet from space); how bright a unit of the light it sees is, cd/m² (0: no rods).
uniform vec2 u_adapted;
vec3 asSeen(vec3 x) {
  x = max(x, vec3(0.0));
  float cd = u_adapted.y > 0.0 ? dot(x, vec3(0.2126, 0.7152, 0.0722)) * u_adapted.y : 1e9;
  // (None at all from 10^0.5 cd/m² up, where the cones see alone: no logarithm worked out a pixel by day.)
  if (cd < 3.1623) {
    float rods = 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd, 1e-9)) * 0.4342945));
    // (What the rods see of it, blue-green the most, as a blue-grey.)
    x = mix(x, dot(x, vec3(0.02, 0.55, 0.43)) * vec3(0.75, 1.02, 1.55), rods);
  }
  float m = max(x.r, max(x.g, x.b));
  vec3 kept = x * ((1.0 - exp(-m)) / max(m, 1e-6));
  // (What is very bright, the sun and the moon, its aureole, goes white as it does in the eye.)
  vec3 t = clamp(mix(kept, 1.0 - exp(-x), 0.25 + 0.6 * smoothstep(2.0, 14.0, m)), 0.0, 1.0);
  // (Made for the screen as it takes it, sRGB (IEC 61966-2-1), by its usual fit of three roots, within 0.007 of it: the light itself is linear, the
  // screen's numbers are not; shown as they were, every colour came out darker and more saturated than it is (docs/real-sky-plan/05 phase 2).)
  vec3 s1 = sqrt(t);
  vec3 s2 = sqrt(s1);
  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, 0.0, 1.0);
}
#endif
`;
/**
 * GLSL, once a pixel's shader: a colour as the screen takes it, its 256 steps hidden: half a step more or less a pixel, in a fine even grain that stays where it is (Jimenez's
 * interleaved gradient noise, 2014), each colour its own. Without it a night's sky, a dozen steps in all, lay in bands 250 px wide (the owner's video, 2026-12-16). After the
 * eye's curve, last of all.
 */
export const DITHER_GLSL = `
#ifndef DITHER_GLSL_
#define DITHER_GLSL_
vec3 dithered(vec3 c) {
  vec3 n = fract(52.9829189 * fract(gl_FragCoord.x * vec3(0.06711056, 0.00583715, 0.04113713) + gl_FragCoord.y * vec3(0.00583715, 0.06711056, 0.07193321)));
  return c + (n - 0.5) / 255.0;
}
#endif
`;
/**
 * GLSL: the planet's air as light crosses it (air.ts, docs/REAL_SKY_PLAN.md phase 4), what the sky's tables need alone (glSky360.ts Sky360: the sky seen from the
 * eye, the light scattered many times) and the rest of GLOBE_GLSL with it: its gas, its dust, its haze and its ozone, each as thick as it is at each height; how
 * much of the sun is left so high up; the light along a way, scattered once by each as it does (Rayleigh's, Cornette and Shanks's), and many times (Hillaire 2020's
 * table), by the sun and the brightest moon, and the air's own glow at night; where a way meets a ball round the planet.
 */
export const AIR_GLSL = `${ZERO_GLSL}
${TONE_GLSL}
// How much of the planet's own drawing is seen; how high the eye is; its exposure (as the eye has adapted); how much as from space.
uniform vec4 u_globe;
// The land's right, up and back under the eye, as the planet has them; the sun there.
uniform mat3 u_frame;
uniform vec3 u_sunAt;
// How fast the gas and the dust thin out, where the air ends; how much its clouds show from above.
uniform vec4 u_airs;
// How fast the haze thins out; its ozone layer's middle and half width; how far forward its haze sends light.
uniform vec4 u_airs2;
uniform vec3 u_gasScatters;
uniform vec3 u_gasTakes;
uniform vec3 u_ozoneTakes;
uniform vec3 u_dustScatters;
uniform vec3 u_dustTakes;
uniform vec3 u_hazeScatters;
uniform vec3 u_hazeTakes;
uniform vec3 u_dustG;
uniform vec3 u_star;
uniform sampler2D u_through;
// The light scattered many times, per unit of scattering (Hillaire 2020: by the sun's height there and the height); whether its table is there.
uniform sampler2D u_manyTimes;
uniform float u_manyOn;
// Its other bodies, the brightest first (world.ts bodyLightsOf: its moons, its giant, its other suns): each one's way, as the planet has it; its light on
// the air, as a share of the star's; whether it is there (none: its a 0, and those after it), bright enough to count by day (2) or only at night (1).
uniform vec3 u_bodyAt[${BODIES_LIT}];
uniform vec4 u_bodyLight[${BODIES_LIT}];
// The air's own glow at night (airglow): its light per radius in the middle of its layer, of its own (not the star's); the layer's middle and half width.
uniform vec3 u_airglow;
// The night's own light on level ground (world.ts nightLightOf: the airglow's, the starlight's), as a share of the Sun's from the Earth.
uniform vec3 u_night;
uniform vec2 u_glowAt;
// How thick the gas, the dust, the haze and the ozone are so high up (radii; under the gate's ground, thicker).
vec4 densities(float high) {
  float h = max(high, -0.0006);
  return vec4(exp(-h / u_airs.x), exp(-h / u_airs.y), exp(-h / u_airs2.x), max(0.0, 1.0 - abs(h - u_airs2.y) / u_airs2.z));
}
vec3 takesAt(vec4 n) { return u_gasTakes * n.x + u_dustTakes * n.y + u_hazeTakes * n.z + u_ozoneTakes * n.w; }
// How much of the sun's light is left so high up, at that height of it (its sine): its table holds the air's optical depth and how much of its disc shows.
vec3 sunThrough(float high, float sun) {
  // (An airless world's top 0: every height its ground's.)
  vec2 at = vec2(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(u_airs.z, 1e-9), 0.0, 1.0)));
  vec4 t = textureLod(u_through, (at * vec2(${TABLE.sun - 1}.0, ${TABLE.high - 1}.0) + 0.5) / vec2(${TABLE.sun}.0, ${TABLE.high}.0), 0.0);
  return t.a * exp(-t.rgb);
}
// The light scattered many times there, per unit of scattering; without its table, a little, as it was.
vec3 manyTimes(float high, float sun) {
  if (u_manyOn < 0.5) return 0.0035 * smoothstep(-0.16, 0.25, sun) * vec3(0.7, 0.85, 1.0);
  vec2 at = vec2(0.5 + 0.5 * sun, clamp(high / u_airs.z, 0.0, 1.0));
  return textureLod(u_manyTimes, (at * ${MANY - 1}.0 + 0.5) / ${MANY}.0, 0.0).rgb;
}
float phaseR(float c) { return 0.0596831 * (1.0 + c * c); }
vec3 phaseCS(vec3 g, float c) {
  vec3 g2 = g * g;
  return 0.1193662 * (1.0 - g2) * (1.0 + c * c) / ((2.0 + g2) * pow(max(vec3(1e-4), 1.0 + g2 - 2.0 * g * c), vec3(1.5)));
}
// (1 - exp(-x)) / x, as x goes to nothing too.
vec3 within(vec3 x) { return mix(1.0 - 0.5 * x, (1.0 - exp(-x)) / max(x, vec3(1e-6)), step(vec3(1e-3), x)); }
// How long the way o + d t, from t0 to t1, is inside the ball of radius r round the planet's middle.
float inBall(vec3 o, vec3 d, float t0, float t1, float r) {
  float b = dot(o, d);
  float s = b * b - dot(o, o) + r * r;
  if (s <= 0.0) return 0.0;
  float q = sqrt(s);
  return max(0.0, min(t1, -b + q) - max(t0, -b - q));
}
// The air from o (its place, from the planet's middle) the way d, between t0 and t1 (radii): what it lets through, and the light it sends to the eye (the star's
// light scattered, the moon's, its own glow: linear). lean: its steps closer together towards t0 (over 1), towards t1 (under -1), or even (1).
void airLight(vec3 o, vec3 d, float t0, float t1, int steps, float lean, out vec3 through, out vec3 light) {
  float c = dot(d, u_sunAt);
  vec3 gasPhase = vec3(phaseR(c));
  vec3 dustPhase = phaseCS(u_dustG, c);
  vec3 hazePhase = phaseCS(vec3(u_airs2.w), c);
  // (Each other body's phases along this way, once: as many as are there.)
  vec3 gasPhaseM[${BODIES_LIT}];
  vec3 dustPhaseM[${BODIES_LIT}];
  vec3 hazePhaseM[${BODIES_LIT}];
  int moons = 0;
  for (int m = 0; m < ${BODIES_LIT}; m++) {
    if (u_bodyLight[m].a <= 0.0) break;
    float cm = dot(d, u_bodyAt[m]);
    gasPhaseM[m] = vec3(phaseR(cm));
    dustPhaseM[m] = phaseCS(u_dustG, cm);
    hazePhaseM[m] = phaseCS(vec3(u_airs2.w), cm);
    moons = m + 1;
  }
  vec3 thr = vec3(1.0);
  vec3 sum = vec3(0.0);
  float before = 0.0;
  float k = abs(lean);
  for (int i = 0; i < steps + u_zero; i++) {
    float u = (float(i) + 1.0) / float(steps);
    // (Never pow(0.0, k): Direct3D's may give NaN, which its min() turns white. The last step ends at t1 exactly.)
    float p = pow(max(lean >= 0.0 ? u : 1.0 - u, 1e-6), k);
    float to = i == steps - 1 ? 1.0 : lean >= 0.0 ? p : 1.0 - p;
    float dt = (to - before) * (t1 - t0);
    vec3 at = o + d * (t0 + 0.5 * (before + to) * (t1 - t0));
    before = to;
    float r = length(at);
    float high = r - 1.0;
    vec4 n = densities(high);
    vec3 sg = u_gasScatters * n.x;
    vec3 sd = u_dustScatters * n.y;
    vec3 sh = u_hazeScatters * n.z;
    vec3 scatter = sg + sd + sh;
    vec3 ext = takesAt(n);
    vec3 w = within(ext * dt) * dt;
    float h0 = max(high, 0.0);
    float sun = dot(at, u_sunAt) / r;
    vec3 S = sunThrough(h0, sun) * (sg * gasPhase + sd * dustPhase + sh * hazePhase) + manyTimes(h0, sun) * scatter;
    for (int m = 0; m < ${BODIES_LIT}; m++) {
      if (m >= moons) break;
      float mu = dot(at, u_bodyAt[m]) / r;
      S += u_bodyLight[m].rgb * (sunThrough(h0, mu) * (sg * gasPhaseM[m] + sd * dustPhaseM[m] + sh * hazePhaseM[m]) + manyTimes(h0, mu) * scatter);
    }
    sum += thr * S * w;
    thr *= exp(-ext * dt);
  }
  through = thr;
  // The air's own glow: a thin shell as bright as its layer is in all (its half width times the root of pi), as long as the way is in it, never sampled
  // (its steps made rings of it); seen through the air under it from below it, through none from above.
  float wide = 0.8862269 * u_glowAt.y;
  float inGlow = inBall(o, d, t0, t1, 1.0 + u_glowAt.x + wide) - inBall(o, d, t0, t1, 1.0 + u_glowAt.x - wide);
  light = u_star * sum + u_airglow * inGlow * (length(o) < 1.0 + u_glowAt.x ? thr : vec3(1.0));
}
// What the air lets through along the way, and its light as the eye sees it (exposed, through its curve): the far trees' dots' (forest.ts). Its colour
// as it is: greyed before, as if the eye were used to it, which no eye is (docs/real-sky-plan/05 phase 3).
void airAlong(vec3 o, vec3 d, float t0, float t1, int steps, out vec3 through, out vec3 shines) {
  vec3 light;
  // (From inside the air, closer steps near the eye, where it is thickest; from above it, near the far end, the ground.)
  airLight(o, d, t0, t1, steps, length(o) - 1.0 < u_airs.z ? 1.7 : -1.7, through, light);
  shines = asSeen(u_globe.z * light);
}
vec3 throughAir(vec3 c, vec3 through, vec3 shines) { return 1.0 - (1.0 - min(c * through, vec3(1.0))) * (1.0 - shines); }
// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
vec2 meets(vec3 up, vec3 d, float high) {
  float r = 1.0 + u_globe.y;
  float b = r * dot(up, d);
  float c = (u_globe.y - high) * (r + 1.0 + high);
  float s = b * b - c;
  if (s < 0.0) return vec2(1.0, -1.0);
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  float q = b > 0.0 ? -b - s : -b + s;
  return b > 0.0 ? vec2(q, c / q) : vec2(c / q, q);
}
`;
/** GLSL: its map's finer levels, and its map read with them (`mapAt`), for the far land's pixels and, from high up, its corners (terrainGlsl.ts TERRAIN_VS `lie`). */
const MAP_TILES_GLSL = `// Its finer levels round where one is (lod.ts): their tiles, then their water's (its layers ${SLOTS} on: one texture for both, glSky360.ts TILE_UNITS); which is where in each level (0: none; else its slot and one), how far each has faded in;
// where they are finest, as the map has it; each level's reach there (radii; 0: none) and how much of it shows from so high.
uniform highp sampler2DArray u_tiles;
uniform highp usampler2DArray u_where;
// (Four slots to a vector: an array of floats takes a vector each, of the few a shader is sure to have.)
uniform vec4 u_fade[${SLOTS / 4}];
uniform vec3 u_mapFocus;
uniform vec4 u_levelReach;
uniform vec4 u_levelSeen;
`;
const MAP_AT_GLSL = `// Its map the way d (globe.ts mapHere): read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight; its finer levels
// over it round where one is, each within its reach, as lod.ts Lod.at has them; its water there in w, read the same way.
vec4 mapAt(vec3 d, out vec4 w) {
  vec3 q = asideOf(u_toMap * d);
  vec4 m = textureLod(u_map, q, 0.0);
  w = textureLod(u_water, q, 0.0);
  float off = length(q - u_mapFocus);
  if (u_levelReach.x <= 0.0 || off >= ${f(NONE)} * u_levelReach.x) return m;
  // (Which face of the cube it is on, where on it: globeMap.ts wayFace.)
  vec3 a = abs(q);
  int face;
  vec2 st;
  if (a.x >= a.y && a.x >= a.z) {
    face = q.x > 0.0 ? 0 : 1;
    st = vec2(q.x > 0.0 ? -q.z : q.z, -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = q.y > 0.0 ? 2 : 3;
    st = vec2(q.x, q.y > 0.0 ? q.z : -q.z) / a.y;
  } else {
    face = q.z > 0.0 ? 4 : 5;
    st = vec2(q.z > 0.0 ? q.x : -q.x, -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  for (int l = 0; l < ${LEVELS}; l++) {
    float r = u_levelReach[l];
    float w_ = r > 0.0 ? (1.0 - smoothstep(${f(FULL)} * r, ${f(NONE)} * r, off)) * u_levelSeen[l] : 0.0;
    if (w_ <= 0.0) break;
    float size = ${f(FACE)} * exp2(2.0 * float(l + 1));
    // (To its face's very edge: a tile's cells one more all round are the next face's there, lod.ts Lod.at.)
    vec2 x = st * size - 0.5;
    ivec2 tile = clamp(ivec2(floor(x / ${f(TILE)})), ivec2(0), ivec2(int(size) / ${TILE} - 1));
    uint slot = texelFetch(u_where, ivec3(tile, l * 6 + face), 0).r;
    if (slot == 0u) continue;
    vec2 at = x - vec2(tile) * ${f(TILE)} + 1.0;
    vec3 st3 = vec3((at + 0.5) / ${f(TILE_SIDE)}, float(slot - 1u));
    int s_ = int(slot) - 1;
    float k = w_ * u_fade[s_ >> 2][s_ & 3];
    m = mix(m, textureLod(u_tiles, st3, 0.0), k);
    w = mix(w, textureLod(u_tiles, st3 + vec3(0.0, 0.0, ${f(SLOTS)}), 0.0), k);
  }
  return m;
}
`;
export const MAP_READ_GLSL = `uniform samplerCube u_map;
uniform samplerCube u_water;
${MAP_TILES_GLSL}${LAND_GLSL}
${MAP_AT_GLSL}`;
/**
 * An airless world's land lit as its dust is from so high up, in its radius, fully from DUST_TO (docs/real-sky-plan/11 phase 5, Option A): there the other
 * pages draw it as a ball by that law (glSky360.ts planetFace's and its moons'); on foot, its land's own light, as before.
 */
export const DUST_FROM = 0.05;
export const DUST_TO = 0.5;
export const GLOBE_GLSL = `${ZERO_GLSL}
${AIR_GLSL}
// An airless world's dust (glSky360.ts setGlobe): its phase law's two terms (heavens.ts lawOf), how much it lights the land so (0 on foot, or with air).
uniform vec3 u_dust;
// Its light so, as a share of a white matte ground's lit straight on: Lommel and Seeliger's (\`mu0\` the light's cosine on the ground, \`mu\` the eye's),
// darkened by its phase as its law has it over theirs (heavens.ts moonPhase over dustPhase: \`a\` the phase angle, radians), twice its ground's own
// (its geometric albedo an eighth of its single scattering's). As the other pages' ball of it lights it.
float dustLit(float mu0, float mu, float a) {
  a = clamp(a, 1e-3, 3.1405927);
  float deg_ = degrees(a);
  float dust_ = 1.0 - sin(0.5 * a) * tan(0.5 * a) * log(1.0 / tan(0.25 * a));
  return 2.0 * max(mu0, 0.0) / (max(mu0, 0.0) + max(mu, 1e-3)) * pow(10.0, -0.4 * (u_dust.x * deg_ + u_dust.y * deg_ * deg_ * deg_ * deg_)) / max(dust_, 1e-4);
}
// The light the whole sky sends down on level ground, by its height and the star's there (skyLight.ts, docs/real-sky-plan/05 phase 1): on the unit
// the 2D's day table had (glSky360.ts GLOBE_UNITS).
${SKY_LIGHT_GLSL}
// 1: the land's own colour alone, unlit and without its air (?show=albedo: what scripts/bench/landApproach.mjs reads).
uniform float u_albedo;
// How open the eye is: its exposure times how it has adapted (glSky360.ts, the sky's own); how much of the star's light an eclipse leaves.
uniform float u_eye;
uniform float u_sunShows;
${REFLECTS_GLSL}
// Its map (globeMap.ts): its height over its sea (m), its warmth (°C), its rain (m a year), how mountainous it is; the way from the gate's land to it.
uniform samplerCube u_map;
uniform mat3 u_toMap;
// Its water as it is drawn (globeMap.ts wet), the first level's and its tiles': the surface of its sea or lake there (m over the sea; far under any
// ground where there is none), how much of it a river covers, its salt.
uniform samplerCube u_water;
// Its climate (globeMap.ts GlobeMap.climate, climate.ts CLIMATE): its seasons' swing, its rain's season, its driest moment; the first level's only.
uniform samplerCube u_climate;
// Its season now (cover.ts turnedNow): what each of its changing plants (woods, taiga, tundra, savanna: in its north, then in its south) is now over what it is painted
// in; w: that half's season, 1 the middle of its summer, -1 of its winter.
uniform vec4 u_turned[${CHANGING.length * 2}];
// The chart's axes at its middle (globe.ts origin) and the eye's where it is (its right, its up, its back), as the planet has them, by columns.
uniform mat3 u_chart;
uniform mat3 u_eyeTurn;
${MAP_TILES_GLSL}${HERE_GLSL}
${LAND_GLSL}
${MAP_AT_GLSL}// How high over the gate's ground its land stands the way d, at the flat place p, m, over its relief as it was last read (reliefAt: the sum of the two is land.ts farHeight, less of it
// near its sea: relief.ts shored).
float overAt(vec3 d, vec2 p, vec4 m, float px) { return m.x + u_land.x + shored(m.x, midAt(d, px, m.x), whole_, mean_) - byShore_ * whole_; }
// Its sea's colour where its floor lies so far over it, m (coasts.ts seaAt: the same).
${SEA_GLSL.trim()}
// Its covers, as the land near one has them (cover.ts: their chain, their tones now).
${COVER_GLSL}
// The ground or the sea the way d as it is lit: n as the land lies there, in the chart's axes carried there; look: the way to the eye from there, as the eye has it (u_eyeTurn).
// (The sun and that way in the chart's axes too, as n: by the gate's carried there and the eye's own, they turned apart the further from the gate, and the sun in the sea was a
// star and a streak on the planet's other side: 2026-12-13. Nothing one sees lies opposite the chart's middle, where its axes have no way.)
// The light on the land the way d (as the planet has it), so high over the gate's ground (m): its star's, as the air leaves it on its way down there
// (sunThrough: by the air's composition, gone as the star's disc sets: no twilight of its own), and what the whole sky sends down there (skyLightAt: the
// twilight's light is the sky's), its brightest moon's the same way; the stronger's straight down its way (direct; from: as the land there has its
// axes, the chart's carried there), the rest from all of the sky (ambient); as a white matte ground gives it off, for the eye as it is open. Light.ts
// starLight's, at each place its own height and its own star's height: docs/real-sky-plan/05 phase 3. The terrain near lit by it too, pixel by pixel
// (glTrial.ts): one light near and far, nothing switched between two.
${MIST_GLSL}
// The sun's light on the land so high over its sea (radii), as much as the air leaves; on a world without water setting at the land's own horizon (air.ts
// sunOnLand: the same): its heights are over its lowest land, no sea.
vec3 sunOnLand(float up, float sun) {
  vec3 left = sunThrough(up, sun);
  return kit_.x > 0.5 ? left * clamp(sun / 0.0094 + 0.5, 0.0, 1.0) : left;
}
void starLitAt(vec3 d, float high, out vec3 direct, out vec3 ambient, out vec3 from) {
  float up = max(0.0, high - u_land.x) / R_;
  vec3 sun = carried(u_sunAt, d, u_chart[1]) * u_chart;
  vec3 star = u_star * (u_eye / 3.1415927);
  vec3 sunDirect = star * u_sunShows * sunOnLand(up, sun.y);
  ambient = star * u_sunShows * skyLightAt(up, sun.y);
  direct = sunDirect;
  from = sun;
  // (Its other bodies' (light.ts starLight): by day only the bright (a second sun, a lit giant), a moon's a hundred-thousandth of the sun's or less. Each
  // through the air its own way; the strongest down its way, one within 3 degrees of it with it (a close pair's: one shadow), the rest as they light level
  // ground.)
  for (int m = 0; m < ${BODIES_LIT}; m++) {
    if (u_bodyLight[m].a <= 0.0) break;
    if (u_bodyLight[m].a < 1.5 && sun.y >= 0.1) continue;
    vec3 body = carried(u_bodyAt[m], d, u_chart[1]) * u_chart;
    if (body.y <= -0.1) continue;
    vec3 bodyLight = star * u_bodyLight[m].rgb;
    vec3 bodyDirect = bodyLight * sunOnLand(up, body.y);
    ambient += bodyLight * skyLightAt(up, body.y);
    float now = dot(direct, vec3(0.2126, 0.7152, 0.0722));
    if (now > 0.0 && dot(body, from) > 0.9986295) direct += bodyDirect;
    else if (dot(bodyDirect, vec3(0.2126, 0.7152, 0.0722)) > now) {
      ambient += direct * max(0.0, from.y);
      direct = bodyDirect;
      from = body;
    } else ambient += bodyDirect * max(0.0, body.y);
  }
  // (Through the weather's fog and dust over it: its direct light dimmed, the shade given what they scatter on down; docs/real-sky-plan/05 phase 6.)
  mistVeil(high, direct, ambient, from.y);
  // (And the night's own light, the airglow's and the stars', as the sky's: docs/real-sky-plan/05 phase 5.)
  ambient += u_night * (u_eye / 3.1415927);
}
// All of the planet and its air the way d (as the planet has it), over what is behind it; px: how much of the way a pixel is.
vec3 globeOver(vec3 behind, vec3 d, float px) {
  vec3 up = u_frame[1];
  vec3 o = up * (1.0 + u_globe.y);
  vec2 air = meets(up, d, u_airs.z);
  if (air.x > air.y || air.y <= 0.0) return behind;
  air.x = max(air.x, 0.0);
  vec2 land = meets(up, d, globeUnder_);
  bool hits = land.x <= land.y && land.x > 0.0;
  vec3 through;
  vec3 light;
  bool inside = length(o) - 1.0 < u_airs.z;
  if (hits) airLight(o, d, air.x, land.x, 16, inside ? 1.7 : -1.7, through, light);
  else {
    // (Along the limb, closer steps on each side of where the way passes nearest the ground, where its air is thickest: no rings.)
    float mid = clamp(-dot(o, d), air.x, air.y);
    if (mid - air.x < 1e-7) airLight(o, d, air.x, air.y, 16, 1.7, through, light);
    else {
      vec3 far;
      vec3 more;
      airLight(o, d, air.x, mid, 12, -1.7, through, light);
      airLight(o, d, mid, air.y, 12, 1.7, far, more);
      light += through * more;
      through *= far;
    }
  }
  through = mix(vec3(dot(through, vec3(0.2126, 0.7152, 0.0722))), through, 0.25);
  return throughAir(behind, through, asSeen(u_globe.z * light));
}`;
/**
 * GLSL: the planet's ground far off, by the near land's own colours averaged over its pixels (`groundAt`, `litGround`: docs/DETAIL_PLAN.md phase 3, one painter
 * from the boots to space). The land's shader's alone (glTrial.ts), after what it paints with: GLOBE_GLSL, cover.ts FIRED_GLSL, grassSeen.ts, canopy.ts CANOPY_GLSL
 * and SHADE_GLSL, firePaint.ts.
 */
export const GROUND_FAR_GLSL = `
// How much of what is seen there is its woods' crowns, how thick they stand.
// How high its land stands there as the near land has it, m over the gate's ground (glTrial.ts): what its climate goes by. Its own relief's noise, made for its coasts,
// had drawn a net of snow over every high country from 1,000 km up (2026-12-16).
float landHigh_ = 0.0;
// How steeply its ground is looked down on there, its own slope's way up (the sine).
float grazes_ = 1.0;
float canopyFar_ = 0.0;
float woodsFar_ = 0.0;
// What it is made of the way d, at the flat place p, so high (m, over the gate's ground), on ground facing n, m its map there: its colour; a: how much of it is
// sea. Its biomes as the land near one has them (the biomes plan's phase 1: one rule on foot, at the gate, on the maps and from space): its covers by
// their chain (cover.ts), each in its own tones now, its woods standing as the near land's (turf.ts woodsAt); bare rock and snow up its mountains.
// (The 3D planet viewer's From space paints by these same rules, system/surface.ts: a change to one is a change to the other.)
vec4 groundAt(vec3 d, vec3 q, float high, vec3 n, float px, float home, vec4 m, vec4 w) {
  // Its sea and its lakes: wherever the ground lies under their surface (docs/TERRAIN_PLAN.md phase 5): the sea's (its surface 0, its level) as it is
  // drawn; a lake's, or none (its surface far under any ground), as its map has it, under the noise drawn over it. (Its shore as sharp as its land rises within a pixel there: hardly on
  // a plain or over a shelf, where the colours of its land showed kilometres out through the shallows, 2026-12-12.)
  float surface = w.x + u_land.x;
  float lakes = smoothstep(1.0, 3.0, abs(w.x));
  float sea = mix(1.0 - smoothstep(-1.0, 1.0, (high - surface) / (0.2 + px * mix(0.005, 0.05, min(1.0, 2.0 * m.w)))), 1.0 - smoothstep(-1.0, 1.0, (m.x - w.x) / (1.0 + 0.01 * px)), lakes);
  // Its warmth there over the year: its place's on the map, cooler as it stands higher than the map has it; its rain. The same climate everywhere, the
  // gate's country too, as its trees have it (globe.ts climateAt; docs/LAND_UP_CLOSE_PLAN.md phase 1, the owner's D4: no noise of its own over it).
  float warm = m.y - u_land.z * (landHigh_ - m.x - u_land.x);
  float rain = m.z;
  // Its climate there (climate.ts, its first level's): half its year's swing, what its rain's season adds to its dry edge, its driest moment. Its
  // summer's warmth (what trees, snow and sea ice go by), its coldest season's; its rain over Köppen's dry edge.
  vec4 k = textureLod(u_climate, u_toMap * d, 0.0);
  float summer = warm + k.x;
  float winter = warm - k.x;
  float wets = rain / max(0.02, 0.02 * warm + k.y);
  float country = 0.6 * mix(${look('country', 'q')}, 0.5, blurred(px, 26000.0)) + 0.4 * mix(${look('country2', 'q')}, 0.5, blurred(px, 7300.0));
  // Its covers there, by the chain the land near one goes by (cover.ts coverWeights; biomes.ts biomeAt names them by it): the field that breaks their
  // borders lost where a pixel is wider than a fifth of its largest size (3 km), their borders as wide as a pixel's worth of their margins, and once the
  // field is lost, as wide as it would have broken them (a band some 0.4 of their tolerance each way: what its ragged borders average to over a wide
  // pixel, never a line along the climate); each in its own tones now (cover.ts tonesNow, the near land's), its north's or its south's. (The near land
  // keeps its own shares in the same numbers: given back.)
${COVERS.map((_, i) => `  float was${i}_ = cw${i}_;`).join('\n')}
  float lost_ = smoothstep(600.0, 2000.0, px);
  float field = mix(choiceAt(q, px), 0.0, lost_);
  float growing = growingWarmth(warm, k.x);
  // (Its wet ground, by its lakes and on its quiet coasts: wetGround.ts, as the land near one has it.)
  float above_ = overSea(high - u_land.x, step(w.x, -0.5));
  wetLow_ = lakes > 0.5 && w.x > -1000.0 ? high - surface : ${f(NO_WATER_BY)};
  wetSoft_ = 0.1 + 0.01 * px;
  wetRun_ = 0.0;
  float up_ = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = 0.0;
  wetTide_ = abs(above_) < ${f(2 * TIDE.top)} && wetTan_ < ${f(TIDE.flat[1])} ? tideOf(mix(${look('country', 'q')}, 0.5, blurred(px, 26000.0)), wetLow_) : 0.0;
  coverWeights(summer, warm, winter, wets, growing, dryOf(rain, k.z), k.y, 0.0, field, mix(0.002 + 0.6 * px / 1500.0, ${f(FAR_SOFT)}, lost_), above_);
  // (What fire laid over them, as the near land has read it for this pixel: fire.ts.)
  if (FIRES_) fired(warm, wets, field, above_);
  // (Along its rivers in a dry land, its green ribbon, some 130 m either side: so much of a pixel or of its map's cell.)
  float green_ = (1.0 - kit_.y) * ${f(RIBBON_FAR.most)} * smoothstep(${RIBBON_FAR.river.map(f).join(', ')}, w.y) * (1.0 - smoothstep(0.8, 1.2, wets)) * smoothstep(${f(CHOICE.treeLine - CHOICE.warmth)}, ${f(CHOICE.treeLine + CHOICE.warmth)}, growing) * min(1.0, ${f(RIBBON_FAR.wide)} / max(px, 1.0)) * (1.0 - smoothstep(${MARSH.flat.map(f).join(', ')}, wetTan_));
  if (green_ > 0.0) {
${COVERS.map((_, i) => `    cw${i}_ *= 1.0 - green_;`).join('\n')}
    cw${COVERS.indexOf('green ribbon')}_ += green_;
  }
  float north = smoothstep(-0.05, 0.05, (u_toMap * d).y);
  vec3 grass = mix(tonesOf(${N_COVERS}, 0), tonesOf(0, 0), north);
  vec3 leaf = mix(tonesOf(${N_COVERS}, 1), tonesOf(0, 1), north);
  vec3 soil = mix(tonesOf(${N_COVERS}, 2), tonesOf(0, 2), north);
  // How much of it is wooded, its woods thinning towards their limit (land.ts woodedAt), its trees standing as the near land's do (turf.ts woodsAt); how
  // much of its open ground is bare soil (no grass: a desert's, the bare grounds', a tundra's patches as they average out).
  float grown_ = grownIn(growing, 0.0, wets, field);
  float trees_ = ${COVERS.map((c, i) => (WOODED[c] ? `${f(WOODED[c])} * cw${i}_` : '')).filter(Boolean).join(' + ')};
  float wooded = max(0.0, trees_ - crownsLess(wets, 0.5)) * crownsGrown(grown_);
  // (Standing as its covers' trees stand, under one roof or in groves (biomeKit.ts stand); where it lies is too small to see from here.)
  float stood_ = woodsBy(q, px, 0.03, standHere(0.0, 0.0, 0.0));
  float woods = crownsShown(stood_ * wooded, grazes_, 1e9);
  float bareSoil = ${COVERS.map((c, i) => (!GRASSY[c] && c !== 'ice' && c !== 'bare rock' ? `cw${i}_` : '')).filter(Boolean).join(' + ')};
  floor_ = floorShare(stood_ * wooded, bareSoil);
  float tundra_ = ${f(TUNDRA_SOIL)} * cw${COVERS.indexOf('tundra')}_;
  float dry = cw${COVERS.indexOf('desert')}_;
  // (Its meadows as the near land's on average (glTrial.ts basesAt: MEADOW_MEAN), under their grass as it is seen past its last tufts (grassSeen.ts); its
  // woods their own trees' crowns (canopy.ts), as they are painted where no tree is drawn; its rock the near land's, its bands' mean.)
  vec3 open = mix(grassed(grass * vec3(${MEADOW_MEAN.map(f).join(', ')}), crownUp_, summer, stood_ * trees_ * mix(${f(THIN.fewest)}, 1.0, grown_)), soil, bareSoil);
  open = among(among(open, soil, tundra_), u_floor, floor_);
  // (Its crowns' colour, and their light in litGround, the near land's own for this pixel, worked out already (glTrial.ts farLand): a second copy of either had made the land's
  // programs 80 % longer to compile. Where the near land has no wood, its canopy's leaves.)
  vec3 c = among(open, crownedBy_ > 0.0 ? crown_ : leaf, woods);
  vec3 stone = u_rock * ${f(STONE_MEAN)};
  // Its bare rock and its ice as covers, as near one (glTrial.ts farLand); what fire laid.
  c = mix(c, stone, cw1_);
  c = mix(c, u_snow, cw0_);
  vec3 burnt = FIRES_ ? fireLaid() : vec3(0.0);
  canopyFar_ = woods * (1.0 - cw1_) * (1.0 - cw0_);
  woodsFar_ = wooded;
${COVERS.map((_, i) => `  cw${i}_ = was${i}_;`).join('\n')}
  float rough = 260.0 * (mix(${look('rough', 'q')}, 0.5, lost(px, 900.0)) - 0.5) + 120.0 * (mix(${look('rough2', 'q')}, 0.5, lost(px, 230.0)) - 0.5);
  // (Its lines as wide as its land rises within a pixel, by its slope there and by how mountainous it is, what is too fine to see of it; and as ragged as its noise had
  // them, once that is lost. Half a pixel's width whatever its land, snow lay thin over every bare height from space; by its slope alone, its lines were a map's.)
  float soft = 14.0 + length(vec2(0.5 * px * max(min(wetTan_, 1.0), 0.03 + 0.12 * m.w), 90.0 * lost(px, 900.0)));
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line: by its warmth there (the gate's country by its own).
  float steep = smoothstep(-0.02, 0.02, steepOver(n.y, landHigh_));
  float bare = max(smoothstep(-1.0, 1.0, (${f(BARE_UNDER)} - summer + 0.006 * rough) / (0.1 + 0.004 * soft)) * (1.0 - kit_.x), steep);
  c = mix(c, stone, bare);
  float ice = smoothstep(-1.0, 1.0, (-1.0 - summer - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough) / (0.1 + 0.004 * soft));
  // (Without water, its caps alone: where even its summer stays colder than its coldest land's, kit.ts.)
  ice = mix(ice, smoothstep(-1.0, 1.0, (kit_.z - summer) / ${f(CHOICE.warmth)}), kit_.x);
  c = mix(c, u_snow, ice);
  if (FIRES_) c = fireFar(c, burnt);
  // (Its plants are in the season it is now already, as near one: their covers' tones are.)
  float lushWoods = woods * (1.0 - bare) * (1.0 - ice);
  // And its snow, where its warmth now is under freezing: ragged, less of it on its steep ground, less of it seen on its woods.
  float now = warm + k.x * mix(u_turned[1].w, u_turned[0].w, north);
  float edge = ${f(SNOW.soft)} + 0.004 * soft;
  // (Without water, a Mars's frost alone, where it is as cold now as its caps are all summer: its year, kit.ts.)
  float lies = smoothstep(-1.0, 1.0, (mix(${f(SNOW.at)}, kit_.z, kit_.x) - now - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough) / edge);
  c = mix(clamp(c, 0.0, 1.0), u_snow * ${f(SNOW.white)}, lies * (1.0 - ${f(Number((1 - SNOW.canopy).toFixed(4)))} * min(1.0, lushWoods)));
  // Bare gravel: a braided river's bed, a dry fan (docs/TERRAIN_PLAN.md phase 7).
  float gravel = clamp(w.w, 0.0, 1.0);
  c = mix(c, mix(vec3(0.6, 0.57, 0.5), soil, 0.35), gravel);
  // A salt lake's white shores and its flats, where the water has gone.
  float salt = clamp(w.z, 0.0, 1.0);
  c = mix(c, vec3(0.88, 0.86, 0.8), 0.85 * salt * smoothstep(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix(c, vec3(0.72, 0.64, 0.44), 0.5 * clamp(-w.z, 0.0, 1.0) * (1.0 - 0.6 * woods * (1.0 - dry)) * (1.0 - ice));
  // The sea and the lakes: by how deep they are (seaAt), a salt lake's paler and greener; frozen where it is cold all year.
  float under = mix(high - surface, m.x - w.x, lakes);
  vec3 water = seaAt(under);
  water = mix(water, vec3(0.2, 0.46, 0.48), 0.7 * salt);
  // Its rivers, as wide as they are: over a pixel wider than them, so much of it. Its ice where its water's summer stays under freezing (the map's
  // warmth over water is its surface's: never colder for its depth), its shallows a little sooner.
  float river = clamp(w.y, 0.0, 1.0) * (1.0 - sea);
  float sooner = 1.5 * smoothstep(-300.0, 0.0, under) - 3.0 * (country - 0.5);
  float floes = smoothstep(2.0, -1.0, summer - sooner);
  // (And its winter's, where it is cold enough now: the sea's salt water later than a lake's.)
  floes = max(floes, ${f(SNOW.white)} * smoothstep(-1.0, 1.0, (${f(SNOW.at)} - now + sooner - ${f(SNOW.sea)} * (1.0 - lakes)) / edge));
  vec3 still = mix(water, u_snow, floes);
  c = mix(c, mix(vec3(0.06, 0.16, 0.24), u_snow, floes), river);
  canopyFar_ *= (1.0 - bare) * (1.0 - ice) * (1.0 - min(1.0, burnt.x + burnt.y + burnt.z)) * (1.0 - gravel) * (1.0 - salt) * (1.0 - river) * (1.0 - sea)
    * (1.0 - lies * (1.0 - ${f(Number((1 - SNOW.canopy).toFixed(4)))} * min(1.0, lushWoods)));
  return vec4(mix(c, still, sea), (sea + river) * (1.0 - floes));
}
// The ground or the sea the way d as it is lit (starLitAt), as the eye has it before its curve (asSeen): what it reflects times its light; open_: how much
// of the light reaches it (the land's own shadow, where it is worked out: 1 from the sky's shader).
vec3 litGround(vec3 d, vec3 q, float high, vec3 n, float px, float home, vec4 m, vec4 w, vec3 look, float open_) {
  look = carried(u_eyeTurn * look, d, u_chart[1]) * u_chart;
  // (Its grass and its crowns by how steeply one looks down on them there.)
  crownUp_ = clamp(look.y, 0.0, 1.0);
  grazes_ = clamp(dot(n, look), 0.0, 1.0);
  vec4 g = groundAt(d, q, high, n, px, home, m, w);
  if (u_albedo > 0.5) return g.rgb;
  n = normalize(mix(n, vec3(0.0, 1.0, 0.0), g.a));
  vec3 direct, ambient, from;
  starLitAt(d, high, direct, ambient, from);
  // (In the near land's bands (glTrial.ts, docs/land-up-close-plan/10 R2): as much of the light as it faces, level ground lit as it faces it; the sunlit
  // ground round it lighting what is turned to it, by its own colour. No clouds' shade: none in Play in 3D for now, the owner's request, 2026-12-11.)
  float facing = dot(n, from);
  float lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5)) * 0.75;
  // (An airless world from high up as its dust is, as the other pages' ball of it: docs/real-sky-plan/11 phase 5.)
  if (u_dust.z > 0.0) lit = mix(lit, dustLit(facing, dot(n, look), acos(clamp(dot(look, from), -1.0, 1.0))), u_dust.z);
  vec3 light = ambient + direct * lit * open_ * (1.0 - shadeOnFloor(woodsFar_, facing)) + direct * g.rgb * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  // (Its woods their trees' light, as the near land's: glTrial.ts.)
  if (canopyFar_ > 0.0 && canopy_ > 0.0 && u_dust.z <= 0.0) light = mix(light, crownLit_, canopyFar_);
  vec3 c = reflects(g.rgb) * light;
  // The star in the sea: its light off the water as off a mirror a little rough (Blinn's, as much light as comes in; Schlick's share of it reflected,
  // 2 % straight down, all of it grazing).
  vec3 sun = carried(u_sunAt, d, u_chart[1]) * u_chart;
  if (g.a > 0.0 && sun.y > 0.0) {
    vec3 half_ = normalize(look + sun);
    float shine = max(0.0, half_.y);
    float reflected = 0.02 + 0.98 * pow(1.0 - max(dot(look, half_), 0.0), 5.0);
    float up = max(0.0, high - u_land.x) / R_;
    vec3 starLit = u_star * u_sunShows * (u_eye / 3.1415927) * sunThrough(up, sun.y);
    c += g.a * reflected * starLit * sun.y * (6.1 * pow(max(shine, 1e-4), 90.0) + 56.8 * pow(max(shine, 1e-4), 900.0));
  }
  return c;
}`;
