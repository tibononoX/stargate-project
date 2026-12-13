// What covers the land at a spot (docs/LAND_UP_CLOSE_PLAN.md phase 3; TERRAIN_RULES 5.4): one ground a spot, chosen by its climate there, as the
// quick biomes are (biomes.ts biomeAt: Köppen's thresholds), each threshold moved by a field of the planet's own (the choosing field, look.ts
// `choice`, its own salt: salts.ts) within so much of its plants' tolerance: its borders crisp and ragged, as wide as the climate changes slowly, the same from
// any height; the tree line where the growing season's warmth is 6.4 °C (Körner and Paulsen 2004), higher on great masses of mountains. Each its
// own tones in each season, the 2D game's for its biome (shared landCover): a reference, not a rule (the owner, 2026-12-11). The graphics card's
// the same (COVER_GLSL), but for its edges, a pixel wide (`soft`): so from afar, where a pixel holds both, it shows their mixture. Pure.
import { landCover, seasonAt, type Biome, type Environment, type Variant } from '@stargate/shared';
import { BARE_UNDER } from './biomes.ts';
import { wetEnough } from './climate.ts';
import { look, lookAt } from './look.ts';
import type { V3 } from './globeMap.ts';

/** The land's covers, the quick biomes' (biomes.ts) but the sea's. */
export const COVERS = ['ice', 'bare rock', 'tundra', 'taiga', 'woods', 'meadows', 'steppe', 'savanna', 'jungle', 'desert'] as const;
export type Cover = (typeof COVERS)[number];
export const N_COVERS = COVERS.length;
/** Which of them are woods (their trees standing: treePlaces.ts), and how much of them. */
export const WOODED: Record<Cover, number> = { ice: 0, 'bare rock': 0, tundra: 0, taiga: 1, woods: 1, meadows: 0, steppe: 0, savanna: 0.25, jungle: 1, desert: 0 };
/** How much of their open ground grows grass (its tufts, turf.ts; its texture, glTrial.ts GROUND_LAY): none on ice, bare rock or a desert's sand. */
export const GRASSY: Record<Cover, number> = { ice: 0, 'bare rock': 0, tundra: 1, taiga: 1, woods: 1, meadows: 1, steppe: 1, savanna: 1, jungle: 1, desert: 0 };
/** GLSL: a number a cover (WOODED, GRASSY), by its place in COVERS. */
export const ofCoverGlsl = (name: string, of: Record<Cover, number>) => `float ${name}(int i) { return ${COVERS.map((c, i) => (of[c] ? `i == ${i} ? ${f(of[c])} : ` : '')).join('')}0.0; }`;
/**
 * How far its thresholds move (the field at its most, either way): so many °C of warmth, so much of its rain over its dry edge (as a share); how
 * much higher trees grow on a great mass of mountains (m, by how mountainous: Körner's mass effect); the growing season's warmth at the tree line
 * (°C) and the warmth over which a day grows (°C).
 */
export const CHOICE = { warmth: 1.5, wets: 0.2, mass: 300, treeLine: 6.4, grows: 0.9 } as const;

/** The mean warmth of the part of the year warmer than `CHOICE.grows` (°C), its yearly mean `mean`, half its swing `half`: a sine's mean over it. */
export function growingWarmth(mean: number, half: number): number {
  const a = Math.max(0.01, Math.abs(half));
  const c = (CHOICE.grows - mean) / a;
  if (c <= -1) return mean;
  if (c >= 1) return CHOICE.grows - 5;
  const t0 = Math.acos(c);
  return mean + (a * Math.sin(t0)) / t0;
}
/** A place's climate as the choice reads it: its summer's, its year's and its winter's warmth so high (°C), its rain over its dry edge, its growing
 * season's warmth (°C), how much its driest month lacks of being wet enough (mm: under 0 wet enough), how mountainous it is round it. */
export type CoverClimate = { summer: number; warm: number; winter: number; wets: number; growing: number; dry: number; belts: number };

/** The choosing field at the planet's point p (look.ts lookPoint), -1 to 1: three sizes of the planet's own noise (its salt salts.ts `choice`). GLSL choiceAt: the same. */
export function choiceAt(p: V3): number {
  const v = 0.55 * lookAt(p, 'choice') + 0.3 * lookAt(p, 'choice2') + 0.15 * lookAt(p, 'choice3');
  return Math.min(1, Math.max(-1, 2.4 * (v - 0.5)));
}
/**
 * A place's climate as the choice reads it, from its summer's warmth so high (°C), its rain (m a year), half its year's swing (°C), what its rain's
 * season adds to its dry edge (m), its driest moment's rain over its year's (climate.ts CLIMATE), how mountainous it is.
 */
export function coverClimate(summer: number, rain: number, half: number, term: number, driest: number, belts: number): CoverClimate {
  const warm = summer - half;
  return { summer, warm, winter: warm - half, wets: rain / Math.max(0.02, 0.02 * warm + term), growing: growingWarmth(warm, half), dry: wetEnough(rain * 1000) - (rain * driest * 1000) / 12, belts };
}
/**
 * How the land's shape moves a spot's climate (docs/LAND_UP_CLOSE_PLAN.md phase 4; TERRAIN_RULES 3.12, 5.4 step 2): a valley's floor wetter (its
 * deep soil, its water), a ridge drier (thin soil, the wind), a hollow closed all round colder (the night's cold air pools there: a frost pocket,
 * wholly from `frostDeep` m deep), a slope facing the equator warmer and drier, the pole's side cooler and moister (sunny: from -1 to 1 times the
 * sine of its slope: a 30° slope some 1.5 °C and a fifth of its rain). Dry lands woodier on the pole's side, cold lands on the sun's, by themselves.
 */
export const SHIFTS = { floorRain: 0.35, ridgeRain: 0.25, frost: 2, frostDeep: 30, sunWarm: 3, sunDry: 0.4 } as const;
/** A spot's summer warmth and rain, shifted by where it lies (relief.ts shapeFrom: its floor, ridge, hollow) and how sunny its slope is. GLSL: the same. */
export function shiftedBy(summer: number, rain: number, floor: number, ridge: number, hollow: number, sunny: number): [number, number] {
  return [summer - SHIFTS.frost * Math.min(1, hollow / SHIFTS.frostDeep) + SHIFTS.sunWarm * sunny, rain * (1 + SHIFTS.floorRain * floor - SHIFTS.ridgeRain * ridge) * (1 - SHIFTS.sunDry * sunny)];
}
/**
 * How far a spot is within its woods' limits, in their tolerances' own units (its growing season's warmth over the tree line's, its rain over the
 * woods' dry edge: the lesser), the field moving it as it moves the choice: trees fewer and smaller towards 0 (docs/LAND_UP_CLOSE_PLAN.md phase 5;
 * TERRAIN_RULES 5.4: trees thin and shrink towards their limit, in islands, the field's). `THIN`: wholly grown from so far in; so few and so small
 * at the limit.
 */
export const THIN = { within: 2, fewest: 0.2, smallest: 0.35 } as const;
export function forestMargin(c: CoverClimate, field: number): number {
  const mass = 0.0065 * CHOICE.mass * Math.min(1, Math.max(0, c.belts));
  return Math.min((c.growing + mass - CHOICE.treeLine) / CHOICE.warmth, (Math.log(Math.max(1e-6, c.wets)) - Math.log(1.88)) / Math.log(1 + CHOICE.wets)) + field;
}
/** Each cover's share of the spot, into out (crisp: 0 or 1, but within `soft` of a border); field from -1 to 1. GLSL coverWeights: the same. */
export function coverWeights(c: CoverClimate, field: number, soft: number, out: Float32Array): Float32Array {
  out.fill(0);
  const s = Math.max(1e-6, soft);
  // (Over 0, its first way: a margin in its tolerance's own units, moved by the field.)
  const side = (m: number) => {
    const t = Math.min(1, Math.max(0, (m + field + s) / (2 * s)));
    return t * t * (3 - 2 * t);
  };
  const T = CHOICE.warmth;
  const W = Math.log(1 + CHOICE.wets);
  const lw = Math.log(Math.max(1e-6, c.wets));
  let rest = 1;
  const take = (i: number, k: number) => {
    out[i]! += rest * k;
    rest *= 1 - k;
  };
  take(0, side((-1 - c.summer) / T));
  take(1, side((BARE_UNDER - c.summer) / T));
  take(9, side((Math.log(0.5) - lw) / W));
  // Woods where the growing season is warm enough for trees and it rains enough (biomes.ts: its woods' share over 0.565).
  const mass = 0.0065 * CHOICE.mass * Math.min(1, Math.max(0, c.belts));
  const forest = side(Math.min((c.growing + mass - CHOICE.treeLine) / T, (lw - Math.log(1.88)) / W));
  if (forest > 0) {
    const r = rest * forest;
    const taiga = side((-1 - c.warm) / T);
    const tropical = side((c.winter - 18) / T);
    const jungle = side(-c.dry / 10);
    out[3]! += r * taiga;
    out[8]! += r * (1 - taiga) * tropical * jungle;
    out[7]! += r * (1 - taiga) * tropical * (1 - jungle);
    out[4]! += r * (1 - taiga) * (1 - tropical);
    rest *= 1 - forest;
  }
  take(2, side((8 - c.summer) / T));
  const dry = side(Math.max(-lw / W, (c.winter - 18) / T));
  const hot = side((c.warm - 18) / T);
  out[7]! += rest * dry * hot;
  out[6]! += rest * dry * (1 - hot);
  out[5]! += rest * (1 - dry);
  return out;
}

/** Where its year is now (shared calendar.ts yearPhase: 0 its northern spring's equinox, 0.25 its summer's solstice): Play in 3D sets it each beat. */
export const season = { phase: 0.25 };
/** Each cover's biome in the 2D game and its seasons' variants (summer, autumn, winter, spring), where it has them. */
const SOURCES: Record<Cover, { biome: Biome; seasons?: readonly [Variant, Variant, Variant, Variant] }> = {
  ice: { biome: 'ice' },
  'bare rock': { biome: 'rocky' },
  // (Their winters without the 2D game's snow on them, 'polar' and 'snowbound': snow lies where it is cold enough then, coversHere.)
  tundra: { biome: 'tundra', seasons: ['summer', 'fall', 'lakes', 'lakes'] },
  taiga: { biome: 'taiga', seasons: ['spruce', 'larch', 'thaw', 'thaw'] },
  woods: { biome: 'forest', seasons: ['mixed', 'autumn', 'winter', 'spring'] },
  meadows: { biome: 'plains' },
  steppe: { biome: 'plains' },
  savanna: { biome: 'savanna', seasons: ['green', 'dry', 'dry', 'green'] },
  jungle: { biome: 'jungle' },
  desert: { biome: 'desert' },
};
/** How much later in its year a planet's south is than its north: half of it; nothing on a world without seasons (its axis hardly tilted, or one face
 * for ever to its sun: shared seasonAt), whose covers keep their summer everywhere. */
export const southLater = (env: Environment, seed: number) => (seasonAt(env, seed, 0) === null ? 0 : 0.5);
/**
 * The 2D game's ground under a cover now (its biome, and its season's look where it has them: what a step there sounds of, lib/character/surfaces.ts
 * `groundKind`); `phase` as tonesNow's season, `southLater` more in the south.
 */
export function coverGround(cover: Cover, phase: number): { biome: Biome; variant?: Variant } {
  const { biome, seasons } = SOURCES[cover];
  if (!seasons) return { biome };
  return { biome, variant: seasons[Math.round((((phase % 1) + 1) % 1) * 4) % 4]! };
}

/** Its tones a cover: its open ground's plants, its woods' canopy, its soil or sand. */
export const TONES_EACH = 3;
const rgb = (c: { r: number; g: number; b: number }, k = 1): [number, number, number] => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
/** A cover's tones in each of its seasons (summer, autumn, winter, spring), as the 2D game paints its biome there: a world's own. */
function seasonsOf(env: Environment, seed: number, cover: Cover): number[][] {
  const { biome, seasons } = SOURCES[cover];
  return [0, 1, 2, 3].map((k) => {
    const lc = landCover({ ...env, biome, ...(seasons ? { variant: seasons[k] } : {}) } as Environment, seed);
    // (A steppe: the plains' grass dried towards its soil.)
    const grass = cover === 'steppe' ? rgb(lc.grass).map((v, i) => v * 0.6 + rgb(lc.soil)[i]! * 0.4) : rgb(lc.grass);
    return [...grass, ...rgb(lc.forest, 1.3), ...rgb(lc.soil)];
  });
}
const kept = new Map<string, number[][][]>();
/**
 * Every cover's tones on a world now, for each half of the planet (its north first): its seasons' tones between them, by where its year is (`season`:
 * 0 its north's summer's middle, a quarter its autumn's, a half its winter's...), the south half a year on (`southLater`). 2 × covers × TONES_EACH × 3 numbers.
 */
export function tonesNow(env: Environment, seed: number, season: number, out = new Float32Array(2 * N_COVERS * TONES_EACH * 3)): Float32Array {
  const key = `${seed} ${env.biome} ${env.star.temperature}`;
  let all = kept.get(key);
  if (!all) kept.set(key, (all = COVERS.map((c) => seasonsOf(env, seed, c))));
  const later = southLater(env, seed);
  for (let h = 0; h < 2; h++) {
    const s = ((((season + h * later) % 1) + 1) % 1) * 4;
    const [a, u] = [Math.floor(s) % 4, s - Math.floor(s)];
    const b = (a + 1) % 4;
    for (let c = 0; c < N_COVERS; c++)
      for (let k = 0; k < TONES_EACH * 3; k++) out[((h * N_COVERS + c) * TONES_EACH) * 3 + k] = all[c]![a]![k]! * (1 - u) + all[c]![b]![k]! * u;
  }
  return out;
}

/**
 * Snow lies where it is colder than that (°C: the near land's, glTrial.ts coversHere's); the sea lies under ice so much later: where its air's month is under -3.2 °C on the Earth
 * [S158]; how crisp its edge is at least, °C; how much of it shows through a wood's canopy; its white, a little under the ice's that never melts.
 */
export const SNOW = { at: -1, sea: 2.2, soft: 0.3, canopy: 0.55, white: 0.97 } as const;
/** The covers whose plants change with the season; whether it is a wood's canopy that does, or an open land's plants (`TONES_EACH`). */
export const CHANGING = ['woods', 'taiga', 'tundra', 'savanna'] as const satisfies readonly Cover[];
export const CANOPY: readonly boolean[] = [true, true, false, false];
/** What the savanna is painted in from afar (globeGlsl.ts groundAt, system/surface.ts `paint`), between its green and its dry; the others in their own summer's tones. */
export const SAVANNA: [number, number, number] = [0.6, 0.53, 0.3];
/**
 * How the planet seen from afar, painted in its summer (globeGlsl.ts groundAt), turns with the season as its covers near one do: for each of `CHANGING`, in its north then
 * in its south, how its tone now differs from what it is painted in, then that half's season (1 the middle of its summer, -1 of its winter). `now`, `summer`: tonesNow's,
 * now and in the middle of its north's summer (whose north's half is every cover's summer); `season`: its north's. Four numbers each.
 */
export function turnedNow(now: Float32Array, summer: Float32Array, season: number, out: Float32Array = new Float32Array(CHANGING.length * 8)): Float32Array {
  CHANGING.forEach((cover, i) => {
    const tone = (COVERS.indexOf(cover) * TONES_EACH + (CANOPY[i] ? 1 : 0)) * 3;
    for (let h = 0; h < 2; h++) {
      for (let c = 0; c < 3; c++) out[(i * 2 + h) * 4 + c] = now[h * N_COVERS * TONES_EACH * 3 + tone + c]! - (cover === 'savanna' ? SAVANNA[c]! : summer[tone + c]!);
      out[(i * 2 + h) * 4 + 3] = h ? -season : season;
    }
  });
  return out;
}

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/**
 * How many of the woods' trees are firs (the taiga's all are; the jungle's and the savanna's none): all of them where the year's warmth is `cold` °C, none
 * where it is `warm`, so more as one climbs or goes towards the pole; the choosing field as much as `field` more or fewer, over hundreds of metres; in each
 * grove (look.ts `groves`, 60 m) as much as `grove` (treePlaces.ts kindOf): stands of both, ever mixed, never one or the other alone (`few`).
 */
export const FIRS = { warm: 9, cold: -3, field: 0.35, grove: 1, few: 0.04 } as const;
/** The same before its groves, at a place whose year is so warm (°C), its choosing field there. GLSL: firShare. */
export const firShare = (warm: number, field: number) => (FIRS.warm - warm) / (FIRS.warm - FIRS.cold) + FIRS.field * field;
/**
 * The choosing field (GLSL, needs look.ts LOOK_GLSL; once a shader, guarded): in each pixel of the far land, or at the terrain's vertices where the
 * cost cut is tried (terrainGlsl.ts TERRAIN_VS `field`, Play in 3D's ?landtrials).
 */
export const CHOICE_GLSL = `
#ifndef CHOICE_GLSL_
#define CHOICE_GLSL_
// The choosing field at q (cover.ts choiceAt; look.ts, read from the eye).
// (Its finest size, 190 m, its mean where a pixel there is wider than a fifth of it: none of it seen, nothing grows by it so far off.)
float choiceAt(vec3 q, float px) {
  float k = smoothstep(40.0, 120.0, px);
  float fine = k < 1.0 ? mix(${look('choice3', 'q')}, 0.5, k) : 0.5;
  return clamp(2.4 * (0.55 * ${look('choice', 'q')} + 0.3 * ${look('choice2', 'q')} + 0.15 * fine - 0.5), -1.0, 1.0);
}
#endif
`;
/** GLSL: coverWeights (the same), and each cover's tones now (u_tones: tonesNow's, the north's then the south's). */
export const COVER_GLSL = `
uniform vec3 u_tones[${2 * N_COVERS * TONES_EACH}];
// Its north's season: 1 the middle of its summer, -1 of its winter.
uniform float u_season;
float side_(float m, float field, float s) { return smoothstep(-s, s, m + field); }
// Each cover's share of the spot, one float each (the card keeps them as it keeps any other, not as an array): cw0_ ice to cw9_ desert, COVERS' order.
float ${COVERS.map((_, i) => `cw${i}_`).join(', ')};
// Each cover's share of the spot (cover.ts coverWeights): summer, year and winter warmth so high, rain over the dry edge, the growing season's warmth,
// what the driest month lacks (mm), how mountainous; the choosing field, -1 to 1; how soft its borders are (a pixel's worth of its margins).
void coverWeights(float summer, float warm, float winter, float wets, float growing, float dry, float belts, float field, float s) {
${COVERS.map((_, i) => `  cw${i}_ = 0.0;`).join('\n')}
  s = max(s, 1e-6);
  float lw = log(max(wets, 1e-6));
  float W = ${f(Math.log(1 + CHOICE.wets))};
  float rest = 1.0;
  float k = side_((-1.0 - summer) / ${f(CHOICE.warmth)}, field, s);
  cw0_ = k;
  rest *= 1.0 - k;
  k = side_((${f(BARE_UNDER)} - summer) / ${f(CHOICE.warmth)}, field, s);
  cw1_ = rest * k;
  rest *= 1.0 - k;
  k = side_((${f(Math.log(0.5))} - lw) / W, field, s);
  cw9_ = rest * k;
  rest *= 1.0 - k;
  float mass = ${f(0.0065 * CHOICE.mass)} * clamp(belts, 0.0, 1.0);
  float forest = side_(min((growing + mass - ${f(CHOICE.treeLine)}) / ${f(CHOICE.warmth)}, (lw - ${f(Math.log(1.88))}) / W), field, s);
  if (forest > 0.0) {
    float r = rest * forest;
    float taiga = side_((-1.0 - warm) / ${f(CHOICE.warmth)}, field, s);
    float tropical = side_((winter - 18.0) / ${f(CHOICE.warmth)}, field, s);
    float jungle = side_(-dry / 10.0, field, s);
    cw3_ += r * taiga;
    cw8_ += r * (1.0 - taiga) * tropical * jungle;
    cw7_ += r * (1.0 - taiga) * tropical * (1.0 - jungle);
    cw4_ += r * (1.0 - taiga) * (1.0 - tropical);
    rest *= 1.0 - forest;
  }
  k = side_((8.0 - summer) / ${f(CHOICE.warmth)}, field, s);
  cw2_ += rest * k;
  rest *= 1.0 - k;
  float dry_ = side_(max(-lw / W, (winter - 18.0) / ${f(CHOICE.warmth)}), field, s);
  float hot = side_((warm - 18.0) / ${f(CHOICE.warmth)}, field, s);
  cw7_ += rest * dry_ * hot;
  cw6_ += rest * dry_ * (1.0 - hot);
  cw5_ += rest * (1.0 - dry_);
}
// A spot's summer warmth and rain, shifted by where it lies and how sunny its slope is (cover.ts shiftedBy).
vec2 shiftedBy(float summer, float rain, float floor_, float ridge, float hollow, float sunny) {
  return vec2(summer - ${f(SHIFTS.frost)} * min(1.0, hollow / ${f(SHIFTS.frostDeep)}) + ${f(SHIFTS.sunWarm)} * sunny, rain * (1.0 + ${f(SHIFTS.floorRain)} * floor_ - ${f(SHIFTS.ridgeRain)} * ridge) * (1.0 - ${f(SHIFTS.sunDry)} * sunny));
}
// How far within its woods' limits (cover.ts forestMargin), wholly grown from THIN.within: 0 to 1.
float grownIn(float growing, float belts, float wets, float field) {
  float m = min((growing + ${f(0.0065 * CHOICE.mass)} * clamp(belts, 0.0, 1.0) - ${f(CHOICE.treeLine)}) / ${f(CHOICE.warmth)}, (log(max(wets, 1e-6)) - ${f(Math.log(1.88))}) / ${f(Math.log(1 + CHOICE.wets))}) + field;
  return smoothstep(0.0, ${f(THIN.within)}, m);
}
// How many of its woods' trees are firs, before their groves (cover.ts firShare).
float firShare(float warm, float field) { return (${f(FIRS.warm)} - warm) / ${f(FIRS.warm - FIRS.cold)} + ${f(FIRS.field)} * field; }
// The growing season's warmth (cover.ts growingWarmth).
float growingWarmth(float mean, float half_) {
  float a = max(0.01, abs(half_));
  float c = (${f(CHOICE.grows)} - mean) / a;
  if (c <= -1.0) return mean;
  if (c >= 1.0) return ${f(CHOICE.grows - 5)};
  float t0 = acos(c);
  return mean + a * sin(t0) / t0;
}
${CHOICE_GLSL}
// What the driest moment lacks of being wet enough, mm (cover.ts coverClimate; climate.ts wetEnough).
float dryOf(float rain, float driest) { return min(60.0, 100.0 - rain * 40.0) - rain * driest * 1000.0 / 12.0; }
// A cover's tone now (0 its plants, 1 its canopy, 2 its soil), north (h 0) or south (h 1).
// Its north's and its south's by how far north it is (north: 1; near the equator between them: no line along it).
// Every cover's tone t (0 its plants, 1 its canopy, 2 its soil) summed by its share, the hemisphere h's (0 the north's, N_COVERS the south's).
vec3 tonesOf(int h, int t) { return ${COVERS.map((_, i) => `cw${i}_ * u_tones[(h + ${i}) * ${TONES_EACH} + t]`).join(' + ')}; }
vec3 toneOf(float north, int cover, int tone) { return mix(u_tones[(${N_COVERS} + cover) * ${TONES_EACH} + tone], u_tones[cover * ${TONES_EACH} + tone], north); }
`;
