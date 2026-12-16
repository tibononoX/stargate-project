// Wet ground (the biomes plan's phase 8, docs/biomes-plan/13): which of the land's covers the water in its ground makes, by how high a place stands over its
// own water (nearWater.ts: its lake's, its river's; the sea's apart), how flat it lies, whether its coast is out of the waves and its climate: marsh, swamp
// forest, bog, mangrove, salt marsh, and the green ribbon along the water of a dry land. Nothing of it is kept anywhere: each place's water is known already
// (terrain.ts WATER_KEPT). Then what stands in its water and by it, zone by zone. Read by the covers' chain (cover.ts coverWeights and its GLSL: A CHANGE TO ONE IS A
// CHANGE TO THE OTHER), by the trees (treePlaces.ts) and by what grows low (thingPlaces.ts). Pure.

/** Its covers, in their rows' order (biomeKit.ts). */
export const WET_COVERS = ['marsh', 'swamp forest', 'bog', 'mangrove', 'salt marsh', 'green ribbon'] as const;
export type WetCover = (typeof WET_COVERS)[number];
export const isWet = (cover: string | null): cover is WetCover => (WET_COVERS as readonly string[]).includes(cover ?? '');

/**
 * What a place's wetness goes by: how high it stands over its own fresh water, m (under 0, how deep it lies; far over it where it has none), how much that changes
 * over a pixel, how steep its big forms are (a tangent), how much of a valley's floor it is (relief.ts shapeFrom), how far its coast is out of the waves; whether its water runs (1 a river's, 0 a lake's).
 */
export type WetHere = { low: number; soft: number; tan: number; floor: number; tide: number; run: number };
export const NO_WATER_BY = 1000;
export const DRY_HERE: WetHere = { low: NO_WATER_BY, soft: 0, tan: 10, floor: 0, tide: 0, run: 0 };

/**
 * Marsh (docs/biomes-plan/04): from so deep in its water up to so high over it, on the whole, so much more or less by the choosing field: here a wide one, there a bare
 * bank. `flat`: none where its big forms are steeper than the second, all under the first (tangents). A river's ground is told as rising 4 cm a metre off it
 * (nearWater.ts RIVER.falls): 1.2 m over its water is some 20 m from it. `edge`: how crisp, m.
 */
export const MARSH = { top: 1.25, by: 0.95, deep: -2, flat: [0.12, 0.2], edge: 0.06 } as const;
/**
 * By a river (the owner, 2026-12-16: the trees round it its biome's own, none in it) no swamp, no bog of its water's and no marsh's willows: its biome's trees down to its bank, and
 * at its water's edge alone a fringe of a marsh's reeds and sedges, up to so high, so much more or less by the choosing field: under where a marsh's trees begin
 * (`MARSH_TREES`); its water open from so deep. A dry land's keeps its ribbon.
 */
export const RUNS = { top: 0.3, by: 0.25, deep: -0.25 } as const;
/** A dry land's green ribbon, its rain under its dry edge: up to so high over its water (some 130 m from a river), so much more or less; where trees can grow. */
export const RIBBON = { top: 6, by: 2.2, deep: -0.3 } as const;
/**
 * The same from afar, where its rivers are a share of a map's cell (globeGlsl.ts groundAt): some so many m wide on the whole, where so much of its cell is a river's
 * (from none to all: a stream of some 4 m), so much of a pixel at most.
 */
export const RIBBON_FAR = { wide: 260, river: [0.004, 0.012], most: 0.75 } as const;
/** Swamp forest in a marsh's place where trees grow and its year is over `warm` °C: up to so much higher than a marsh. */
export const SWAMP = { warm: 14, higher: 0.8 } as const;
/**
 * Bog: a marsh's place where its year is under `warm` °C, its water's edge alone (`deep`); the cold woods' flat floors (raised bog: `floor`, its tolerance, `few`
 * of them by the choosing field, `flat`); and where it rains `rain` m a year and more under cool summers, its year mild, all but steep ground (blanket bog). None
 * under summers of `summer` °C.
 */
export const BOG = { warm: 3, deep: -0.2, floor: 0.85, floors: 0.1, few: 0.3, flat: [0.04, 0.08], rain: 1.2, rains: 0.15, cool: 15, mild: [3, 12], steep: [0.1, 0.18], summer: 5 } as const;
/**
 * Between the tides, on a flat coast out of the waves: from so far under the sea's level to so high over it, m; flat as a delta; mangrove where its winters stay
 * over 18 °C, salt marsh else; none on a desert's coast. Out of the waves: where the planet's country (look.ts `country`, 26 km) goes from the first to the second, or
 * by a river's mouth (its water under so high over it).
 */
export const TIDE = { deep: -0.6, top: 1.2, flat: [0.03, 0.06], winter: 18, out: [0.5, 0.56], mouth: [5, 2], own: 0.15 } as const;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const LOG_WOODS = Math.log(1.88);
/** The tolerances of the covers' chain (cover.ts CHOICE): °C, and its rain's logarithm. */
export type Tolerances = { T: number; W: number };

/** How far its coast is out of the waves there: the planet's country, 0 to 1, and how high it stands over its own fresh water. GLSL tideOf: the same. */
export const tideOf = (country: number, low: number) => Math.max(smooth(TIDE.out[0], TIDE.out[1], country), 1 - smooth(TIDE.mouth[1], TIDE.mouth[0], low));
/** (Nor on bare gravel, a braided river's bars: nearWater.ts BARRED.) No fresh water's where so much of its ground is salt: nothing but its own plants by a salt lake (nearWater.ts RIM). */
export const SALTED = 0.05;
/** Whether a place's water is its sea's own (as high over it as over its sea): no fresh water's, its tides' (`TIDE`). */
export const seasOwn = (low: number, above: number) => Math.abs(low - above) < TIDE.own;

/** How much of a place each of the wet covers is, 0 to 1, one after the other as the chain takes them: the tide's two before the beach, the fresh water's after it. */
export type WetShares = { tide: number; mangrove: number; near: number; ribbon: number; swamp: number; cold: number; peat: number };
export type WetClimate = { summer: number; warm: number; winter: number; rain: number; growing: number; lw: number };
export function wetShares(c: WetClimate, field: number, s: number, above: number, h: WetHere, { T, W }: Tolerances, treeLine: number, desertAt: number): WetShares {
  const side = (m: number) => smooth(-s, s, m + field);
  const e = Math.max(MARSH.edge, h.soft);
  const over = (v: number) => smooth(-e, e, v);
  const tide = h.tide > 0 ? h.tide * over(TIDE.top - above) * over(above - TIDE.deep) * (1 - smooth(TIDE.flat[0], TIDE.flat[1], h.tan)) * (1 - side((desertAt - c.lw) / W)) : 0;
  const ribbon = side(-c.lw / W);
  const cold = side((BOG.warm - c.warm) / T);
  const trees = side((c.lw - LOG_WOODS) / W);
  const still = 1 - h.run;
  const boggy = cold * still;
  const swamp = (1 - cold) * side((c.warm - SWAMP.warm) / T) * trees * still;
  const top = ((MARSH.top + MARSH.by * field) * still + (RUNS.top + RUNS.by * field) * h.run + SWAMP.higher * swamp) * (1 - ribbon) + (RIBBON.top + RIBBON.by * field) * ribbon;
  const deep = ((MARSH.deep * (1 - cold) + BOG.deep * cold) * still + RUNS.deep * h.run) * (1 - ribbon) + RIBBON.deep * ribbon;
  const near = over(top - h.low) * over(h.low - deep) * (1 - smooth(MARSH.flat[0], MARSH.flat[1], h.tan)) * (1 - ribbon + ribbon * side((c.growing - treeLine) / T));
  const raised = cold * side((h.floor - BOG.floor) / BOG.floors - BOG.few) * (1 - smooth(BOG.flat[0], BOG.flat[1], h.tan));
  const blanket = side((c.rain - BOG.rain) / BOG.rains) * side((BOG.cool - c.summer) / T) * side((BOG.mild[1] - c.warm) / T) * side((c.warm - BOG.mild[0]) / T) * (1 - smooth(BOG.steep[0], BOG.steep[1], h.tan));
  return { tide, mangrove: side((c.winter - TIDE.winter) / T), near, ribbon, swamp, cold: boggy, peat: trees * (1 - (1 - raised) * (1 - blanket)) * side((c.summer - BOG.summer) / T) };
}

/** Its plants have all the water they need: its rain over its dry edge counts as so much at least (cover.ts forestMargin, its trees' and its plants' growth), by how much of the place it is. */
export const WATERED = 3;
export const wateredBy = (wets: number, share: number) => wets + share * Math.max(0, WATERED - wets);

// ------------------------------------------------------------------------------------------------ what stands in it

/** A marsh's trees, its willows and its alders, a step above its water alone (docs/flora/16): from none to all, m over it. */
export const MARSH_TREES = [0.75, 0.95] as const;
/** How deep a swamp's trees stand at most, m; fewer from the first on; how far under the sea's level a mangrove's. */
export const IN_WATER = { swamp: 1.5, fewer: [1.5, 0.4], mangrove: 0.6 } as const;
/** How many of its own trees a wet cover has there, 0 to 1, so high over its water. GLSL wetTrees: the same. */
export const wetTrees = (cover: string | null, low: number) =>
  cover === 'marsh' ? smooth(MARSH_TREES[0], MARSH_TREES[1], low) : cover === 'swamp forest' ? 1 - 0.7 * smooth(IN_WATER.fewer[1], IN_WATER.fewer[0], -low) : 1;
/** Whether a tree of that cover may stand where its ground lies so deep under its water (nearWater.ts depth) and so high over its sea: the dry land's as ever (`shore`, `bar`). */
export const treeStands = (cover: string | null, deep: number, over: number, shore: number, bar: number) =>
  cover === 'mangrove' ? over > -IN_WATER.mangrove : over >= shore && deep <= (cover === 'swamp forest' ? IN_WATER.swamp : bar);

/** How deep what grows low in a wet cover may stand: past it, open water, m. */
export const LOW_DEEP = 2;
/**
 * What grows low in a wet cover, by how high it stands over its water (`low`, m; a tide's over its sea), by its own chance `k` (0 to 1), whether its water is still
 * (a lake's) and its winters hot (over 18 °C), how much of a bog's pool is there: its kind, or none (docs/flora/16, 17: the zones' order matters more than
 * any plant). Each row: up to so high, each kind up to so much of the chance.
 */
export type WetRow = { to: number; kinds: readonly (readonly [kind: WetKind, upTo: number])[]; hot?: readonly (readonly [kind: WetKind, upTo: number])[]; still?: boolean };
export type WetKind = 'lily' | 'reed' | 'cattail' | 'papyrus' | 'iris' | 'pencils' | 'tussock' | 'yellow' | 'white' | 'spike' | 'tuft' | 'fern' | 'cotton' | 'heather' | 'hummock' | 'cushion' | 'glasswort';
export const WET_ROWS: Record<WetCover, readonly WetRow[]> = {
  marsh: [
    { to: -1, kinds: [['lily', 0.45]], still: true },
    { to: 0.05, kinds: [['reed', 0.6], ['cattail', 0.92]], hot: [['papyrus', 0.4], ['reed', 0.9]] },
    { to: 0.3, kinds: [['tussock', 0.6], ['cattail', 0.68], ['iris', 0.78]] },
    { to: 99, kinds: [['iris', 0.12], ['yellow', 0.26], ['white', 0.34], ['tuft', 0.7]] },
  ],
  'swamp forest': [
    { to: -0.35, kinds: [['lily', 0.3]], still: true },
    { to: 0.1, kinds: [['reed', 0.12], ['iris', 0.18]] },
    { to: 99, kinds: [['fern', 0.4], ['iris', 0.46]] },
  ],
  bog: [{ to: 0, kinds: [['reed', 0.2]] }, { to: 99, kinds: [['cotton', 0.32], ['heather', 0.56], ['hummock', 0.68], ['cushion', 0.78]] }],
  mangrove: [{ to: 99, kinds: [['pencils', 0.25]] }],
  'salt marsh': [{ to: 0.35, kinds: [['glasswort', 0.45]] }, { to: 99, kinds: [['tuft', 0.35], ['spike', 0.43], ['glasswort', 0.5]] }],
  'green ribbon': [{ to: 0, kinds: [['reed', 0.6]] }, { to: 0.6, kinds: [['reed', 0.3], ['tuft', 0.6]] }, { to: 99, kinds: [['tuft', 0.4], ['yellow', 0.44]] }],
};
export function wetKind(cover: WetCover, low: number, k: number, still: boolean, hot: boolean, pool: number): WetKind | null {
  if (low < -LOW_DEEP || (cover === 'bog' && pool > 0.5)) return null;
  const row = WET_ROWS[cover].find((r) => low < r.to)!;
  if (row.still && !still) return null;
  for (const [kind, upTo] of (hot && row.hot) || row.kinds) if (k < upTo) return kind;
  return null;
}
/** What floats: it lies on its water, not on its bed. */
export const FLOATS: readonly string[] = ['lily'];

/**
 * A bog's pools (docs/biomes-plan/04: brown water, some 15 % of it), where it is flat, in hollows some tens of metres wide by two of the look's noises together (soft
 * blobs, no bands: docs/LOOK_RULES.md): from none to all. GLSL poolOf: the same.
 */
export const POOLS = { from: [0.658, 0.678], groves: 0.6, flat: [0.05, 0.08], brown: [0.085, 0.06, 0.04] } as const;
export const poolOf = (groves: number, tops: number, tan: number) => smooth(POOLS.from[0], POOLS.from[1], POOLS.groves * groves + (1 - POOLS.groves) * tops) * (1 - smooth(POOLS.flat[0], POOLS.flat[1], tan));

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const two = (v: readonly number[]) => v.map(f).join(', ');
/**
 * GLSL: the same (after cover.ts side_). What a place's wetness goes by is set before its covers are chosen: wetLow_ and on, `WetHere`'s. `cw`: a cover's share's
 * number. `WET_TAKE.tide` goes before the beach's, `WET_TAKE.fresh` after it: each with lw, W and T the chain's, `rest` what is left.
 */
export const WET_GLSL = `
float wetLow_ = ${f(NO_WATER_BY)};
float wetSoft_ = 0.0;
float wetTan_ = 10.0;
float wetFloor_ = 0.0;
float wetTide_ = 0.0;
float wetRun_ = 0.0;
float tideOf(float country, float low) { return max(smoothstep(${two(TIDE.out)}, country), 1.0 - smoothstep(${two([TIDE.mouth[1], TIDE.mouth[0]])}, low)); }
bool seasOwn(float low, float above) { return abs(low - above) < ${f(TIDE.own)}; }
float wateredBy(float wets, float share) { return wets + share * max(0.0, ${f(WATERED)} - wets); }
float poolOf(float groves, float tops, float tan_) { return smoothstep(${two(POOLS.from)}, mix(tops, groves, ${f(POOLS.groves)})) * (1.0 - smoothstep(${two(POOLS.flat)}, tan_)); }`;
export const WET_TAKE = (cw: Record<WetCover, number>, warmth: number, treeLine: number, desertAt: number) => ({
  tide: `
  float wetE_ = max(${f(MARSH.edge)}, wetSoft_);
  if (wetTide_ > 0.0) {
    k = wetTide_ * smoothstep(-wetE_, wetE_, ${f(TIDE.top)} - above) * smoothstep(-wetE_, wetE_, above - ${f(TIDE.deep)}) * (1.0 - smoothstep(${two(TIDE.flat)}, wetTan_)) * (1.0 - side_((${f(desertAt)} - lw) / W, field, s));
    float hot_ = side_((winter - ${f(TIDE.winter)}) / ${f(warmth)}, field, s);
    cw${cw.mangrove}_ = rest * k * hot_;
    cw${cw['salt marsh']}_ = rest * k * (1.0 - hot_);
    rest *= 1.0 - k;
  }`,
  fresh: `
  // (Nothing of it on a slope, nor on dry ground far from its water.)
  if (wetTan_ < ${f(MARSH.flat[1])} && (wetLow_ < ${f(RIBBON.top + RIBBON.by + 2)} || wets > 1.5)) {
    float ribbon_ = side_(-lw / W, field, s);
    float boggy_ = side_((${f(BOG.warm)} - warm) / ${f(warmth)}, field, s);
    float trees_ = side_((lw - ${f(LOG_WOODS)}) / W, field, s);
    float swamp_ = (1.0 - boggy_) * side_((warm - ${f(SWAMP.warm)}) / ${f(warmth)}, field, s) * trees_ * (1.0 - wetRun_);
    float top_ = mix(mix(${f(MARSH.top)} + ${f(MARSH.by)} * field, ${f(RUNS.top)} + ${f(RUNS.by)} * field, wetRun_) + ${f(SWAMP.higher)} * swamp_, ${f(RIBBON.top)} + ${f(RIBBON.by)} * field, ribbon_);
    float deep_ = mix(mix(mix(${f(MARSH.deep)}, ${f(BOG.deep)}, boggy_), ${f(RUNS.deep)}, wetRun_), ${f(RIBBON.deep)}, ribbon_);
    k = smoothstep(-wetE_, wetE_, top_ - wetLow_) * smoothstep(-wetE_, wetE_, wetLow_ - deep_) * (1.0 - smoothstep(${two(MARSH.flat)}, wetTan_)) * mix(1.0, side_((growing - ${f(treeLine)}) / ${f(warmth)}, field, s), ribbon_);
    cw${cw['green ribbon']}_ = rest * k * ribbon_;
    // (A river's none: RUNS.)
    float bogged_ = boggy_ * (1.0 - wetRun_);
    cw${cw.bog}_ = rest * k * (1.0 - ribbon_) * bogged_;
    cw${cw['swamp forest']}_ = rest * k * (1.0 - ribbon_) * swamp_;
    cw${cw.marsh}_ = rest * k * (1.0 - ribbon_) * (1.0 - bogged_ - swamp_);
    rest *= 1.0 - k;
    float rainy_ = wets * max(0.02, 0.02 * warm + term);
    float raised_ = boggy_ * side_((wetFloor_ - ${f(BOG.floor)}) / ${f(BOG.floors)} - ${f(BOG.few)}, field, s) * (1.0 - smoothstep(${two(BOG.flat)}, wetTan_));
    float blanket_ = side_((rainy_ - ${f(BOG.rain)}) / ${f(BOG.rains)}, field, s) * side_((${f(BOG.cool)} - summer) / ${f(warmth)}, field, s) * side_((${f(BOG.mild[1])} - warm) / ${f(warmth)}, field, s)
      * side_((warm - ${f(BOG.mild[0])}) / ${f(warmth)}, field, s) * (1.0 - smoothstep(${two(BOG.steep)}, wetTan_));
    k = trees_ * (1.0 - (1.0 - raised_) * (1.0 - blanket_)) * side_((summer - ${f(BOG.summer)}) / ${f(warmth)}, field, s);
    cw${cw.bog}_ += rest * k;
    rest *= 1.0 - k;
  }`,
});
/** GLSL: wetTrees, treeStands and wetKind, by the covers' numbers and the kinds' (`kn`), for the makers of what stands on the land (treePlacesGlsl.ts). -1: none. */
export const WET_STANDS_GLSL = (at: (cover: WetCover) => number, kn: (kind: WetKind) => number) => `
float wetTrees(int cover, float low) {
  return cover == ${at('marsh')} ? smoothstep(${two(MARSH_TREES)}, low) : cover == ${at('swamp forest')} ? 1.0 - 0.7 * smoothstep(${two([IN_WATER.fewer[1], IN_WATER.fewer[0]])}, -low) : 1.0;
}
bool treeStands(int cover, float deep, float over, float shore, float bar) {
  return cover == ${at('mangrove')} ? over > ${f(-IN_WATER.mangrove)} : over >= shore && deep <= (cover == ${at('swamp forest')} ? ${f(IN_WATER.swamp)} : bar);
}
int wetKind(int cover, float low, float k, bool still, bool hot, float pool) {
  if (low < ${f(-LOW_DEEP)} || (cover == ${at('bog')} && pool > 0.5)) return -1;
${WET_COVERS.map((c) => {
  const of = (kinds: WetRow['kinds']) => kinds.map(([kind, upTo]) => `k < ${f(upTo)} ? ${kn(kind)} : `).join('') + '-1';
  return `  if (cover == ${at(c)}) {\n${WET_ROWS[c].map((r) => `    if (low < ${f(r.to)}) return ${r.still ? '!still ? -1 : ' : ''}${r.hot ? `hot ? (${of(r.hot)}) : ` : ''}${of(r.kinds)};`).join('\n')}\n  }`;
}).join('\n')}
  return -1;
}`;
