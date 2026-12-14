// Craters, on every world that keeps them (docs/CRATER_PLAN.md; docs/terrain/2-geology.md 2.9, the owner's decision 8): the rule as code, one for the small
// moons (rock.ts, glRock.ts: the planets' session's numbers, the same here), the planets' land (relief.ts cratersAt, land.ts, terrainGlsl.ts landAt; its
// big ones on its map, mapCraters.ts) and what is seen from afar. How many there are by the age of their ground, its system's bombardment, a giant's
// moons more; none under what the air stops; none older than what wears them away; each crater's shape by its size, simple bowls to complex ones with a
// flat floor and a central peak. Pure: CRATER_GLSL is its shape on the card, the same.
import { seededRandom } from '@stargate/shared';
import type { Environment, PlanetBody } from '@stargate/shared';
import { WORLD_GLSL } from './worldGlsl.ts';

/** Rule 2.9: craters over 1 km per km² on a surface so many Gyr old (the Moon's chronology, Neukum et al. [S12]): 0.0008 for 1 Gyr, 0.06 for 4. */
export const craters1km = (age: number) => 5.44e-14 * (Math.exp(6.93 * age) - 1) + 8.38e-4 * age;
/** A surface's craters: how old it is, Gyr; its system's bombardment, times what a giant draws onto its moons (`rate`, 1 the Moon's). */
export type CraterSurface = { age: number; rate: number };
/** Craters wider than `d` km per km² on a surface (rule 2.9): as D^-2 over 1 km, D^-3 under, never past the equilibrium, 0.08 / D². */
export function cratersOver(d: number, s: CraterSurface): number {
  const n = craters1km(s.age) * s.rate;
  return Math.min(0.08 / (d * d), d >= 1 ? n / (d * d) : n / (d * d * d));
}
/** A fresh crater stays bright, its rays too, so long (Gyr: rules 2.9 and 2.11), then space darkens it. */
export const RAYS_LAST = 1;
/**
 * The share of the craters so wide (`d`, km) still bright with rays: those made in the last RAYS_LAST at today's steady rate, among all it shows (those of
 * its whole age, or under the equilibrium those not yet worn away by the next ones: the smaller, the younger).
 */
export function youngShare(d: number, s: CraterSurface): number {
  const young = 8.38e-4 * Math.min(RAYS_LAST, s.age) * s.rate * (d >= 1 ? 1 / (d * d) : 1 / (d * d * d));
  return Math.min(1, young / Math.max(1e-30, cratersOver(d, s)));
}
/** Rule 2.9 [S14]: craters wider than so much (km) are complex, a flat floor and a central peak: 3 km over its pull in Earth's g, on ice half. */
export const complexFrom = (gravity: number, ice: boolean) => ((ice ? 1.5 : 3) * 9.80665) / Math.max(1e-6, gravity);
/**
 * As made (rule 2.9 [S14], Pike's figures): a simple bowl as deep as a fifth of its diameter, its rim 0.036 of it; a complex one's depth growing ever more
 * slowly past its complex size (`shallower`), a Tycho (85 km on the Moon) some 5 km deep.
 */
export const CRATER_SHAPE = { deep: 0.2, rim: 0.036, slower: 0.7, softOnIce: 0.7 } as const;
/** How much shallower than a fifth a crater so wide is (d and its world's complex size, km). */
export const shallower = (d: number, complex: number) => (d > complex ? (complex / d) ** CRATER_SHAPE.slower : 1);

/**
 * A crater's height over its ground so far from its middle (`s`: over its bowl's radius): a simple one's bowl and rim; a complex one's flat floor, its walls,
 * its central peak; nothing past twice its radius. `deep` and `rim` in whatever it is counted in (a rock's radii, m). (rock.ts's, the same.)
 */
export function crater(s: number, deep: number, rim: number, complex: boolean): number {
  if (s >= 2) return 0;
  if (s >= 1) return rim * Math.exp(-9 * (s - 1) ** 2);
  if (!complex) return deep * (s * s - 1) + rim * s ** 6;
  const t = Math.min(1, Math.max(0, (s - 0.55) / 0.45));
  return -deep + (deep + rim) * t * t * (3 - 2 * t) + 0.3 * deep * Math.exp(-((s / 0.12) ** 2));
}
/** How much a crater holds, its height summed over its ground out to twice its radius, over its radius² (`deep` and `rim` 1): of its bowl, of its rim. */
const volumeOf = (complex: boolean): [number, number] => {
  const sum = (deep: number, rim: number) => {
    let v = 0;
    for (let i = 0; i < 4000; i++) {
      const s = (i + 0.5) / 2000;
      v += crater(s, deep, rim, complex) * 2 * Math.PI * s * (1 / 2000);
    }
    return v;
  };
  return [sum(1, 0), sum(0, 1)];
};
/** Its volumes (`volumeOf`): a simple one's, a complex one's. */
export const VOLUMES = { simple: volumeOf(false), complex: volumeOf(true) } as const;
/** The smooth dip a crater too small for the land's pieces leaves in their place (s over its radius): a bell to twice its radius, its sum `HOLLOW`. */
export const hollow = (s: number) => (s >= 2 ? 0 : (1 - (s / 2) ** 2) ** 2);
export const HOLLOW = (2 * Math.PI * 4) / 6;
/**
 * A crater as a piece so coarse sees it (`gone`, 0 whole to 1 too small for it): its shape whole, fading to the smooth dip that holds as much (`hollow`),
 * so that a coarser piece's land is not lifted where its craters are lost (the "pumping" the owner saw once of the hills, 2026-12-10).
 */
export function craterSeen(s: number, deep: number, rim: number, complex: boolean, gone: number): number {
  if (gone <= 0) return crater(s, deep, rim, complex);
  const [vd, vr] = complex ? VOLUMES.complex : VOLUMES.simple;
  const held = ((deep * vd + rim * vr) / HOLLOW) * hollow(s);
  return gone >= 1 ? held : crater(s, deep, rim, complex) * (1 - gone) + held * gone;
}

/**
 * A world's craters, as its land reads them (CRATER_GLSL and land.ts the same; the world block's `craterAges_`, `craterRule_`, `craterComplex_`):
 * - its ground's ages, Gyr (rule 2.9, "surface age"): its old crust (`old`) over `parts` m over its sea, its younger plains under (`plains`: the lava
 *   seas of an airless world once molten, a still lid's lava plains), its sea floors (`seaFloor`: plates' young ones);
 * - its system's bombardment times what a giant draws onto its moons (`rate`); the air's cut (`cut`, km: none under half of it, all over twice it); how
 *   fast its ground wears (`wear`, km of a crater's width a Gyr: none older than its width over it); whether its crust is ice (softer, flatter); its
 *   complex size (`complex`, km);
 * - how much of an old crater's bowl what its ground carries has filled (`fill`, at the oldest: FILLS).
 */
export type CraterWorld = { old: number; plains: number; parts: number; seaFloor: number; rate: number; cut: number; wear: number; ice: number; complex: number; salt: number; fill: number };
/** No craters (no planet: the flat land round the gate). */
export const NO_CRATERS: CraterWorld = { old: 0, plains: 0, parts: 0, seaFloor: 0, rate: 0, cut: 1e9, wear: 0, ice: 0, complex: 3, salt: 0, fill: 0 };

/**
 * Rule 2.9: the craters' width (km) under which the air stops what would make them, by its column over the ground (its pressure over its pull, Earth's
 * 1): Mars (0.016) down to metres, the Earth few under 100 m, Titan (some 10) few under a few km, Venus (some 100) none under 2 to 3 km, few under 20
 * [S13]; between, by the column's logarithm; airless, none.
 */
export const AIR_CUT: readonly (readonly [column: number, km: number])[] = [[0.016, 0.005], [1, 0.1], [10, 2], [100, 10]];
export function airCut(pressure: number, gravity: number): number {
  const m = pressure / Math.max(1e-6, gravity / 9.80665);
  if (m <= AIR_CUT[0]![0]) return (AIR_CUT[0]![1] * m) / AIR_CUT[0]![0];
  for (let i = 1; i < AIR_CUT.length; i++) {
    const [[a, x], [b, y]] = [AIR_CUT[i - 1]!, AIR_CUT[i]!];
    if (m <= b) return Math.exp(Math.log(x) + ((Math.log(y) - Math.log(x)) * (Math.log(m) - Math.log(a))) / (Math.log(b) - Math.log(a)));
  }
  return AIR_CUT[AIR_CUT.length - 1]![1] * (m / AIR_CUT[AIR_CUT.length - 1]![0]);
}
/** Of the craters so wide (km), the share the air let through (`cut`: airCut). */
export const airLets = (d: number, cut: number) => {
  const t = Math.min(1, Math.max(0, (d - 0.5 * cut) / (1.5 * cut)));
  return t * t * (3 - 2 * t);
};
/**
 * Rule 2.9: how fast its ground wears a crater away, km of its width a Gyr (a crater lasts its width over it): the Earth's land some 0.05 mm a year (50 km a
 * Gyr), where water runs; a Titan's methane rain a tenth of it (an estimate); a thick dry air (a Venus) a hundredth; a thin one (a Mars today) a thousandth;
 * an airless world's micrometeorites only soften them (none: its equilibrium is their wear).
 */
export const WEAR = { water: 50, methane: 5, thick: 0.5, thin: 0.05 } as const;

/** Its seed in its craters' hashes (rule 8: a place's thing from the planet's seed, a salt and its cell), added to each draw's salt: a whole number the card's
 * hash takes as the processor's does. */
export const saltOf = (seed: number) => (Math.abs(Math.trunc(seed)) % 1_000_003) * 101;
/** How its crust moves, as craters care (shared geology.ts Regime). */
type Regime = PlanetBody['regime'];
/**
 * A world's craters (rule 2.9): by its age (Gyr), its regime, its air, its water, its pull (m/s²), its seed (stream 2010: its system's bombardment, 0.3
 * to 3; then an episodic lid's one age), whether it is a giant's moon (stream 78 of its seed: 2 to 4 times more), the height over its sea over which its
 * old high ground lies (kit.ts `high`: an airless world's highlands over its lava seas), whether its crust is ice.
 */
/**
 * How much of its oldest craters' bowls what its ground carries has filled (rules 2.9 and 2.11: a Mars's dust, blown in and settled, the most; a wet world's
 * rivers' and lakes' mud; a Titan's organic sands), estimates: the floors flatter, the rims as worn. An airless world's regolith only softens them (none).
 */
export const FILLS = { dusty: 0.6, wet: 0.4, titan: 0.5 } as const;
/**
 * Ice flows (rule 2.9: "on ice, softer and flatter, the oldest ghosts"): an old crater on an icy crust sinks back as its ice creeps, the wider the more, from
 * `from` to `to` km wide; at the oldest its floor `flat` and its rim `rim` gone: a palimpsest, a ring of its own colour on level ground.
 */
export const GHOSTS = { from: 10, to: 100, flat: 0.9, rim: 0.7 } as const;
export function craterWorld(o: { env: Environment; seed: number; regime: Regime; age: number; gravity: number; water: boolean; high: number; ice: boolean; giantMoon: boolean; titan: boolean; dusty?: boolean }): CraterWorld {
  const random = seededRandom(o.seed, 2010);
  const system = Math.exp(Math.log(0.3) + random() * Math.log(10));
  const episodic = 0.3 + 0.5 * random();
  const rate = system * (o.giantMoon ? 2 + 2 * seededRandom(o.seed, 78)() : 1);
  const pressure = o.env.atmosphere.pressure;
  // (Its ground's ages by its regime: rule 2.9, "surface age". Plates: its sea floors 0 to 0.2 Gyr, its continents patchy 0.1 to 3, here as one, its
  // wear the most of what it keeps; an episodic lid one age for all; a still lid's old crust 3 to 4, its lava plains younger; a dead world's its age, its
  // lava seas (an airless world once molten) younger, the Moon's 3.5 to its highlands' 4.4; ice by its activity, half its age here (an estimate); a
  // heat-pipe's none.)
  const ages: Record<Regime, [old: number, plains: number, sea: number]> = {
    plates: [1, 1, 0.1],
    episodic: [episodic, episodic, episodic],
    stagnant: [Math.min(o.age, 3.8), 0.5 * Math.min(o.age, 3.8), 0.5 * Math.min(o.age, 3.8)],
    dead: [o.age, 0.8 * o.age, 0.8 * o.age],
    ice: [0.5 * o.age, 0.5 * o.age, 0.5 * o.age],
    heatpipe: [0, 0, 0],
  };
  const [old, plains, seaFloor] = ages[o.regime];
  const wear = o.water ? WEAR.water : o.titan ? WEAR.methane : pressure >= 0.5 ? WEAR.thick : pressure >= 0.003 ? WEAR.thin : 0;
  return { old, plains, parts: o.high, seaFloor, rate, cut: airCut(pressure, o.gravity), wear, ice: o.ice ? 1 : 0, complex: complexFrom(o.gravity, o.ice), salt: saltOf(o.seed), fill: o.dusty ? FILLS.dusty : o.water ? FILLS.wet : o.titan ? FILLS.titan : 0 };
}
/** Its ground's age at a place so high over its sea (m), Gyr: its sea floor's under it, its plains' under `parts`, its old crust's over, eased over 400 m. */
export function groundAge(w: CraterWorld, over: number): number {
  if (over < 0) return w.seaFloor;
  const t = Math.min(1, Math.max(0, (over - w.parts + 200) / 400));
  return w.plains + (w.old - w.plains) * t * t * (3 - 2 * t);
}
/** Craters wider than `d` km per km² on ground so old (Gyr): those made since its wear began on them, those the air let through. */
export function seenOver(d: number, w: CraterWorld, age: number): number {
  if (w.rate <= 0 || age <= 0) return 0;
  return cratersOver(d, { age: w.wear > 0 ? Math.min(age, d / w.wear) : age, rate: w.rate }) * airLets(d, w.cut);
}
/** Of those so wide (km), the share still bright with rays. */
export const seenYoung = (d: number, w: CraterWorld, age: number) => (w.rate <= 0 || age <= 0 ? 0 : youngShare(d, { age: w.wear > 0 ? Math.min(age, d / w.wear) : age, rate: w.rate }));

/**
 * The land's craters, a lattice each size (relief.ts, its cells of so many m: CRATER_CELLS): in each cell at most one, its middle anywhere in it; shown on
 * the ground where its middle lies within half a cell of the planet's sphere there (so each is whole, as round as made, and as many a km² as the rule
 * says); as wide as `smallest` to `widest` of a cell (four times: the next lattice's smallest), more of the small ones by their counts' slope there. The
 * map holds the wider ones (mapCraters.ts, from MAP_CRATERS_FROM km).
 */
export const CRATER_CELLS = [102400, 25600, 6400, 1600, 400, 100, 25] as const;
export const CRATER_SPAN = { smallest: 0.2, widest: 0.8 } as const;
/** The map's craters from so wide on, km: the land's widest. */
export const MAP_CRATERS_FROM = (CRATER_CELLS[0] / 1000) * CRATER_SPAN.widest;

/** In a lattice of cells so wide (km) at a place: the share of its cells holding a crater, and how the widths' counts fall (their power). */
export function cellsHold(cellKm: number, w: CraterWorld, age: number): { fill: number; slope: number } {
  const [lo, hi] = [seenOver(CRATER_SPAN.smallest * cellKm, w, age), seenOver(CRATER_SPAN.widest * cellKm, w, age)];
  const fill = Math.min(1, Math.max(0, lo - hi) * cellKm * cellKm);
  const slope = hi > 0 && lo > hi ? Math.log(lo / hi) / Math.log(CRATER_SPAN.widest / CRATER_SPAN.smallest) : 2;
  return { fill, slope };
}
/** A crater's width in a cell, km, from a draw `u` (0 to 1): its counts falling as so much a power of its width, from the smallest to the widest. */
export function widthOf(cellKm: number, slope: number, u: number): number {
  const k = Math.max(0.3, slope);
  const span = CRATER_SPAN.widest / CRATER_SPAN.smallest;
  return CRATER_SPAN.smallest * cellKm * Math.pow(1 - u * (1 - Math.pow(span, -k)), -1 / k);
}
/**
 * Its depth and rim, m, as made and as worn (`worn`: 1 as made, 0.3 worn most), by its width (km), its world's complex size, ice; its bowl filled as old as
 * it is (FILLS), an icy one's sunk back the wider and the older it is (GHOSTS).
 */
export function depthsOf(widthKm: number, w: CraterWorld, worn: number): { deep: number; rim: number; complex: boolean } {
  const k = 1000 * widthKm * worn * (w.ice > 0.5 ? CRATER_SHAPE.softOnIce : 1) * shallower(widthKm, w.complex);
  const old = Math.min(1, Math.max(0, (1 - worn) / 0.7));
  const t = Math.min(1, Math.max(0, (widthKm - GHOSTS.from) / (GHOSTS.to - GHOSTS.from)));
  const ghost = w.ice > 0.5 ? old * t * t * (3 - 2 * t) : 0;
  return { deep: CRATER_SHAPE.deep * k * (1 - w.fill * old) * (1 - GHOSTS.flat * ghost), rim: CRATER_SHAPE.rim * k * (1 - GHOSTS.rim * ghost), complex: widthKm > w.complex };
}
/** How worn a crater is that is not young (its draw `u`): as the small moons' are, 0.3 to 1, most of them well worn. */
export const wornOf = (u: number) => 0.3 + 0.7 * (1 - u) ** 2;
/** Its mean over all draws (0.3 + 0.7 / 3). */
const WORN_MEAN = 0.3 + 0.7 / 3;
/**
 * How a piece of spacing px (m) sees a crater so wide (km): 0 whole to 1 too small for it, gone into the dip that holds as much (craterSeen): whole up to
 * a twentieth of its width, gone from a fifth of it (relief.ts's `lost`, at a quarter of its width).
 */
export const SEEN_AT = 250;
/** Whether a lattice of cells so wide (km) is all whole at spacing px (m), or all gone (its narrowest and widest craters so seen). */
export const levelWhole = (cellKm: number, px: number) => px <= 0.22 * SEEN_AT * CRATER_SPAN.smallest * cellKm;
export const levelGone = (cellKm: number, px: number) => px >= 0.8 * SEEN_AT * CRATER_SPAN.widest * cellKm;
/** The draws a lattice's mean is taken over (its widths' quantiles). */
const MEAN_DRAWS = [0.1, 0.3, 0.5, 0.7, 0.9] as const;
/**
 * A lattice's craters, all too small for a piece, as their mean height there, m: as many a km² as its cells hold (`fill` a cell's worth of ground), each
 * holding what its width and its wear make it (VOLUMES), over the widths its draws give: a level ground, as their dips summed would be on the whole.
 */
export function levelMean(cellKm: number, fill: number, slope: number, w: CraterWorld, age: number): number {
  if (fill <= 0) return 0;
  let v = 0;
  for (const u of MEAN_DRAWS) {
    const width = widthOf(cellKm, slope, u);
    const young = seenYoung(width, w, age);
    const d = depthsOf(width, w, young + (1 - young) * WORN_MEAN);
    const [vd, vr] = d.complex ? VOLUMES.complex : VOLUMES.simple;
    v += (d.deep * vd + d.rim * vr) * (500 * width) ** 2;
  }
  return ((fill / (cellKm * cellKm * 1e6)) * v) / MEAN_DRAWS.length;
}

/** GLSL: a crater's shape (crater, hollow, craterSeen), the same: needs nothing of the world (the map's tiles' card, tileGlsl.ts). */
export const CRATER_SHAPE_GLSL = `
#ifndef CRATER_SHAPE_ONCE
#define CRATER_SHAPE_ONCE
float crater_(float s, float deep, float rim, bool complex) {
  if (s >= 2.0) return 0.0;
  if (s >= 1.0) return rim * exp(-9.0 * (s - 1.0) * (s - 1.0));
  if (!complex) return deep * (s * s - 1.0) + rim * pow(s, 6.0);
  float t = clamp((s - 0.55) / 0.45, 0.0, 1.0);
  return -deep + (deep + rim) * t * t * (3.0 - 2.0 * t) + 0.3 * deep * exp(-(s / 0.12) * (s / 0.12));
}
float craterSeen_(float s, float deep, float rim, bool complex, float gone) {
  vec2 v = complex ? vec2(${VOLUMES.complex.map((v) => v.toPrecision(8)).join(', ')}) : vec2(${VOLUMES.simple.map((v) => v.toPrecision(8)).join(', ')});
  float b = s >= 2.0 ? 0.0 : (1.0 - s * s / 4.0) * (1.0 - s * s / 4.0);
  float held = (deep * v.x + rim * v.y) / ${HOLLOW.toPrecision(8)} * b;
  return gone <= 0.0 ? crater_(s, deep, rim, complex) : mix(crater_(s, deep, rim, complex), held, min(gone, 1.0));
}
#endif
`;
/** GLSL: the counts and the world's (seenOver, seenYoung, cellsHold, widthOf, depthsOf, wornOf, groundAge, levelMean), its numbers from the world block. */
export const CRATER_GLSL = `${WORLD_GLSL}${CRATER_SHAPE_GLSL}
float craters1km_(float age) { return 5.44e-14 * (exp(6.93 * age) - 1.0) + 8.38e-4 * age; }
float cratersOver_(float d, float age, float rate) {
  float n = craters1km_(age) * rate;
  return min(0.08 / (d * d), d >= 1.0 ? n / (d * d) : n / (d * d * d));
}
float effAge_(float d, float age) { return craterRule_.z > 0.0 ? min(age, d / craterRule_.z) : age; }
float airLets_(float d) { float t = clamp((d - 0.5 * craterRule_.y) / (1.5 * craterRule_.y), 0.0, 1.0); return t * t * (3.0 - 2.0 * t); }
float seenOver_(float d, float age) { return craterRule_.x <= 0.0 || age <= 0.0 ? 0.0 : cratersOver_(d, effAge_(d, age), craterRule_.x) * airLets_(d); }
float seenYoung_(float d, float age) {
  if (craterRule_.x <= 0.0 || age <= 0.0) return 0.0;
  float a = effAge_(d, age);
  float young = 8.38e-4 * min(${RAYS_LAST.toFixed(1)}, a) * craterRule_.x * (d >= 1.0 ? 1.0 / (d * d) : 1.0 / (d * d * d));
  return min(1.0, young / max(1e-30, cratersOver_(d, a, craterRule_.x)));
}
float groundAge_(float over) {
  if (over < 0.0) return craterAges_.w;
  return mix(craterAges_.y, craterAges_.x, smoothstep(craterAges_.z - 200.0, craterAges_.z + 200.0, over));
}
// (fill, slope)
vec2 cellsHold_(float cellKm, float age) {
  float lo = seenOver_(${CRATER_SPAN.smallest.toFixed(2)} * cellKm, age);
  float hi = seenOver_(${CRATER_SPAN.widest.toFixed(2)} * cellKm, age);
  return vec2(clamp(max(0.0, lo - hi) * cellKm * cellKm, 0.0, 1.0), hi > 0.0 && lo > hi ? log(lo / hi) / ${Math.log(CRATER_SPAN.widest / CRATER_SPAN.smallest).toPrecision(8)} : 2.0);
}
float widthOf_(float cellKm, float slope, float u) {
  float k = max(0.3, slope);
  return ${CRATER_SPAN.smallest.toFixed(2)} * cellKm * pow(1.0 - u * (1.0 - pow(${(CRATER_SPAN.widest / CRATER_SPAN.smallest).toFixed(1)}, -k)), -1.0 / k);
}
float wornOf_(float u) { return 0.3 + 0.7 * (1.0 - u) * (1.0 - u); }
bool levelWhole_(float cellKm, float px) { return px <= ${(0.22 * SEEN_AT * CRATER_SPAN.smallest).toFixed(4)} * cellKm; }
bool levelGone_(float cellKm, float px) { return px >= ${(0.8 * SEEN_AT * CRATER_SPAN.widest).toFixed(4)} * cellKm; }
// (deep, rim, complex: 1 or 0), m.
vec3 depthsOf_(float widthKm, float worn) {
  float c = craterComplex_;
  float k = 1000.0 * widthKm * worn * (craterRule_.w > 0.5 ? ${CRATER_SHAPE.softOnIce.toFixed(2)} : 1.0) * (widthKm > c ? pow(c / widthKm, ${CRATER_SHAPE.slower.toFixed(2)}) : 1.0);
  float old = clamp((1.0 - worn) / 0.7, 0.0, 1.0);
  float ghost = craterRule_.w > 0.5 ? old * smoothstep(${GHOSTS.from.toFixed(1)}, ${GHOSTS.to.toFixed(1)}, widthKm) : 0.0;
  return vec3(${CRATER_SHAPE.deep.toFixed(3)} * k * (1.0 - craterFill_ * old) * (1.0 - ${GHOSTS.flat.toFixed(2)} * ghost), ${CRATER_SHAPE.rim.toFixed(3)} * k * (1.0 - ${GHOSTS.rim.toFixed(2)} * ghost), widthKm > c ? 1.0 : 0.0);
}
float levelMean_(float cellKm, vec2 hold, float age) {
  if (hold.x <= 0.0) return 0.0;
  float v = 0.0;
  for (int i = 0; i < ${MEAN_DRAWS.length}; i++) {
    float width = widthOf_(cellKm, hold.y, 0.1 + 0.2 * float(i));
    float young = seenYoung_(width, age);
    vec3 d = depthsOf_(width, young + (1.0 - young) * ${WORN_MEAN.toPrecision(8)});
    vec2 vol = d.z > 0.5 ? vec2(${VOLUMES.complex.map((x) => x.toPrecision(8)).join(', ')}) : vec2(${VOLUMES.simple.map((x) => x.toPrecision(8)).join(', ')});
    v += (d.x * vol.x + d.y * vol.y) * (500.0 * width) * (500.0 * width);
  }
  return hold.x / (cellKm * cellKm * 1e6) * v / ${MEAN_DRAWS.length.toFixed(1)};
}
`;
