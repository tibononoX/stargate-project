// What covers the land at a spot (docs/LAND_UP_CLOSE_PLAN.md phase 3; TERRAIN_RULES 5.4): one ground a spot, chosen by its climate there (the maps
// and the gate name them by this same chain, its field even: biomes.ts biomeAt), each threshold moved by a field of the planet's own (the choosing field, look.ts
// `choice`, its own salt: salts.ts) within so much of its plants' tolerance: its borders crisp and ragged, as wide as the climate changes slowly, the same from
// any height; the tree line where the growing season's warmth is 6.4 °C (Körner and Paulsen 2004), higher on great masses of mountains. Each its
// own tones in each season, the 2D game's for its biome (shared landCover): a reference, not a rule (the owner, 2026-12-11). The graphics card's
// the same (COVER_GLSL), but for its edges, a pixel wide (`soft`): so from afar, where a pixel holds both, it shows their mixture. Pure.
import { landCover, rockOf, ROCK_COLORS, seasonAt, type Biome, type Environment, type Variant } from '@stargate/shared';
import { BARE_UNDER, BIOME_ROWS, fieldOf, GROVES_OF_OLD, rowOf, type BiomeName, type BiomeRow, type Stand } from './biomeKit.ts';
import { EARTHLIKE, groundKind, rustOf, type KitNumbers } from './kit.ts';
import { formsKept } from './forms.ts';
import { wetEnough } from './climate.ts';
import { look, lookAt } from './look.ts';
import { fireShares, type FireHere } from './fire.ts';
import { DRY_HERE, WET_COVERS, WET_GLSL, WET_TAKE, wetShares, type WetCover, type WetHere } from './wetGround.ts';
import type { V3 } from './globeMap.ts';

/** The land's covers, the quick biomes' (biomes.ts) but the sea's. */
/** The covers, by the biomes' table (biomeKit.ts: their rows, in their order). */
export const COVERS: readonly BiomeName[] = BIOME_ROWS.map((r) => r.name);
export type Cover = BiomeName;
export const N_COVERS = COVERS.length;
/** Which of them are woods (their trees standing: treePlaces.ts), and how much of them: their rows'. */
export const WOODED: Record<Cover, number> = fieldOf('wooded');
/** How much of their open ground grows grass (its tufts, turf.ts; its texture, glTrial.ts GROUND_LAY): none on ice, bare rock or a desert's sand. */
export const GRASSY: Record<Cover, number> = fieldOf('grassy');
/** GLSL: a number a cover (WOODED, GRASSY), by its place in COVERS. */
/** How each cover's trees stand (biomeKit.ts `stand`): the woods' groves and glades of old where its row says nothing. */
export const STANDS: Record<Cover, Stand> = fieldOf('stand') as Record<Cover, Stand | undefined> as Record<Cover, Stand>;
for (const c of Object.keys(STANDS) as Cover[]) STANDS[c] ??= GROVES_OF_OLD;
/**
 * How the trees stand at a spot (land.ts woodBy), its covers' make-ups by their shares (`shares`, COVERS' order): how closed their roof is, how fine its
 * gaps, what they open over, moved by where it lies (relief.ts shapeFrom: its valley's floor, its ridge, 0 to 1) and how sunny its slope is (-1 to 1:
 * `shiftedBy`'s). GLSL standHere: the same.
 */
export function standOf(shares: ArrayLike<number>, floor: number, ridge: number, sunny: number): [closed: number, fine: number, over: number] {
  let [closed, fine, over] = [0, 0, 0];
  for (let i = 0; i < COVERS.length; i++) {
    const [w, s] = [shares[i]!, STANDS[COVERS[i]!]];
    if (!w) continue;
    closed += w * s.closed;
    fine += w * s.fine;
    over += w * (s.over - s.byLand * (ridge - floor) - s.bySun * sunny);
  }
  return [closed, fine, over];
}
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
 * season's warmth (°C), how much its driest month lacks of being wet enough (mm: under 0 wet enough), how mountainous it is round it, what its rain's
 * season adds to its dry edge (m: climate.ts seasonTerm, 0 where it all falls in winter, 0.28 in summer). */
export type CoverClimate = { summer: number; warm: number; winter: number; wets: number; growing: number; dry: number; belts: number; term: number };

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
  return { summer, warm, winter: warm - half, wets: rain / Math.max(0.02, 0.02 * warm + term), growing: growingWarmth(warm, half), dry: wetEnough(rain * 1000) - (rain * driest * 1000) / 12, belts, term };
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
/** Where in COVERS each is, for the chain (its GLSL twin's `cw0_` and on). */
const AT = Object.fromEntries(BIOME_ROWS.map((r, i) => [r.name, i])) as Record<BiomeName, number>;
/** The covers of plants: on a world that has none, their place is its badlands', its cold ones' its frost-broken stone's (kit.ts). */
export const PLANT_COVERS: readonly Cover[] = ['tundra', 'taiga', 'woods', 'meadows', 'steppe', 'savanna', 'jungle', 'tussock moor', 'evergreen forest', 'mediterranean', 'heath and moor', 'temperate rainforest', ...WET_COVERS, 'old lava'];
export const COLD_PLANTS: readonly Cover[] = ['tundra', 'taiga', 'tussock moor', 'bog'];
/** How wide the covers' borders are where a pixel is far wider than the field that breaks them near one (the planet from afar, globeGlsl.ts groundAt; the
 * planet viewer, system/surface.ts): what their ragged borders average to over it, in their tolerance's units each way. */
export const FAR_SOFT = 0.4;
/** How sharp the border between a dry world's old high ground and its plains is, m (moved by the field). */
export const HIGH_EDGE = 150;
/** This world's kit, as its land reads it (land.ts): set once its planet is made (globe.ts). */
export const worldKit: KitNumbers = { ...EARTHLIKE };
/**
 * A desert's sand seas, where its rain over its dry edge is under so much (a desert's: 0.5): its driest, some fifth of it (rule 5.2: the Sahara's ergs a fifth
 * of it; the biomes plan's phase 3, part 08). Their edge as smooth as the climate (no choosing field: ragged, it streaked the gravel orange from 1 km up),
 * `soft` times as wide as the covers' own. GLSL: COVER_GLSL's coverWeights, the same.
 */
export const ERG = { wets: 0.085, soft: 3 } as const;
/**
 * The cold and dry lands (phase 6; part 02's rows): under summers of 3 °C, polar desert where the land is low (under `high`, m over its sea), bare rock over
 * it, the mountains'; a desert whose year is under `warm` °C, cold desert; where it is too cold for trees, tussock moor with hardly a season (its summer within
 * `swing` °C of its year's mean, part 02's H < 6) and wet (w over 1), tundra else. Each edge moved by the choosing field, as the chain's others (`edge`: its
 * tolerance, m or °C).
 */
export const POLAR = { high: 1100, edge: 300 } as const;
export const COLD_DESERT = { warm: 12 } as const;
export const MOOR = { swing: 6, edge: 1, hot: [5, 8] } as const;
/** So many trees, of the woods', a tussock moor's giant rosettes stand in, where its year is warmer than MOOR.hot (the hot belt's high moors: part 08). */
export const ROSETTES = 0.12;
/**
 * The evergreen forest (phase 7; part 02's row, "Trees, wet, W ≥ 4"; part 07 [S145]): woods whose coldest season stays over `winter` °C keep their leaves
 * all year, laurels and gums; the woods' broadleaves, bare in winter, colder (its edge moved by the choosing field, as the chain's others).
 */
export const EVERGREEN_WOODS = { winter: 4 } as const;
/**
 * The mediterranean (phase 7; part 02's row): where 60 % of its rain or more falls in its winter half (its rain's season adding under `term` to its dry edge,
 * climate.ts seasonTerm; its tolerance `edge`), its winters over `winter` °C and under the tropics' 18, its summers over `summer`, its rain over its dry edge
 * `wets` or more (a steppe's under it): woods and open land alike, before the woods' rows.
 */
export const MEDITERRANEAN = { term: 0.07, edge: 0.02, winter: -3, summer: 17, wets: 0.75 } as const;
/**
 * Its trees thin out towards its own dry edge (MEDITERRANEAN.wets), not the woods' (1.88: forestMargin): its rain over its dry edge counted so many times more
 * for them, by its share of the place (land.ts grownAt; GLSL grownIn: the same).
 */
export const MED_THIN = 1.88 / MEDITERRANEAN.wets - 1;
/**
 * Heath and moor (phase 7; part 02's row, "Trees, wet, H < 9, S < 16.5, M > 3, R > 0.9, open to the wind: half of such ground, in patches"): where woods
 * could stand but its year swings less than `swing` °C either way, its summers stay under `summer`, its year over `warm`, its rain over `rain` m (tolerance
 * `rains`); half of it, where the choosing field is over 0, in its patches (wind and fire keep woods and heath apart sharply: part 03), woods the rest; where
 * the field is even, `open` over it, heath (the maps, the gate: all of such ground).
 */
export const HEATH = { swing: 9, summer: 16.5, warm: 3, rain: 0.9, rains: 0.15, open: 0.001 } as const;
/**
 * A wood with hardly a year, in the hot belt's highlands: a cloud forest's mossy trees and tree ferns, not the temperate woods' (part 02's row: its year's
 * swing under 5 °C, its summer at most `swing` over its year's mean; its year 9 to 21 °C, `warm`; over 900 m, `high`, where the clouds lie on its slopes; wet,
 * as woods are). On a beach, palms where it is warm (its year over `palms` °C), pines behind cold ones (part 08). Drawn in the woods (treePlaces.ts kindOf),
 * and so kept woods before heath, rainforest and evergreen forest, as part 02's chain has it (coverWeights).
 */
export const CLOUD_BY = { swing: [2, 3], warm: [8, 10], high: [700, 1100], palms: [17, 20] } as const;
const smooth01 = (e: readonly [number, number], v: number) => {
  const t = Math.min(1, Math.max(0, (v - e[0]) / (e[1] - e[0])));
  return t * t * (3 - 2 * t);
};
const mid = (e: readonly [number, number]) => (e[0] + e[1]) / 2;
export const cloudOf = (warm: number, summer: number, above: number) => (1 - smooth01(CLOUD_BY.swing, summer - warm)) * smooth01(CLOUD_BY.warm, warm) * smooth01(CLOUD_BY.high, above);
/**
 * The temperate rainforest (phase 7; part 02's row, "Trees, wet: R > 1.5, S < 23, H < 11; or dry summers, M 3 to 13, R > 0.8"): woods' climate with over
 * `rain` m (tolerance `rains`), summers under `summer` °C, its year swinging under `swing` either way; or with dry summers (MEDITERRANEAN.term) and a mild
 * year, `mild` °C, over `dryRain` m: those before the mediterranean, as the chain has them (the Pacific's north-west).
 */
export const RAINFOREST = { rain: 1.5, rains: 0.15, summer: 23, swing: 11, mild: [3, 13], dryRain: 0.8 } as const;
/**
 * An evergreen forest's trees (part 08): gums on its dry side, from all of them where its rain over its dry edge is under `dry`'s first to none over its second,
 * laurels on its wet side (10 of each); as many fewer trees on its dry side, `sparse` (land.ts woodedAt: more sky than leaf); on its wet side so many tree ferns
 * in its gullies (`ferns`, by how much its place is a valley's floor, `gully`: relief.ts shapeFrom). treePlaces.ts evergreenOf.
 */
export const EVERGREEN_BY = { dry: [2.2, 3.2], gully: [0.45, 0.75], ferns: 0.3, sparse: 0.5 } as const;
/** How much of an evergreen forest's trees are gums there, by its rain over its dry edge. GLSL treePlacesGlsl.ts gumsBy: the same. */
export const gumsBy = (wets: number) => {
  const t = Math.min(1, Math.max(0, (wets - EVERGREEN_BY.dry[0]) / (EVERGREEN_BY.dry[1] - EVERGREEN_BY.dry[0])));
  return 1 - t * t * (3 - 2 * t);
};
/** A beach: the land so high over its sea at most, m, its edge so soft (part 03: the first metres over the sea), on a world with water. */
export const BEACH = { top: 1, soft: 0.4 } as const;
/** How high a place stands for its covers where its sea does not reach (a hollow lower than the sea, the land round it): no beach there, however near the sea's level. GLSL overSea: the same. */
export const inland = (above: number): number => Math.abs(above) + BEACH.top + 2 * BEACH.soft;
/** How near (m) the heights that part a world without water's high ground, plains and old sea floors its own must be for its craters to count (`crater`):
 * past it, its covers as its height has them (the card's cost: cover.ts craterNear, land.ts the same). */
export const CRATER_NEAR = 600;
export function coverWeights(c: CoverClimate, field: number, soft: number, out: Float32Array, kit: KitNumbers = EARTHLIKE, above = Infinity, crater = 0, wet: WetHere = DRY_HERE): Float32Array {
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
  // (Under summers of 3 °C: polar desert on the low land, bare rock on the mountains.)
  const bare = side((BARE_UNDER - c.summer) / T);
  const polar = side((POLAR.high - above) / POLAR.edge);
  out[AT['polar desert']]! += rest * bare * polar;
  out[1]! += rest * bare * (1 - polar);
  rest *= 1 - bare;
  // (Between the tides of a flat coast out of the waves, mangrove or salt marsh; by its fresh water, marsh, swamp, bog or a dry land's ribbon; bogs where it
  // rains enough or lies low enough: wetGround.ts, the biomes plan's phase 8.)
  const w = wet.tan < 1 ? wetShares({ summer: c.summer, warm: c.warm, winter: c.winter, rain: c.wets * Math.max(0.02, 0.02 * c.warm + c.term), growing: c.growing, lw }, field, s, above, wet, { T, W }, CHOICE.treeLine, Math.log(0.5)) : null;
  if (w) {
    out[AT.mangrove]! += rest * w.tide * w.mangrove;
    out[AT['salt marsh']]! += rest * w.tide * (1 - w.mangrove);
    rest *= 1 - w.tide;
  }
  // (The first metres over the sea: its beach.)
  take(AT.beach, ((t) => t * t * (3 - 2 * t))(Math.min(1, Math.max(0, (BEACH.top - above) / (2 * BEACH.soft) + 0.5))));
  if (w) {
    out[AT['green ribbon']]! += rest * w.near * w.ribbon;
    out[AT.bog]! += rest * w.near * (1 - w.ribbon) * w.cold;
    out[AT['swamp forest']]! += rest * w.near * (1 - w.ribbon) * w.swamp;
    out[AT.marsh]! += rest * w.near * (1 - w.ribbon) * (1 - w.cold - w.swamp);
    rest *= 1 - w.near;
    take(AT.bog, w.peat);
  }
  // (A desert, and in its driest its sand seas: ERG.)
  const desert = side((Math.log(0.5) - lw) / W);
  const sand = ((t) => t * t * (3 - 2 * t))(Math.min(1, Math.max(0, ((Math.log(ERG.wets) - lw) / W + ERG.soft * s) / (2 * ERG.soft * s))));
  out[AT['sand sea']]! += rest * desert * sand;
  const cold = side((COLD_DESERT.warm - c.warm) / T);
  out[AT['cold desert']]! += rest * desert * (1 - sand) * cold;
  out[9]! += rest * desert * (1 - sand) * (1 - cold);
  rest *= 1 - desert;
  // Woods where the growing season is warm enough for trees and it rains enough (biomes.ts: its woods' share over 0.565).
  const mass = 0.0065 * CHOICE.mass * Math.min(1, Math.max(0, c.belts));
  const forest = side(Math.min((c.growing + mass - CHOICE.treeLine) / T, (lw - Math.log(1.88)) / W));
  // (A temperate rainforest's: very wet and cool; or dry summers in a mild year, before the mediterranean: RAINFOREST.)
  const rain = c.wets * Math.max(0.02, 0.02 * c.warm + c.term);
  const drySummer = side((MEDITERRANEAN.term - c.term) / MEDITERRANEAN.edge);
  const rainDry = drySummer * side((c.warm - RAINFOREST.mild[0]) / T) * side((RAINFOREST.mild[1] - c.warm) / T) * side((rain - RAINFOREST.dryRain) / RAINFOREST.rains);
  const rainWet = side((rain - RAINFOREST.rain) / RAINFOREST.rains) * side((RAINFOREST.summer - c.summer) / T) * side((RAINFOREST.swing - (c.summer - c.warm)) / T);
  // (Dry summers and mild wet winters: the mediterranean, MEDITERRANEAN.)
  take(AT.mediterranean, drySummer * side((c.winter - MEDITERRANEAN.winter) / T) * side((18 - c.winter) / T) * side((c.summer - MEDITERRANEAN.summer) / T) * side((lw - Math.log(MEDITERRANEAN.wets)) / W) * (1 - forest * rainDry));
  if (forest > 0) {
    const r = rest * forest;
    const taiga = side((-1 - c.warm) / T);
    const tropical = side((c.winter - 18) / T);
    const jungle = side(-c.dry / 10);
    // (Its winters mild: the evergreen forest, EVERGREEN_WOODS.)
    const evergreen = side((c.winter - EVERGREEN_WOODS.winter) / T);
    // (Mild, wet and windy, half of it: heath and moor, HEATH.)
    const heath = side((HEATH.swing - (c.summer - c.warm)) / T) * side((HEATH.summer - c.summer) / T) * side((c.warm - HEATH.warm) / T) * side((rain - HEATH.rain) / HEATH.rains) * side(HEATH.open);
    let mild = r * (1 - taiga) * (1 - tropical);
    out[3]! += r * taiga;
    out[8]! += r * (1 - taiga) * tropical * jungle;
    out[7]! += r * (1 - taiga) * tropical * (1 - jungle);
    const rainforest = 1 - (1 - rainWet) * (1 - rainDry);
    // (A cloud forest's climate stays woods, its mossy trees there: CLOUD_BY's middles, crisp as the chain's others.)
    const cloud = side((mid(CLOUD_BY.swing) - (c.summer - c.warm)) / T) * side((c.warm - mid(CLOUD_BY.warm)) / T) * side((above - mid(CLOUD_BY.high)) / POLAR.edge);
    out[4]! += mild * cloud;
    mild *= 1 - cloud;
    out[AT['heath and moor']]! += mild * heath;
    out[AT['temperate rainforest']]! += mild * (1 - heath) * rainforest;
    out[AT['evergreen forest']]! += mild * (1 - heath) * (1 - rainforest) * evergreen;
    out[4]! += mild * (1 - heath) * (1 - rainforest) * (1 - evergreen);
    rest *= 1 - forest;
  }
  // (Too cold for trees: tussock moor where it has hardly a season and is wet, tundra else.)
  const cold8 = side((8 - c.summer) / T);
  const moor = side((MOOR.swing - (c.summer - c.warm)) / MOOR.edge) * side(lw / W);
  out[AT['tussock moor']]! += rest * cold8 * moor;
  out[2]! += rest * cold8 * (1 - moor);
  rest *= 1 - cold8;
  const dry = side(Math.max(-lw / W, (c.winter - 18) / T));
  const hot = side((c.warm - 18) / T);
  out[7]! += rest * dry * hot;
  out[6]! += rest * dry * (1 - hot);
  out[5]! += rest * (1 - dry);
  // (What the world can have, kit.ts: no plants, their place badlands, frost-broken stone where it is cold; no water, no ice but its caps, and its ground
  // by its past: its old seas' floors in its lowest, its old high ground over the lowest third of its land, its lava plains between.)
  if (kit.noPlants > 0.5)
    for (const p of PLANT_COVERS) {
      const to = AT[COLD_PLANTS.includes(p) ? 'frost-broken stone' : 'badlands'];
      out[to]! += out[AT[p]]!;
      out[AT[p]] = 0;
    }
  if (kit.noWater > 0.5) {
    const caps = side((kit.caps - c.summer) / T);
    // (By its ground as it lies under its craters (`crater`: their height there, relief.ts cratersAt): a crater's floor in the highlands is no lava plain.)
    const sea = side((kit.oldSea - (above - crater)) / HIGH_EDGE);
    const high = side((above - crater - kit.high) / HIGH_EDGE);
    out.fill(0);
    out[AT.ice] = caps;
    out[AT['dried sea bed']] = (1 - caps) * sea;
    out[AT['high ground']] = (1 - caps) * (1 - sea) * high;
    out[AT['lava plain']] = (1 - caps) * (1 - sea) * (1 - high);
  }
  return out;
}

const LAID: [number, number, number] = [0, 0, 0];
/** How much of the place `fired` last read is ash, of its bare lava's share (one cover, 'fresh lava'). GLSL burntAsh_: the same. */
export const ASH = { share: 0 };
/** So many of the trees that would stand there stand dead on it, killed by its fall (docs/flora/18: some 100 a hectare). */
export const ASH_SNAGS = 0.12;
/** How young a flow melts the ice it runs on, years; older, the ice lies over it. */
export const MELTS = 80;
/**
 * What fire laid over a place's covers (`out`: coverWeights'), whatever its climate made of it (fire.ts `h`): its lava bare, its lava its first plants are on, its ash; none under
 * the sea (`above`), nor under the ice of years. GLSL fired: the same.
 */
export function fired(out: Float32Array, c: CoverClimate, field: number, h: FireHere, kit: KitNumbers = EARTHLIKE, above = Infinity): Float32Array {
  ASH.share = 0;
  if (above <= 0 && kit.noWater < 0.5) return out;
  const [bare, old, ash] = fireShares(h, c.warm, c.wets, field, kit.noPlants, LAID);
  const all = bare + old + ash;
  if (all <= 0) return out;
  const k = Math.min(h.years, h.ashYears) < MELTS ? 1 : 1 - out[0]!;
  for (let i = 0; i < out.length; i++) out[i]! *= 1 - k * all;
  out[AT['fresh lava']]! += k * (bare + ash);
  ASH.share = k * ash;
  out[AT['old lava']]! += k * old;
  return out;
}

/** Where its year is now (shared calendar.ts yearPhase: 0 its northern spring's equinox, 0.25 its summer's solstice): Play in 3D sets it each beat. */
export const season = { phase: 0.25 };
/** Each cover's biome in the 2D game and its seasons' variants (summer, autumn, winter, spring), where it has them: its row's `after`. */
const SOURCES: Record<Cover, { biome: Biome; seasons?: readonly [Variant, Variant, Variant, Variant] }> = fieldOf('after');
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

/**
 * The near land's colours on the whole, where a pixel is too wide for what they are made of (glTrial.ts basesAt, soilOf): its meadow's over its grass's tone, its
 * rock's bands', and how much of a tundra is bare soil (so much of it in patches where the noise is over 0.62: 0.227 of the land, worked out).
 */
export const MEADOW_MEAN = [0.865, 0.9425, 0.8275] as const;
export const STONE_MEAN = 0.98;
export const TUNDRA_SOIL = 0.08;
/** Its tones a cover: its open ground's plants, its woods' canopy, its soil or sand. */
export const TONES_EACH = 3;
const rgb = (c: { r: number; g: number; b: number }, k = 1): [number, number, number] => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
type C3 = [number, number, number];
const hexOf = (h: string): C3 => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255) as C3;
const blend = (a: readonly number[], b: readonly number[], t: number): C3 => [0, 1, 2].map((i) => a[i]! + (b[i]! - a[i]!) * t) as C3;
/** Dry grass's colour (the 2D game's straw, shared palette.ts landCover). */
const STRAW = hexOf('#c9b36a');
/**
 * Without free oxygen, no red (the rules' section 7): its grey, a little green, as bright; `rust` 1 as it is. `airless`: its grey alone (the owner,
 * 2026-12-15: no green on an airless planet; that green is of iron worn by water and air, and nothing wears a ground so without either).
 */
export const unrusted = (c: readonly number[], rust: number, airless = false): C3 => {
  const l = (c[0]! + c[1]! + c[2]!) / 3;
  return blend(c, airless ? [l, l, l] : [l * 0.96, l * 1.02, l * 0.95], 0.65 * (1 - rust));
};
/** The colour rust gives a weathered earth, a dust (a Mars's: iron oxides, ochre to red), a basalt. */
const RUSTED = { earth: [0.45, 0.3, 0.2], dust: [0.76, 0.48, 0.3], basalt: [0.36, 0.25, 0.19] } as const;
/**
 * A bare ground's tone (the biomes' table's `paint`), from its world's own rock weathered as the rules' section 7 has it, red only by its rust (kit.ts
 * `rustOf`): `clay`, what its rain wears its rock to, darker for the wet (badlands; an early Earth's; a crystal world's in its own colours); `stone`, its
 * rock broken by the frost, a little paler; `seabed`, an old sea's floor, pale clay, gypsum and salt; `dust`, its old high ground, the palest (an
 * airless world's anorthosite, a Titan's ice under its dust, a Mars's red); `basalt`, its old lava plains, dark (a Titan's organic sand, dark brown).
 * Read by its covers' tones (`seasonsOf`), and so by the planet from afar and by the planet viewer.
 */
export function bareTone(env: Environment, seed: number, paint: NonNullable<BiomeRow['paint']>): C3 {
  const kind = groundKind(env);
  const rust = rustOf(env);
  const airless = kind === 'airless';
  const rock = hexOf(ROCK_COLORS[rockOf(env, seed)]);
  if (paint === 'clay') {
    if (env.biome === 'crystal') return rgb(landCover(env, seed).soil);
    return unrusted(blend(blend(rock, [0.42, 0.4, 0.37], 0.45), RUSTED.earth, 0.3 * rust).map((v) => v * 0.88), rust, airless);
  }
  if (paint === 'stone') return unrusted(blend(rock, [0.62, 0.62, 0.6], 0.3).map((v) => Math.min(1, v * 1.05)), rust, airless);
  // (A beach's sand: its rock ground pale, the paler the older; rusted a little where there is oxygen.)
  if (paint === 'shore') return unrusted(blend(blend(rock, [0.88, 0.83, 0.72], 0.6), RUSTED.dust, 0.15 * rust), rust, airless);
  // (A stony desert's gravel: its rock, browned and darkened by its varnish, redder the more it has rusted.)
  if (paint === 'reg') return unrusted(blend(blend(rock, [0.52, 0.45, 0.36], 0.45), RUSTED.earth, 0.35 * rust).map((v) => v * 0.92), rust, airless);
  if (paint === 'seabed') return unrusted(blend(blend(rock, [0.86, 0.83, 0.77], 0.65), RUSTED.dust, 0.25 * rust), rust, airless);
  if (kind === 'titan') return paint === 'dust' ? [0.5, 0.46, 0.4] : [0.22, 0.18, 0.14];
  if (paint === 'dust') {
    const pale = airless ? blend(hexOf('#bdbab3'), rock, 0.2).map((v) => v * 0.86) : blend(rock, [0.8, 0.76, 0.7], 0.35);
    return unrusted(blend(pale, RUSTED.dust, (kind === 'mars' ? 0.75 : 0.35) * rust), rust, airless);
  }
  return unrusted(blend(blend(hexOf(ROCK_COLORS.basalt), rock, 0.2), RUSTED.basalt, 0.3 * rust), rust, airless);
}
/**
 * How many of their leaves its woods' trees have in each season (summer, autumn, winter, spring): the mean of the flora's broadleaves' year (trees/kinds.ts
 * oak, beech, birch; test/biomeShares.test.ts holds them to it), and the colour of their bare branches, seen from afar over their floor (the biomes plan's
 * phase 2: "bare branches in winter", "with the paint under them").
 */
export const WOODS_LEAVES = [1, 0.9, 0.03, 1] as const;
export const BARE_BRANCHES = [0.36, 0.32, 0.28] as const;
/** A cover's tones in each of its seasons (summer, autumn, winter, spring), as the 2D game paints its biome there: a world's own. */
/**
 * What a sandy ground reflects of the light at least (its albedo, docs/terrain/sources.md [S249]: deserts 0.20 to 0.45, dry sand 0.35 to 0.45), its
 * tone's hue kept (docs/real-sky-plan/05 phase 2: the land lit by its star as it is). The 2D's tones, made for its flat
 * light, are darker taken as what they reflect: a desert's some 0.14; every other ground's already in its measured range (plants 0.16, woods 0.09, soil 0.15).
 */
export const SAND_ALBEDO: Partial<Record<Cover, number>> = { desert: 0.35, 'sand sea': 0.4, beach: 0.35, 'dried sea bed': 0.4 };
/** sRGB made linear and back (IEC 61966-2-1): light.ts reflects. */
const linear = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const written = (l: number) => (l <= 0.0031308 ? 12.92 * l : 1.055 * l ** (1 / 2.4) - 0.055);
/** A tone at least as bright as that albedo, as what it reflects, its hue kept (none of it past white). */
export function atLeast(tone: readonly number[], albedo: number): number[] {
  const l = tone.map(linear);
  const bright = 0.2126 * l[0]! + 0.7152 * l[1]! + 0.0722 * l[2]!;
  if (bright >= albedo || bright <= 0) return [...tone];
  return l.map((c) => written(Math.min(1, (c * albedo) / bright)));
}
function seasonsOf(env: Environment, seed: number, cover: Cover): number[][] {
  const { biome, seasons } = SOURCES[cover];
  // (A bare ground: its one tone, the same all year, from its own rock: bareTone.)
  const paint = rowOf(cover)?.paint;
  if (paint) {
    const t = atLeast(bareTone(env, seed, paint), SAND_ALBEDO[cover] ?? 0);
    return [0, 1, 2, 3].map(() => [...t, ...t, ...t]);
  }
  return [0, 1, 2, 3].map((k) => {
    const lc = landCover({ ...env, biome, ...(seasons ? { variant: seasons[k] } : {}) } as Environment, seed);
    // (A steppe: the plains' grass dried towards its soil.)
    const grass = cover === 'steppe' ? rgb(lc.grass).map((v, i) => v * 0.6 + rgb(lc.soil)[i]! * 0.4) : rgb(lc.grass);
    // (Its soil without the red of rust where there is no oxygen to rust it: unrusted.)
    const soil = atLeast(unrusted(rgb(lc.soil), groundKind(env) === 'titan' ? 1 : rustOf(env), groundKind(env) === 'airless'), SAND_ALBEDO[cover] ?? 0);
    // (Its woods' canopy as many of their leaves as are on them then, their bare branches over their floor seen through the rest: WOODS_LEAVES; in its
    // autumn its world's own, a little redder or yellower: forms.ts.)
    const leaves = cover === 'woods' ? WOODS_LEAVES[k]! : 1;
    const autumn = cover === 'woods' && k === 1 ? formsKept(seed).autumn : [1, 1, 1];
    const canopy = rgb(lc.forest, 1.3).map((v, i) => v * autumn[i]! * leaves + (soil[i]! * 0.5 + BARE_BRANCHES[i]! * 0.5) * (1 - leaves));
    // (Its own tones where no 2D look has them: its row's tint, biomeKit.ts.)
    // (Its own tones where no 2D look has them, its row's tint; a dry summer's year where its 2D look has none: its plants so much straw then, the 2D
    // game's: biomeKit.ts.)
    const [tint, straw, year] = [rowOf(cover)?.tint, rowOf(cover)?.straw, rowOf(cover)?.year];
    const own = [(straw ? blend(grass, STRAW, straw[k]!) : grass).map((v, i) => v * (year ? year[k]![i]! : 1)), canopy, soil];
    return own.flatMap((t, n) => t.map((v, i) => v * (tint ? tint[n]![i]! : 1)));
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
// (Four at most: the planet viewer keeps their shares in a texture's four numbers, system/season.ts. The mediterranean's straw year is not among them: from
// afar it keeps its summer's.)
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
 * where it is `warm`, so more as one climbs or goes towards the pole; the choosing field as much as `field` more or fewer, over hundreds of metres; stand
 * by stand (treePlaces.ts ONE_KIND, kindOf): stands of either, ever mixed, never one or the other alone (`few`).
 */
export const FIRS = { warm: 9, cold: -3, field: 0.35, few: 0.04 } as const;
/** In a taiga, so many of its trees are conifers, the rest birches (docs/biomes-plan/08: 8 spruce or larch, 1 pine, 1 birch). */
export const TAIGA_FIRS = 0.9;
/**
 * A desert's cacti, on a world that has them (forms.ts): as many as so much of a wood (some 10 a hectare where they stand thickest: part 08). A savanna's
 * trees kept off the patches its fires keep open (look.ts `fire`): so many of them there, from none to all as its pattern goes from `open` to `shut`.
 */
export const CACTI = 0.25;
export const FIRE = { open: 0.38, shut: 0.62, fewest: 0.15 } as const;
/** How many of a savanna's trees stand at a place by its fires (its pattern there, 0 to 1). GLSL: the same in treePlacesGlsl.ts. */
export const unburnt = (fire: number) => {
  const t = Math.min(1, Math.max(0, (fire - FIRE.open) / (FIRE.shut - FIRE.open)));
  return FIRE.fewest + (1 - FIRE.fewest) * t * t * (3 - 2 * t);
};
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
const WET_STEPS = WET_TAKE(Object.fromEntries(WET_COVERS.map((c) => [c, AT[c]])) as Record<WetCover, number>, CHOICE.warmth, CHOICE.treeLine, Math.log(0.5));
/** The wet covers whose plants have all the water they need (wetGround.ts WATERED): their share of a place. A bog's poor, as its climate has it. */
const DRINKS = WET_COVERS.filter((c) => c !== 'bog').map((c) => AT[c]);
export const wateredShare = (shares: ArrayLike<number>) => DRINKS.reduce((sum, i) => sum + shares[i]!, 0);
/** GLSL: coverWeights (the same), and each cover's tones now (u_tones: tonesNow's, the north's then the south's). */
export const COVER_GLSL = `
#ifndef COVER_GLSL_
#define COVER_GLSL_
uniform vec3 u_tones[${2 * N_COVERS * TONES_EACH}];
// Its north's season: 1 the middle of its summer, -1 of its winter.
uniform float u_season;
float side_(float m, float field, float s) { return smoothstep(-s, s, m + field); }
// What a place's wet ground goes by, set before its covers are chosen (wetGround.ts WetHere; dry as it is here).${WET_GLSL}
// Its craters' height there, m (relief.ts cratersOf): a world without water's high ground and plains told by its ground as it lies under them; only where
// its height is near the ones that part them (craterNear: farther, its craters change nothing of it but on a big one's rim).
float craterUnder_ = 0.0;
// (So high over its sea, m, for its covers; sealess: 1 where that does not reach, cover.ts inland.)
float overSea(float above, float sealess) { return sealess > 0.5 ? abs(above) + ${f(BEACH.top + 2 * BEACH.soft)} : above; }
bool craterNear(float above) { return abs(above - kit_.w) < ${f(CRATER_NEAR)} || abs(oldSea_ - above) < ${f(CRATER_NEAR)}; }
// How fresh its ground is there, 0 to 1 (relief.ts craterFresh): a young crater's bowl, ejecta and rays.
float craterFresh_ = 0.0;
// Each cover's share of the spot, one float each (the card keeps them as it keeps any other, not as an array): cw0_ ice to cw9_ desert, COVERS' order.
float ${COVERS.map((_, i) => `cw${i}_`).join(', ')};
// Each cover's share of the spot (cover.ts coverWeights): summer, year and winter warmth so high, rain over the dry edge, the growing season's warmth,
// what the driest month lacks (mm), how mountainous; the choosing field, -1 to 1; how soft its borders are (a pixel's worth of its margins).
// (Its last, above: so high over its sea's level, m: a world without water's old high ground over its plains.)
void coverWeights(float summer, float warm, float winter, float wets, float growing, float dry, float term, float belts, float field, float s, float above) {
${COVERS.map((_, i) => `  cw${i}_ = 0.0;`).join('\n')}
  s = max(s, 1e-6);
  // (A world without water's, by its caps, its old seas' floors and its high ground alone, at once: nothing of what follows is of one. The same as above.)
  if (kit_.x > 0.5) {
    float caps = side_((kit_.z - summer) / ${f(CHOICE.warmth)}, field, s);
    float sea = side_((oldSea_ - (above - craterUnder_)) / ${f(HIGH_EDGE)}, field, s);
    float high = side_((above - craterUnder_ - kit_.w) / ${f(HIGH_EDGE)}, field, s);
    cw${AT.ice}_ = caps;
    cw${AT['dried sea bed']}_ = (1.0 - caps) * sea;
    cw${AT['high ground']}_ = (1.0 - caps) * (1.0 - sea) * high;
    cw${AT['lava plain']}_ = (1.0 - caps) * (1.0 - sea) * (1.0 - high);
    return;
  }
  float lw = log(max(wets, 1e-6));
  float W = ${f(Math.log(1 + CHOICE.wets))};
  float rest = 1.0;
  float k = side_((-1.0 - summer) / ${f(CHOICE.warmth)}, field, s);
  cw0_ = k;
  rest *= 1.0 - k;
  k = side_((${f(BARE_UNDER)} - summer) / ${f(CHOICE.warmth)}, field, s);
  float polar_ = side_((${f(POLAR.high)} - above) / ${f(POLAR.edge)}, field, s);
  cw${AT['polar desert']}_ = rest * k * polar_;
  cw1_ = rest * k * (1.0 - polar_);
  rest *= 1.0 - k;${WET_STEPS.tide}
  k = smoothstep(${f(-BEACH.soft)}, ${f(BEACH.soft)}, ${f(BEACH.top)} - above);
  cw${AT.beach}_ = rest * k;
  rest *= 1.0 - k;${WET_STEPS.fresh}
  k = side_((${f(Math.log(0.5))} - lw) / W, field, s);
  float sand_ = side_((${f(Math.log(ERG.wets))} - lw) / W, 0.0, ${f(ERG.soft)} * s);
  cw${AT['sand sea']}_ = rest * k * sand_;
  float cold_ = side_((${f(COLD_DESERT.warm)} - warm) / ${f(CHOICE.warmth)}, field, s);
  cw${AT['cold desert']}_ = rest * k * (1.0 - sand_) * cold_;
  cw9_ = rest * k * (1.0 - sand_) * (1.0 - cold_);
  rest *= 1.0 - k;
  float mass = ${f(0.0065 * CHOICE.mass)} * clamp(belts, 0.0, 1.0);
  float forest = side_(min((growing + mass - ${f(CHOICE.treeLine)}) / ${f(CHOICE.warmth)}, (lw - ${f(Math.log(1.88))}) / W), field, s);
  float rain_ = wets * max(0.02, 0.02 * warm + term);
  float drySummer_ = side_((${f(MEDITERRANEAN.term)} - term) / ${f(MEDITERRANEAN.edge)}, field, s);
  float rainDry_ = drySummer_ * side_((warm - ${f(RAINFOREST.mild[0])}) / ${f(CHOICE.warmth)}, field, s) * side_((${f(RAINFOREST.mild[1])} - warm) / ${f(CHOICE.warmth)}, field, s) * side_((rain_ - ${f(RAINFOREST.dryRain)}) / ${f(RAINFOREST.rains)}, field, s);
  float rainWet_ = side_((rain_ - ${f(RAINFOREST.rain)}) / ${f(RAINFOREST.rains)}, field, s) * side_((${f(RAINFOREST.summer)} - summer) / ${f(CHOICE.warmth)}, field, s) * side_((${f(RAINFOREST.swing)} - (summer - warm)) / ${f(CHOICE.warmth)}, field, s);
  k = drySummer_ * side_((winter - ${f(MEDITERRANEAN.winter)}) / ${f(CHOICE.warmth)}, field, s) * side_((18.0 - winter) / ${f(CHOICE.warmth)}, field, s)
    * side_((summer - ${f(MEDITERRANEAN.summer)}) / ${f(CHOICE.warmth)}, field, s) * side_((lw - ${f(Math.log(MEDITERRANEAN.wets))}) / W, field, s) * (1.0 - forest * rainDry_);
  cw${AT.mediterranean}_ += rest * k;
  rest *= 1.0 - k;
  if (forest > 0.0) {
    float r = rest * forest;
    float taiga = side_((-1.0 - warm) / ${f(CHOICE.warmth)}, field, s);
    float tropical = side_((winter - 18.0) / ${f(CHOICE.warmth)}, field, s);
    float jungle = side_(-dry / 10.0, field, s);
    float evergreen_ = side_((winter - ${f(EVERGREEN_WOODS.winter)}) / ${f(CHOICE.warmth)}, field, s);
    float heath_ = side_((${f(HEATH.swing)} - (summer - warm)) / ${f(CHOICE.warmth)}, field, s) * side_((${f(HEATH.summer)} - summer) / ${f(CHOICE.warmth)}, field, s)
      * side_((warm - ${f(HEATH.warm)}) / ${f(CHOICE.warmth)}, field, s) * side_((rain_ - ${f(HEATH.rain)}) / ${f(HEATH.rains)}, field, s) * side_(${f(HEATH.open)}, field, s);
    float mild_ = r * (1.0 - taiga) * (1.0 - tropical);
    cw3_ += r * taiga;
    cw8_ += r * (1.0 - taiga) * tropical * jungle;
    cw7_ += r * (1.0 - taiga) * tropical * (1.0 - jungle);
    float rainforest_ = 1.0 - (1.0 - rainWet_) * (1.0 - rainDry_);
    float cloud_ = side_((${f(mid(CLOUD_BY.swing))} - (summer - warm)) / ${f(CHOICE.warmth)}, field, s) * side_((warm - ${f(mid(CLOUD_BY.warm))}) / ${f(CHOICE.warmth)}, field, s)
      * side_((above - ${f(mid(CLOUD_BY.high))}) / ${f(POLAR.edge)}, field, s);
    cw4_ += mild_ * cloud_;
    mild_ *= 1.0 - cloud_;
    cw${AT['heath and moor']}_ += mild_ * heath_;
    cw${AT['temperate rainforest']}_ += mild_ * (1.0 - heath_) * rainforest_;
    cw${AT['evergreen forest']}_ += mild_ * (1.0 - heath_) * (1.0 - rainforest_) * evergreen_;
    cw4_ += mild_ * (1.0 - heath_) * (1.0 - rainforest_) * (1.0 - evergreen_);
    rest *= 1.0 - forest;
  }
  k = side_((8.0 - summer) / ${f(CHOICE.warmth)}, field, s);
  float moor_ = side_((${f(MOOR.swing)} - (summer - warm)) / ${f(MOOR.edge)}, field, s) * side_(lw / W, field, s);
  cw${AT['tussock moor']}_ += rest * k * moor_;
  cw2_ += rest * k * (1.0 - moor_);
  rest *= 1.0 - k;
  float dry_ = side_(max(-lw / W, (winter - 18.0) / ${f(CHOICE.warmth)}), field, s);
  float hot = side_((warm - 18.0) / ${f(CHOICE.warmth)}, field, s);
  cw7_ += rest * dry_ * hot;
  cw6_ += rest * dry_ * (1.0 - hot);
  cw5_ += rest * (1.0 - dry_);
  // (What the world can have, kit.ts, worldGlsl.ts kit_ and oldSea_: no plants, their place badlands, frost-broken stone where cold; no water, no ice
  // but its caps, its ground by its past.)
  if (kit_.y > 0.5) {
${PLANT_COVERS.map((p) => `    cw${AT[COLD_PLANTS.includes(p) ? 'frost-broken stone' : 'badlands']}_ += cw${AT[p]}_;\n    cw${AT[p]}_ = 0.0;`).join('\n')}
  }
}
// A spot's summer warmth and rain, shifted by where it lies and how sunny its slope is (cover.ts shiftedBy).
vec2 shiftedBy(float summer, float rain, float floor_, float ridge, float hollow, float sunny) {
  return vec2(summer - ${f(SHIFTS.frost)} * min(1.0, hollow / ${f(SHIFTS.frostDeep)}) + ${f(SHIFTS.sunWarm)} * sunny, rain * (1.0 + ${f(SHIFTS.floorRain)} * floor_ - ${f(SHIFTS.ridgeRain)} * ridge) * (1.0 - ${f(SHIFTS.sunDry)} * sunny));
}
// How the trees stand there (cover.ts standOf): how closed their roof, how fine its gaps, what they open over, moved by where it lies and how sunny.
vec3 standHere(float floor_, float ridge, float sunny) {
  return vec3(${COVERS.map((c, i) => (STANDS[c].closed ? `${f(STANDS[c].closed)} * cw${i}_` : '')).filter(Boolean).join(' + ') || '0.0'},
    ${COVERS.map((c, i) => (STANDS[c].fine ? `${f(STANDS[c].fine)} * cw${i}_` : '')).filter(Boolean).join(' + ') || '0.0'},
    ${COVERS.map((c, i) => `cw${i}_ * (${f(STANDS[c].over)}${STANDS[c].byLand ? ` - ${f(STANDS[c].byLand)} * (ridge - floor_)` : ''}${STANDS[c].bySun ? ` - ${f(STANDS[c].bySun)} * sunny` : ''})`).join(' + ')});
}
// How much of it is wet ground (wetGround.ts WET_COVERS).
float wetGround() { return ${WET_COVERS.map((c) => `cw${AT[c]}_`).join(' + ')}; }
// How much of it its plants have all the water they need on (cover.ts wateredShare).
float watered() { return ${DRINKS.map((i) => `cw${i}_`).join(' + ')}; }
// How far within its woods' limits (cover.ts forestMargin), wholly grown from THIN.within: 0 to 1.
float grownIn(float growing, float belts, float wets, float field) {
  wets = wateredBy(wets * (1.0 + ${f(MED_THIN)} * cw${AT.mediterranean}_), watered());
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
#endif
`;

/**
 * How much of its ground a full wood hides, seen from straight above: by its trees as they are drawn (measured on 2026-12-17 on world 3000's own species, the share
 * of a tile under their living crowns: 0.14 to 0.46 in full woods of every kind; the hand-made trees before them, some 0.65); by its crowns all told, a closed
 * roof's. Seen aslant, more: its gaps as many times over as the way through its crowns is longer. What is still drawn is not painted as well (docs/DETAIL_PLAN.md
 * phase 3): the ground under drawn trees is painted as what they leave out of that, a thin wood's hardly, and takes all of it on as they go. (A closed wood's painted
 * all along, as it was: far off its trees are drawn by groups, a third of them, and with its floor between them a jungle came out brown from 2.5 km up, 2026-12-16.)
 */
export const WOOD_HIDES = { drawn: 0.3, all: 0.95 } as const;
/** How much of the ground shows through so full a wood (0 to 1), seen so steeply over it (the sine). GLSL woodGaps: the same. */
export const woodGaps = (full: number, up: number, hides: number) => (1 - hides * Math.min(1, full)) ** (1 / Math.max(up, 0.08));
/**
 * How much of the land its woods' crowns hide, 0 to 1, where it is so wet (`wets`), its woods so far grown (land.ts grownAt): as many as its trees' own rule grows there (land.ts
 * woodedAt), as wide as they grow; `fire`: the savanna's patches' noise, 0.5 on the whole. GLSL CROWNS_GLSL: the same.
 */
export function crownsOver(shares: ArrayLike<number>, wets: number, grown: number, fire = 0.5): number {
  const all = COVERS.reduce((sum, c, i) => sum + WOODED[c] * shares[i]!, 0);
  const less = shares[AT.savanna]! * WOODED.savanna * (1 - unburnt(fire)) + shares[AT['evergreen forest']]! * EVERGREEN_BY.sparse * gumsBy(wets);
  return Math.max(0, all - less) * (THIN.fewest + (1 - THIN.fewest) * grown) * (THIN.smallest + (1 - THIN.smallest) * grown) ** 2;
}
/**
 * GLSL, the land's, its crowns as they are painted where no tree is drawn (docs/DETAIL_PLAN.md phase 3): as many as its trees' own rule grows there (land.ts woodedAt,
 * treePlacesGlsl.ts), as wide as they grow. `crownsLess`: what its covers' shares of woods (WOODED) lose, its savanna's where it burnt (fire: look.ts `fire`, 0.5 on
 * the whole), its evergreen forest's on its dry side; `crownsGrown`: towards its woods' limit they are fewer, and smaller.
 */
export const CROWNS_GLSL = `
float crownsLess(float wets, float fire) {
  return cw${AT.savanna}_ * ${f(Number((WOODED.savanna * (1 - FIRE.fewest)).toFixed(4)))} * (1.0 - smoothstep(${f(FIRE.open)}, ${f(FIRE.shut)}, fire))
    + cw${AT['evergreen forest']}_ * ${f(EVERGREEN_BY.sparse)} * (1.0 - smoothstep(${EVERGREEN_BY.dry.map(f).join(', ')}, wets));
}
float crownsGrown(float grown) { float wide = mix(${f(THIN.smallest)}, 1.0, grown); return mix(${f(THIN.fewest)}, 1.0, grown) * wide * wide; }`;
/** GLSL: what fire laid over its covers (`fired`: the same; needs COVER_GLSL, fire.ts FIRE_GLSL, its place read by fireAt). */
export const FIRED_GLSL = `
float burnt_ = 0.0;
float burntAsh_ = 0.0;
void fired(float warm, float wets, float field, float above) {
  burnt_ = burntAsh_ = 0.0;
  if (above <= 0.0 && kit_.x < 0.5) return;
  vec3 laid = fireShares(warm, wets, field, kit_.y);
  float all = laid.x + laid.y + laid.z;
  if (all <= 0.0) return;
  float k = min(fireYears_, fireAshYears_) < ${f(MELTS)} ? 1.0 : 1.0 - cw0_;
  burnt_ = k * all;
${COVERS.map((_, i) => `  cw${i}_ *= 1.0 - burnt_;`).join('\n')}
  cw${AT['fresh lava']}_ += k * (laid.x + laid.z);
  burntAsh_ = k * laid.z;
  cw${AT['old lava']}_ += k * laid.y;
}`;
