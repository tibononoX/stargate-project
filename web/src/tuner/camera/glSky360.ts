// The whole sky round the rising camera (CameraTrial.tsx): the hour's colours by height, the glow on the sun's side, the sun, the moons lit by it,
// the stars, and the game's own clouds (lib/glDecks.ts) drawn twice, ahead and behind, each half of the sky into a picture. Rough: a trial.
import { LAG } from '@stargate/shared';
import type { SkyLook } from '../../lib/atmosphere.ts';
import type { Rect, Surface } from '../../lib/glSurface.ts';
import { TABLE, sunLeft, MIST_GLSL, mistAtEye } from './air.ts';
import { AIR_FAR_FROM, AIR_FAR_FS, AIR_FAR_ROWS, AIR_FAR_TABLE, airReach } from './airTable.ts';
import { season, tonesNow, turnedNow } from './cover.ts';
import { AIR_GLSL, BODIES_LIT, DITHER_GLSL, DUST_FROM, DUST_TO, GLOBE_GLSL, MANY, TONE_GLSL } from './globeGlsl.ts';
import { BRIGHTEST, FAINTEST, MILKY as MILKY_MAP, MILKY_LOG, STAR_CELLS } from './galaxyStars.ts';
import { SMUDGE, type GalaxySeen } from './galaxies.ts';
import { DRY, LEVELS, NEAR, TILE, TILE_SIDE, WET, levelSize } from './globeMap.ts';
import { SLOTS, type LodTile } from './lod.ts';
import { bedPacked } from './valleys.ts';
import { HERE, RADIUS, frameAt, origin, outOf, planetMade, type Planet, type V3 as Way } from './globe.ts';
import { manyTable, massTable, SKY_LIGHT, SKY_LIGHT_FS, skyLightAt, skyLightHigh, skyLightSun } from './skyLight.ts';
import { ENV, SEED } from './planet.ts';
import { WORLD_GLSL } from './worldGlsl.ts';
import { TURF_GLSL } from './turf.ts';
import type { GlobeNow } from './world.ts';
import { GAS_TAKES, HAZE_TAKES, type GiantFace, type PhaseLaw } from './heavens.ts';
import { AURORA_UNIT } from './glAurora.ts';
import { GROUND_SIDE, NEIGHBOUR_SIDE, type Ground } from './maps/ground.ts';
import type { Turn } from './neighbours.ts';
import { PLANET_AIR_GLSL, type PlanetAir } from './planetAir.ts';
import { FAR_FROM, HOME_DISC } from './space.ts';
import { SMALLEST } from '../system/surfaceTexture.ts';

type V3 = readonly [number, number, number];
/**
 * What the sky shows: its look, the clouds, where the sun and the moons are (right, up, ahead: heavens.ts, where they really are), the moons' sizes (the
 * Sun's from Earth = 1), tints and how much of the sun reaches them (their world's shadow), the sun's radius (radians), the stars' way among the bodies
 * (from the gate's land's ways to the system's, by columns).
 */
export type SkyNow = { look: SkyLook; picked: number; sun: V3; /** Where its glare in the eye comes from: the middle of what is seen of its disc past a moon or the giant (heavens.ts seenMiddle); its own middle if unset. */ glare?: V3; moons: { at: V3; size: number; tint: number; lit: number; /** What it reflects, its colour aside (heavens.ts albedoOf); how it darkens from full (lawOf); the planet's light on it, a share of the star's (planetshine). */ albedo: number; law: PhaseLaw; shine: V3 }[]; stars: number[]; sunRadius: number; /** A moon in its world's shadow: the light its air bends in there (none without air). */ umbra: V3; /** How much of the sun a moon (or the giant, or a nearer sun) hides, 0 to 1. */ eclipsed: number; /** The giant the world goes round, if any. */ giant?: SkyGiant | null; /** Its other suns. */ suns?: SkySun[]; /** Its system's other planets. */ planets?: SkyPlanet[]; /** The sun's light at the eye beside the planet's (out in space: space.ts sunFrom); 1 near the planet. */ sunLight?: number };
/**
 * The giant the world goes round as the sky has it from the eye (world.ts clockFrom): its way, its radius over its distance, its axis, where its prime
 * meridian faces; where the planet's middle is from the eye, and its radius, in the giant's distance (its shadow on the giant); its face (heavens.ts).
 */
export type SkyGiant = { at: V3; wide: number; axis: V3; meridian: V3; home: readonly number[]; face: GiantFace };
/** An other sun as the sky has it: its way, its radius (radians), its light by colour as a share of the sun's (unhidden), whether it is behind the sun. */
export type SkySun = { at: V3; radius: number; light: V3; behind: boolean };
/**
 * One of its system's other planets as the sky has it (docs/real-sky-plan/08 phase 1; world.ts planetsOf): its way and the way to its sun from it, in the
 * gate's land's frame (x right, y up, z back: the stars' and the moons' faces' frame, the same from anywhere on the planet, so far off it is); its radius
 * (radians); its light at the eye by colour, as a share of the star's at the planet (neighbours.ts neighbourLight: as bright as its world and its phase
 * make it); whether it is nearer than its sun (crossing it, it hides it). How its light lies over its disc and round it (phase 3, planetAir.ts): its air
 * (none airless), whether it is a plain Lambert ball (a giant), what its ground reflects on the mean, its whole by its phase (`spread`: planetAir.ts spreadOf),
 * how far out its air is drawn (`reach`, its radii). The planet's own light on it, a share of the star's by colour (`shine`: planetshine, phase 5). Its
 * ground on its disc, once baked (phase 2; maps/ground.ts): its place among the sky's grounds, what takes a way of the gate's land onto its map now
 * (neighbours.ts groundTurn). Which of the system's planets it is, its ground to ask for once it shows (world.ts askShownGrounds: -1 the gate's world's own, from
 * far out; null none: a giant, the Earth's planets, a moon); its finer ground once it is near and big (`near`: docs/real-sky-plan/10 phase 7).
 */
/** (`moon`: a moon's id on the system map, its ground its own world's; `ownMoon`: one of the page's own world's, which of the sky's: docs/real-sky-plan/11.) */
export type SkyPlanet = { index: number | null; moon?: string; ownMoon?: number; near?: SkyGround | null; close?: SkyClose | null; at: V3; wide: number; sun: V3; light: V3; before: boolean; air: PlanetAir | null; lambert: boolean; mean: V3; spread: V3; reach: number; shine: V3; ground?: SkyGround | null };
export type SkyGround = { slot: number; of: Ground; turn: Turn };
/**
 * The planet whose pull holds the eye, close (docs/real-sky-plan/10 phase 7): its highest land over its sea, its radii (its relief in its finer ground's alpha:
 * maps/groundWorker.ts; 0 none); the sun's radius from it, radians; its moons, each where it is from its middle and its radius, its radii, and its light
 * on it, a share of the star's, by colour, as much as it is lit; its air's own glow at night (world.ts glowOf: its light a radius of its layer's middle, a
 * share of the Sun's light from Earth a steradian; its layer's middle and half width, its radii).
 */
export type SkyClose = { relief: number; sun: number; moons: { at: V3; radius: number; light: V3 }[]; glow: V3; glowAt: readonly [number, number] };
/** So many bands, ringlets and other suns the sky draws at most: shared giant.ts rolls up to 11 bands and 9 ringlets; a triple has two other suns. */
export const GIANT_BANDS = 12;
export const RINGLETS = 10;
export const SUNS = 2;

export const MOONS = 4;
/**
 * So many planets have a ground in the sky: as many as a system has other than the gate's world (shared system.ts planetsOf: four inside its orbit, six
 * outside), and the gate's world itself from far out (docs/real-sky-plan/10 phase 6), its ground in the last place (`HOME_SLOT`). And so many moons drawn
 * as they are (phase 7: the planet whose pull holds the eye's; docs/real-sky-plan/11 phase 1: the page's own world's too, from space), each its own ground
 * in a place after the planets' (`MOON_SLOT`): so many bodies the sky draws at most.
 */
export const PLANET_SLOTS = 11;
export const NEAR_MOONS = 6;
export const HOME_SLOT = PLANET_SLOTS - 1;
export const MOON_SLOT = PLANET_SLOTS;
export const GROUND_SLOTS = PLANET_SLOTS + NEAR_MOONS;
export const PLANETS = GROUND_SLOTS;
/** Where their grounds are (one picture of six layers each, a cube's faces, in their places: SkyGround `slot`); their airs (`AIR_TEXELS` a planet, a row each). */
const PLANET_GROUND_UNIT = 30;
const PLANET_AIR_UNIT = 31;
/** The near one's finer ground (phase 7): one picture of six layers, as fine as the gate's world's. */
const PLANET_NEAR_UNIT = 25;
const AIR_TEXELS = 6;
/** Their grounds' levels, from NEIGHBOUR_SIDE down to the smallest a ground is made (surfaceTexture.ts mipsOf). */
const GROUND_LEVELS = Math.log2(NEIGHBOUR_SIDE / SMALLEST) + 1;
const NEAR_LEVELS = Math.log2(GROUND_SIDE / SMALLEST) + 1;
/** The Sun's radius from Earth, radians: what the sky's bodies' sizes are counted in (shared MoonView `size`). */
const SUN_SIZE = 0.00465;

/** A texture a renderer draws into, in this context. */
export class Picture implements Surface {
  readonly gl: WebGL2RenderingContext;
  readonly canvas = null;
  readonly tex: WebGLTexture;
  readonly fbo: WebGLFramebuffer;
  width = 0;
  height = 0;
  box: Rect = { x: 0, y: 0, w: 1, h: 1 };

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.tex = gl.createTexture()!;
    this.fbo = gl.createFramebuffer()!;
  }
  place(width: number, height: number, box: Rect) {
    const gl = this.gl;
    this.box = box;
    if (width === this.width && height === this.height) return;
    [this.width, this.height] = [width, height];
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.tex, 0);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
  }
  bind() {
    this.gl.bindFramebuffer(this.gl.FRAMEBUFFER, this.fbo);
    this.gl.viewport(0, 0, this.width, this.height);
  }
}

/**
 * The sky seen from the eye as a picture (`Sky360.see`, each beat: its air worked out from there, docs/REAL_SKY_PLAN.md phases 3 and 4): all the way round (its
 * columns) by how high (its rows, finer near the horizon), px; its texture unit; the table of the light scattered many times (once a world), its unit.
 */
export const SKY_VIEW = { wide: 256, high: 128 } as const;
const SKY_VIEW_UNIT = 20;
/** The galaxy's stars' cells (starsAt). */
const STAR_UNIT = 23;
/** The sky's depth, behind all else drawn (glTrial.ts LAND_DEEPEST: the land never as deep). */
export const SKY_DEPTH = 0.99999;
/** So many galaxies at most in the sky (galaxiesAt): the brightest. */
const GALAXY_MOST = 8;
const MANY_UNIT = 21;
/** The air between the eye and the land from high up (airTable.ts): bound as each program that reads it is given it, others bind theirs there. */
const FAR_AIR_UNIT = 29;
/** Its stars: cells along each side of the cube round the sky, and the share of them that hold a star (some 17,800 to the 7.5th magnitude). */
export { STAR_CELLS };
const STAR_SHARE = 17_800 / (6 * STAR_CELLS * STAR_CELLS);
/** How much darker the sun's disc is to its rim, by colour (Hestroffer and Magnan 1998); the Milky Way's axis among the stars. */
const LIMB = 'vec3(0.397, 0.503, 0.652)';
const MILKY = 'normalize(vec3(0.32, 0.86, 0.4))';
/**
 * GLSL: the sky's colour along a way (right, up, ahead, as the land lies under the eye), without its bodies and clouds, as the eye takes it: what the far land fades
 * into, too. Its picture holds the sky's light as it is (u_skyHdr.x 1: exposed for a day's eye, u_skyHdr.y its adaptation since) or as the eye takes it already (0, a
 * card that draws in no floats). The sun's glare in the eye (CIE's disability glare, Vos 2003, for a camera: less than an eye's), its light in the eye through the
 * air, exposed, as much of it as is seen (u_glare.a), round the middle of what is seen of it (u_glareWay: a moon or the giant before it, its edge alone showing,
 * not round its hidden middle).
 */
export const SKY_GLSL = `
${TONE_GLSL}
uniform sampler2D u_skyView;
uniform vec2 u_skyHdr;
uniform vec3 u_sunway;
uniform vec4 u_glare;
uniform vec3 u_glareWay;
// Its other suns (a close pair's second, a far companion): each one's way and radius; their count; each one's glare as the sun's is.
uniform vec4 u_suns[${SUNS}];
uniform int u_sunCount;
uniform vec4 u_sunsGlare[${SUNS}];
vec3 glareAt(vec3 d) {
  float off = max(0.3, degrees(acos(clamp(dot(d, u_glareWay), -1.0, 1.0))));
  vec3 g = u_glare.rgb * u_glare.a * (10.0 / (off * off * off) + 0.6 / (off * off));
  // (Its other suns' too, each as bright as it is.)
  for (int i = 0; i < ${SUNS}; i++) {
    if (i >= u_sunCount) break;
    float o = max(0.3, degrees(acos(clamp(dot(d, u_suns[i].xyz), -1.0, 1.0))));
    g += u_sunsGlare[i].rgb * (10.0 / (o * o * o) + 0.6 / (o * o));
  }
  return g;
}
vec2 skyAt(vec3 d) {
  float e = asin(clamp(d.y, -1.0, 1.0)) / 1.5707963;
  return vec2(atan(d.x, d.z) / 6.2831853 + 0.5, 0.5 + 0.5 * sign(e) * sqrt(abs(e)));
}
vec3 skyAlong(vec3 d) {
  vec3 c = textureLod(u_skyView, skyAt(d), 0.0).rgb;
  return u_skyHdr.x > 0.5 ? asSeen(u_skyHdr.y * c) : c;
}`;
/**
 * Its picture's program: each pixel's way (right, up, ahead), its air along it from the eye (globeGlsl.ts airLight), its light exposed for a day's eye (u_view.x),
 * as it is (u_view.y 0) or as the eye takes it (1: no floats to draw in).
 */
const VIEW_FS = `#version 300 es
precision highp float;
precision highp int;
out vec4 o;
uniform vec2 u_view;
${WORLD_GLSL}
${AIR_GLSL}
void main() {
  vec2 at = gl_FragCoord.xy / vec2(${SKY_VIEW.wide}.0, ${SKY_VIEW.high}.0);
  float a = (at.x - 0.5) * 6.2831853;
  float s = 2.0 * at.y - 1.0;
  float e = sign(s) * s * s * 1.5707963;
  vec3 d = vec3(sin(a) * cos(e), sin(e), cos(a) * cos(e));
  vec3 way = u_frame * vec3(d.x, d.y, -d.z);
  vec3 up = u_frame[1];
  vec2 air = meets(up, way, u_airs.z);
  vec3 through = vec3(1.0);
  vec3 light = vec3(0.0);
  if (air.x <= air.y && air.y > 0.0) {
    // (Down to the ground under it, a little under the gate's: the far land covers what is beyond.)
    vec2 land = meets(up, way, globeUnder_);
    bool hits = land.x <= land.y && land.x > 0.0;
    airLight(up * (1.0 + u_globe.y), way, max(air.x, 0.0), hits ? land.x : air.y, 40, 1.7, through, light);
  }
  light *= u_view.x;
  o = vec4(u_view.y > 0.5 ? asSeen(light) : light, 1.0);
}`;
/**
 * The light scattered many times (Hillaire 2020, his table: docs/REAL_SKY_PLAN.md phase 4), once a world: for each height (its rows, the ground to the top) and the
 * sun's height there (its columns, its sine from -1 to 1), the light that comes in from all round, scattered once more, per unit of scattering, as the sum of all its
 * orders (the second's, over one less what the air sends back each time). Its 64 ways round, 20 steps each, the ground below them lit too (an albedo of 0.25).
 */
const MANY_FS = `#version 300 es
precision highp float;
precision highp int;
out vec4 o;
${AIR_GLSL}
void main() {
  vec2 at = (gl_FragCoord.xy - 0.5) / ${MANY - 1}.0;
  float mu = 2.0 * at.x - 1.0;
  float high = max(1e-7, at.y * u_airs.z);
  vec3 sun = vec3(sqrt(max(0.0, 1.0 - mu * mu)), mu, 0.0);
  vec3 from = vec3(0.0, 1.0 + high, 0.0);
  vec3 second = vec3(0.0);
  vec3 back = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    for (int j = 0; j < 8; j++) {
      float th = 6.2831853 * (float(i) + 0.5) / 8.0;
      float ph = acos(1.0 - 2.0 * (float(j) + 0.5) / 8.0);
      vec3 d = vec3(sin(ph) * cos(th), cos(ph), sin(ph) * sin(th));
      float b = dot(from, d);
      float r2 = dot(from, from);
      float sg = b * b - r2 + 1.0;
      bool ground = sg >= 0.0 && b < 0.0;
      float st = b * b - r2 + (1.0 + u_airs.z) * (1.0 + u_airs.z);
      // (Both roots kept real: Direct3D may work out the side it does not take, and a NaN there would spread.)
      float end = max(0.0, ground ? -b - sqrt(max(sg, 0.0)) : -b + sqrt(max(st, 0.0)));
      float dt = end / 20.0;
      vec3 thr = vec3(1.0);
      vec3 light = vec3(0.0);
      vec3 sends = vec3(0.0);
      for (int k = 0; k < 20; k++) {
        vec3 p = from + d * (float(k) + 0.5) * dt;
        float r = length(p);
        float h = max(0.0, r - 1.0);
        vec4 n = densities(h);
        vec3 scatter = u_gasScatters * n.x + u_dustScatters * n.y + u_hazeScatters * n.z;
        vec3 ext = takesAt(n);
        vec3 w = within(ext * dt) * dt;
        light += thr * sunThrough(h, dot(p, sun) / r) * scatter * 0.0795775 * w;
        sends += thr * scatter * w;
        thr *= exp(-ext * dt);
      }
      if (ground) {
        vec3 g = normalize(from + d * end);
        float lit = dot(g, sun);
        light += thr * sunThrough(0.0, lit) * max(0.0, lit) * 0.25 / 3.1415927;
      }
      second += light / 64.0;
      back += sends / 64.0;
    }
  }
  o = vec4(second / (1.0 - min(back, vec3(0.95))), 1.0);
}`;

/** Where the eye is over the planet: the way there from its middle, how high over the gate's ground (m) and over the ground under it; how much of the planet's own drawing shows (globe.ts `spaceAt`). */
/** (`near`: the nearest drawn there, m, when something is near the eye high up: the jumper flown, docs/jumper-plan/12 phase 1.) */
export type Aloft = { up: Way; y: number; high: number; space: number; globe: GlobeNow; near?: number };
/** The texture units of its air's table and its day's, and of the planet's map. */
const GLOBE_UNITS = [7, 8, 9] as const;
/**
 * The map's finer levels' tiles, their water's after them (globeMap.ts `wet`: a tile's in the layer SLOTS on from its land's, one texture for
 * both so that the land's program has a unit free for its ground's textures, docs/land-up-close-plan/10 phase 2), and which is where (lod.ts).
 */
const TILE_UNITS = [10, 11] as const;
/** Its water as it is drawn (globeMap.ts `wet`): the first level's (its tiles' are with their land's, TILE_UNITS). */
const WATER_UNITS = [12] as const;
/** Its climate (globeMap.ts `GlobeMap.climate`): the first level's only. */
const CLIMATE_UNIT = 14;
/** A tile that came without its water: dry. */
const NO_WATER = Float32Array.from({ length: TILE_SIDE * TILE_SIDE * WET }, (_, k) => (k % WET === 0 ? DRY : 0));
/** And with no river by it (globeMap.ts NEAR). */
const NO_RIVERS = Float32Array.from({ length: TILE_SIDE * TILE_SIDE * WET }, (_, k) => (k % WET === 0 ? 1e6 : k % WET === 2 ? bedPacked(0, 1) : 0));
/** How many of its layers a tile takes: its land, its water, its rivers for the land near one. (640 in all: every card Chromium runs on has 2,048, Direct3D 11's and desktop OpenGL's.) */
const TILE_LAYERS = 1 + (WET + NEAR) / WET;
/** The widest of the levels' tile grids, a face's side: the finest's. */
const WHERE_SIDE = levelSize(LEVELS) / TILE;
/** The eye's meter: the level of the sky's picture it reads (4 by 2 px), and its size. */
const METER_LEVEL = 6;
const METER_SIDE = [SKY_VIEW.wide >> METER_LEVEL, SKY_VIEW.high >> METER_LEVEL] as const;
/**
 * How the eye adapts to the dusk and the night: from the sky as bright as a low sun's (its picture's mean over the horizon, exposed for the day), as a power of how
 * much darker it is (not all the way: a moonlit night is dark blue, a night without a moon darker still), at most so much; from space, over a bright planet, down
 * to so little (its clouds white, its seas dark under their blue air, as photographs of the Earth have them).
 */
/**
 * How the eye sets itself from what it meters (eyeFor): the view's mean taken to mid-grey (`from`: what the eye's curve makes 18 % of the light, the screen
 * 0.46: a camera's meter's aim), as a power of how much brighter or darker it is (`power`: not all the way, a bright day stays bright, a moonlit night
 * dark blue, a night without a moon darker still), between so little (`least`: a sunlit snowfield) and so much (`most`). docs/real-sky-plan/05 phase 2.
 */
export const ADAPT = { from: 0.2, power: 0.9, most: 1e7, least: 0.005 } as const;
/** The light, cd/m², above which the cones keep what is seen as bright as by day (Weber's law: their threshold as the light; Ferwerda et al. 1996). */
export const WEBER = 10 ** 1.9;
/**
 * The faintest difference of light the eye sees, cd/m², adapted to `la` cd/m²: its cones' or its rods', whichever see less (Ferwerda, Pattanaik, Shirley and
 * Greenberg 1996, after Blackwell's and Hecht's measurements). Above WEBER as the light (Weber's law: all seen as by day); lower, the cones and then the
 * rods keep up less and less (de Vries and Rose's), till under 1e-4 cd/m², a starlit night's, it gains no more: the most a dark eye sees.
 */
export function seesFrom(la: number): number {
  const l = Math.log10(Math.max(la, 1e-12));
  const cones = l <= -2.6 ? -0.72 : l >= 1.9 ? l - 1.255 : (0.249 * l + 0.65) ** 2.7 - 0.72;
  const rods = l <= -3.94 ? -2.86 : l >= -1.44 ? l - 0.395 : (0.405 * l + 1.6) ** 2.18 - 2.86;
  return 10 ** Math.min(cones, rods);
}
/** How much of the view is land on foot, the horizon through its middle: metered with the sky (docs/real-sky-plan/05 phase 2). */
export const LAND_IN_VIEW = 0.5;
/** How much of the sun the eye takes in, up in its sky: some of it is always in view, or near it. */
const SUN_IN_VIEW = 0.01;
/** How bright the sun's light makes what is as bright as it (its light a steradian), cd/m²: the Sun's at the Earth, some 127,000 lux. */
export const SUN_CD = 127_000;
/**
 * How far the eye opens (1: as by day), from what its meter reads (`cd`: the cd/m² of a 1 of it), all exposed for a day's eye (docs/REAL_SKY_PLAN.md phase 4): the sky over the horizon and,
 * on foot, the land round it in the light (`land`: LAND_IN_VIEW of the view; docs/real-sky-plan/05 phase 2, the land lit by its star as the sky is); from
 * high up the planet under it, its air (`below`) and its land and clouds in the sun (`ground`), more of the view the higher it is; the sun's own light reaching
 * it (`sun`); the eye `high` up, m. It closes as far over a bright land by day as over a bright planet from space (before, never past a day's eye on
 * the ground, the land's light the 2D's and unmetered).
 */
export function eyeFor({ sky, below, ground, land, sun }: { sky: number; below: number; ground: number; land: number; sun: number }, high: number, cd: number): number {
  const planet = smooth(500, 30_000, high);
  const seen = (1 - planet) * ((1 - LAND_IN_VIEW) * sky + LAND_IN_VIEW * land) + planet * (below + 0.4 * ground) + SUN_IN_VIEW * sun;
  const day = (s: number) => (ADAPT.from / Math.max(s, 1e-12)) ** ADAPT.power;
  // (By day, as bright as the light is but for a little: a bright day stays bright. Under WEBER, as much more open as the eye's threshold of seeing is lower
  // than there (seesFrom): a full moon's land some 15 times darker than a sunlit one, a starlit night's some 300 times, as a human eye sees them. Before, a
  // power of the light alone: a near-full moon's land shown half as bright as noon's.)
  const la = seen * cd;
  const eye = la >= WEBER ? day(seen) : (day(WEBER / cd) * seesFrom(WEBER)) / seesFrom(la);
  return Math.min(ADAPT.most, Math.max(ADAPT.least, eye));
}
/** Out in space, a planet's disc is metered as it is from so wide (its radius, radians) to so wide on: from 0.1 to 1.5 degrees (glSky360.ts `see`). */
const DISC_SEEN = [0.1 * (Math.PI / 180), 1.5 * (Math.PI / 180)] as const;
/**
 * The eye handed with the ship to the page ahead (`held`), let go there: it settles to that page's own reading with so long a time constant, s, for so long,
 * s (docs/real-sky-plan/11 phase 5: a planet's page and its moon's meter the same sight some 1.2 times apart, which a second's easing showed).
 */
export const SETTLE = { tau: 6, for: 20 } as const;
/**
 * The sun's glare's veil over where the eye looks, in the meter's units (Stiles and Holladay's equivalent veiling luminance: 10 E / theta^2, the light at
 * the eye from the sun in lux, theta degrees between it and the way the eye looks, the veil in cd/m2), from `sun` (its light at the eye, as the meter has
 * it, as much as is seen) and `off` (radians): no closer than a degree, none past some 60 degrees. The eye out in space metered by it too (the owner,
 * 2026-12-15: "Rework the sun's look in space"): looking at the sun it closes, its disc crisp with a small glow about it. Before, the sun counted the same
 * wherever the eye looked (SUN_IN_VIEW, still so looking away), the black of space and a cabin's walls set the eye open, and its glare, as open,
 * swallowed the disc in a soft ball some 15 degrees wide.
 */
export function sunVeil(sun: number, off: number): number {
  const deg = Math.max(1, (off * 180) / Math.PI);
  return ((10 * sun) / (deg * deg)) * smooth(70, 50, deg);
}
/**
 * High up (past ORBIT_FROM), the stars, the Milky Way and the galaxies always seen: at least so much of how bright an eye opened for the dark would see
 * them (the owner, 2026-12-15: "Star always visible sounds good, or a middle ground, instead of metering 100% maybe do 15 or 20%, for the taste"). The eye
 * there stays as it was, set by the sun as some of it always in view, some 15 times a day's, and they want it some thousands of times: never seen. Opened
 * for them, a sunlit part of the jumper in view, which the meter does not read, was blown white.
 */
export const STARS_IN_SPACE = 0.2;
/** So from so high over the ground to so high, m: none of that lift under it, all of it over, between as even steps of brightness (all at once at 100 km, they all came on in one frame: the owner, 2026-12-15). */
export const STARS_RISE = [40_000, 120_000] as const;
/** What the eye meters in the dark: nothing. */
const DARK = { sky: 0, below: 0, ground: 0, land: 0, sun: 0 } as const;
/** The sun's glare in a camera, a share of a young eye's (CIE). */
const GLARE = 0.15;
/** A star at magnitude 0, as a share of the Sun's light from Earth: 10^(-0.4 x 26.74). */
export const STAR_LIGHT = 10 ** (-0.4 * 26.74);
/** How much of the sun's light reaches the eye through the air (the CPU's table: air.ts), from where it is. */
function sunThroughEye(eye: Aloft): [number, number, number] {
  const sun = eye.up.reduce((s, c, i) => s + c * eye.globe.sun[i]!, 0);
  return sunLeft(eye.globe.air, Math.max(0, eye.y / RADIUS), sun);
}
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const lum = (c: ArrayLike<number>) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;

const VS = `#version 300 es
layout(location = 0) in vec2 a_at;
out vec2 v_at;
void main() { v_at = a_at; gl_Position = vec4(a_at, ${SKY_DEPTH}, 1.0); }`;
const FS = `#version 300 es
precision highp float;
// (Its integers too: a fragment shader's are mediump unless it says, which Vulkan on an NVIDIA card keeps to 16 bits, and the noise
// of whole cells (globeGlsl.ts one3) hashed garbage there: the sky full of black dots, the Milky Way's, 2026-12-11.)
precision highp int;
in vec2 v_at;
// The way through the window's middle, and how it changes to its sides.
uniform mat3 u_way;
uniform vec4 u_sun;
uniform vec4 u_moons[${MOONS}];
// Each moon's colour and what it reflects by its ground, its colour aside (heavens.ts albedoOf); its phase law (lawOf: magnitudes a degree, and times the
// degrees to the fourth); the planet's light on it (planetshine), as the star's is given (u_sun).
uniform vec4 u_tints[${MOONS}];
uniform vec2 u_laws[${MOONS}];
uniform vec3 u_shine[${MOONS}];
// How much of the sun reaches each moon (its world's shadow on it); the red light its world's air bends into that shadow.
uniform vec4 u_moonLit;
uniform vec3 u_umbra;
uniform float u_moonShows;
uniform int u_moonCount;
uniform float u_stars;
// A star's light as a share of the sun's at the planet, at magnitude 0; how much the air bends light near the horizon, Earth's 1.
uniform float u_starLight;
// The aurora along each way (glAurora.ts): its picture, half the window's, in billionths of the sky's unit (AURORA_STORE); that to the sky's (0: none drawn);
// whether the eye is above its floor (all the air and the land then under it: laid over them, as over the land drawn after, glTrial.ts).
uniform sampler2D u_aurora;
uniform vec2 u_auroraOn;
uniform float u_refract;
// The stars where they are among the bodies: from the gate's land's ways to the system's (heavens.ts).
uniform mat3 u_starTurn;
// How big the sun is (radians); how much the clouds seen from the ground show.
uniform vec2 u_seen;
uniform vec3 u_grass;
uniform vec3 u_leaf;
uniform vec3 u_rock;
uniform vec3 u_snow;
// The giant it goes round (heavens.ts giantFace; none: u_giant.w 0): its way and its radius over its distance; its axis; where its prime meridian faces;
// where the planet's middle is from the eye, and its radius, in the giant's distance. Its bands from its north down: where each starts (the sine of its
// latitude), what it reflects; how many. Its storm: its latitude's sine, its longitude, its half width and height (none: z 0); what it reflects. Its
// rings: from, to (its radii), how many ringlets; what they reflect; each ringlet: from, to (shares of their span), how dense, how bright.
uniform vec4 u_giant;
uniform vec3 u_giantAxis;
uniform vec3 u_giantMeridian;
uniform vec4 u_giantHome;
uniform vec4 u_bands[${GIANT_BANDS}];
uniform int u_bandCount;
uniform vec4 u_spot;
uniform vec3 u_spotAlbedo;
uniform vec4 u_rings;
uniform vec3 u_ringAlbedo;
uniform vec4 u_ringlets[${RINGLETS}];
// Its own air (heavens.ts GiantAir, after the 2D game's lib/limbAir.ts): its scale height (its radii), its haze's optical depth straight up, its gas's
// share of the scattering, its haze's g (none: its depth 0); what its haze gives back of the light, by colour; what its methane swallows a scale height up.
uniform vec4 u_giantAir;
uniform vec3 u_giantHaze;
uniform vec3 u_giantAbsorb;
// Its other suns' light, as a share of the sun's by colour; whether each is behind the sun (1) or before it (0).
uniform vec4 u_sunsLight[${SUNS}];
// Its system's other planets (world.ts planetsOf), in the gate's land's frame: each one's way and radius (radians); the way to its sun from it, and whether
// it is before its sun (1); its light by colour as a share of the star's at the planet, and how far out its air is drawn (its radii); how many.
uniform vec4 u_planets[${PLANETS}];
uniform vec4 u_planetSun[${PLANETS}];
uniform vec4 u_planetLight[${PLANETS}];
uniform int u_planetCount;
// Their airs, a row each (planetAir.ts): its gas's scattering and its height; its dust's and haze's and their g; all it takes and its clouds' share; its
// ground's mean and its deck's reflectance; its whole over its disc by its phase and its ground's place among the grounds (-1: none yet); the planet's own
// light on it (planetshine), a share of the star's.
uniform highp sampler2D u_planetAirs;
// Their grounds, once baked (maps/ground.ts): what takes a way of the gate's land onto each one's map (a turn); their cubes' faces, six layers each, linear (sRGB).
uniform vec4 u_planetTurn[${PLANETS}];
uniform mediump sampler2DArray u_planetGrounds;
// The near one's finer ground (docs/real-sky-plan/10 phase 7: its row's sixth texel's w 1), its faces six layers, linear (sRGB), its heights in its alpha.
uniform mediump sampler2DArray u_planetNear;
// The one whose pull holds the eye, close (SkyClose): which it is (-1 none); its relief's height, the sun's radius from it, how many moons; its moons where
// they are and their radii, and their light on it; its air's glow, a radius of its layer, and its layer's middle and half width.
uniform int u_near;
uniform vec3 u_nearClose;
uniform vec4 u_nearMoons[${NEAR_MOONS}];
uniform vec3 u_nearMoonLight[${NEAR_MOONS}];
uniform vec3 u_nearGlow;
uniform vec2 u_nearGlowAt;
// How much of a disc of angular radius a one of radius b hides, their middles apart (radians): heavens.ts covered.
float discCover(float a, float b, float apart) {
  if (apart >= a + b) return 0.0;
  if (apart <= abs(b - a)) return b >= a ? 1.0 : (b * b) / (a * a);
  float x = (apart * apart + a * a - b * b) / (2.0 * apart);
  float y = apart - x;
  float lens = a * a * acos(clamp(x / a, -1.0, 1.0)) - x * sqrt(max(0.0, a * a - x * x)) + b * b * acos(clamp(y / b, -1.0, 1.0)) - y * sqrt(max(0.0, b * b - y * y));
  return clamp(lens / (3.1415927 * a * a), 0.0, 1.0);
}
// Its air's glow along a way passing so far from its middle (its radii) outside it, its layer met along it: a few steps along it.
vec3 nearGlowPast(float rho) {
  float top = 1.0 + u_nearGlowAt.x + 3.0 * u_nearGlowAt.y;
  if (rho >= top) return vec3(0.0);
  float half_ = sqrt(top * top - rho * rho);
  float sum = 0.0;
  for (int k = 0; k < 12; k++) {
    float s = half_ * ((float(k) + 0.5) / 6.0 - 1.0);
    float h = sqrt(rho * rho + s * s) - 1.0 - u_nearGlowAt.x;
    sum += exp(-h * h / (u_nearGlowAt.y * u_nearGlowAt.y));
  }
  return u_nearGlow * sum * half_ / 6.0;
}
${DITHER_GLSL}out vec4 o;
${PLANET_AIR_GLSL}
// A way turned by a turn (neighbours.ts turned).
vec3 planetTurned(vec4 q, vec3 v) {
  return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}
// Which face of a cube a way is on and where (globeMap.ts wayFace, the graphics card's own order): s, t, face.
vec3 cubeAt(vec3 d) {
  vec3 a = abs(d);
  if (a.x >= a.y && a.x >= a.z) return d.x > 0.0 ? vec3(-d.z / a.x, -d.y / a.x, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 0.0) : vec3(d.z / a.x, -d.y / a.x, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 1.0);
  if (a.y >= a.z) return d.y > 0.0 ? vec3(d.x / a.y, d.z / a.y, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 2.0) : vec3(d.x / a.y, -d.z / a.y, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 3.0);
  return d.z > 0.0 ? vec3(d.x / a.z, -d.y / a.z, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 4.0) : vec3(-d.x / a.z, -d.y / a.z, 0.0) * vec3(0.5, 0.5, 1.0) + vec3(0.5, 0.5, 5.0);
}
${SKY_GLSL}
${MIST_GLSL}
// What the giant's air swallows straight up, by colour, all of it; and what its haze scatters of it.
vec3 giantTakes() { return u_giantAir.y * (u_giantAir.z * vec3(${GAS_TAKES.join(', ')}) + (1.0 - u_giantAir.z) * ${HAZE_TAKES.toFixed(2)}) + u_giantAbsorb; }
vec3 giantHaze() { return u_giantAir.y * (1.0 - u_giantAir.z) * ${HAZE_TAKES.toFixed(2)} * u_giantHaze; }
// The sunlight reaching its air at p (its radii, from its middle), hp scale heights up, through what is over it (its haze's forward-scattered light going
// on), and how much of its air there is lit: under the sun's horizon only what rises above its shadow, the light grazing through its air, reddened: its
// terminator soft, a band of sunsets along it.
vec3 giantSunAt(vec3 p, float hp, out float lit) {
  float h = u_giantAir.x;
  float chap = sqrt(1.5707963 / h);
  float e = dot(normalize(p), u_sunway);
  vec3 take = giantTakes() - giantHaze() * u_giantAir.w;
  if (e >= 0.0) {
    lit = 1.0;
    return exp(-take * exp(-hp) * min(chap, 1.0 / max(e, 1e-3)));
  }
  float high = (inversesqrt(max(1.0 - e * e, 1e-6)) - 1.0) / h;
  lit = exp(-max(0.0, high - hp));
  return exp(-take * 2.0 * chap * exp(-max(high, hp)));
}
// The light its air sends the eye along d, met at p hp scale heights up, column times its air straight up on the way: its gas's blue (Rayleigh's) and
// its haze's own colour, mostly forward (Henyey and Greenstein's), once scattered; and what it lets through of what is behind (its forward light going on).
vec3 giantAirAt(vec3 p, float hp, float column, vec3 d, out vec3 through_) {
  vec3 takes = giantTakes();
  vec3 haze = giantHaze();
  through_ = exp(-(takes - haze * u_giantAir.w) * column);
  float lit;
  vec3 sun = giantSunAt(p, hp, lit);
  float c = dot(u_sunway, d);
  float g = u_giantAir.w;
  vec3 scatter = u_giantAir.y * u_giantAir.z * vec3(${GAS_TAKES.join(', ')}) * 0.0596831 * (1.0 + c * c) + haze * 0.0795775 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
  return u_sun.rgb * sun * lit * scatter / max(takes, vec3(1e-6)) * (1.0 - exp(-takes * column));
}
// How dense its rings are rho of its radii from its middle, and how bright the ringlet there is.
vec2 ringAt(float rho) {
  if (rho < u_rings.x || rho > u_rings.y) return vec2(0.0, 1.0);
  float x = (rho - u_rings.x) / max(u_rings.y - u_rings.x, 1e-6);
  vec2 o_ = vec2(0.0, 1.0);
  for (int i = 0; i < ${RINGLETS}; i++) {
    if (float(i) >= u_rings.z) break;
    vec4 l = u_ringlets[i];
    float inside = smoothstep(l.x - 0.003, l.x + 0.003, x) * (1.0 - smoothstep(l.y - 0.003, l.y + 0.003, x));
    if (inside * l.z > o_.x) o_ = vec2(inside * l.z, l.w);
  }
  return o_;
}
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
${TURF_GLSL}
${GLOBE_GLSL}
float hash(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
// The stars (docs/REAL_SKY_PLAN.md phase 4): as many as the eye sees, down to the 7.5th magnitude (log N = 0.42 m + 1.1, some 17,800 over the sky), each a point
// as bright as its magnitude makes it (Pogson's, the Sun's from Earth -26.74, as a share of the star's own light at the planet: u_starLight), of its own colour, in
// cells about as big all over a cube round the sky. Its light per steradian; px: how wide a pixel is there.
// The galaxy's own stars round the system (galaxyStars.ts, docs/real-sky-plan/12): each cell's, where in it, how bright, its colour (none: alpha 0), the
// six faces side by side; under them the Milky Way's light (milkyAt); else (u_starsMapped 0) a star a cell by chance, and a band, as before. The way from
// the system's ways into the galaxy's (by rows: its turn's own, galaxyTurn).
uniform sampler2D u_starCells;
uniform float u_starsMapped;
uniform mat3 u_galaxyTurn;
// The galaxies seen from the system (galaxies.ts, the night sky's third): each one's way and how wide it looks (radians); its disc's axis and its bulge's
// share; its light at its middle by colour (as u_starLight's) and how lumpy it is; how many.
uniform vec4 u_galaxies[${GALAXY_MOST}];
uniform vec4 u_galaxyAxes[${GALAXY_MOST}];
uniform vec4 u_galaxyLight[${GALAXY_MOST}];
uniform int u_galaxyCount;
vec3 starsAt(vec3 s, float px) {
  vec3 a = abs(s);
  vec3 f;
  float face;
  if (a.x >= a.y && a.x >= a.z) {
    f = vec3(s.y, s.z, a.x);
    face = s.x > 0.0 ? 0.0 : 1.0;
  } else if (a.y >= a.z) {
    f = vec3(s.z, s.x, a.y);
    face = s.y > 0.0 ? 2.0 : 3.0;
  } else {
    f = vec3(s.x, s.y, a.z);
    face = s.z > 0.0 ? 4.0 : 5.0;
  }
  vec2 g = (atan(f.xy / f.z) * 1.2732395 * 0.5 + 0.5) * ${STAR_CELLS}.0;
  vec2 cell = floor(g);
  vec2 at;
  float m;
  float t;
  if (u_starsMapped > 0.5) {
    vec4 c = texelFetch(u_starCells, ivec2(int(face) * ${STAR_CELLS} + int(cell.x), int(cell.y)), 0);
    if (c.a == 0.0) return vec3(0.0);
    at = cell + 0.2 + 0.6 * c.rg;
    m = ${BRIGHTEST.toFixed(1)} + c.b * ${(FAINTEST - BRIGHTEST).toFixed(1)};
    t = (c.a * 255.0 - 1.0) / 254.0;
  } else {
    vec3 key = vec3(cell, face * 17.0 + 3.0);
    if (hash(key + 0.37) > ${STAR_SHARE.toFixed(4)}) return vec3(0.0);
    at = cell + 0.2 + 0.6 * vec2(hash(key + 1.7), hash(key + 2.9));
    m = max(-1.5, 7.5 + log(max(hash(key + 4.1), 1e-7)) / (0.42 * 2.3025851));
    t = hash(key + 5.3);
  }
  float r = length(g - at) * ${(Math.PI / 2 / STAR_CELLS).toFixed(7)};
  float sigma = 0.6 * px;
  // (Their colours as faint as the eye sees them: white, a little blue or orange.)
  vec3 hue = mix(vec3(0.8, 0.88, 1.0), mix(vec3(1.0), vec3(1.0, 0.88, 0.74), smoothstep(0.55, 1.0, t)), smoothstep(0.0, 0.45, t));
  hue /= dot(hue, vec3(0.2126, 0.7152, 0.0722));
  return hue * u_starLight * exp2(-0.4 * 3.3219281 * m) * exp(-r * r / (2.0 * sigma * sigma)) / (6.2831853 * sigma * sigma);
}
// The Milky Way: a band of the faint stars along a great circle among them, some 20.5 magnitudes a square arcsecond at its brightest, lanes of dust along it.
// The galaxies as smudges, each leaning as its disc does: its light falling off from its middle over its disc, its bulge's; an irregular one lumpy.
vec3 galaxiesAt(vec3 s) {
  vec3 sum = vec3(0.0);
  for (int i = 0; i < ${GALAXY_MOST}; i++) {
    if (i >= u_galaxyCount) break;
    vec4 g = u_galaxies[i];
    float along = dot(s, g.xyz);
    if (along < cos(min(3.0 * g.w, 1.5))) continue;
    vec3 o = s - g.xyz * along;
    vec3 n = u_galaxyAxes[i].xyz;
    vec3 c = cross(g.xyz, n);
    vec3 major = length(c) > 1e-4 ? normalize(c) : normalize(cross(g.xyz, abs(g.x) < 0.9 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0)));
    vec3 minor = cross(g.xyz, major);
    float q = max(abs(dot(n, g.xyz)), 0.1);
    float x = dot(o, major) / g.w;
    float y = dot(o, minor) / (g.w * q);
    float r = sqrt(x * x + y * y);
    float lumps = mix(1.0, 0.55 + 0.9 * same3(vec3(x * 4.0, y * 4.0, float(i) * 7.0), 94), u_galaxyLight[i].w);
    sum += u_galaxyLight[i].rgb * (exp(-r / ${SMUDGE.fall}) + u_galaxyAxes[i].w * exp(-r * r / ${(SMUDGE.bulge ** 2).toFixed(4)})) * lumps;
  }
  return sum * u_starLight;
}
vec3 milkyAt(vec3 s) {
  // (The galaxy's own light along the way from where the system lies, its dust's lanes and clouds in it, by colour (galaxyStars.ts milkyFrom): as
  // bright from the Earth's place at its brightest as the band was; a fine grain of its star clouds over it.)
  if (u_starsMapped > 0.5) {
    vec3 g = s * u_galaxyTurn;
    float lon = atan(g.y, g.x);
    float lat = asin(clamp(g.z, -1.0, 1.0));
    vec2 t = vec2(clamp((lon / 6.2831853 + 0.5) * ${MILKY_MAP.wide}.0, 0.5, ${MILKY_MAP.wide}.5), ${STAR_CELLS}.0 + clamp((lat / 3.1415927 + 0.5) * ${MILKY_MAP.high}.0, 0.5, ${MILKY_MAP.high - 0.5}));
    vec4 c = texture(u_starCells, t / vec2(${6 * STAR_CELLS}.0, ${STAR_CELLS + MILKY_MAP.high}.0));
    if (c.a == 0.0) return vec3(0.0);
    float grain = 0.85 + 0.3 * same3(g * 9.0, 92);
    return c.rgb / max(dot(c.rgb, vec3(0.2126, 0.7152, 0.0722)), 1e-3) * exp2(${MILKY_LOG.low}.0 + c.a * ${MILKY_LOG.high - MILKY_LOG.low}.0) * u_starLight * 300.0 * grain;
  }
  float lat = asin(clamp(dot(s, ${MILKY}), -1.0, 1.0));
  float band = exp(-lat * lat / 0.045) + 0.25 * exp(-lat * lat / 0.4);
  if (band < 0.01) return vec3(0.0);
  float lanes = 1.0 - 0.6 * smoothstep(0.45, 0.75, same3(s * 7.0, 91)) * exp(-lat * lat / 0.01);
  float clumps = 0.55 + 0.45 * same3(s * 3.0, 92) + 0.25 * same3(s * 13.0, 93);
  return vec3(1.0, 0.96, 0.9) * u_starLight * 5.4e-9 / 1.8e-11 * band * lanes * clumps;
}
void main() {
  vec3 d = normalize(u_way * vec3(v_at, 1.0));
  vec3 up = vec3(d.x, max(d.y, 0.0), d.z);
  // (As the planet has it: the stars and the moons stay where they are as the eye goes round it.)
  vec3 way = u_frame * vec3(d.x, d.y, -d.z);
  float px = max(length(fwidth(d)), 1e-5);
  // What shines beyond the air (docs/REAL_SKY_PLAN.md phase 4), its light per steradian as a share of the star's own at the planet: the stars and the Milky Way,
  // still among the bodies (the planet turns under them), behind the sun and the moons; the sun; the moons in front.
  vec3 beyond = vec3(0.0);
  if (u_stars > 0.0) {
    vec3 s = normalize(u_starTurn * way);
    beyond = u_stars * (starsAt(s, px) + milkyAt(s) + galaxiesAt(s));
  }
  // Its system's other planets (docs/real-sky-plan/08 phases 1 to 3), each where it is, as bright as its own world and its phase make it: a point as a star is
  // while its disc is under a pixel or two, a ball lit by its sun from where it is once bigger, its light laid over the face it shows and round its limb by
  // its air (planetAir.ts), its ground on it; hiding the stars behind it; one before its sun hiding it where they meet (planetOver). A way far from every
  // planet and its air costs a test each.
  float planetOver = 0.0;
  for (int i = 0; i < ${PLANETS}; i++) {
    if (i >= u_planetCount) break;
    vec4 p_ = u_planets[i];
    float along_ = dot(way, p_.xyz);
    vec3 t_ = way - p_.xyz * along_;
    float off_ = length(t_);
    float r_ = p_.w;
    if (along_ <= 0.0 || off_ > r_ * u_planetLight[i].a + 4.0 * px) continue;
    vec3 light_ = u_sun.rgb * u_planetLight[i].rgb;
    // (Smaller than a pixel or two: as a star's point, all its light over the eye's spread; bigger, its disc, the same light on the whole.)
    float sigma_ = 0.6 * px;
    vec3 point_ = light_ * exp(-off_ * off_ / (2.0 * sigma_ * sigma_)) / (6.2831853 * sigma_ * sigma_);
    float shown_ = smoothstep(0.75 * px, 2.0 * px, r_);
    // (A ball as wide as it looks, its sum exact however near: a moon filling the view as round as it is, docs/real-sky-plan/11 phase 1. Its radius's
    // sine over its middle's distance, its way's off the middle's sine against it.)
    float sr_ = sin(r_);
    float q_ = off_ / max(sr_, 1e-9);
    float disc_ = (1.0 - smoothstep(1.0 - 1.5 * px / max(r_, 1e-9), 1.0, q_)) * shown_;
    vec3 n_ = normalize(way * (along_ - sr_ * sqrt(max(0.0, 1.0 - q_ * q_))) - p_.xyz);
    vec3 face_ = vec3(0.0);
    vec3 limb_ = vec3(0.0);
    if (shown_ > 0.0) {
      vec4 a0_ = texelFetch(u_planetAirs, ivec2(0, i), 0);
      vec4 a1_ = texelFetch(u_planetAirs, ivec2(1, i), 0);
      vec4 a2_ = texelFetch(u_planetAirs, ivec2(2, i), 0);
      vec4 a3_ = texelFetch(u_planetAirs, ivec2(3, i), 0);
      vec4 a4_ = texelFetch(u_planetAirs, ivec2(4, i), 0);
      vec4 a5_ = texelFetch(u_planetAirs, ivec2(5, i), 0);
      // (All its light over its disc and round it as its air lays it, by its phase: its whole, a share of each place's.)
      vec3 whole_ = light_ / (3.1415927 * r_ * r_ * max(a4_.rgb, vec3(1e-12)));
      vec3 s_ = u_planetSun[i].xyz;
      float c_ = dot(s_, way);
      if (disc_ > 0.0) {
        // (Its ground there once baked, else its mean: read as fine as a pixel covers of it.)
        vec3 g_ = a3_.rgb;
        // (In the sun as much as its ground there is turned to it: its relief, close.)
        float lit_ = 1.0;
        if (a4_.w >= 0.0 || a5_.w > 0.5) {
          vec3 at_ = cubeAt(planetTurned(u_planetTurn[i], n_));
          float lod_ = log2(max(1.0, px * ${NEIGHBOUR_SIDE}.0 / (2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01)))));
          if (a5_.w > 0.5) {
            float fine_ = log2(max(1.0, px * ${GROUND_SIDE}.0 / (2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01)))));
            vec4 f_ = textureLod(u_planetNear, at_, fine_);
            g_ = f_.rgb;
            // (Its slopes as steep as they are (never steeper from space: TERRAIN_RULES section 9), from its heights a texel apart at the pixel's own
            // scale, as the sun lights them: Lambert's, over what level ground there would have.)
            if (i == u_near && u_nearClose.x > 0.0) {
              vec3 m_ = normalize(planetTurned(u_planetTurn[i], n_));
              vec3 sm_ = planetTurned(u_planetTurn[i], s_);
              vec3 e1_ = normalize(cross(m_, abs(m_.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0)));
              vec3 e2_ = cross(m_, e1_);
              float step_ = 1.5707963 / ${GROUND_SIDE}.0 * exp2(max(fine_, 0.0));
              float h1_ = textureLod(u_planetNear, cubeAt(normalize(m_ + step_ * e1_)), fine_).a;
              float h2_ = textureLod(u_planetNear, cubeAt(normalize(m_ + step_ * e2_)), fine_).a;
              vec3 nr_ = normalize(m_ - u_nearClose.x * ((h1_ - f_.a) * e1_ + (h2_ - f_.a) * e2_) / step_);
              float level_ = dot(m_, sm_);
              if (level_ > 0.0) lit_ = clamp(max(0.0, dot(nr_, sm_)) / max(level_, 0.02), 0.0, 3.0);
            }
          } else g_ = textureLod(u_planetGrounds, vec3(at_.xy, a4_.w * 6.0 + at_.z), lod_).rgb;
        }
        float mu_ = clamp(-dot(n_, way), 0.0, 1.0);
        // (Its moons' shadows on it, close: how much of the sun each hides from there.)
        float shade_ = 0.0;
        if (i == u_near) for (int k = 0; k < ${NEAR_MOONS}; k++) {
          if (float(k) >= u_nearClose.z) break;
          vec3 v_ = u_nearMoons[k].xyz - n_;
          float t = dot(v_, s_);
          if (t <= 0.0) continue;
          float far_ = length(v_);
          shade_ = max(shade_, discCover(u_nearClose.y, asin(min(0.9999, u_nearMoons[k].w / far_)), atan(length(v_ - s_ * t), t)));
        }
        face_ = whole_ * planetFace(a0_, a1_, a2_, a3_.w, g_ * lit_, mu_, dot(n_, s_), c_) * (1.0 - shade_);
        // (And the planet's own light on it, lit from where the eye nearly is: its dark side's glow, as the moons' planetshine; its light per light on it.)
        face_ += u_sun.rgb * a5_.rgb * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, mu_, -1.0);
        // (Close: its moons' light on it, each from where it is (its night side lit as the Moon lights the Earth's); its air's own glow, through its layer.)
        if (i == u_near) {
          for (int k = 0; k < ${NEAR_MOONS}; k++) {
            if (float(k) >= u_nearClose.z) break;
            vec3 w_ = normalize(u_nearMoons[k].xyz);
            face_ += u_sun.rgb * u_nearMoonLight[k] * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, dot(n_, w_), dot(w_, way));
          }
          face_ += u_nearGlow * u_nearGlowAt.y * 1.7724539 / max(mu_, 0.05);
        }
      }
      // (Its air round its limb: what a way grazing it meets, lit as it is there.)
      if (a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) limb_ = whole_ * planetLimb(a0_, a1_, a2_, max(q_, 1.0), dot(t_ / max(off_, 1e-12), s_), c_);
      // (Close, its air's glow along its limb: the band seen edge on from space.)
      if (i == u_near && a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) limb_ += nearGlowPast(max(1.0, off_ / sin(r_)));
    }
    beyond = beyond * (1.0 - disc_) + point_ * (1.0 - shown_) + face_ * disc_ + limb_ * (1.0 - disc_) * shown_;
    if (u_planetSun[i].w > 0.5) planetOver = max(planetOver, disc_);
  }
  // How much a moon's disc covers there: what is behind it (the stars, the sun) hidden; the moons' own light.
  float cover = 0.0;
  vec3 moons = vec3(0.0);
  vec4 moonsOld = vec4(0.0);
  // The giant it goes round: its clouds lit by the sun as a Lambert ball's, its bands by latitude, its storm, its rings' shadow and the planet's on it; its
  // rings round it in its equator's plane, lit or seen from their dark side, its shadow on them, hidden behind it; hiding what is beyond, the moons before it.
  if (u_giant.w > 0.0) {
    vec3 m = u_giant.xyz;
    float r = u_giant.w;
    float along = dot(d, m);
    float q = length((d - m * along) / r);
    float hit = 1e9;
    bool airy = u_giantAir.y > 0.0;
    float chap = sqrt(1.5707963 / max(u_giantAir.x, 1e-6));
    float disc = 0.0;
    if (q < 1.05 && along > 0.0) {
      hit = along - r * sqrt(max(0.0, 1.0 - q * q));
      vec3 n = normalize(d * hit - m);
      vec3 north = u_giantAxis;
      float lat = dot(n, north);
      vec3 prime = normalize(u_giantMeridian - north * dot(u_giantMeridian, north));
      float lon = atan(dot(n, cross(north, prime)), dot(n, prime));
      vec3 albedo = u_bands[0].yzw;
      for (int i = 1; i < ${GIANT_BANDS}; i++) {
        if (i >= u_bandCount) break;
        albedo = mix(albedo, u_bands[i].yzw, smoothstep(u_bands[i].x + 0.01, u_bands[i].x - 0.01, lat));
      }
      if (u_spot.z > 0.0) {
        float dl = mod(lon - u_spot.y + 3.1415927, 6.2831853) - 3.1415927;
        float e = length(vec2(dl / u_spot.z, (lat - u_spot.x) / u_spot.w));
        albedo = mix(albedo, u_spotAlbedo, 0.85 * (1.0 - smoothstep(0.75, 1.0, e)));
      }
      float facing = dot(n, u_sunway);
      float lit = max(0.0, facing);
      // (Its rings' shadow on it: the way to the sun through their plane.)
      float s = dot(u_sunway, north);
      if (u_rings.y > 0.0 && lit > 0.0 && abs(s) > 1e-4) {
        float t = -lat / s;
        if (t > 0.0) lit *= 1.0 - ringAt(length(n + u_sunway * t)).x;
      }
      // (The planet's shadow on it where the planet is before the sun from there: a dark spot crossing it, soft as the sun is wide.)
      vec3 p = m + n * r;
      float tp = dot(u_giantHome.xyz - p, u_sunway);
      if (tp > 0.0) lit *= smoothstep(u_giantHome.w - u_seen.x * tp, u_giantHome.w + u_seen.x * tp, length(p + u_sunway * tp - u_giantHome.xyz));
      disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
      // (Its clouds seen through its air, the sunlight down to them through it too; its air's own light over them: thicker towards its limb, its bands veiled
      // in its haze there; past its terminator its high haze still lit a while.)
      vec3 through_ = vec3(1.0);
      vec3 air = vec3(0.0);
      vec3 down = vec3(1.0);
      if (airy) {
        float lit_;
        air = giantAirAt(n, 0.0, min(chap, 1.0 / max(dot(n, -d), 1e-3)), d, through_);
        down = giantSunAt(n, 0.0, lit_);
        if (tp > 0.0) air *= smoothstep(u_giantHome.w - u_seen.x * tp, u_giantHome.w + u_seen.x * tp, length(p + u_sunway * tp - u_giantHome.xyz));
      }
      moons = (u_sun.rgb * albedo / 3.1415927 * lit * down * through_ + air) * disc;
      cover = disc;
      float old = smoothstep(-0.03, 0.06, facing);
      moonsOld = vec4(albedo * mix(1.0, old, u_globe.x), disc * mix(old * u_moonShows, 1.0, u_globe.x));
    }
    // (Its air round its limb, a scale height and more over its clouds: what a way grazing it meets, lit as it is there (lib/limbAir.ts's rim in three
    // dimensions): lit from behind, an arc bright on the sun's side; from the front, a faint blue edge; none where its air is in its shadow.)
    if (airy && along > 0.0 && q > 1.0 - 2.0 * px / r && q < 1.0 + 9.0 * u_giantAir.x) {
      float qq = max(q, 1.0);
      vec3 p = normalize(d * along - m) * qq;
      float z = (qq - 1.0) / u_giantAir.x;
      vec3 th;
      moons += giantAirAt(p, z, 2.0 * chap * exp(-z), d, th) * (1.0 - smoothstep(7.0, 9.0, z)) * (1.0 - disc);
    }
    // (Its rings: where the way meets its equator's plane, before it or beside it, not behind it; never near the eye: seen edge on from its equator, a line.)
    float dn = dot(d, u_giantAxis);
    if (u_rings.y > 0.0 && abs(dn) > 1e-5) {
      float t = dot(m, u_giantAxis) / dn;
      vec2 ring = t > 0.2 && t < hit ? ringAt(length(d * t - m) / r) : vec2(0.0);
      if (ring.x > 0.0) {
        float mu0 = abs(dot(u_sunway, u_giantAxis));
        // (Lit from the side one sees, as dust is (Lommel and Seeliger's); from the other, a little of the light through them; the giant's shadow on them.)
        float side = sign(dot(u_sunway, u_giantAxis)) == sign(-dn) ? 1.0 : 0.15;
        vec3 h = d * t;
        float tg = dot(m - h, u_sunway);
        float shade = tg > 0.0 ? smoothstep(r * 0.98, r * 1.02, length(h + u_sunway * tg - m)) : 1.0;
        vec3 own = u_sun.rgb * u_ringAlbedo * ring.y / 3.1415927 * 2.0 * mu0 / max(mu0 + abs(dn), 1e-4) * side * shade;
        moons = mix(moons, own, ring.x);
        cover = 1.0 - (1.0 - cover) * (1.0 - ring.x);
        moonsOld = vec4(mix(moonsOld.rgb, u_ringAlbedo * ring.y, ring.x), 1.0 - (1.0 - moonsOld.a) * (1.0 - ring.x * mix(u_moonShows, 1.0, u_globe.x)));
      }
    }
  }
  // The moons, each lit by the sun from where it is.
  for (int i = 0; i < ${MOONS}; i++) {
    if (i >= u_moonCount) break;
    vec3 m = u_moons[i].xyz;
    float r = u_moons[i].w;
    float along = dot(d, m);
    vec3 off = (d - m * along) / r;
    float q = length(off);
    if (q > 1.05 || along < 0.0) continue;
    // (A ball, seen from as near as one likes.)
    vec3 n = normalize((d * (along - r * sqrt(max(0.0, 1.0 - q * q))) - m) / r);
    float facing = dot(n, u_sunway);
    float disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
    vec3 ground = u_tints[i].rgb;
    if (u_globe.x > 0.0) {
      // Its plains and its craters, the same side of it always to the planet.
      vec3 face = carried(u_frame * vec3(n.x, n.y, -n.z), normalize(u_frame * vec3(m.x, m.y, -m.z)), vec3(0.0, 1.0, 0.0)) + float(i) * 9.0;
      float fine = px / r;
      float plains = smoothstep(0.42, 0.6, 0.65 * same3(face * 2.3, 61) + 0.35 * same3(face * 5.7, 62));
      float bumps = 0.0;
      float k = 6.0;
      for (int j = 0; j < 5; j++) {
        bumps += (abs(2.0 * same3(face * k, 63 + j) - 1.0) - 0.5) * (1.0 - smoothstep(0.2, 0.7, fine * k));
        k *= 2.4;
      }
      ground *= mix(1.0, mix(0.72, 1.0, plains) * (1.0 + 0.16 * bumps), u_globe.x);
    }
    // Its light: the sun's on its dust (Lommel and Seeliger's: a moon's face as bright to its rim as it is full), as much of the sun as reaches it; in its world's
    // shadow, the red of all its sunsets at once, dim (none without air).
    float lit = max(0.0, facing) * 2.0 / (max(0.0, facing) + max(0.05, -dot(n, d)));
    // (Its light on the whole as the Moon's is by its phase (heavens.ts moonPhase over dustPhase): its rough dust's shadows darken it away from full, a
    // quarter to 0.09 of its full where Lommel and Seeliger's alone had 0.38. Its phase angle: between the sun from it and the eye from it.)
    float phase_ = clamp(acos(clamp(-dot(u_sunway, m), -1.0, 1.0)), 1e-3, 3.1405927);
    float deg_ = phase_ * 57.29578;
    float dust_ = 1.0 - sin(0.5 * phase_) * tan(0.5 * phase_) * log(1.0 / tan(0.25 * phase_));
    lit *= pow(10.0, -0.4 * (u_laws[i].x * deg_ + u_laws[i].y * deg_ * deg_ * deg_ * deg_)) / max(dust_, 1e-4);
    // (And the planet's light on all the face the eye sees (planetshine: earthshine on our Moon), its dark side's glow: lit from where the eye nearly is,
    // its face as bright to its rim, at its brightest by its phase law.)
    vec3 own = ground * u_tints[i].a / 3.1415927 * (u_sun.rgb * (lit * u_moonLit[i] + u_umbra * (1.0 - u_moonLit[i]) * smoothstep(-0.2, 0.3, facing + 0.3) * 1e-3) + u_shine[i]);
    moons = mix(moons, own, disc);
    cover = 1.0 - (1.0 - cover) * (1.0 - disc);
    // (Without the sky's light as it is (an old card): as it was drawn, its dark side the sky's by day.)
    float old = smoothstep(-0.03, 0.06, facing) * u_moonLit[i];
    float there = disc * mix(old * u_moonShows, 1.0, u_globe.x);
    moonsOld = vec4(mix(moonsOld.rgb, ground * mix(1.0, old, u_globe.x), there), 1.0 - (1.0 - moonsOld.a) * (1.0 - there));
  }
  beyond *= 1.0 - cover;
  // The sun: its disc darker to its rim (limb darkening: Hestroffer and Magnan's), as bright as all its light over it; raised and flattened near the horizon by the
  // air's refraction (Bennett's, as much as the air bends light: u_refract), hidden by a moon before it.
  if (u_sun.a > 0.0) {
    float e = degrees(asin(clamp(d.y, -1.0, 1.0)));
    float lifted = u_refract * 0.0166667 / tan(radians(max(e, -1.0) + 7.31 / (max(e, -1.0) + 4.4)));
    vec3 t = normalize(vec3(d.x, 0.0, d.z) * cos(radians(e - lifted)) / max(1e-6, length(d.xz)) + vec3(0.0, sin(radians(e - lifted)), 0.0));
    float off = acos(clamp(dot(t, u_sunway), -1.0, 1.0));
    float rs = u_seen.x;
    // (Its other suns, each as bright as all its light over its disc, a point one over a pixel: one before the sun hides it where they meet, one behind it
    // is hidden.)
    float sunDisc = 1.0 - smoothstep(rs - px, rs + px, off);
    float before = 0.0;
    for (int i = 0; i < ${SUNS}; i++) {
      if (i >= u_sunCount) break;
      float rs2 = max(u_suns[i].w, 0.7 * px);
      float off2 = acos(clamp(dot(t, u_suns[i].xyz), -1.0, 1.0));
      if (off2 < rs2 + 2.0 * px) {
        float mu2 = sqrt(max(0.0, 1.0 - min(1.0, off2 / rs2) * (off2 / rs2)));
        vec3 dim2 = pow(vec3(max(mu2, 1e-3)), ${LIMB}) * (${LIMB} + 2.0) * 0.5;
        float disc2 = 1.0 - smoothstep(rs2 - px, rs2 + px, off2);
        beyond += u_sun.rgb * u_sunsLight[i].rgb * dim2 * disc2 * (u_sunsLight[i].a > 0.5 ? 1.0 - sunDisc : 1.0) * (1.0 - cover) / (3.1415927 * rs2 * rs2);
        if (u_sunsLight[i].a < 0.5) before = max(before, disc2);
      }
    }
    if (off < rs + 2.0 * px) {
      float mu = sqrt(max(0.0, 1.0 - min(1.0, off / rs) * (off / rs)));
      vec3 dim = pow(vec3(max(mu, 1e-3)), ${LIMB}) * (${LIMB} + 2.0) * 0.5;
      beyond += u_sun.rgb * u_sun.a * dim * sunDisc * (1.0 - cover) * (1.0 - before) * (1.0 - planetOver) / (3.1415927 * rs * rs);
    }
  }
  // (And the aurora, in front of them all, over the air: seen through it as they are, before the eye's curve; from above its floor, laid over all below.)
  vec3 aurora = u_auroraOn.x > 0.0 ? textureLod(u_aurora, v_at * 0.5 + 0.5, 0.0).rgb * u_auroraOn.x : vec3(0.0);
  beyond += moons + aurora * (1.0 - u_auroraOn.y);
  vec3 glare = glareAt(d);
  // Seen through all of the air that way (as much as the sun's light comes down that way: the same air), with the sky's own light, as the eye takes them.
  vec3 c;
  // (Far out, where the planet is a disc among the others, nothing of its air round the eye: its own air is on its disc, space.ts HOME_DISC.)
  vec3 through = u_globe.y < ${HOME_DISC - 1}.0 ? sunThrough(max(0.0, u_globe.y), d.y) : vec3(1.0);
  // (Through the weather's fog and dust that way, up to where they thin out, their light with them: glsl.ts airAt, as the land.)
  vec2 mist_ = mistAlong(1.0, 0.0) * vec2(u_mist.y, u_mist.w) / max(d.y, 0.004);
  float veiled_ = exp(-mist_.x - mist_.y);
  vec3 mistLight_ = (u_mistFog * mist_.x + u_mistDust * mist_.y) / max(mist_.x + mist_.y, 1e-7) * (1.0 - veiled_);
  if (u_skyHdr.x > 0.5) c = asSeen((u_skyHdr.y * textureLod(u_skyView, skyAt(normalize(up)), 0.0).rgb + u_globe.z * through * beyond) * veiled_ + mistLight_);
  else {
    // (An old card: the sky as the eye sees it already, the bodies as they were drawn over it.)
    vec4 body = vec4(asSeen(u_globe.z * (beyond - moons)), 0.0);
    body = vec4(mix(body.rgb, moonsOld.rgb, moonsOld.a), moonsOld.a);
    c = throughAir(body.rgb, mix(vec3(dot(through, vec3(0.2126, 0.7152, 0.0722))), through, 0.25), skyAlong(normalize(up)));
    c = mix(c, asSeen(mistLight_ / max(1.0 - veiled_, 1e-4)), 1.0 - veiled_);
  }
  // (No clouds in Play in 3D for now: the 2D game's, drawn into two pictures ahead and behind, taken out, the owner's request, 2026-12-11.)
  // (Its ball from space, till it is drawn as its system's other planets are, far out: space.ts HOME_DISC.)
  if (u_globe.x > 0.0 && u_globe.y < ${HOME_DISC - 1}.0) c = mix(c, globeOver(asSeen(u_globe.z * beyond), normalize(way), px), u_globe.x);
  if (u_auroraOn.y > 0.5) c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - asSeen(u_globe.z * aurora));
  // The sun's glare in the eye, over all.
  c = 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - asSeen(glare));
  o = vec4(dithered(c), 1.0);
}`;

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
/**
 * What the sky keeps of one world on the graphics card (docs/ONE_SYSTEM_PLAN.md phase 4): its air's tables, its map and its finer levels' tiles, its covers'
 * tones. Another world of the system has its own: its land drawn beside the page's, or its frame the page's next, nothing is made or sent again.
 */
export type SkyWorld = Pick<Own, 'tables' | 'map' | 'tiles' | 'lightTable' | 'many' | 'turned' | 'tones'>;
type Own = {
  tables: { through: WebGLTexture; of: GlobeNow['air'] | null };
  map: { tex: WebGLTexture; water: WebGLTexture; climate: WebGLTexture; of: Planet | null } | null;
  tiles: { atlas: WebGLTexture; where: WebGLTexture; shown: (LodTile | null)[] } | null;
  lightTable: { made: Made | null; tex: WebGLTexture; fbo: WebGLFramebuffer | null; of: GlobeNow['air'] | null; values: Float32Array | null } | null;
  many: { made: Made; tex: WebGLTexture; fbo: WebGLFramebuffer; of: GlobeNow['air'] | null } | null;
  turned: { at: number; of: typeof ENV; now: Float32Array } | null;
  tones: { at: number; of: typeof ENV; now: Float32Array<ArrayBuffer> } | null;
};

export class Sky360 {
  /** The small moons drawn this beat as the rocks they are (glRock.ts), by their ids: not drawn here too. */
  apart: ReadonlySet<string> = new Set();
  private gl: WebGL2RenderingContext;
  /** How much of the sun's disc the eye sees, 0 to 1 (sunSeen.ts): its glare held to it, none through what hides it. */
  sunSeen = 1;
  /** The sun's light as it reaches the eye through the air, its brightest colour 1, and how much the clouds and a moon leave of it (sunShafts.ts). */
  sunTint: [number, number, number] = [1, 1, 1];
  sunLeft = 1;
  private made: Made;
  private vao: WebGLVertexArrayObject;
  private tables: { through: WebGLTexture; of: GlobeNow['air'] | null };
  /** The planet's map as a cube (globeMap.ts), once it is worked out: till then one cell, never a sampler left without its kind of texture. */
  private map: Own['map'] = null;
  /** The sky seen from the eye (SKY_VIEW), its program; where the eye was when it was made, which the sky is drawn from too. */
  private view: { made: Made; tex: WebGLTexture; fbo: WebGLFramebuffer; air: Aloft | null; eclipsed: number; drawnAt: number };
  /** The light scattered many times (MANY_FS), for which air it was made. */
  private many: Own['many'] = null;
  /**
   * The light the sky sends down to the land (skyLight.ts SKY_LIGHT_FS), for which air it was made, on the unit the 2D's day table had (GLOBE_UNITS):
   * made by the card (its program, its framebuffer), or on a card that draws no floats its twin, worked out once an air (setTables).
   */
  private lightTable: Own['lightTable'] = null;
  /** Whether the card draws in floats: the sky's light kept as it is, the eye metering it. */
  private readonly fine: boolean;
  /**
   * The eye's light meter (docs/REAL_SKY_PLAN.md phase 4): the sky seen from it averaged by the card (its picture's small copies), read back without waiting
   * (a buffer, a fence); how much the eye has opened since, for the dusk and the night, and when it last did.
   */
  private meter: { fbo: WebGLFramebuffer; buffer: WebGLBuffer; fence: WebGLSync | null; read: Float32Array; at: number; beats: number; asked: number; scale: number } | null = null;
  adapt = 1;
  /**
   * How open the eye is held, its exposure times its adaptation, or not held (null): a page made ahead, as the one the ship leaves has it, till it takes
   * the ship (voyage.ts Following `seen`); then easing to its own reading from there (docs/real-sky-plan/11 phase 5).
   */
  held: number | null = null;
  /** Where the eye last looked, in the sky's ways (draw's window middle). */
  private lookWay: V3 | null = null;
  /** Whether the eye last metered out in space (past FAR_FROM). */
  private inSpace = false;
  /** How much brighter the stars are drawn than the eye as it is sees them (STARS_IN_SPACE; 1 from the ground). */
  private starsLift = 1;
  /**
   * Out in space, how much of a sun's glare is in the eye, the sun that way: all of it while the sun is within some 50 degrees of where the eye looks, none
   * past 70 (sunVeil's): a veil is the eye's own, from a light within its view. Opened for the dark there (held so, `&eye=500`), the eye saw the tail
   * of the glare of a sun behind it over the whole sky, a grey sky (its tail as wide as the sky, never seen from the ground, where the sun up never lets the
   * eye open so far). From the ground, all of it as before.
   */
  private glareInView(way: readonly number[]): number {
    if (!this.inSpace || !this.lookWay) return 1;
    const c = this.lookWay.reduce((s, v, i) => s + v * way[i]!, 0) / (Math.hypot(way[0]!, way[1]!, way[2]!) || 1);
    return smooth(70, 50, (Math.acos(Math.max(-1, Math.min(1, c))) * 180) / Math.PI);
  }
  /** The galaxy's stars round the system and its Milky Way's light, in the stars' own picture, and its turn (world.ts galaxySky), or none (as before). */
  private starTex: { galaxy: { picture: Uint8Array; turn: number[]; galaxies: readonly GalaxySeen[] }; tex: WebGLTexture | null } | null = null;
  setGalaxy(galaxy: { picture: Uint8Array; turn: number[]; galaxies: readonly GalaxySeen[] } | null) {
    if (this.starTex?.galaxy === galaxy || (!galaxy && !this.starTex)) return;
    const gl = this.gl;
    if (this.starTex?.tex) gl.deleteTexture(this.starTex.tex);
    if (!galaxy) return void (this.starTex = null);
    const tex = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0 + STAR_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, tex);
    // (Its cells read texel by texel (texelFetch), its Milky Way smoothly.)
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, 6 * STAR_CELLS, STAR_CELLS + MILKY_MAP.high, 0, gl.RGBA, gl.UNSIGNED_BYTE, galaxy.picture);
    gl.activeTexture(gl.TEXTURE0);
    this.starTex = { galaxy, tex };
  }
  /** How long it still settles slowly to its own reading once let go, s (SETTLE). */
  private settling = 0;
  /** The page's own world's dust's phase law, if it is airless (TrialView `dust`): its land lit so from high up (globeGlsl.ts dustLit, setGlobe). */
  dust: readonly [number, number] | null = null;
  /** The aurora's picture this beat (glAurora.ts AuroraPass) and its units to the sky's (0: none drawn); whether the eye is above its floor. */
  aurora = 0;
  auroraTex: WebGLTexture | null = null;
  auroraOver = false;
  /**
   * Its system's other planets' grounds on the graphics card (docs/real-sky-plan/08 phase 2): one picture of six layers a planet in its place, each with
   * its smaller copies, linear (sRGB); which ground is in each place. Made when the first comes; each sent once, as it comes.
   */
  private grounds: { tex: WebGLTexture; in: (Ground | null)[] } | null = null;
  private none: WebGLTexture | null = null;
  /** The near one's finer ground on the card (phase 7), which it is; let go as no planet drawn has it. */
  private near: { tex: WebGLTexture; of: Ground } | null = null;
  private nearGround(planets: readonly SkyPlanet[]): WebGLTexture {
    const gl = this.gl;
    const g = planets.find((p) => p.near)?.near?.of ?? null;
    if (this.near && this.near.of !== g) {
      gl.deleteTexture(this.near.tex);
      this.near = null;
    }
    if (!g || this.near) return this.near?.tex ?? this.noGrounds();
    if (g.side !== GROUND_SIDE || g.faces[0]!.length < NEAR_LEVELS) return this.noGrounds();
    gl.activeTexture(gl.TEXTURE0 + PLANET_NEAR_UNIT);
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, NEAR_LEVELS, gl.SRGB8_ALPHA8, GROUND_SIDE, GROUND_SIDE, 6);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    g.faces.forEach((mips, f) => mips.slice(0, NEAR_LEVELS).forEach((texels, level) => {
      const side = GROUND_SIDE >> level;
      gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, level, 0, 0, f, side, side, 1, gl.RGBA, gl.UNSIGNED_BYTE, texels);
    }));
    gl.activeTexture(gl.TEXTURE0);
    this.near = { tex, of: g };
    return tex;
  }
  /** A picture of nothing, so that the sampler always has one (no ground has come yet). */
  private noGrounds(): WebGLTexture {
    if (this.none) return this.none;
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.SRGB8_ALPHA8, 1, 1, 1);
    gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, 0, 1, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(4));
    return (this.none = tex);
  }
  /** The planets' airs, a row each (planetAir.ts; the shader's u_planetAirs), sent each time the sky is drawn; made the first time. */
  private airs: WebGLTexture | null = null;
  private planetAirs(planets: readonly SkyPlanet[], grounds: boolean): WebGLTexture {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + PLANET_AIR_UNIT);
    if (!this.airs) {
      this.airs = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, this.airs);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA32F, AIR_TEXELS, PLANETS);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    } else gl.bindTexture(gl.TEXTURE_2D, this.airs);
    if (planets.length) {
      // (Its height 0 airless, -1 a plain Lambert ball.)
      const rows = planets.flatMap((p) => {
        const a = p.air;
        const none = [0, 0, 0] as const;
        return [
          ...(a?.rayleigh ?? none), a ? a.height : p.lambert ? -1 : 0,
          ...(a?.mie ?? none), a?.g ?? 0,
          ...(a?.takes ?? none), a?.clouds ?? 0,
          ...p.mean, a?.deck ?? 0,
          ...p.spread, p.ground && grounds ? p.ground.slot : -1,
          ...p.shine, p.near ? 1 : 0,
        ];
      });
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, AIR_TEXELS, planets.length, gl.RGBA, gl.FLOAT, new Float32Array(rows));
    }
    gl.activeTexture(gl.TEXTURE0);
    return this.airs;
  }
  /** A ground's place among them: the one it has, else a free one, else one none drawn now has. */
  private slotOf(of: Ground, wanted: ReadonlySet<Ground>): number {
    const held: readonly (Ground | null)[] = this.grounds?.in ?? [null];
    const its = held.indexOf(of);
    if (its >= 0) return its;
    const free = held.indexOf(null);
    return free >= 0 ? free : held.findIndex((g) => !wanted.has(g!));
  }
  /** The grounds the planets drawn have, each sent to its place if it is not there yet; whether there is a picture of them. */
  private planetGrounds(planets: readonly SkyPlanet[]): boolean {
    const gl = this.gl;
    const wanted = new Set(planets.flatMap((p) => (p.ground ? [p.ground.of] : [])));
    for (const p of planets) {
      // (Each ground in the place it has: sent once, wherever it is seen from: the sky of another world of the system has the same ones in another order.)
      const g = p.ground && { ...p.ground, slot: this.slotOf(p.ground.of, wanted) };
      if (g) p.ground = g;
      // (A larger one, the gate's world's own: from its level as large as theirs down.)
      const from = Math.log2(g ? g.of.side / NEIGHBOUR_SIDE : 0);
      if (!g || g.slot >= GROUND_SLOTS || !Number.isInteger(from) || from < 0 || g.of.faces[0]!.length - from < GROUND_LEVELS || this.grounds?.in[g.slot] === g.of) continue;
      gl.activeTexture(gl.TEXTURE0 + PLANET_GROUND_UNIT);
      if (!this.grounds) {
        const tex = gl.createTexture()!;
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
        gl.texStorage3D(gl.TEXTURE_2D_ARRAY, GROUND_LEVELS, gl.SRGB8_ALPHA8, NEIGHBOUR_SIDE, NEIGHBOUR_SIDE, 6 * GROUND_SLOTS);
        gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        this.grounds = { tex, in: new Array(GROUND_SLOTS).fill(null) };
      } else gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.grounds.tex);
      g.of.faces.forEach((mips, f) => mips.slice(from, from + GROUND_LEVELS).forEach((texels, level) => {
        const side = NEIGHBOUR_SIDE >> level;
        gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, level, 0, 0, 6 * g.slot + f, side, side, 1, gl.RGBA, gl.UNSIGNED_BYTE, texels);
      }));
      this.grounds.in[g.slot] = g.of;
      gl.activeTexture(gl.TEXTURE0);
    }
    return this.grounds !== null;
  }
  /** How the eye takes the sky now: its exposure for a day (the planet's), how far it has opened; none till it has seen it. */
  eyeNow(): { exposure: number; adapt: number } | null {
    return this.view.air ? { exposure: this.view.air.globe.exposure, adapt: this.adapt } : null;
  }
  /** What the land round the eye reflects of the light on the whole (glTrial.ts: its colours', light.ts reflects), for the eye's meter. */
  landReflects = 0.2;
  /**
   * A room the eye is in (the puddle jumper's cabin: camera/jumperHere.ts `cabinFor`): how much of what it sees is the room (0: none, 1: all), the light
   * of its own lamps there (lux), the share of the day's light on level ground its openings let in. The eye metered by it as much: it adapts indoors.
   */
  room: { share: number; lux: number; day: number; /** Its lamps on their way up: the eye closes with them. */ lighting?: boolean } = { share: 0, lux: 0, day: 0 };
  /**
   * The lamps' light on the land before him, as a share of the Sun's light, by colour (glTrial.ts: his flashlight's pool, torch.ts torchPool; the gate's light
   * where he is, gateWorld.ts poolAt), for the eye's meter: the eye closing for them as for any light in view.
   */
  lampLight: readonly number[] = [0, 0, 0];
  /** The light the weather's fog and its dust give back where the eye is (glTrial.ts: the land's light there, white, and as the dust's colour), as the scene counts light. */
  mistLight: { fog: readonly number[]; dust: readonly number[] } = { fog: [0, 0, 0], dust: [0, 0, 0] };
  /**
   * The sky's own colour over the horizon, as its meter last read it (its upper row's mean, any scale): what the land's shade is lit by (light.ts
   * shadedBy, the owner's request, 2026-12-11). Null till it has read it, and where the card draws no floats.
   */
  skyLight: [number, number, number] | null = null;

  /**
   * The planet from afar in the season it is now (cover.ts turnedNow), as the land near one has it (glTrial.ts: the same moment of its year): no disc of another season's
   * colours under whoever flies. Worked out again as its year goes on.
   */
  private turned: Own['turned'] = null;
  /** Every cover's tones now, each half of the planet's (cover.ts tonesNow, as the near land's: glTrial.ts), for its land from afar: once a season's step. */
  private tones: Own['tones'] = null;
  private tonesNow(): Float32Array {
    const at = season.phase - 0.25 - LAG;
    if (!this.tones || this.tones.at !== at || this.tones.of !== ENV) this.tones = { at, of: ENV, now: tonesNow(ENV, SEED, at, this.tones?.now) as Float32Array<ArrayBuffer> };
    return this.tones.now;
  }
  private turnedNow(): Float32Array {
    const at = season.phase - 0.25 - LAG;
    if (!this.turned || this.turned.at !== at || this.turned.of !== ENV)
      this.turned = { at, of: ENV, now: turnedNow(tonesNow(ENV, SEED, at), tonesNow(ENV, SEED, 0), Math.cos(2 * Math.PI * at), this.turned?.now) };
    return this.turned.now;
  }

  /** The map's heights to the float (the planet terrain is made from them: terrain.ts), where the card can read them so between their cells. */
  private readonly exact: boolean;
  constructor(gl: WebGL2RenderingContext, program: (gl: WebGL2RenderingContext, vs: string, fs: string) => Made) {
    this.gl = gl;
    this.exact = !!gl.getExtension('OES_texture_float_linear');
    this.made = program(gl, VS, FS);
    const viewTex = gl.createTexture()!;
    gl.activeTexture(gl.TEXTURE0 + SKY_VIEW_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, viewTex);
    // (Its light as it is, where the card can draw in floats, with its small copies for the eye's meter; else as the eye takes it, 0 to 1.)
    const fine = (this.fine = !!gl.getExtension('EXT_color_buffer_float'));
    if (fine) gl.texStorage2D(gl.TEXTURE_2D, METER_LEVEL + 1, gl.RGBA16F, SKY_VIEW.wide, SKY_VIEW.high);
    else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, SKY_VIEW.wide, SKY_VIEW.high, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    // (All the way round: its first column next to its last.)
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
    const viewFbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, viewFbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, viewTex, 0);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.activeTexture(gl.TEXTURE0);
    this.view = { made: program(gl, VS, VIEW_FS), tex: viewTex, fbo: viewFbo, air: null, eclipsed: 0, drawnAt: 1 };
    if (fine) {
      this.airPrograms = { many: program(gl, VS, MANY_FS), light: program(gl, VS, SKY_LIGHT_FS(AIR_GLSL)) };
      const meterFbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, meterFbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, viewTex, METER_LEVEL);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      const buffer = gl.createBuffer()!;
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, buffer);
      gl.bufferData(gl.PIXEL_PACK_BUFFER, METER_SIDE[0] * METER_SIDE[1] * 16, gl.STREAM_READ);
      gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
      this.meter = { fbo: meterFbo, buffer, fence: null, read: new Float32Array(METER_SIDE[0] * METER_SIDE[1] * 4), at: 0, beats: 0, asked: 1, scale: 0 };
    }
    this.vao = gl.createVertexArray()!;
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    if (fine) {
      const tex = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE0 + FAR_AIR_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, AIR_FAR_TABLE.around, AIR_FAR_ROWS);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.activeTexture(gl.TEXTURE0);
      this.farAir = { made: program(gl, VS, AIR_FAR_FS(WORLD_GLSL, AIR_GLSL)), tex, fbo, of: null, reach: [0, 1], drawnAt: 1 };
    }
    const own = this.fresh();
    this.tables = own.tables;
    this.lightTable = own.lightTable;
    this.many = own.many;
    // (No clouds in Play in 3D for now: the 2D game's, drawn here into two pictures of the sky ahead and behind, taken out, the owner's request,
    // 2026-12-11.)
  }

  /** The programs that make an air's tables on the card, where it draws floats: the light scattered many times, the sky's light on the land. */
  private readonly airPrograms: { many: Made; light: Made } | null = null;
  /** The air between the eye and the land below it, for which eye it was last drawn, its nearest and farthest, how open the eye was (airTable.ts); none, no floats. */
  private farAir: { made: Made; tex: WebGLTexture; fbo: WebGLFramebuffer; of: Aloft | null; reach: [number, number]; drawnAt: number } | null = null;
  /** It drawn for this eye, from high enough, on a world with air. */
  private drawFarAir(air: Aloft) {
    const t = this.farAir;
    if (!t) return;
    t.of = null;
    if (air.high < AIR_FAR_FROM || air.space <= 0 || !(air.globe.air.top > 0)) return;
    const gl = this.gl;
    t.of = air;
    t.reach = airReach(air.y, RADIUS).map(Math.log2) as [number, number];
    t.drawnAt = air.globe.exposure * this.adapt;
    gl.bindFramebuffer(gl.FRAMEBUFFER, t.fbo);
    gl.viewport(0, 0, AIR_FAR_TABLE.around, AIR_FAR_ROWS);
    gl.useProgram(t.made.p);
    this.setGlobe(t.made, air, 'raw');
    if (t.made.u.u_farAir) gl.uniform4f(t.made.u.u_farAir, ...t.reach, t.drawnAt, 1);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
  }
  /** A world's, none of it made yet but its tables' room. */
  fresh(): SkyWorld {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0);
    const table = (w: number, h: number) => {
      const tex = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.RGBA16F, w, h);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D, k, v);
      return tex;
    };
    const into = (tex: WebGLTexture) => {
      const fbo = gl.createFramebuffer()!;
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      return fbo;
    };
    const made = this.airPrograms;
    const light = table(SKY_LIGHT.sun, SKY_LIGHT.high);
    const many = made && table(MANY, MANY);
    return {
      tables: { through: table(TABLE.sun, TABLE.high), of: null },
      map: null,
      tiles: null,
      lightTable: { made: made?.light ?? null, tex: light, fbo: made && into(light), of: null, values: null },
      many: made && { made: made.many, tex: many!, fbo: into(many!), of: null },
      turned: null,
      tones: null,
    };
  }
  /** What it keeps of the world it has drawn taken out, another's put in its stead: its own again once put back. */
  swap(own: SkyWorld): SkyWorld {
    const was: SkyWorld = { tables: this.tables, map: this.map, tiles: this.tiles, lightTable: this.lightTable, many: this.many, turned: this.turned, tones: this.tones };
    [this.tables, this.map, this.tiles, this.lightTable, this.many, this.turned, this.tones] = [own.tables, own.map, own.tiles, own.lightTable, own.many, own.turned, own.tones];
    return was;
  }
  /** A world's own given the card a part at a time (`part`, 0 to 2), before it is first drawn: its air's tables, its map, its tiles' room. */
  warm(part: number, air: Aloft) {
    if (part === 0) this.airTables(air);
    else if (part === 1) this.bindMap(planetMade());
    else this.bindTiles(null);
  }
  /** All a world's holds on the card let go. */
  letGo(w: SkyWorld) {
    const gl = this.gl;
    for (const tex of [w.tables.through, w.map?.tex, w.map?.water, w.map?.climate, w.tiles?.atlas, w.tiles?.where, w.lightTable?.tex, w.many?.tex]) if (tex) gl.deleteTexture(tex);
    for (const fbo of [w.lightTable?.fbo, w.many?.fbo]) if (fbo) gl.deleteFramebuffer(fbo);
  }
  /** Another world's land about to be drawn (glTrial.ts otherDrawn): its dust, how much of its sun is hidden there; what puts the page's back. */
  lit(dust: readonly [number, number] | null, eclipsed: number): () => void {
    const was = [this.dust, this.view.eclipsed] as const;
    [this.dust, this.view.eclipsed] = [dust, eclipsed];
    return () => void ([this.dust, this.view.eclipsed] = was);
  }
  /** Over to another world, its frame the eye's from now on: the eye as open as it was (its exposure is each world's own), then settling to its own reading there. */
  carried(exposureWas: number, exposure: number) {
    this.adapt *= exposureWas / exposure;
    this.settling = SETTLE.for;
  }

  /**
   * The sky seen from the eye (`air`: where it is, its height, the planet's air and light then: docs/REAL_SKY_PLAN.md phase 3), worked out into its
   * picture, which all that fades into the sky reads (SKY_GLSL skyAlong). Each beat, before anything is drawn: it leaves no framebuffer bound.
   */
  /**
   * The sky's light on level ground `high` up (radii), a body's height's sine `sun` there, per unit of its light (skyLight.ts SKY_LIGHT_GLSL's reading,
   * from its table as the card made it for the air `air`); none till it is made for it (an old card draws no floats: never).
   */
  skyLightOn(air: GlobeNow['air'], high: number, sun: number): [number, number, number] | null {
    const t = this.lightTable;
    if (!t?.values || t.of !== air) return null;
    const x = (0.5 + 0.5 * Math.sign(sun) * Math.sqrt(Math.min(1, Math.abs(sun)))) * (SKY_LIGHT.sun - 1);
    const y = Math.sqrt(Math.min(1, Math.max(0, high / air.top))) * (SKY_LIGHT.high - 1);
    const [i, j] = [Math.min(SKY_LIGHT.sun - 2, Math.floor(x)), Math.min(SKY_LIGHT.high - 2, Math.floor(y))];
    const [fx, fy] = [x - i, y - j];
    const v = (ii: number, jj: number, c: number) => t.values![(jj * SKY_LIGHT.sun + ii) * 4 + c]!;
    const at = (c: number) => (v(i, j, c) * (1 - fx) + v(i + 1, j, c) * fx) * (1 - fy) + (v(i, j + 1, c) * (1 - fx) + v(i + 1, j + 1, c) * fx) * fy;
    return [at(0), at(1), at(2)];
  }
  /** The sky's light table as it was made (four numbers a pixel), for the shot helper's check against skyLight.ts's twin; none till it is. */
  skyLightRead(): Float32Array | null {
    const made = this.lightTable;
    if (!made?.of) return null;
    if (!made.fbo) return made.values;
    const gl = this.gl;
    const out = new Float32Array(SKY_LIGHT.sun * SKY_LIGHT.high * 4);
    gl.bindFramebuffer(gl.FRAMEBUFFER, made.fbo);
    gl.readPixels(0, 0, SKY_LIGHT.sun, SKY_LIGHT.high, gl.RGBA, gl.FLOAT, out);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return out;
  }
  see(air: Aloft, sky: SkyNow) {
    const gl = this.gl;
    const { made, fbo } = this.view;
    this.view.air = air;
    this.view.eclipsed = sky.eclipsed;
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.vao);
    this.airTables(air);
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.viewport(0, 0, SKY_VIEW.wide, SKY_VIEW.high);
    gl.useProgram(made.p);
    this.setGlobe(made, air, 'raw');
    this.dimmed(made);
    // (As it is, exposed for the eye as it has adapted (a moonless night's light, exposed for a day's, is too faint for half floats); or, an old card, as the
    // eye takes it, its adaptation by the sun's height.)
    this.view.drawnAt = this.adapt;
    if (made.u.u_view) gl.uniform2f(made.u.u_view, air.globe.exposure * this.adapt, this.fine ? 0 : 1);
    if (made.u.u_adapted && !this.fine) gl.uniform2f(made.u.u_adapted, this.adapt, SUN_CD / (air.globe.exposure * this.adapt));
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    this.drawFarAir(air);
    gl.bindVertexArray(null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.metered(air, sky);
  }
  /** What a world's air's own tables are once made for it (`see`), on the card: none of them on one that draws no floats. Leaves a framebuffer bound. */
  airTables(air: Aloft) {
    const gl = this.gl;
    gl.disable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.vao);
    // The light scattered many times, once for each air (its program then the only one drawing into it, its own table unread).
    const many = this.many;
    if (many && many.of !== air.globe.air) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, many.fbo);
      gl.viewport(0, 0, MANY, MANY);
      gl.useProgram(many.made.p);
      this.setGlobe(many.made, air, 'raw');
      if (many.made.u.u_manyOn) gl.uniform1f(many.made.u.u_manyOn, 0);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      many.of = air.globe.air;
    }
    // The sky's light on the land, once for each air, from the light scattered many times made above (skyLight.ts; docs/real-sky-plan/05): the star
    // overhead the planet's top and as 1, no moon, no glow of its own (the place is moved round the planet in its place, its star's light added after).
    const table = this.lightTable;
    if (table?.made && table.fbo && many && many.of === air.globe.air && table.of !== air.globe.air) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, table.fbo);
      gl.viewport(0, 0, SKY_LIGHT.sun, SKY_LIGHT.high);
      gl.useProgram(table.made.p);
      this.setGlobe(table.made, air, 'raw');
      const u = table.made.u;
      if (u.u_sunAt) gl.uniform3f(u.u_sunAt, 0, 1, 0);
      if (u.u_star) gl.uniform3f(u.u_star, 1, 1, 1);
      if (u.u_bodyLight) gl.uniform4f(u.u_bodyLight, 0, 0, 0, 0);
      if (u.u_airglow) gl.uniform3f(u.u_airglow, 0, 0, 0);
      if (u.u_manyOn) gl.uniform1f(u.u_manyOn, 1);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      table.of = air.globe.air;
      // (Read back once, for the land's light worked out each beat where the eye is: skyLightOn.)
      table.values = new Float32Array(SKY_LIGHT.sun * SKY_LIGHT.high * 4);
      gl.readPixels(0, 0, SKY_LIGHT.sun, SKY_LIGHT.high, gl.RGBA, gl.FLOAT, table.values);
    }
  }

  /**
   * The eye's meter: the sky seen from it averaged (its picture's small copies, the upper half of the sky: the land under it covers the rest), read back a beat or
   * two later; the eye opening for the dusk and the night (a power of how much darker the sky is than a low sun's, ADAPT: not all the way, the night stays
   * dark), quickly as the light grows, slowly as it fades. Without floats, by the sun's height (the 2D's).
   */
  private metered(air: Aloft, sky: SkyNow) {
    const gl = this.gl;
    const now = performance.now();
    const dt = Math.min(1, Math.max(0, (now - (this.meter?.at ?? now)) / 1000));
    const altitude = (Math.asin(Math.min(1, Math.max(-1, air.up.reduce((s, c, i) => s + c * air.globe.sun[i]!, 0)))) * 180) / Math.PI;
    let want = 1 + 1.5 * (1 - smooth(-2, 12, altitude)) + 4 * (1 - smooth(-12, -1, altitude));
    const meter = this.meter;
    if (meter) {
      meter.at = now;
      gl.bindTexture(gl.TEXTURE_2D, this.view.tex);
      gl.generateMipmap(gl.TEXTURE_2D);
      if (meter.fence) {
        const state = gl.clientWaitSync(meter.fence, 0, 0);
        if (state === gl.ALREADY_SIGNALED || state === gl.CONDITION_SATISFIED) {
          gl.deleteSync(meter.fence);
          meter.fence = null;
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, meter.buffer);
          gl.getBufferSubData(gl.PIXEL_PACK_BUFFER, 0, meter.read);
          gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
          meter.scale = meter.asked;
        }
      }
      // (Every few beats: it changes slowly.)
      if (!meter.fence && meter.beats++ % 6 === 0) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, meter.fbo);
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, meter.buffer);
        gl.readPixels(0, 0, METER_SIDE[0], METER_SIDE[1], gl.RGBA, gl.FLOAT, 0);
        meter.asked = this.view.drawnAt;
        gl.bindBuffer(gl.PIXEL_PACK_BUFFER, null);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        meter.fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      }
      // (Its upper row: the sky over the horizon; its lower: under it, what the air there sends the eye; as it would be for a day's eye.)
      const row = (j: number) => {
        let sum = 0;
        for (let i = 0; i < METER_SIDE[0]; i++) sum += lum(meter.read.subarray((METER_SIDE[0] * j + i) * 4));
        return sum / METER_SIDE[0] / meter.scale;
      };
      const g = air.globe;
      const mu = air.up.reduce((s, c, i) => s + c * g.sun[i]!, 0);
      // (The land and the clouds under the eye in the sun; from far off, the planet's day side as a whole.)
      const lit = Math.max(0, mu + (0.5 - mu) * smooth(100_000, 3_000_000, air.high));
      const ground = (g.exposure * lum(sunLeft(g.air, 0, lit).map((c, i) => c * g.star[i]!)) * lit * (0.12 + 0.5 * g.cover)) / Math.PI;
      // (And its other suns', each through the air its own way, as much as is not hidden.)
      const others = g.suns.reduce((sum, o) => {
        const up = air.up.reduce((s, c, i) => s + c * o.way[i]!, 0);
        return sum + g.exposure * lum(sunLeft(g.air, Math.max(0, air.y / RADIUS), up).map((c, i) => c * g.star[i]! * o.light[i]!)) * (1 - o.hidden);
      }, 0);
      const sun = g.exposure * lum(sunThroughEye(air).map((c, i) => c * g.star[i]!)) * (1 - 0.98 * this.view.eclipsed) + others;
      // (Once it has read the sky at all: black over space.)
      // (The land round the eye on foot, as its light lights it there (light.ts starLight's: the star's through the air on level ground, the sky's),
      // times what it reflects on the whole (landReflects), over pi, exposed for a day's eye.)
      const sunHere = Math.max(0, mu);
      const skyHere = this.skyLightOn(g.air, 0, mu) ?? [0, 0, 0];
      const landLit = sunLeft(g.air, 0, mu).map((c, i) => g.star[i]! * (1 - this.view.eclipsed) * (c * sunHere + skyHere[i]!));
      // (And every moon's, its own way through the air there: by night the land's light.)
      // (And the night's own light, the airglow's and the stars'; and the lamps' light in view, his flashlight's and the gate's, the eye closing for it.)
      for (let i = 0; i < 3; i++) landLit[i]! += g.night[i]! + this.lampLight[i]!;
      for (const m of g.bodyLights) {
        const up = Math.max(-1, Math.min(1, air.up.reduce((s, c, i) => s + c * m.at[i]!, 0)));
        const left = sunLeft(g.air, 0, up);
        const sky = this.skyLightOn(g.air, 0, up) ?? [0, 0, 0];
        for (let i = 0; i < 3; i++) landLit[i]! += g.star[i]! * m.light[i]! * (left[i]! * Math.max(0, up) + sky[i]!);
      }
      const land = (g.exposure * this.landReflects * lum(landLit)) / Math.PI;
      // (The giant's disc in the sky the eye meters, as much as it is up: its light over 2 pi, its mean radiance over its disc times its share of the sky's
      // half (its light is pi (R/d)² times that radiance); through the air its way. Its disc is not in the sky's picture: without it, a full giant 44 degrees
      // wide lit the land as an overcast day while the eye stayed open for that land, the giant blown white.)
      // (And so the system's other planets' discs, too small to matter but when one is near and bright.)
      const giant = g.bodyLights.filter((b) => b.kind === 'giant' || b.kind === 'planet').reduce((sum, b) => {
        const up = air.up.reduce((s, c, i) => s + c * b.at[i]!, 0);
        return sum + (g.exposure * lum(sunLeft(g.air, Math.max(0, air.y / RADIUS), up).map((c, i) => c * g.star[i]! * b.light[i]!)) * smooth(-0.1, 0.1, up)) / (2 * Math.PI);
      }, 0);
      // (And the aurora's light over the sky, as the land under it sees it: aurora.ts auroraOnLand.)
      const aurora = g.aurora ? g.exposure * lum(g.aurora.sky) : 0;
      // (Out in space, past FAR_FROM of the planet's radii (docs/real-sky-plan/10 phase 6): no longer the planet under the eye filling its view, but the
      // brightest disc in view, the planet's or one of its system's others', as bright as its day side is on the whole and as much as it is big enough to
      // look at (a degree and a half across all of it); and the sun's light where the eye is.)
      const disc = (p: SkyPlanet) => (g.exposure * lum(p.light.map((c, i) => c * g.star[i]!))) / (Math.PI * Math.sin(p.wide) ** 2) * smooth(DISC_SEEN[0], DISC_SEEN[1], p.wide);
      const out = sky.sunLight !== undefined && RADIUS + air.y > FAR_FROM * RADIUS;
      this.inSpace = out;
      // (The sun still as some of it always in view (SUN_IN_VIEW): the eye some 15 times a day's wherever one looks, the stars, which want it some thousands
      // of times, not seen. Without it the eye opened for the dark and a sunlit part of the jumper in view, which the meter does not read, was blown white:
      // what holds the eye there is the owner's to choose, 2026-12-15.)
      if (meter.scale > 0 && out) want = eyeFor({ sky: row(METER_SIDE[1] - 1) + aurora, below: 0, ground: Math.max(0, ...(sky.planets ?? []).map(disc)), land, sun: sun * (sky.sunLight ?? 1) }, air.high, SUN_CD / g.exposure);
      // (Nearer, a moon big in view as bright as it is, as a planet's disc out there: near one, the eye was left open for black space and the moon blown
      // white, docs/real-sky-plan/11 phase 1.)
      else if (meter.scale > 0) want = eyeFor({ sky: row(METER_SIDE[1] - 1) + giant + aurora, below: row(0), ground: Math.max(ground, ...(sky.planets ?? []).filter((p) => p.moon !== undefined).map(disc)), land, sun }, air.high, SUN_CD / g.exposure);
      // (In a room, as much as it sees of it: its walls' light (what they reflect, some 0.25, of its lamps' and of the day its openings let in) in the
      // meter's units, as the land's; the eye by its threshold of seeing there as anywhere.)
      if (meter.scale > 0 && this.room.share > 0) {
        // (Out in space, the day its openings let in the sun's own where it is (sunLight), not the land's under it: there at night, the eye was left
        // open in a sunlit cabin, all of it blown white, a moon most: docs/real-sky-plan/11 phase 1.)
        const day = sky.sunLight !== undefined ? lum(sunThroughEye(air).map((c, i) => c * g.star[i]!)) * sky.sunLight * (1 - 0.98 * this.view.eclipsed) : lum(landLit);
        const walls = (g.exposure * 0.25 * (this.room.lux / SUN_CD + this.room.day * day)) / Math.PI;
        // (Its walls round the eye whatever its height: from high up, not the planet below, docs/jumper-plan/12 phase 1.)
        const inside = eyeFor({ sky: walls, below: 0, ground: 0, land: walls, sun: 0 }, 0, SUN_CD / g.exposure);
        want = Math.exp(Math.log(want) + (Math.log(inside) - Math.log(want)) * this.room.share);
      }
      // (High up, the stars as bright as a dark eye would see them at least so much (STARS_IN_SPACE), by the eye as it is set but for the sun's veil:
      // looking at the sun, as the eye closes, they go with it.)
      this.starsLift = meter.scale > 0 ? Math.max(1, (STARS_IN_SPACE * eyeFor(DARK, air.high, SUN_CD / g.exposure)) / want) ** smooth(STARS_RISE[0], STARS_RISE[1], air.high) : 1;
      // (Out in space, the sun where the eye looks: its glare's veil there closing the eye, a cabin's walls round it or not (sunVeil). From the ground as
      // before.)
      if (meter.scale > 0 && sky.sunLight !== undefined && this.lookWay) {
        const veil = sunVeil(sun * sky.sunLight * this.sunSeen, Math.acos(Math.max(-1, Math.min(1, this.lookWay.reduce((s, c, i) => s + c * sky.sun[i]!, 0)))));
        if (veil > 0) want = Math.min(want, eyeFor({ sky: veil, below: veil, ground: 0, land: veil, sun: 0 }, air.high, SUN_CD / g.exposure));
      }
      // (The sky's colour over the horizon, for the land's shade.)
      if (meter.scale > 0) {
        const top = METER_SIDE[0] * (METER_SIDE[1] - 1) * 4;
        const mean = (c: number) => Array.from({ length: METER_SIDE[0] }, (_, i) => meter.read[top + i * 4 + c]!).reduce((sum, v) => sum + v, 0) / METER_SIDE[0];
        const rgb: [number, number, number] = [mean(0), mean(1), mean(2)];
        this.skyLight = rgb.every((c) => Number.isFinite(c) && c >= 0) ? rgb : null;
      }
    }

    // (Let go once the ship is over: to its own reading slowly, as an eye settles, so that two pages metering a little differently never show it.)
    if (this.held !== null) this.settling = SETTLE.for;
    const k = 1 - Math.exp(-dt / (this.held === null && this.settling > 0 ? SETTLE.tau : want < this.adapt ? (this.room.lighting && this.room.share > 0.5 ? 0.18 : 0.3) : 0.9));
    if (this.held === null) this.settling = Math.max(0, this.settling - dt);
    const exposure = this.view.air?.globe.exposure;
    if (this.held !== null && exposure) this.adapt = this.held / exposure;
    else this.adapt = Math.exp(Math.log(this.adapt) + (Math.log(want) - Math.log(this.adapt)) * (this.adapt === 1 && dt === 0 ? 1 : k));
  }

  /** The giant's place and face for the sky's program (none: its u_giant.w 0). */
  private giantUniforms(u: Made['u'], giant: SkyGiant | null) {
    const gl = this.gl;
    if (!u.u_giant) return;
    gl.uniform4f(u.u_giant, ...((giant ? [...giant.at, giant.wide] : [0, 0, 0, 0]) as [number, number, number, number]));
    if (!giant) return;
    const { face } = giant;
    gl.uniform3fv(u.u_giantAxis!, giant.axis);
    gl.uniform3fv(u.u_giantMeridian!, giant.meridian);
    gl.uniform4fv(u.u_giantHome!, giant.home);
    const air = face.air;
    if (u.u_giantAir) gl.uniform4fv(u.u_giantAir, air ? [air.height, air.depth, air.rayleigh, air.g] : [0.01, 0, 0, 0]);
    if (air && u.u_giantHaze) gl.uniform3fv(u.u_giantHaze, air.haze);
    if (air && u.u_giantAbsorb) gl.uniform3fv(u.u_giantAbsorb, air.absorb);
    const bands = face.bands.slice(0, GIANT_BANDS);
    gl.uniform4fv(u.u_bands!, bands.flatMap((b) => [b.top, ...b.albedo]));
    gl.uniform1i(u.u_bandCount!, bands.length);
    gl.uniform4fv(u.u_spot!, face.spot ? [face.spot.lat, face.spot.lon, face.spot.w, face.spot.h] : [0, 0, 0, 0]);
    if (face.spot) gl.uniform3fv(u.u_spotAlbedo!, face.spot.albedo);
    const rings = face.rings;
    const ringlets = rings ? rings.ringlets.slice(0, RINGLETS) : [];
    gl.uniform4fv(u.u_rings!, rings ? [rings.inner, rings.outer, ringlets.length, 0] : [0, 0, 0, 0]);
    if (rings) {
      gl.uniform3fv(u.u_ringAlbedo!, rings.albedo);
      if (ringlets.length) gl.uniform4fv(u.u_ringlets!, ringlets.flatMap((l) => [l.from, l.to, l.opacity, l.shade]));
    }
  }

  /** The sun's light as much as a moon leaves of it (what the air sends the eye is all its light): a solar eclipse seen from where the eye is. */
  private dimmed({ u }: Made) {
    const air = this.view.air;
    if (u.u_star && air) this.gl.uniform3fv(u.u_star, air.globe.star.map((c) => c * (1 - 0.98 * this.view.eclipsed)));
  }

  /** The planet's tables for this moment, on their units. */
  private setTables(globe: GlobeNow) {
    const gl = this.gl;
    const put = (unit: number, tex: WebGLTexture, w: number, h: number, data: Float32Array | null) => {
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      if (!data) return;
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, w, h, gl.RGBA, gl.FLOAT, data);
    };
    const { of } = this.tables;
    // (Each world's air's own: made once and never again, the next world's sunsets had the first one's air.)
    put(GLOBE_UNITS[0], this.tables.through, TABLE.sun, TABLE.high, of === globe.air ? null : massTable(globe.air));
    // The sky's light on the land (skyLight.ts), on the unit the 2D's day table had: the card's, made for each air in see(); without floats, its twin worked
    // out here once an air (some 1024 places of the sky over the land, each its own ways: a second or so, once).
    const light = this.lightTable!;
    if (!light.made && light.of !== globe.air) {
      const values = new Float32Array(SKY_LIGHT.sun * SKY_LIGHT.high * 4);
      const many = manyTable(globe.air);
      for (let j = 0; j < SKY_LIGHT.high; j++)
        for (let i = 0; i < SKY_LIGHT.sun; i++) values.set([...skyLightAt(globe.air, skyLightHigh(j, globe.air.top), skyLightSun(i), many), 1], (j * SKY_LIGHT.sun + i) * 4);
      put(GLOBE_UNITS[1], light.tex, SKY_LIGHT.sun, SKY_LIGHT.high, values);
      [light.of, light.values] = [globe.air, values];
    } else put(GLOBE_UNITS[1], light.tex, SKY_LIGHT.sun, SKY_LIGHT.high, null);
    this.tables.of = globe.air;
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The planet's map on its unit, made the first time, filled once the planet is. */
  private bindMap(planet: Planet | null) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE0 + GLOBE_UNITS[2]);
    if (!this.map) {
      this.map = { tex: gl.createTexture()!, water: gl.createTexture()!, climate: gl.createTexture()!, of: null };
      for (const [tex, unit, first] of [
        [this.map.tex, GLOBE_UNITS[2], [500, 10, 1, 0]],
        [this.map.water, WATER_UNITS[0], [DRY, 0, 0, 0]],
        [this.map.climate, CLIMATE_UNIT, [8, 0.14, 0.5, 1]],
      ] as const) {
        gl.activeTexture(gl.TEXTURE0 + unit);
        gl.bindTexture(gl.TEXTURE_CUBE_MAP, tex);
        for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_CUBE_MAP, k, v);
        for (let f = 0; f < 6; f++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, 0, tex === this.map.tex && this.exact ? gl.RGBA32F : gl.RGBA16F, 1, 1, 0, gl.RGBA, gl.FLOAT, new Float32Array(first));
      }
    }
    const fill = (tex: WebGLTexture, unit: number, values: Float32Array) => {
      const size = planet!.map.size;
      gl.activeTexture(gl.TEXTURE0 + unit);
      gl.bindTexture(gl.TEXTURE_CUBE_MAP, tex);
      for (let f = 0; f < 6; f++) gl.texImage2D(gl.TEXTURE_CUBE_MAP_POSITIVE_X + f, 0, tex === this.map!.tex && this.exact ? gl.RGBA32F : gl.RGBA16F, size, size, 0, gl.RGBA, gl.FLOAT, values.subarray(f * size * size * 4, (f + 1) * size * size * 4));
    };
    if (planet && this.map.of !== planet) {
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      fill(this.map.tex, GLOBE_UNITS[2], planet.map.cells);
      fill(this.map.water, WATER_UNITS[0], planet.map.wet);
      fill(this.map.climate, CLIMATE_UNIT, planet.map.climate);
      this.map.of = planet;
    }
    gl.activeTexture(gl.TEXTURE0 + GLOBE_UNITS[2]);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.tex);
    gl.activeTexture(gl.TEXTURE0 + WATER_UNITS[0]);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.water);
    gl.activeTexture(gl.TEXTURE0 + CLIMATE_UNIT);
    gl.bindTexture(gl.TEXTURE_CUBE_MAP, this.map.climate);
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The map's finer levels: each tile the planet's levels hold, on the graphics card in its slot, and the slot in the grid of its level and face. */
  private tiles: Own['tiles'] = null;
  private bindTiles(planet: Planet | null) {
    const gl = this.gl;
    const [atlasUnit, whereUnit] = TILE_UNITS;
    if (!this.tiles) {
      const [atlas, where] = [gl.createTexture()!, gl.createTexture()!];
      // (The land's tiles, then their water's, then its rivers for the land near one (globeMap.ts NEAR): SLOTS layers each.)
      gl.activeTexture(gl.TEXTURE0 + atlasUnit);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, atlas);
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, this.exact ? gl.RGBA32F : gl.RGBA16F, TILE_SIDE, TILE_SIDE, TILE_LAYERS * SLOTS);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
      gl.activeTexture(gl.TEXTURE0 + whereUnit);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, where);
      // (Nothing anywhere at first: WebGL's textures start at nought.)
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 1, gl.R8UI, WHERE_SIDE, WHERE_SIDE, LEVELS * 6);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
      this.tiles = { atlas, where, shown: new Array(SLOTS).fill(null) };
    }
    const t = this.tiles;
    gl.activeTexture(gl.TEXTURE0 + atlasUnit);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, t.atlas);
    gl.activeTexture(gl.TEXTURE0 + whereUnit);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, t.where);
    if (planet) {
      // (On the unit of the grid of where each is.)
      const mark = (h: LodTile, slot: number) => {
        gl.activeTexture(gl.TEXTURE0 + whereUnit);
        gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, h.key.i, h.key.j, (h.key.level - 1) * 6 + h.key.face, 1, 1, 1, gl.RED_INTEGER, gl.UNSIGNED_BYTE, new Uint8Array([slot]));
      };
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
      planet.lod.slots.forEach((h, slot) => {
        const was = t.shown[slot];
        if (was === h) return;
        if (was) mark(was, 0);
        if (h) {
          gl.activeTexture(gl.TEXTURE0 + atlasUnit);
          gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, slot, TILE_SIDE, TILE_SIDE, 1, gl.RGBA, gl.FLOAT, h.data);
          for (let k = 1; k < TILE_LAYERS; k++) {
            const each = TILE_SIDE * TILE_SIDE * WET;
            const layer = h.water && h.water.length >= k * each ? h.water.subarray((k - 1) * each, k * each) : k === 1 ? NO_WATER : NO_RIVERS;
            gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, k * SLOTS + slot, TILE_SIDE, TILE_SIDE, 1, gl.RGBA, gl.FLOAT, layer);
          }
          mark(h, slot + 1);
        }
        t.shown[slot] = h;
      });
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    }
    gl.activeTexture(gl.TEXTURE0);
  }

  /** The map and its finer levels' tiles bound, for a program in use that reads them alone (terrainGlsl.ts MAKER_FS; glLandOnce.ts FS_PACK's vertex shader, its climate's year). */
  setLand({ u }: Made) {
    const gl = this.gl;
    const planet = planetMade();
    this.bindMap(planet);
    this.bindTiles(planet);
    if (u.u_map) gl.uniform1i(u.u_map, GLOBE_UNITS[2]);
    if (u.u_tiles) gl.uniform1i(u.u_tiles, TILE_UNITS[0]);
    if (u.u_where) gl.uniform1i(u.u_where, TILE_UNITS[1]);
    if (u.u_climate) gl.uniform1i(u.u_climate, CLIMATE_UNIT);
    if (u.u_water) gl.uniform1i(u.u_water, WATER_UNITS[0]);
    this.setLevels(u, planet);
    if (u.u_toMap) gl.uniformMatrix3fv(u.u_toMap, false, planet ? planet.turn : [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    if (u.u_land) gl.uniform3f(u.u_land, planet?.sea ?? -320, planet?.ridges ?? 1, (planet?.map.land.lapse ?? 6.5) / 1000);
    if (u.u_sea) gl.uniform1f(u.u_sea, planet?.sea ?? -320);
  }

  /** Its map's finer levels, how far each reaches and how much of it shows (globeGlsl.ts mapAt), for a program in use. */
  private setLevels(u: Made['u'], planet: Planet | null) {
    const gl = this.gl;
    const lod = planet?.lod;
    if (u.u_fade && lod) gl.uniform4fv(u.u_fade, lod.fades);
    if (u.u_mapFocus) gl.uniform3fv(u.u_mapFocus, lod ? lod.focus : [0, 1, 0]);
    if (u.u_levelReach) gl.uniform4fv(u.u_levelReach, lod ? lod.reach : [0, 0, 0, 0]);
    if (u.u_levelSeen) gl.uniform4fv(u.u_levelSeen, lod ? lod.seen : [0, 0, 0, 0]);
  }
  /** What GLOBE_GLSL needs, for a program in use: the planet as the eye has it (null: on the ground, none of it shows). */
  setGlobe({ u }: Made, aloft: Aloft | null, as: 'raw' | 'seen' = 'seen') {
    // (A program of the air alone, the light scattered many times', may not read the eye's u_globe.)
    if (!u.u_globe && !u.u_airs) return;
    const gl = this.gl;
    // (Two samplers are never left on one unit with another kind of texture.)
    if (u.u_through) gl.uniform1i(u.u_through, GLOBE_UNITS[0]);
    if (u.u_skyLight) gl.uniform1i(u.u_skyLight, GLOBE_UNITS[1]);
    if (u.u_frame) gl.uniformMatrix3fv(u.u_frame, false, (aloft ? frameAt(aloft.up) : frameAt([0, 1, 0])).flat());
    // (An airless world's dust lights its land from high up as the other pages' ball of it: from DUST_FROM to DUST_TO of its radius up.)
    if (u.u_dust) gl.uniform3f(u.u_dust, this.dust?.[0] ?? 0, this.dust?.[1] ?? 0, this.dust && aloft ? smooth(DUST_FROM * RADIUS, DUST_TO * RADIUS, aloft.y) : 0);
    if (u.u_farAirs) {
      const t = this.farAir;
      gl.activeTexture(gl.TEXTURE0 + FAR_AIR_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, t?.tex ?? null);
      gl.activeTexture(gl.TEXTURE0);
      gl.uniform1i(u.u_farAirs, FAR_AIR_UNIT);
      // (Its light holds the eye's opening as it was drawn; the land's program gives it its own, u_globe.z.)
      gl.uniform4f(u.u_farAir!, ...(t?.reach ?? ([0, 1] as const)), 1 / (t?.drawnAt ?? 1), t && aloft && t.of === aloft ? 1 : 0);
    }
    const planet = planetMade();
    if (u.u_map) {
      this.bindMap(planet);
      gl.uniform1i(u.u_map, GLOBE_UNITS[2]);
      if (u.u_water) gl.uniform1i(u.u_water, WATER_UNITS[0]);
      if (u.u_climate) gl.uniform1i(u.u_climate, CLIMATE_UNIT);
    }
    if (u.u_tiles) {
      this.bindTiles(planet);
      gl.uniform1i(u.u_tiles, TILE_UNITS[0]);
      if (u.u_where) gl.uniform1i(u.u_where, TILE_UNITS[1]);
      this.setLevels(u, planet);
    }
    if (u.u_toMap) gl.uniformMatrix3fv(u.u_toMap, false, planet ? planet.turn : [1, 0, 0, 0, 1, 0, 0, 0, 1]);
    if (u.u_turned) gl.uniform4fv(u.u_turned, this.turnedNow());
    if (u.u_tones) gl.uniform3fv(u.u_tones, this.tonesNow());
    if (u.u_chart) gl.uniformMatrix3fv(u.u_chart, false, origin.turn);
    // (The eye's, on foot too, where its sky is seen from: `see`.)
    if (u.u_eyeTurn) gl.uniformMatrix3fv(u.u_eyeTurn, false, frameAt((aloft ?? this.view.air)?.up ?? [0, 1, 0]).flat());
    if (u.u_land) gl.uniform3f(u.u_land, planet?.sea ?? -320, planet?.ridges ?? 1, (planet?.map.land.lapse ?? 6.5) / 1000);
    if (u.u_sea) gl.uniform1f(u.u_sea, planet?.sea ?? -320);
    // (The gate's own climate: as a 2D forest's till the planet says, land.ts here.)
    if (u.u_here) gl.uniform4fv(u.u_here, (planet?.here ?? HERE).slice(0, 4));
    if (!aloft) {
      if (u.u_globe) gl.uniform4f(u.u_globe, 0, 0, 0, 0);
      // (Its air and its light on foot too: the terrain lit pixel by pixel by them (globeGlsl.ts starLitAt), its sea and shores too (they had none, lit as
      // by a sun on the horizon at any hour, 2026-12-12).)
      const now = this.view.air;
      if (now) {
        this.setTables(now.globe);
        this.airAndLight(u, now.globe, now.high, this.adapt);
      }
      return;
    }
    const { globe, high, y } = aloft;
    this.setTables(globe);
    const space = smooth(15_000, 300_000, high);
    // (The eye as it has adapted (`metered`): one exposure for the sky and the land, from the ground to space; its tables drawn for a day's eye.)
    if (u.u_globe) gl.uniform4f(u.u_globe, aloft.space, y / RADIUS, globe.exposure * (as === 'raw' ? 1 : this.adapt), space);
    if (u.u_adapted) gl.uniform2f(u.u_adapted, as === 'raw' ? 1 : this.adapt, as === 'raw' ? 0 : SUN_CD / (globe.exposure * this.adapt));
    this.airAndLight(u, globe, high, as === 'raw' ? 1 : this.adapt);
  }

  /** The planet's air, its star's and its brightest moon's light, the eye's opening (`adapt`: its adaptation), for a program in use, so high (m). */
  private airAndLight(u: Made['u'], globe: GlobeNow, high: number, adapt: number) {
    const gl = this.gl;
    if (u.u_sunAt) gl.uniform3fv(u.u_sunAt, globe.sun);
    const a = globe.air;
    if (u.u_airs) gl.uniform4f(u.u_airs, a.gas, a.dust, a.top, smooth(5000, 16_000, high));
    if (u.u_airs2) gl.uniform4f(u.u_airs2, a.haze, a.ozone[0], a.ozone[1], a.hazeG);
    for (const [name, value] of [['u_gasScatters', a.gasScatters], ['u_gasTakes', a.gasTakes], ['u_ozoneTakes', a.ozoneTakes], ['u_dustScatters', a.dustScatters], ['u_dustTakes', a.dustTakes], ['u_hazeScatters', a.hazeScatters], ['u_hazeTakes', a.hazeTakes], ['u_dustG', a.dustG]] as const) if (u[name]) gl.uniform3fv(u[name], value);
    if (u.u_star) gl.uniform3fv(u.u_star, globe.star);
    if (u.u_manyTimes) {
      gl.activeTexture(gl.TEXTURE0 + MANY_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.many?.tex ?? null);
      gl.uniform1i(u.u_manyTimes, MANY_UNIT);
      gl.activeTexture(gl.TEXTURE0);
    }
    if (u.u_manyOn) gl.uniform1f(u.u_manyOn, this.many?.of === a ? 1 : 0);
    // The brightest moon's light on the air at night; the air's own glow.
    // (Every other body, the brightest first (world.ts bodyLightsOf): its light, whether it is there and bright enough to count by day (2) or not (1); its way.)
    if (u.u_bodyLight) gl.uniform4fv(u.u_bodyLight, Array.from({ length: BODIES_LIT }, (_, i) => globe.bodyLights[i]).flatMap((m) => (m ? [...m.light, m.bright ? 2 : 1] : [0, 0, 0, 0])));
    if (u.u_bodyAt) gl.uniform3fv(u.u_bodyAt, Array.from({ length: BODIES_LIT }, (_, i) => globe.bodyLights[i]).flatMap((m) => (m ? [...m.at] : [0, 1, 0])));
    if (u.u_airglow) gl.uniform3fv(u.u_airglow, globe.airglow.light);
    if (u.u_night) gl.uniform3fv(u.u_night, globe.night);
    if (u.u_glowAt) gl.uniform2f(u.u_glowAt, ...globe.airglow.at);
    // (The land's light in the sky's units, as the eye is open (globeGlsl.ts starLitAt): the sky's exposure times its adaptation; an eclipse's share.)
    if (u.u_eye) gl.uniform1f(u.u_eye, globe.exposure * adapt);
    if (u.u_sunShows) gl.uniform1f(u.u_sunShows, 1 - this.view.eclipsed);
  }

  /** What SKY_GLSL needs, for a program in use. */
  setSky({ u }: Made, { look, sun, glare, eclipsed, suns = [], sunLight = 1 }: SkyNow) {
    const gl = this.gl;
    // The air between the eye and what it sees (glsl.ts airAt): the planet's, per metre.
    const air = this.view.air?.globe.air;
    if (u.u_hazeHigh && air) {
      gl.uniform3f(u.u_hazeHigh, air.gas * RADIUS, air.dust * RADIUS, air.haze * RADIUS);
      gl.uniform3fv(u.u_hazeGas!, air.gasTakes.map((c, i) => (c + air.ozoneTakes[i]! * (air.ozone[1] / air.gas) * Math.exp(-air.ozone[0] / air.gas)) / RADIUS));
      gl.uniform3fv(u.u_hazeDust!, air.dustTakes.map((c) => c / RADIUS));
      gl.uniform3fv(u.u_hazeHaze!, air.hazeTakes.map((c) => c / RADIUS));
      gl.uniform1f(u.u_hazeEye!, this.view.air!.y);
    }
    // (The weather's fog and dust, what each takes where the eye is, as high as it is over the gate's ground: air.ts mistOf; MIST_GLSL.)
    const mist = this.view.air?.globe.mist;
    if (u.u_mist) {
      const y = this.view.air?.y ?? 0;
      gl.uniform4fv(u.u_mist, mist ? mistAtEye(mist, y) : [0, 1, 0, 1]);
      if (u.u_mistEye) gl.uniform1f(u.u_mistEye, y);
      gl.uniform3fv(u.u_mistFog!, this.mistLight.fog);
      gl.uniform3fv(u.u_mistDust!, this.mistLight.dust);
    }
    // (Its picture drawn for the eye as it was a moment ago: as it is now.)
    if (u.u_skyHdr) gl.uniform2f(u.u_skyHdr, this.fine ? 1 : 0, this.adapt / this.view.drawnAt);
    // (The eye as it has adapted, and how bright what it sees is: its rods in the dark.)
    if (u.u_adapted && this.view.air) gl.uniform2f(u.u_adapted, this.adapt, SUN_CD / (this.view.air.globe.exposure * this.adapt));
    if (u.u_skyView) {
      gl.activeTexture(gl.TEXTURE0 + SKY_VIEW_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.view.tex);
      gl.uniform1i(u.u_skyView, SKY_VIEW_UNIT);
      gl.activeTexture(gl.TEXTURE0);
    }
    if (u.u_sunway) gl.uniform3fv(u.u_sunway, sun);
    if (u.u_glareWay) gl.uniform3fv(u.u_glareWay, glare ?? sun);
    // (Its other suns: their ways and sizes, their light, their glare as the sun's, through the air there, as the clouds leave it.)
    const shown = suns.slice(0, SUNS);
    if (u.u_sunCount) gl.uniform1i(u.u_sunCount, shown.length);
    if (u.u_suns && shown.length) gl.uniform4fv(u.u_suns, shown.flatMap((s) => [...s.at, s.radius]));
    if (u.u_sunsLight && shown.length) gl.uniform4fv(u.u_sunsLight, shown.flatMap((s) => [...s.light, s.behind ? 1 : 0]));
    const seer = this.view.air;
    // (What the weather's fog and dust leave of a sun's light that way: air.ts mistVeil's.)
    const mistEye = seer?.globe.mist ? mistAtEye(seer.globe.mist, seer.y) : null;
    const veiled = (sine: number) => (mistEye ? Math.exp(-(mistEye[0] * mistEye[1] + mistEye[2] * mistEye[3]) / Math.max(sine, 0.05)) : 1);
    if (u.u_sunsGlare && seer && shown.length) {
      const k = seer.globe.exposure * this.adapt * GLARE * (1 - look.overcast.opacity);
      gl.uniform4fv(u.u_sunsGlare, shown.flatMap((s) => [...sunLeft(seer.globe.air, Math.max(0, seer.y / RADIUS), s.at[1]).map((c, i) => c * seer.globe.star[i]! * s.light[i]! * k * veiled(s.at[1]) * this.glareInView(s.at)), 0]));
    }
    // (Its light in the eye: the star's through the air there, exposed as the eye is; as much as a moon and the clouds leave of it. A camera's, a share of an eye's.)
    const eye = this.view.air;
    if (u.u_glare && eye) {
      const through = sunThroughEye(eye);
      const k = eye.globe.exposure * this.adapt * GLARE;
      const most = Math.max(1e-9, ...through.map((c, i) => c * eye.globe.star[i]!));
      this.sunTint = through.map((c, i) => (c * eye.globe.star[i]!) / most) as [number, number, number];
      this.sunLeft = (1 - look.overcast.opacity) * (1 - 0.98 * eclipsed) * veiled(sun[1]);
      gl.uniform4f(u.u_glare, ...(eye.globe.star.map((c, i) => c * through[i]! * k * sunLight) as [number, number, number]), (1 - look.overcast.opacity) * (1 - 0.98 * eclipsed) * veiled(sun[1]) * this.sunSeen * this.glareInView(sun));
    }
  }

  /** Behind all that is drawn; `way`: from the window (right, up, 1) to the sky's ways (right, up, ahead), by columns. */
  draw(sky: SkyNow, way: readonly number[], aloft: Aloft | null = null, land: Record<'u_grass' | 'u_leaf' | 'u_rock' | 'u_snow', V3> | null = null) {
    const gl = this.gl;
    const { p, u } = this.made;
    const { look } = sky;
    // (Where the eye looks, the window's middle in the sky's ways: what its glare's veil is metered by out in space.)
    const ahead = Math.hypot(way[6]!, way[7]!, way[8]!) || 1;
    this.lookWay = [way[6]! / ahead, way[7]! / ahead, way[8]! / ahead];
    gl.useProgram(p);
    this.setSky(this.made, sky);
    // (From the ground too, its air from where the eye is: seen through it, what shines beyond.)
    this.setGlobe(this.made, aloft ?? this.view.air);
    if (!aloft) this.dimmed(this.made);
    if (land) for (const [name, value] of Object.entries(land)) gl.uniform3fv(u[name]!, value);
    // (As big as they are, from the ground as from space.)
    gl.uniform2f(u.u_seen!, sky.sunRadius, aloft ? 1 - smooth(3000, 9000, aloft.high) : 1);
    gl.uniformMatrix3fv(u.u_way!, false, way);
    // (The star's own light at the planet: its disc as bright as all of it; a star's at magnitude 0 a share of the Sun's from Earth; the air bending light as much
    // as it is thick, Earth's 1.)
    const globe = (aloft ?? this.view.air)?.globe;
    // (Out in space as bright as it is from there: its disc's own brightness the same, as big as it is from there.)
    gl.uniform4f(u.u_sun!, ...((globe?.star ?? [1, 1, 1]) as [number, number, number]), sky.sunLight ?? 1);
    gl.uniform1f(u.u_starLight!, STAR_LIGHT);
    if (u.u_aurora) {
      gl.activeTexture(gl.TEXTURE0 + AURORA_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.auroraTex);
      gl.activeTexture(gl.TEXTURE0);
      gl.uniform1i(u.u_aurora, AURORA_UNIT);
    }
    if (u.u_auroraOn) gl.uniform2f(u.u_auroraOn, this.aurora, this.auroraOver ? 1 : 0);
    gl.uniform1f(u.u_refract!, globe?.refract ?? 1);
    const there = aloft && frameAt(aloft.up);
    const moons = !aloft
      ? sky.moons.filter((m) => m.at[1] > -0.1).map((m) => ({ ...m, wide: SUN_SIZE * m.size })).slice(0, MOONS)
      : sky.moons
          .slice(0, MOONS)
          .map((m, i) => {
            // Where it really is, from where the eye is (its place, from the gate).
            const { at, radius } = aloft.globe.moons[i]!;
            const eye = aloft.up.map((c, k) => c * (RADIUS + aloft.y) - (k === 1 ? RADIUS : 0));
            const to = outOf(there!, at.map((c, k) => c - eye[k]!) as unknown as Way);
            const far = Math.hypot(...to);
            return { ...m, at: [to[0] / far, to[1] / far, -to[2] / far] as V3, wide: Math.min(0.9999, radius / far) };
          })
          // (Those drawn as the planets are, from space, their own ground on them: docs/real-sky-plan/11 phase 1.)
          .filter((_, i) => !(sky.planets ?? []).some((p) => p.ownMoon === i));
    // (The giant: from the ground as the sky has it; from high up where it really is from the eye, as the moons are.)
    const giant = !aloft
      ? (sky.giant ?? null)
      : aloft.globe.giant
        ? (() => {
            const g = aloft.globe.giant!;
            const eye = aloft.up.map((c, k) => c * (RADIUS + aloft.y) - (k === 1 ? RADIUS : 0));
            const seen = (v: readonly number[]): V3 => {
              const o = outOf(there!, v as unknown as Way);
              return [o[0], o[1], -o[2]];
            };
            const to = g.at.map((c, k) => c - eye[k]!);
            const far = Math.hypot(...to);
            const home = seen([-eye[0]!, -RADIUS - eye[1]!, -eye[2]!]).map((c) => c / far);
            return { at: seen(to).map((c) => c / far) as unknown as V3, wide: Math.min(0.9999, g.radius / far), axis: seen(g.axis), meridian: seen(g.meridian), home: [...home, RADIUS / far], face: g.face };
          })()
        : null;
    this.giantUniforms(u, giant);
    gl.uniform1i(u.u_moonCount!, moons.length);
    gl.uniform1f(u.u_moonShows!, (0.45 + 0.55 * look.night) * (1 - look.overcast.opacity));
    if (moons.length) {
      gl.uniform4fv(u.u_moons!, moons.flatMap((m) => [...m.at, m.wide]));
      gl.uniform4fv(u.u_tints!, moons.flatMap((m) => [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint, m.albedo]));
      gl.uniform2fv(u.u_laws!, moons.flatMap((m) => [...m.law]));
      const star = globe?.star ?? [1, 1, 1];
      gl.uniform3fv(u.u_shine!, moons.flatMap((m) => m.shine.map((c, k) => c * star[k]!)));
      gl.uniform4fv(u.u_moonLit!, [0, 1, 2, 3].map((k) => moons[k]?.lit ?? 1));
    }
    // (Its system's other planets, in the gate's land's frame: the same from anywhere on the planet and from space round it. A small moon drawn as the
    // rock it is left out: docs/real-sky-plan/11 phase 3, glRock.ts.)
    const planets = (sky.planets ?? []).filter((p) => p.moon === undefined || !this.apart.has(p.moon)).slice(0, PLANETS);
    gl.uniform1i(u.u_planetCount!, planets.length);
    if (planets.length) {
      gl.uniform4fv(u.u_planets!, planets.flatMap((p) => [...p.at, p.wide]));
      gl.uniform4fv(u.u_planetSun!, planets.flatMap((p) => [...p.sun, p.before ? 1 : 0]));
      gl.uniform4fv(u.u_planetLight!, planets.flatMap((p) => [...p.light, p.reach]));
      const grounds = this.planetGrounds(planets);
      gl.uniform4fv(u.u_planetTurn!, planets.flatMap((p) => p.ground?.turn ?? p.near?.turn ?? [0, 0, 0, 1]));
      this.planetAirs(planets, grounds);
    }
    gl.activeTexture(gl.TEXTURE0 + PLANET_AIR_UNIT);
    gl.bindTexture(gl.TEXTURE_2D, this.airs ?? this.planetAirs([], false));
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_planetAirs!, PLANET_AIR_UNIT);
    // (Bound always, its picture or none yet: the sampler is never left without one.)
    gl.activeTexture(gl.TEXTURE0 + PLANET_GROUND_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.grounds?.tex ?? this.noGrounds());
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_planetGrounds!, PLANET_GROUND_UNIT);
    // (The one whose pull holds the eye, close: its relief, the sun's size from it, its moons, its air's glow.)
    const close = planets.findIndex((p) => p.close);
    const c = close >= 0 ? planets[close]!.close! : null;
    gl.uniform1i(u.u_near!, close);
    if (c) {
      const moons = c.moons.slice(0, NEAR_MOONS);
      gl.uniform3f(u.u_nearClose!, c.relief, c.sun, moons.length);
      if (moons.length) {
        gl.uniform4fv(u.u_nearMoons!, moons.flatMap((m) => [...m.at, m.radius]));
        gl.uniform3fv(u.u_nearMoonLight!, moons.flatMap((m) => [...m.light]));
      }
      gl.uniform3fv(u.u_nearGlow!, c.glow);
      gl.uniform2f(u.u_nearGlowAt!, c.glowAt[0], c.glowAt[1]);
    }
    // (And the near one's finer ground, or none.)
    const near = this.nearGround(planets);
    gl.activeTexture(gl.TEXTURE0 + PLANET_NEAR_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, near);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_planetNear!, PLANET_NEAR_UNIT);
    // (Its world's air bends the red of its sunsets into its shadow; a world without air throws a black one.)
    gl.uniform3fv(u.u_umbra!, sky.umbra);
    gl.uniformMatrix3fv(u.u_starTurn!, false, sky.stars);
    if (u.u_starCells) {
      gl.activeTexture(gl.TEXTURE0 + STAR_UNIT);
      gl.bindTexture(gl.TEXTURE_2D, this.starTex?.tex ?? null);
      gl.uniform1i(u.u_starCells, STAR_UNIT);
      gl.activeTexture(gl.TEXTURE0);
    }
    if (u.u_starsMapped) gl.uniform1f(u.u_starsMapped, this.starTex?.tex ? 1 : 0);
    if (u.u_galaxyTurn && this.starTex) gl.uniformMatrix3fv(u.u_galaxyTurn, false, this.starTex.galaxy.turn);
    // (The galaxies near enough to be seen, the brightest first.)
    const seen = [...(this.starTex?.galaxy.galaxies ?? [])].sort((a, b) => a.mag - b.mag).slice(0, GALAXY_MOST);
    if (u.u_galaxyCount) gl.uniform1i(u.u_galaxyCount, seen.length);
    if (u.u_galaxies && seen.length) gl.uniform4fv(u.u_galaxies, seen.flatMap((g) => [...g.way, g.wide]));
    if (u.u_galaxyAxes && seen.length) gl.uniform4fv(u.u_galaxyAxes, seen.flatMap((g) => [...g.axis, g.bulge]));
    if (u.u_galaxyLight && seen.length) gl.uniform4fv(u.u_galaxyLight, seen.flatMap((g) => [...g.light, g.lumpy]));
    // (As bright as they are: the day's sky hides them, the dusk shows them, the brightest first; clouds over all hide them.)
    gl.uniform1f(u.u_stars!, (1 - look.overcast.opacity) * this.starsLift);
    gl.depthFunc(gl.LEQUAL);
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
  }
}
