// What is drawn near of lakes, rivers and salt flats (docs/biomes-plan/12, the biomes plan's phase 4), from what each piece of the land keeps of its water
// (terrain.ts WATER_KEPT_GLSL: how deep it is there, what a river covers of it, its salt, its gravel; nearWater.ts): the land's shader's alone (glTrial.ts).
// The colours are the planet's own from afar (globeGlsl.ts groundAt): A CHANGE TO ONE IS A CHANGE TO THE OTHER. Pure text, tested.
import { COVERS, SNOW } from './cover.ts';
import { look } from './look.ts';
import { FILM, RIVER_TOLD } from './nearWater.ts';
import { HIDES } from './riverPixels.ts';
import { POOLS } from './wetGround.ts';
import { WATER_KEPT_GLSL } from './terrain.ts';

/** Its salt's crust, its bare gravel, its loess, a river's water, as they are from afar. */
export const PAINTS = { salt: [0.88, 0.86, 0.8], gravel: [0.6, 0.57, 0.5], loess: [0.72, 0.64, 0.44], river: [0.06, 0.16, 0.24], saltWater: [0.2, 0.46, 0.48], black: [0.1, 0.1, 0.07] } as const;
/**
 * Its shore: bare ground from so high over its water (m) down, wet from so much under that; a salt flat's and a gravel bed's edges in patches so ragged (of their
 * shares), as far as a pixel sees them; how much of a pixel a river's bed is, of what its water hides there (`bed`), and with the wet edges of its bars (`bars`); no crust where its ground is steeper than `level` (how far up it faces: none, all). Ice on it, blown bare of snow here and there: how much snow lies on it; its own colour.
 */
export const SHORE = { bare: [1.3, 0.15], wet: [0.3, 0.02], ragged: 0.3, level: [0.91, 0.97], bed: 1.7, bars: 2.9, ice: [0.66, 0.77, 0.82] } as const;

/** A swamp's dark water gives way to its lake's own as it deepens, m. */
export const DARK = [0.7, 1.9] as const;
/** How much of a flat bog its pools take on the whole (measured over the look's noises: test/wetGround.test.ts). */
export const POOLED = 0.15;
const v3 = (c: readonly number[]) => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;
const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** GLSL: the globals every kind's shader reads (nothing of them but on the land), and the land's functions (`land`). */
export const WET_GLOBALS_GLSL = `
// Of its ground, how much is bare for its water's sake, its salt's crust, its gravel, its shore's wet edge, its water and its ice (nearWaterPaint.ts).
float bared_ = 0.0;
float saltK_ = 0.0;
float gravelK_ = 0.0;
float dampK_ = 0.0;
float waterK_ = 0.0;
float riverK_ = 0.0;
float filmK_ = 0.0;
float iceK_ = 0.0;
// Its wet ground's mud, bare at its water's edge, and a bog's pools (wetGround.ts).
float mudK_ = 0.0;
float poolK_ = 0.0;
// 1 where its sea does not reach (terrain.ts sealess).
float sealess_ = 0.0;`;
export const NEAR_WATER_PAINT_GLSL = `
${WATER_KEPT_GLSL}
// How much of it a river's water hides, worked out by each pixel (riverPixels.ts).
float shareK_ = 0.0;
// Its ground by its water: before its colours are mixed (soilC_, woodedC_: coversHere's), its salt's, its gravel's and its shore's where they lie. (dD: how much its
// depth changes across a pixel; px: the pixel, m; ny: how far up its big forms face.)
void groundByWater(vec3 q, float px, float dD, float ny) {
  vec4 w = pieceWater_;
  float stones = gravelOf(w.w);
  float wet_ = wetGround();
  // (A bog's pools of brown water, their share alone where a pixel is too wide to see them; none under its snow.)
  float bog_ = cw${COVERS.indexOf('bog')}_ * (1.0 - snowNow_);
  if (bog_ > 0.01) {
    poolK_ = bog_ * mix(poolOf(${look('groves', 'q')}, ${look('tops', 'q')}, wetTan_), ${f(POOLED)} * (1.0 - smoothstep(${POOLS.flat.map(f).join(', ')}, wetTan_)), smoothstep(6.0, 30.0, px));
    filmK_ = 0.8 * poolK_;
  }
  if (w.x <= -59.0 && w.y <= 0.0 && w.z == 0.0 && stones <= 0.0) return;
  float n = mix(0.6 * ${look('tops', 'q')} + 0.4 * ${look('groves', 'q')}, 0.5, smoothstep(8.0, 60.0, px)) - 0.5;
  saltK_ = smoothstep(0.18, 0.48, w.z * (1.0 + ${f(4 * SHORE.ragged)} * n)) * smoothstep(${f(SHORE.level[0])}, ${f(SHORE.level[1])}, ny);
  // (Its wet season's film of still water: nearWater.ts FILM.)
  if (saltK_ > 0.0) {
    float turn = mix(-u_season, u_season, north_);
    filmK_ = max(filmK_, smoothstep(0.35, 0.6, w.z) * smoothstep(${f(FILM.from[0])}, ${f(FILM.from[1])}, 0.5 + 0.5 * turn * clamp((own_.z - ${f(FILM.even)}) / ${f(FILM.even)}, -1.0, 1.0) + ${f(FILM.ragged)} * n));
  }
  // (What grows out of wet ground's water stands in black mud, where a bare bank has its gravel: wetGround.ts.)
  gravelK_ = (1.0 - wet_) * 0.9 * smoothstep(0.2, 0.5, stones + 0.3 * n * step(0.04, stones));
  // (Its shore's as wide as a pixel sees it.)
  float soft = 0.5 * dD;
  float shore = (1.0 - wet_) * smoothstep(-${f(SHORE.bare[0])} - soft, -${f(SHORE.bare[1])} + soft, w.x + 1.6 * n);
  dampK_ = smoothstep(-${f(SHORE.wet[0])} - soft, -${f(SHORE.wet[1])} + soft, w.x + 0.15 * n);
  mudK_ = wet_ * smoothstep(-0.4 - soft, -0.04 + soft, w.x + 0.5 * n);
  riverK_ = smoothstep(0.3, 0.7, w.y / ${f(RIVER_TOLD)});
  shareK_ = clamp((w.y - ${f(RIVER_TOLD)}) / ${f(1 - RIVER_TOLD)}, 0.0, 1.0);
  // (The bed a river lies on, some of it seen through: bare and wet under as much of a pixel as its water takes, however little.)
  shore = max(shore, min(1.0, ${f(SHORE.bed)} * shareK_));
  dampK_ = max(dampK_, min(1.0, mix(${f(SHORE.bed)}, ${f(SHORE.bars)}, gravelK_) * shareK_));
  waterK_ = max(smoothstep(-soft - 1e-4, soft + 1e-4, w.x), shareK_);
  // (Still and dark under its trees and its reeds, the sky on it: as a salt flat's film has it.)
  filmK_ = max(filmK_, 0.85 * waterK_ * wet_ * (1.0 - smoothstep(${DARK.map(f).join(', ')}, w.x)) * (1.0 - smoothstep(0.3, 0.7, snowNow_)));
  bared_ = max(max(saltK_, gravelK_), max(shore, waterK_));
  vec3 gravel = mix(${v3(PAINTS.gravel)}, soilC_, 0.35);
  soilC_ = mix(soilC_, gravel, max(gravelK_, 0.7 * shore));
  soilC_ = mix(soilC_, ${v3(PAINTS.salt)}, saltK_);
  // (Its loess, a pale silt, most where little grows on it.)
  soilC_ = mix(soilC_, ${v3(PAINTS.loess)}, 0.5 * clamp(-w.z, 0.0, 1.0));
  grassC_ = mix(grassC_, ${v3(PAINTS.loess)}, 0.4 * clamp(-w.z, 0.0, 1.0));
  woodedC_ *= 1.0 - bared_;
  crownsC_ *= 1.0 - bared_;
}
// Its water over its ground c: its bed seen through its shallows, then its own colour by how deep it is; its ice in its cold (frozen all year where its summer
// stays cold; its season's now over its year's). As the planet has it from afar.
vec3 waterOver(vec3 c, vec3 q, float high, float px) {
  vec4 w = pieceWater_;
  float deep = max(0.0, w.x);
  float salt = clamp(w.z, 0.0, 1.0);
  c *= mix(vec3(1.0), vec3(0.62, 0.62, 0.66), dampK_ * (1.0 - 0.5 * saltK_)) * (1.0 - 0.18 * filmK_);
  c = mix(c, ${v3(POOLS.brown)}, 0.92 * poolK_);
  if (waterK_ <= 0.0) return c;
  // (A river's, narrow and its bed dark under it, a lake's as the sea's: by how deep each is.)
  vec3 still = mix(seaAt(-deep), ${v3(PAINTS.saltWater)}, 0.7 * salt);
  vec3 own = mix(still, ${v3(PAINTS.river)}, riverK_);
  // (Black in a swamp, brown in a bog, over the peat and the leaves that stain it: docs/biomes-plan/04.)
  // (Not a river's where most of its pixel is its bank: near one its water runs clear between its reeds.)
  own = mix(own, ${v3(PAINTS.black)}, (1.0 - riverK_ * step(w.x, 0.0)) * (1.0 - smoothstep(${DARK.map(f).join(', ')}, deep)) * clamp(0.9 * (cw${COVERS.indexOf('swamp forest')}_ + cw${COVERS.indexOf('bog')}_) + 0.5 * cw${COVERS.indexOf('marsh')}_, 0.0, 1.0));
  own = mix(c, own, max(1.0 - exp(-${f(HIDES)} * deep), shareK_ / max(waterK_, 1e-3)));
  float sooner = 1.5 * smoothstep(-300.0, 0.0, -deep);
  float ice = max(smoothstep(2.0, -1.0, own_.x - u_land.z * high - sooner), smoothstep(-1.0, 1.0, (${f(SNOW.at)} - (seasonC_ - 1.5 * fieldC_) + sooner) / ${f(SNOW.soft)}));
  iceK_ = waterK_ * ice;
  if (ice > 0.0) {
    float blown = mix(0.5 * ${look('groves', 'q')} + 0.5 * ${look('tops', 'q')}, 0.5, smoothstep(8.0, 60.0, px));
    own = mix(own, mix(${v3(SHORE.ice)}, u_snow * ${f(SNOW.white)}, clamp(0.3 + 0.9 * blown, 0.0, 1.0)), ice);
  }
  return mix(c, own, waterK_);
}`;
