// The trial's own relief (its hills, uplands, massifs and finest bumps: land.ts ownAt), read in space on the planet's sphere, not on the gate's flat
// chart (docs/PLANET_TERRAIN_PLAN.md phase 6): of the point Q = R (d - UP) + OWN_AT under a place, d its way in the gate's frame (the planet's own,
// fixed for each world), R the planet's radius: the gate stands at OWN_AT whatever the world's size, its relief the same round every gate. Each size
// of noise has its own lattice, turned its own way (a plane along a lattice's axes is a smoother land), its values spread back to the flat noise's
// (`SPREAD`): the owner's numbers keep their meaning, only where the land lies changed. The graphics card reads it from a point whose cells the
// processor worked out in doubles (`cellsOf`, the uniforms u_cell and u_in), each place's step from it in small numbers: the same land. Pure.
import { hash3, noise3, TURN_MATRICES, type V3 } from './globeMap.ts';
import { ZERO_GLSL } from '../../lib/glProgram.ts';
import { cellsHold, CRATER_CELLS, CRATER_GLSL, CRATER_SPAN, craterSeen, depthsOf, groundAge, levelGone, levelMean, SEEN_AT, seenYoung, widthOf, wornOf, type CraterWorld } from './craters.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));

/** How much more the flat noise varies than a plane through the noise in space: 0.2145 against 0.1849 (each over 400,000 places, 2026-12-10). */
export const SPREAD = 1.16;
/** Its ridges' mean, so spread (the flat noise's was 0.643). */
export const RIDGED = 0.648;
/**
 * How much each size of its relief is let through where the larger ones already slope (TERRAIN_RULES 3.12 rule 4: slopes pile up under their
 * material's angle; erosion wears the steep ground smooth before it roughens it): each finer one's own rise about its mean times
 * 1 / (1 + HOLD × slope²), slope² the coarser ones' own slopes² summed (rise over run): never the slope of their sum, whose way turns at once
 * over a crest (the hold stepped there: cliffs). At 0, the relief as it was.
 */
export const HOLD = { damp: 10 };
/**
 * Bare rock where the land is steeper than its soil holds (TERRAIN_RULES 3.12 rule 4: some 36°, the ground's up under `ny`), a little less steep the
 * higher it stands, by `perM` a metre over `from` (thinner soils): docs/LAND_UP_CLOSE_PLAN.md phase 2 (before, any slope 2.5 km up was bare).
 */
export const STEEP_ROCK = { ny: 0.81, perM: 0.00003, from: 1000 } as const;
/** The held relief's mean height, m (measured over 200,000 places, 2026-12-11): its hills' (at their full) and a massif's: its hold keeps them. */
export const RELIEF_MEAN = { hills: 64, massif: 1444 } as const;
export const reliefMean = (up: number) => {
  const t = Math.min(1, Math.max(0, up / 0.6));
  return (0.45 + 0.55 * t * t * (3 - 2 * t)) * RELIEF_MEAN.hills + Math.max(0, up) * RELIEF_MEAN.massif;
};
/** What a relief just read rises about, m, as mountainous as `up` (`heldRelief`'s g): its mean, and its uplands as their valleys cut them. */
export const reliefAbout = (up: number, g: readonly number[]) => reliefMean(up) + g[5]!;
/**
 * What the land drawn over its map adds to it, by how high that map has it over its sea (TERRAIN_RULES 2.14): its rolling land (`rolled`), its own hills and ranges (`hilled`) and its finest
 * bumps (`bumped`), all of them from so high (m), or from so deep under its sea, less and less down to its level, none there. So its coasts lie where its map has them, its low plains are no
 * archipelago of pools, its shelves no sea of islands (both were once its coasts no longer fell off at once to deep water, 2026-12-12). But its hills shift its coast a little (`shore` of their
 * rise about their mean, to so many m over its sea and under it, `fades`): coves and heads smaller than its map's cells, skerries off its mountains.
 */
export const BY_SEA = { rolls: 600, hills: 150, bumps: 40, under: 1000, deep: 3000, shore: 0.04, fades: [40, 12] } as const;
const eased = (v: number) => {
  const t = Math.min(1, Math.max(0, v));
  return t * t * (3 - 2 * t);
};
export const rolled = (over: number) => (over > 0 ? Math.min(1, over / BY_SEA.rolls) : eased(-over / BY_SEA.under));
export const hilled = (over: number) => (over > 0 ? Math.min(1, over / BY_SEA.hills) : eased(-over / BY_SEA.deep));
export const bumped = (over: number) => (over > 0 ? Math.min(1, over / BY_SEA.bumps) : eased(-over / BY_SEA.under));
/**
 * Its beaches, finer than its map: what its waves heap up along its shores, `high` m, as soon as its land is so much over its sea (`within`, m), less and less as it rises behind them (none
 * `inland` m up); and what they dig before them, down to `face` m more, half of it where its floor is `by` m under. So even its flattest coasts come out of the water in some tens of metres,
 * and are over one's head some hundreds of metres out.
 */
export const BEACH = { high: 0.8, within: 0.06, inland: 40, face: 4, by: 1 } as const;
const beached = (h: number) => (h > 0 ? BEACH.high * Math.min(1, h / BEACH.within) * Math.max(0, 1 - h / BEACH.inland) : (BEACH.face * h) / (BEACH.by - h));
/**
 * How much its rolling land `mid` and its own `relief` (m) add to its map's height `over` its sea there, m, its beaches with them (`BEACH`). Never down to its sea: no valley is cut under it, so where they would take the land
 * under half its map's height, less and less. Under its sea its relief is what it rises about its `mean` (`reliefAbout`: its mean, or its ranges' foot heaped land up out of the deep, and its
 * uplands' valleys, which no river cut there). GLSL `shored`: the same.
 */
export function shored(over: number, mid: number, relief: number, mean: number): number {
  const own = relief - mean;
  const off = BY_SEA.shore * Math.max(0, 1 - Math.abs(over) / BY_SEA.fades[over > 0 ? 0 : 1]) * own;
  const o = over + off;
  const x = rolled(o) * mid + hilled(o) * (o > 0 ? relief : own);
  const adds = off + (o > 0 && x < -0.5 * o ? -o - (o * o) / (4 * x) : x);
  return adds + beached(over + adds);
}
/** GLSL: the same. `byShore_`: `hilled` where its land was last read (`cutBy`), what its relief's slopes are drawn by; `whole_` and `mean_`: its relief there (`reliefOf`), and what it rises about. */
export const BY_SEA_GLSL = `
float lowOf(float about, float rugged) { return 0.6 * about - 20.0 - 60.0 * rugged; }
float byShore_ = 1.0;
float whole_ = 0.0;
float mean_ = 0.0;
float bySea_(float over, float whole, float deep) { return over > 0.0 ? min(1.0, over / whole) : smoothstep(0.0, deep, -over); }
float rolled(float over) { return bySea_(over, ${BY_SEA.rolls}.0, ${BY_SEA.under}.0); }
float hilled(float over) { return bySea_(over, ${BY_SEA.hills}.0, ${BY_SEA.deep}.0); }
float bumped(float over) { return bySea_(over, ${BY_SEA.bumps}.0, ${BY_SEA.under}.0); }
float shored(float over, float mid, float relief, float mean) {
  float own = relief - mean;
  float off = ${BY_SEA.shore} * max(0.0, 1.0 - abs(over) / (over > 0.0 ? ${BY_SEA.fades[0]}.0 : ${BY_SEA.fades[1]}.0)) * own;
  float o = over + off;
  float x = rolled(o) * mid + hilled(o) * (o > 0.0 ? relief : own);
  float adds = off + (o > 0.0 && x < -0.5 * o ? -o - o * o / (4.0 * x) : x);
  float h = over + adds;
  return adds + (h > 0.0 ? ${BEACH.high} * min(1.0, h / ${BEACH.within}) * max(0.0, 1.0 - h / ${BEACH.inland}.0) : (${BEACH.face}.0 * h) / (${BEACH.by}.0 - h));
}`;
/**
 * Its noises' sizes, m, each its own lattice: its finest bumps (4), hills (3), the warp its uplands and massifs are read through, uplands (2), massifs (4);
 * frost-cracked ground's polygons (1: FROST), blanket peat's hags (1: PEAT); its craters, one lattice a size (7: craters.ts CRATER_CELLS, from CRATERS).
 */
export const LATTICES = [130, 47, 13, 3, 1900, 620, 210, 3900, 9000, 3700, 5200, 2100, 860, 340, 18, 32, ...CRATER_CELLS] as const;
/** Where its craters' lattices begin among them. */
export const CRATERS = 16;
/** Which of the map's turns its first lattice takes, each the next (globeMap.ts TURN_MATRICES: any will do, each its own; past the last, the first). */
const TURN = 3;
/** Each lattice's turn over its size: from a point (m) to its lattice's. */
const SCALED = LATTICES.map((size, i) => TURN_MATRICES[(TURN + i) % TURN_MATRICES.length]!.map((v) => v / size));
const at = (q: V3, i: number): V3 => {
  const m = SCALED[i]!;
  return [m[0]! * q[0] + m[1]! * q[1] + m[2]! * q[2], m[3]! * q[0] + m[4]! * q[1] + m[5]! * q[2], m[6]! * q[0] + m[7]! * q[1] + m[8]! * q[2]];
};
/** A lattice's noise at a point, 0 to 1 about (spread as the flat noise is). */
const soft = (q: V3, i: number, n: number) => {
  const p = at(q, i);
  return 0.5 + SPREAD * (noise3(p[0], p[1], p[2], n) - 0.5);
};
/** The same by a lattice's index (LATTICES), for the rivers' bends (riverBends.ts). */
export const softAt = (q: readonly [number, number, number], i: number, n: number) => soft(q as V3, i, n);
/**
 * Where in its pattern the gate stands, m (the owner, 2026-12-10: "make the gate spawn on max -/+1 degree slope"): found by web/scripts/ownSearch.ts,
 * where its three parts are gentlest at once within 20 m of it. Nothing of the land bent: the gate stands elsewhere on the same land.
 */
export const OWN_AT: V3 = [38962.22, -9259.59, -13103.65];

/** The point under the way d (the gate's frame) on a planet of that radius (m), where its relief is read. */
export const pointOf = (d: V3, radius: number): V3 => [radius * d[0] + OWN_AT[0], radius * (d[1] - 1) + OWN_AT[1], radius * d[2] + OWN_AT[2]];
/** The same for a place of the flat land round the gate with no planet (x, z m from the gate): as flat. */
export const flatPoint = (x: number, z: number): V3 => [x + OWN_AT[0], OWN_AT[1], z + OWN_AT[2]];

/** Its finest bumps at a point, m. */
export const fineOf = (q: V3) => 26 * (soft(q, 0, 1) - 0.42) + 9 * (soft(q, 1, 2) - 0.5) + 1.3 * (soft(q, 2, 3) - 0.5) + 0.12 * (soft(q, 3, 4) - 0.5);

const lost = (px: number, size: number) => {
  const t = Math.min(1, Math.max(0, (px / size - 0.22) / 0.58));
  return t * t * (3 - 2 * t);
};
/**
 * How far its crests are rounded where they are seen over px m (docs/LAND_UP_CLOSE_PLAN.md phase 2, its stepped ridges): over so many px on either
 * side of a crest's line, never more than so much of its own size (or, where its noise is still whole, it lost much of its height: the "pumping").
 * A sharp crest the terrain's grid samples steps in teeth a spacing apart wherever it runs along the grid's diagonal (a vertex on it, the next off
 * it); rounded over some 1.3 spacings (px a piece's is 0.44 of its spacing: terrainGlsl.ts GEOMETRY), measured along its noise's slope in space
 * at the point itself (a warped crest's taken back through the warp, as the hold takes it; a little wider on the ground where that slope leans
 * up), its teeth some three times smaller up close, twice where pieces are 200 m apart (test/landRelief.test.ts), its top lowered by some two
 * thirds of a spacing's rise,
 * coming back as one comes near. At px 0 (the land walked on: land.ts heightAt, the finest pieces) as sharp as ever. Only its height is rounded:
 * its slope, what holds the finer sizes (`HOLD`), is the sharp crest's, whatever px.
 */
export const CREASE = { px: 3, size: 0.1 } as const;
/** |x| rounded over e either side of 0 (a parabola there, its slope and value met at e): a crest's sharpness (`CREASE`). GLSL roundedAbs: the same. */
const roundedAbs = (a: number, e: number) => (a >= e ? a : (a * a + e * e) / (2 * e));
/** Its hills, uplands and massifs seen over px m, as the graphics card has them (GLSL reliefAt: the same), as mountainous (up) and as cut (cut). */
export function reliefAt(q: V3, up: number, cut: number, px: number): number {
  return heldRelief(q, up, cut, px, 3 * px, G_);
}
const G_ = [0, 0, 0, 0, 0, 0];
/**
 * Frost-cracked ground (docs/biomes-plan/10; TERRAIN_RULES 3.3: polygons 10 to 30 m across where the ground stays frozen): a net of cracks round the cells
 * of its lattice (LATTICES), each a trough `depth` m deep and `wide` m across, where its year's mean at its map's height is colder than `mean` °C (its ice
 * wedges growing in ground frozen through: S248), faded between; none under lasting ice, where its summer there is colder than `ice` °C (cover.ts: under
 * -1 °C). GLSL frostOf: the same, lost as a piece grows too coarse to hold it.
 */
export const FROST = { lattice: 14, depth: 0.5, wide: 3, mean: [-6, -3], ice: [-2, 0], salt: 61, shore: 2 } as const;
/** Its cracks on a coast's flats too, as the Arctic's are thick with them: faded out only within `shore` m of its sea (not as its other fine bumps, BY_SEA). */
export const frostShore = (high: number) => Math.min(1, Math.max(0, high / FROST.shore));
/** How far a point is from the nearest crack: its second-nearest cell's point less its nearest's, in cells of the lattice. GLSL cracks_: the same. */
export const cracks = (q: V3) => edgeIn(q, FROST.lattice, FROST.salt, 0);
/**
 * Blanket peat's hags (docs/biomes-plan/10: a net of gullies in peat 1.5 to 2 m deep on gentle ground, S244): gullies `depth` m deep and `wide` m across,
 * flat-floored, their walls `wall` of their half-width, round the blocks of its lattice (LATTICES) bent by `bend` of a cell; where it is wet (its wets,
 * rain over its dry edge, over `wet`), its summer cool enough that no trees grow (under `summer`, °C), its ground thawed (its year's mean over `thaw`:
 * frozen ground has its polygons, FROST), its slopes gentle (their slopes² summed, HOLD's, under `steep`). All at its map's height. GLSL peatOf: the same.
 */
export const PEAT = { lattice: 15, depth: 1.6, wide: 4, wall: 0.45, bend: 0.3, wet: [1.5, 2.5], summer: [9, 12], thaw: [-3, -1], steep: [0.08, 0.25], salt: 64 } as const;
/** How far its peat's gullies lower the land there, m (0 or less): by its year's mean and summer, °C, its wets and its relief's slopes² (sq). */
export function peatAt(q: V3, mean: number, summer: number, wets: number, sq: number): number {
  const k = smoothTo((wets - PEAT.wet[0]) / (PEAT.wet[1] - PEAT.wet[0])) * (1 - smoothTo((summer - PEAT.summer[0]) / (PEAT.summer[1] - PEAT.summer[0]))) *
    smoothTo((mean - PEAT.thaw[0]) / (PEAT.thaw[1] - PEAT.thaw[0])) * (1 - smoothTo((sq - PEAT.steep[0]) / (PEAT.steep[1] - PEAT.steep[0])));
  if (k <= 0) return 0;
  const w = PEAT.wide / 2 / LATTICES[PEAT.lattice];
  return -PEAT.depth * k * (1 - smoothTo((edgeIn(q, PEAT.lattice, PEAT.salt, PEAT.bend) - w * (1 - PEAT.wall)) / (w * PEAT.wall)));
}
/** How far a point is from the edges of a lattice's cells (its points jittered, bent by `bend` of a cell): in cells. GLSL edgeIn_: the same. */
function edgeIn(q: V3, lattice: number, salt: number, bend: number): number {
  const at_ = at(q, lattice);
  const p = bend > 0 ? at_.map((v, k) => v + bend * (soft(q, lattice, salt + 3 + k) - 0.5)) : at_;
  const [cx, cy, cz] = [Math.floor(p[0]), Math.floor(p[1]), Math.floor(p[2])];
  const [fx, fy, fz] = [p[0] - cx, p[1] - cy, p[2] - cz];
  let [d1, d2] = [9, 9];
  for (let k = 0; k < 27; k++) {
    const [ox, oy, oz] = [(k % 3) - 1, (Math.floor(k / 3) % 3) - 1, Math.floor(k / 9) - 1];
    const [x, y, z] = [cx + ox, cy + oy, cz + oz];
    const [ax, ay, az] = [ox + hash3(x, y, z, salt) - fx, oy + hash3(x, y, z, salt + 1) - fy, oz + hash3(x, y, z, salt + 2) - fz];
    const d = ax * ax + ay * ay + az * az;
    if (d < d1) [d2, d1] = [d1, d];
    else if (d < d2) d2 = d;
  }
  return Math.sqrt(d2) - Math.sqrt(d1);
}
/** How far its cracks lower the land there, m (0 or less), by its year's mean and its summer at its map's height, °C. */
export function frostAt(q: V3, mean: number, summer: number): number {
  const t = (mean - FROST.mean[0]) / (FROST.mean[1] - FROST.mean[0]);
  const u = (summer - FROST.ice[0]) / (FROST.ice[1] - FROST.ice[0]);
  const k = (1 - smoothTo(t)) * smoothTo(u);
  if (k <= 0) return 0;
  return -FROST.depth * k * (1 - smoothTo(cracks(q) / (FROST.wide / LATTICES[FROST.lattice])));
}
const smoothTo = (t: number) => {
  const c = Math.min(1, Math.max(0, t));
  return c * c * (3 - 2 * c);
};
/** Its craters' draws, each its own (`exists`, `mid` and the next two, `width`, `young`, `worn`), in each crater lattice's cells. */
export const CRATER_SALTS = { exists: 71, mid: 72, width: 75, young: 76, worn: 77, rays: 100 } as const;
/** Of the young craters, the share bright at most: under the equilibrium every small one is young (all of them bright, the planets' session found on its
 * rocks, 2026-12-14). Their lattices so many, the widest (cells from 1.6 km: craters from 320 m), whose fresh ground shows from afar. */
export const FRESH = { youngMost: 0.3, levels: 4, gain: 0.5 } as const;
/**
 * How strewn with the blocks its fresh craters threw the ground is there, 0 to 1 (docs/CRATER_PLAN.md phase 4; rule 2.9: a young crater's ejecta, blocks to
 * some two of its radii, worn away with its rays): of each lattice's young craters (at most FRESH.youngMost of those its draws make young, as their
 * brightness, GLSL craterFresh), the younger the more; counted on its old crust's age (what lies there is chosen before its land is read: thingPlaces.ts
 * mayBe). GLSL craterBlocks: the same.
 */
export function craterBlocksAt(q: V3, up: V3, w: CraterWorld, levels: number = CRATER_CELLS.length): number {
  if (w.rate <= 0 || w.old <= 0) return 0;
  const age = w.old;
  let most = 0;
  for (let l = 0; l < levels; l++) {
    const i = CRATERS + l;
    const cellKm = CRATER_CELLS[l]! / 1000;
    const { fill, slope } = cellsHold(cellKm, w, age);
    if (fill <= 0) continue;
    const p = at(q, i);
    const u0 = at(up, i);
    const ul = Math.hypot(u0[0], u0[1], u0[2]);
    const u: V3 = [u0[0] / ul, u0[1] / ul, u0[2] / ul];
    const [cx, cy, cz] = [Math.floor(p[0]), Math.floor(p[1]), Math.floor(p[2])];
    const [fx, fy, fz] = [p[0] - cx, p[1] - cy, p[2] - cz];
    for (let k = 0; k < 27; k++) {
      const [ox, oy, oz] = [(k % 3) - 1, (Math.floor(k / 3) % 3) - 1, Math.floor(k / 9) - 1];
      const [x, y, z] = [cx + ox, cy + oy, cz + oz];
      const young = hash3(x, y, z, CRATER_SALTS.young + w.salt);
      if (young >= FRESH.youngMost || hash3(x, y, z, CRATER_SALTS.exists + w.salt) >= fill) continue;
      const off = [fx - ox - hash3(x, y, z, CRATER_SALTS.mid + w.salt), fy - oy - hash3(x, y, z, CRATER_SALTS.mid + 1 + w.salt), fz - oz - hash3(x, y, z, CRATER_SALTS.mid + 2 + w.salt)];
      const v = off[0]! * u[0] + off[1]! * u[1] + off[2]! * u[2];
      if (Math.abs(v) >= 0.5) continue;
      const across = Math.hypot(off[0]! - v * u[0], off[1]! - v * u[1], off[2]! - v * u[2]);
      if (across >= 1) continue;
      const width = widthOf(cellKm, slope, hash3(x, y, z, CRATER_SALTS.width + w.salt));
      const share = Math.min(FRESH.youngMost, seenYoung(width, w, age));
      if (young >= share) continue;
      const s = across / (width / cellKm / 2);
      const t = Math.min(1, Math.max(0, (s - 0.8) / 1.4));
      most = Math.max(most, (1 - young / share) * (1 - t * t * (3 - 2 * t)));
    }
  }
  return most;
}
/**
 * How bright its ground is on the whole with the young craters a far disc's texels are too coarse to hold (docs/CRATER_PLAN.md phase 6: maps/groundWorker.ts):
 * the mean of their bowls' and ejecta's brightness (craterBlocksAt, FRESH's lattices) over some 400 km by 400 km of its ground of so great a radius, m.
 */
export function freshMean(w: CraterWorld, radius: number): number {
  if (w.rate <= 0 || w.old <= 0) return 0;
  let sum = 0;
  const n = 64;
  for (let k = 0; k < n * n; k++) {
    const [x, z] = [((k % n) / n - 0.5) * 400_000 + 137, (Math.floor(k / n) / n - 0.5) * 400_000 + 59];
    const l = Math.hypot(x / radius, 1, z / radius);
    const up: V3 = [x / radius / l, 1 / l, z / radius / l];
    sum += craterBlocksAt([radius * up[0] + OWN_AT[0], radius * (up[1] - 1) + OWN_AT[1], radius * up[2] + OWN_AT[2]], up, w, FRESH.levels);
  }
  return sum / (n * n);
}
/** Of its craters' lattices, the first so many (the widest, cells from 1.6 km): what a world without water's covers are told by (cover.ts `crater`). */
export const CRATERS_FOR_COVERS = 3;
/**
 * Its craters' height there, m (craters.ts; docs/CRATER_PLAN.md phase 2): of the point q and its way out of the planet (`up`, the gate's frame), its ground
 * so high over its sea (m: how old it is there, groundAge), each crater as a piece of spacing px sees it (whole at 0, the land walked on; a smooth dip that
 * holds as much where a piece is too coarse for it; a lattice all too small for it, their mean, levelMean). In each of its lattices' cells round q
 * (CRATER_CELLS, the first `levels`), a crater where the cell's draw is under its share (cellsHold), its middle anywhere in it, shown where that lies
 * within half a cell of the sphere through q; as wide as its draw makes it, its depth as made if young (seenYoung), else worn. GLSL cratersOf: the same.
 */
export function cratersAt(q: V3, up: V3, over: number, px: number, w: CraterWorld, levels: number = CRATER_CELLS.length): number {
  if (w.rate <= 0) return 0;
  const age = groundAge(w, over);
  if (age <= 0) return 0;
  let h = 0;
  for (let l = 0; l < levels; l++) {
    const i = CRATERS + l;
    const cellKm = CRATER_CELLS[l]! / 1000;
    const { fill, slope } = cellsHold(cellKm, w, age);
    if (fill <= 0) continue;
    if (levelGone(cellKm, px)) {
      h += levelMean(cellKm, fill, slope, w, age);
      continue;
    }
    const p = at(q, i);
    const u0 = at(up, i);
    const ul = Math.hypot(u0[0], u0[1], u0[2]);
    const u: V3 = [u0[0] / ul, u0[1] / ul, u0[2] / ul];
    const [cx, cy, cz] = [Math.floor(p[0]), Math.floor(p[1]), Math.floor(p[2])];
    const [fx, fy, fz] = [p[0] - cx, p[1] - cy, p[2] - cz];
    for (let k = 0; k < 27; k++) {
      const [ox, oy, oz] = [(k % 3) - 1, (Math.floor(k / 3) % 3) - 1, Math.floor(k / 9) - 1];
      const [x, y, z] = [cx + ox, cy + oy, cz + oz];
      if (hash3(x, y, z, CRATER_SALTS.exists + w.salt) >= fill) continue;
      const off = [fx - ox - hash3(x, y, z, CRATER_SALTS.mid + w.salt), fy - oy - hash3(x, y, z, CRATER_SALTS.mid + 1 + w.salt), fz - oz - hash3(x, y, z, CRATER_SALTS.mid + 2 + w.salt)];
      const v = off[0]! * u[0] + off[1]! * u[1] + off[2]! * u[2];
      if (Math.abs(v) >= 0.5) continue;
      const across = Math.hypot(off[0]! - v * u[0], off[1]! - v * u[1], off[2]! - v * u[2]);
      const width = widthOf(cellKm, slope, hash3(x, y, z, CRATER_SALTS.width + w.salt));
      const s = across / (width / cellKm / 2);
      if (s >= 2) continue;
      const worn = hash3(x, y, z, CRATER_SALTS.young + w.salt) < seenYoung(width, w, age) ? 1 : wornOf(hash3(x, y, z, CRATER_SALTS.worn + w.salt));
      const d = depthsOf(width, w, worn);
      h += craterSeen(s, d.deep, d.rim, d.complex, lost(px, SEEN_AT * width));
    }
  }
  return h;
}
/**
 * Its hills by its climate (docs/biomes-plan/10): where it is wet and its ground thaws, soil creeps and rounds its crests over `round` m either side of
 * their line (a top's radius round / slope: 15 to 50 m on slopes of 1 to 0.3, sharper the steeper, the faster it wears: S245); where it is dry, the
 * feet of its slopes worn back into pediments, its relief under what it rises about falling `foot` as steeply, the break sharp (some 0.5 to 7°: S246).
 * By its wets (its rain over its dry edge, climate.ts edgeOf: `wet` and `dry`) and its year's mean (`thaw`), at its map's height. GLSL formBy: the same.
 */
export const FORMED = { round: 15, wet: [1, 2], thaw: [-2, 2], foot: 0.2, dry: [0.4, 0.9] } as const;
export type Formed = { round: number; foot: number };
/** No forms: the relief as it was (the far land's, the system viewer's). */
export const UNFORMED: Formed = { round: 0, foot: 1 };
/** Its forms where its year's mean is `mean` °C, its rain `rain` m a year and its rain's season adds `term` to its dry edge (globe.ts yearOf). */
export function formedBy(mean: number, rain: number, term: number): Formed {
  const wets = rain / Math.max(0.02, 0.02 * mean + term);
  const wet = smoothTo((wets - FORMED.wet[0]) / (FORMED.wet[1] - FORMED.wet[0])) * smoothTo((mean - FORMED.thaw[0]) / (FORMED.thaw[1] - FORMED.thaw[0]));
  const dry = 1 - smoothTo((wets - FORMED.dry[0]) / (FORMED.dry[1] - FORMED.dry[0]));
  return { round: FORMED.round * wet, foot: 1 - (1 - FORMED.foot) * dry };
}
/** Its relief with its slopes' feet worn back (`FORMED`): under what it rises about (`about`: reliefAbout), only `foot` of its fall. GLSL footed. */
export const footed = (relief: number, about: number, foot: number) => (relief >= about ? relief : about - (about - relief) * foot);
/**
 * About its lowest (m, some one place in twenty lower), where its relief rises about so much and it is cut so much (`rugged`): what its rivers' plains lie at
 * (nearWater.ts), so that a mountain's streams run in valleys of its hills, not in trenches as deep as all it stands on. GLSL lowOf: the same.
 */
export const lowOf = (about: number, rugged: number) => 0.6 * about - 20 - 60 * rugged;
/** What the relief read last by `reliefAt` rises about (`shored`'s mean), as mountainous as that. */
export const seenAbout = (up: number) => reliefAbout(up, G_);

/** Each lattice's whole cell at a point and its place in it (for the graphics card: u_cell, u_in), into `cell` and `inside`, 3 numbers a lattice. */
export function cellsOf(q: V3, cell: Int32Array, inside: Float32Array): void {
  for (let i = 0; i < LATTICES.length; i++) {
    const p = at(q, i);
    for (let k = 0; k < 3; k++) {
      const whole = Math.floor(p[k]!);
      cell[3 * i + k] = whole;
      inside[3 * i + k] = p[k]! - whole;
    }
  }
}

const scaled = (i: number) => {
  const m = SCALED[i]!;
  // (GLSL's matrices are given by columns.)
  return `mat3(${[0, 3, 6, 1, 4, 7, 2, 5, 8].map((k) => m[k]!.toPrecision(9)).join(', ')})`;
};
const soft_ = (i: number, n: number, q: string, px: string) => `soft_(${i}, R${i}_, ${f(LATTICES[i]!)}, ${q}, ${n}, ${px})`;
/**
 * GLSL (needs one3 and lost, globeGlsl.ts LAND_GLSL): the same, of a point's step q (m, the gate's frame) from the one whose cells are in u_cell and
 * u_in (the height maker's patch's middle, the far land's eye; none: q the point itself), each noise faded as the land is (`lost`).
 */
export const RELIEF_GLSL = `${CRATER_GLSL}
// (An int never set, 0: loops to N + u_zero are kept loops, their bodies compiled once, not copied out: lib/glProgram.ts ZERO_GLSL.)
${ZERO_GLSL}uniform ivec3 u_cell[${LATTICES.length}];
uniform vec3 u_in[${LATTICES.length}];
${LATTICES.map((_, i) => `const mat3 R${i}_ = ${scaled(i)};`).join('\n')}
// Its forms by its climate (relief.ts FORMED, formedBy: the same): how far its crests are rounded, m either side; how steep its slopes' feet are left.
// None but where they are set (formBy): the far land's and the system viewer's relief as it was.
float round_ = 0.0;
float foot_ = 1.0;
void formBy(float mean, float rain, float term) {
  float wets = rain / max(0.02, 0.02 * mean + term);
  round_ = ${f(FORMED.round)} * smoothstep(${f(FORMED.wet[0])}, ${f(FORMED.wet[1])}, wets) * smoothstep(${f(FORMED.thaw[0])}, ${f(FORMED.thaw[1])}, mean);
  foot_ = 1.0 - ${f(1 - FORMED.foot)} * (1.0 - smoothstep(${f(FORMED.dry[0])}, ${f(FORMED.dry[1])}, wets));
}
float footed(float relief, float about) { return relief >= about ? relief : about - (about - relief) * foot_; }
float lattice_(int i, mat3 m, vec3 q, int n) {
  vec3 p = u_in[i] + m * q;
  vec3 cell = floor(p);
  ivec3 c = u_cell[i] + ivec3(cell);
  vec3 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  vec4 a = vec4(one3(c, n), one3(c + ivec3(1, 0, 0), n), one3(c + ivec3(0, 1, 0), n), one3(c + ivec3(1, 1, 0), n));
  vec4 b = vec4(one3(c + ivec3(0, 0, 1), n), one3(c + ivec3(1, 0, 1), n), one3(c + ivec3(0, 1, 1), n), one3(c + ivec3(1, 1, 1), n));
  a = mix(a, b, f.z);
  return 0.5 + ${f(SPREAD)} * (mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) - 0.5);
}
float soft_(int i, mat3 m, float size, vec3 q, int n, float px) { float k = lost(px, size); return k >= 1.0 ? 0.5 : mix(lattice_(i, m, q, n), 0.5, k); }
// The same with its slope per m (relief.ts noiseD, softD, crestD): its value, then its slope in the point's frame. (slot: its own in what is kept.)
vec4 latticeD_(int i, mat3 m, vec3 q, int n, int slot) {
  vec3 p = u_in[i] + m * q;
  vec3 cell = floor(p);
  ivec3 c = u_cell[i] + ivec3(cell);
  vec3 f = p - cell;
  vec3 u = f * f * (3.0 - 2.0 * f);
  vec3 du = 6.0 * f * (1.0 - f);
  vec4 low_ = vec4(one3(c, n), one3(c + ivec3(1, 0, 0), n), one3(c + ivec3(0, 1, 0), n), one3(c + ivec3(1, 1, 0), n));
  vec4 high_ = vec4(one3(c + ivec3(0, 0, 1), n), one3(c + ivec3(1, 0, 1), n), one3(c + ivec3(0, 1, 1), n), one3(c + ivec3(1, 1, 1), n));
  float a = low_.x, b = low_.y, c2 = low_.z, d = low_.w;
  float e = high_.x, f2 = high_.y, g = high_.z, h = high_.w;
  float k1 = b - a, k2 = c2 - a, k3 = e - a, k4 = a - b - c2 + d, k5 = a - c2 - e + g, k6 = a - b - e + f2, k7 = -a + b + c2 - d + e - f2 - g + h;
  float v = a + u.x * k1 + u.y * k2 + u.z * k3 + u.x * u.y * k4 + u.y * u.z * k5 + u.z * u.x * k6 + u.x * u.y * u.z * k7;
  vec3 dp = du * vec3(k1 + u.y * k4 + u.z * k6 + u.y * u.z * k7, k2 + u.z * k5 + u.x * k4 + u.z * u.x * k7, k3 + u.x * k6 + u.y * k5 + u.x * u.y * k7);
  return vec4(v, transpose(m) * dp);
}
// (A lattice's noise and slope r, as latticeD_ reads it, faded as px sees it: softD_'s, crestD_'s, reliefOf2's two ways of seeing one read.)
vec4 softFrom_(vec4 r, float size, float px) {
  float k = lost(px, size);
  if (k >= 1.0) return vec4(0.5, 0.0, 0.0, 0.0);
  float s = ${f(SPREAD)} * (1.0 - k);
  return vec4(0.5 + s * (r.x - 0.5), s * r.yzw);
}
float roundedAbs(float a, float e) { return a >= e ? a : (a * a + e * e) / (2.0 * e); }
// (How steep the crest read last still is there, 0 on its rounded top's line to 1 past it: its slope's share, for reliefSlope.)
float crestTop_ = 1.0;
// (J: the warp the point was read through, its slope taken back by J^T; none, mat3(1.0).)
vec4 crestFrom_(vec4 r, float size, float px, mat3 J) {
  float k = lost(px, size);
  if (k >= 1.0) return vec4(${f(RIDGED)}, 0.0, 0.0, 0.0);
  float v = 0.5 + ${f(SPREAD)} * (r.x - 0.5);
  // (Rounded over px, as CREASE has it, along its slope at the point itself; its slope the sharp crest's.)
  float a0_ = abs(2.0 * v - 1.0);
  float e_ = max(round_, min(${f(CREASE.px)} * px, ${f(CREASE.size)} * size)) * ${f(2 * SPREAD)} * length(transpose(J) * r.yzw);
  float a = roundedAbs(a0_, e_);
  crestTop_ = a0_ >= e_ ? 1.0 : a0_ / e_;
  return vec4(1.0 - a + (${f(RIDGED)} - 1.0 + a) * k, -2.0 * (2.0 * v - 1.0 < 0.0 ? -1.0 : 1.0) * ${f(SPREAD)} * (1.0 - k) * r.yzw);
}
// (Read only where px sees it at all.)
vec4 latticeIf_(int i, mat3 m, float size, vec3 q, int n, float px, int slot) { return lost(px, size) < 1.0 ? latticeD_(i, m, q, n, slot) : vec4(0.5, 0.0, 0.0, 0.0); }
// (reliefOf's and reliefOf2's lattices, each read in one of two loops, its body compiled once, not a dozen times: copied out, Windows' compiler took
// most of a minute over the land's shader, 2026-12-11. At the point: its hills, its warp's three, its hills' two finer, its finest crest; at the
// warped point: the uplands' two crests, the massif's, its spurs', its finer crests'. Each only where the land has it.)
const int Q_LAT_[7] = int[7](4, 7, 7, 7, 5, 13, 6);
const int Q_SEED_[7] = int[7](11, 18, 19, 20, 12, 17, 13);
const int W_LAT_[5] = int[5](8, 9, 10, 11, 12);
const int W_SEED_[5] = int[5](23, 24, 14, 15, 16);
const mat3 R_ALL_[${LATTICES.length}] = mat3[${LATTICES.length}](${LATTICES.map((_, i) => `R${i}_`).join(', ')});
const float SIZE_ALL_[${LATTICES.length}] = float[${LATTICES.length}](${LATTICES.map((v) => f(v)).join(', ')});
void readsQ_(vec3 q, vec2 land, float px, float hills, out vec4 Q[7]) {
  for (int k = 0; k < 7 + u_zero; k++) {
    int i = Q_LAT_[k];
    bool soft = k == 0 || k == 4 || k == 6;
    bool needed = soft || (k == 5 ? land.x > 0.0 : land.x > 0.0 || land.y > 0.0);
    Q[k] = needed ? latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], q, Q_SEED_[k], soft ? hills : px, k) : vec4(0.5, 0.0, 0.0, 0.0);
  }
}
void readsW_(vec3 w, vec2 land, float px, out vec4 W[5]) {
  for (int k = 0; k < 5 + u_zero; k++) {
    int i = W_LAT_[k];
    W[k] = (k < 2 ? land.y > 0.0 : land.x > 0.0) ? latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], w, W_SEED_[k], px, 7 + k) : vec4(0.5, 0.0, 0.0, 0.0);
  }
}
// Its hills, uplands and massifs (relief.ts heldRelief: the same), as mountainous and as cut as land has it, faded by px, its hills by their own,
// each size held by the slopes of the larger ones (HOLD: docs/LAND_UP_CLOSE_PLAN.md phase 2); their slopes² summed kept for its finest bumps (fineOf).
// (Its sizes under a kilometre's rise about their means: what a valley's floor smooths, floored.)

float slopes_;
float fineRise_;
float held_(float sq) { return 1.0 / (1.0 + ${f(HOLD.damp)} * sq); }
// (A part's own slope², so much of it.)
float sq_(float k, vec3 g) { return k * k * dot(g, g); }
float reliefOf(vec3 q, vec2 land, float px, float hills) {
  vec4 Q[7];
  readsQ_(q, land, px, hills, Q);
  float hk = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
  mean_ = 0.0;
  vec4 A = softFrom_(Q[0], ${f(LATTICES[4]!)}, hills);
  float h = hk * 400.0 * (A.x - 0.34);
  float sq = sq_(hk * 400.0, A.yzw);
  float r = 0.0;
  float s = 0.0;
  vec3 w = q;
  mat3 J = mat3(1.0);
  vec4 C = vec4(0.0);
  vec4 S = vec4(0.0);
  if (land.x > 0.0 || land.y > 0.0) {
    vec4 w0 = softFrom_(Q[1], ${f(LATTICES[7]!)}, px);
    vec4 w1 = softFrom_(Q[2], ${f(LATTICES[7]!)}, px);
    vec4 w2 = softFrom_(Q[3], ${f(LATTICES[7]!)}, px);
    w = q + 2600.0 * (vec3(w0.x, w1.x, w2.x) - 0.5);
    // (Its slope back from the warped point: J^T g, J's rows the warps' slopes.)
    J = mat3(1.0) + 2600.0 * transpose(mat3(w0.yzw, w1.yzw, w2.yzw));
  }
  vec4 W[5];
  readsW_(w, land, px, W);
  if (land.x > 0.0 || land.y > 0.0) {
    if (land.y > 0.0) {
      vec4 a = crestFrom_(W[0], ${f(LATTICES[8]!)}, px, J);
      vec4 b = crestFrom_(W[1], ${f(LATTICES[9]!)}, px, J);
      mean_ = land.y * 420.0 * (0.6 * a.x + 0.4 * b.x - ${f(RIDGED)});
      h += mean_;
      // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
      sq += sq_(land.y * 420.0 * 0.6, transpose(J) * a.yzw) + sq_(land.y * 420.0 * 0.4, transpose(J) * b.yzw);
    }
    if (land.x > 0.0) {
      C = crestFrom_(W[2], ${f(LATTICES[10]!)}, px, J);
      r = C.x;
      h += land.x * 2500.0 * (0.17 + 0.38 * r * r);
      sq += sq_(land.x * 2500.0 * 0.76 * r, transpose(J) * C.yzw);
      S = crestFrom_(W[3], ${f(LATTICES[11]!)}, px, J);
      s = S.x;
      float k = held_(sq);
      float sK = ${f(RIDGED)} + k * (s - ${f(RIDGED)});
      h += land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK;
      sq += sq_(land.x * 2500.0 * 0.25 * 0.7 * sK, transpose(J) * C.yzw) + sq_(land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k, transpose(J) * S.yzw);
    }
  }
  // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
  vec4 B = vec4(0.0);
  float k = 1.0;
  fineRise_ = 0.0;
  if (land.x > 0.0) {
    B = crestFrom_(W[4], ${f(LATTICES[12]!)}, px, J);
    k = held_(sq);
    float tK = ${f(RIDGED)} + k * (B.x - ${f(RIDGED)});
    h += land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s) * tK;
    fineRise_ += land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k * (B.x - ${f(RIDGED)});
    sq += sq_(land.x * 2500.0 * 0.14 * 0.8 * tK, transpose(J) * S.yzw) + sq_(land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k, transpose(J) * B.yzw);
  }
  B = softFrom_(Q[4], ${f(LATTICES[5]!)}, hills);
  k = held_(sq);
  h += hk * 120.0 * k * (B.x - 0.5);
  fineRise_ += hk * 120.0 * k * (B.x - 0.5);
  sq += sq_(hk * 120.0 * k, B.yzw);
  if (land.x > 0.0) {
    B = crestFrom_(Q[5], ${f(LATTICES[13]!)}, px, mat3(1.0));
    k = held_(sq);
    h += land.x * 2500.0 * 0.06 * (${f(RIDGED)} + k * (B.x - ${f(RIDGED)}));
    fineRise_ += land.x * 2500.0 * 0.06 * k * (B.x - ${f(RIDGED)});
    sq += sq_(land.x * 2500.0 * 0.06 * k, B.yzw);
  }
  B = softFrom_(Q[6], ${f(LATTICES[6]!)}, hills);
  k = held_(sq);
  h += hk * 34.0 * k * (B.x - 0.5);
  fineRise_ += hk * 34.0 * k * (B.x - 0.5);
  sq += sq_(hk * 34.0 * k, B.yzw);
  slopes_ = sq;
  // (What it adds to its map's height, less near its sea: shored, which needs what it rises about: reliefAbout.)
  whole_ = h;
  mean_ += hk * ${f(RELIEF_MEAN.hills)} + max(0.0, land.x) * ${f(RELIEF_MEAN.massif)};
  return h;
}
// Its slope there seen two ways at once (px and hills a, and b: the pixel's and its mesh's, glTrial.ts finerGlsl), rise over run along the point's frame, near its
// sea less of it (byShore_): each size's own slope from the read that gave its height, how much the larger ones hold it taken as even round there. One place
// read, once, where three places a step apart had been, for the far land's pixels, whose relief was half the land's time from high up (2026-12-16).
vec3 slopeSeen_;
vec3 slopeHeld_;
void reliefSlopes(vec3 q, vec2 land, float pa, float ha, float pb, float hb) {
  vec4 Q[7];
  readsQ_(q, land, min(pa, pb), min(ha, hb), Q);
  vec3 w = q;
  mat3 J = mat3(1.0);
  if (land.x > 0.0 || land.y > 0.0) {
    // (Warped as its mesh is, for both: the same crests in the same places.)
    vec4 w0 = softFrom_(Q[1], ${f(LATTICES[7]!)}, max(pa, pb));
    vec4 w1 = softFrom_(Q[2], ${f(LATTICES[7]!)}, max(pa, pb));
    vec4 w2 = softFrom_(Q[3], ${f(LATTICES[7]!)}, max(pa, pb));
    w = q + 2600.0 * (vec3(w0.x, w1.x, w2.x) - 0.5);
    // (Its slope back from the warped point: J^T g, J's rows the warps' slopes.)
    J = mat3(1.0) + 2600.0 * transpose(mat3(w0.yzw, w1.yzw, w2.yzw));
  }
  vec4 W[5];
  readsW_(w, land, min(pa, pb), W);
  mat3 Jt = transpose(J);
  for (int way = 0; way < 2 + u_zero; way++) {
    float px = way == 0 ? pa : pb;
    float hills = way == 0 ? ha : hb;
    float hk = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
    vec4 A = softFrom_(Q[0], ${f(LATTICES[4]!)}, hills);
    vec3 g = hk * 400.0 * A.yzw;
    float sq = sq_(hk * 400.0, A.yzw);
    float r = 0.0;
    float s = 0.0;
    vec4 C = vec4(0.0);
    vec4 S = vec4(0.0);
    vec3 gS = vec3(0.0);
    if (land.x > 0.0 || land.y > 0.0) {
      if (land.y > 0.0) {
        vec4 a = crestFrom_(W[0], ${f(LATTICES[8]!)}, px, J);
        g += land.y * 420.0 * 0.6 * crestTop_ * (Jt * a.yzw);
        vec4 b = crestFrom_(W[1], ${f(LATTICES[9]!)}, px, J);
        g += land.y * 420.0 * 0.4 * crestTop_ * (Jt * b.yzw);
        // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
        sq += sq_(land.y * 420.0 * 0.6, Jt * a.yzw) + sq_(land.y * 420.0 * 0.4, Jt * b.yzw);
      }
      if (land.x > 0.0) {
        C = crestFrom_(W[2], ${f(LATTICES[10]!)}, px, J);
        r = C.x;
        vec3 gC = crestTop_ * (Jt * C.yzw);
        g += land.x * 2500.0 * 0.76 * r * gC;
        sq += sq_(land.x * 2500.0 * 0.76 * r, Jt * C.yzw);
        S = crestFrom_(W[3], ${f(LATTICES[11]!)}, px, J);
        s = S.x;
        gS = crestTop_ * (Jt * S.yzw);
        float k = held_(sq);
        float sK = ${f(RIDGED)} + k * (s - ${f(RIDGED)});
        g += land.x * 2500.0 * 0.25 * (0.7 * sK * gC + (0.3 + 0.7 * r) * k * gS);
        sq += sq_(land.x * 2500.0 * 0.25 * 0.7 * sK, Jt * C.yzw) + sq_(land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k, Jt * S.yzw);
      }
    }
    // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
    vec4 B = vec4(0.0);
    float k = 1.0;
    if (land.x > 0.0) {
      B = crestFrom_(W[4], ${f(LATTICES[12]!)}, px, J);
      k = held_(sq);
      float tK = ${f(RIDGED)} + k * (B.x - ${f(RIDGED)});
      g += land.x * 2500.0 * 0.14 * (0.8 * tK * gS + (0.2 + 0.8 * s) * k * crestTop_ * (Jt * B.yzw));
      sq += sq_(land.x * 2500.0 * 0.14 * 0.8 * tK, Jt * S.yzw) + sq_(land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k, Jt * B.yzw);
    }
    B = softFrom_(Q[4], ${f(LATTICES[5]!)}, hills);
    k = held_(sq);
    g += hk * 120.0 * k * B.yzw;
    sq += sq_(hk * 120.0 * k, B.yzw);
    if (land.x > 0.0) {
      B = crestFrom_(Q[5], ${f(LATTICES[13]!)}, px, mat3(1.0));
      k = held_(sq);
      g += land.x * 2500.0 * 0.06 * k * crestTop_ * B.yzw;
      sq += sq_(land.x * 2500.0 * 0.06 * k, B.yzw);
    }
    B = softFrom_(Q[6], ${f(LATTICES[6]!)}, hills);
    k = held_(sq);
    g = byShore_ * (g + hk * 34.0 * k * B.yzw);
    if (way == 0) slopeSeen_ = g;
    else slopeHeld_ = g;
  }
}
// (As its slopes are drawn: less of it near its sea.)
float reliefAt(vec3 q, vec2 land, float px) { return byShore_ * reliefOf(q, land, px, 3.0 * px); }
// The same seen two ways at once (px and hills a, and b: the pixel's and its mesh's, glTrial.ts finerGlsl), each lattice read once for both: its
// heights (a, b) as reliefOf has them, the same arithmetic but the shared reads, times byShore_ (reliefAt's). Its warp the same for both, or each read on its own. (Neither
// slopes_ nor fineRise_ set: nothing reads them after it.)
vec2 reliefOf2(vec3 q, vec2 land, float pa, float ha, float pb, float hb) {
  // (Each way its own warp: reliefOf for each, in a loop the compiler can't unroll, its body compiled once: ZERO_ONCE.)
  if (lost(max(pa, pb), ${f(LATTICES[7]!)}) > 0.0) {
    vec2 both = vec2(0.0);
    for (int j = 0; j < 2 + u_zero; j++) both[j] = reliefOf(q, land, j == 0 ? pa : pb, j == 0 ? ha : hb);
    return both * byShore_;
  }
  float pm = min(pa, pb);
  float hm = min(ha, hb);
  float hk = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
  vec4 Q[7];
  readsQ_(q, land, pm, hm, Q);
  vec4 R = Q[0];
  vec4 Xa = softFrom_(R, ${f(LATTICES[4]!)}, ha);
  vec4 Xb = softFrom_(R, ${f(LATTICES[4]!)}, hb);
  vec2 h = hk * 400.0 * (vec2(Xa.x, Xb.x) - 0.34);
  vec2 sq = vec2(sq_(hk * 400.0, Xa.yzw), sq_(hk * 400.0, Xb.yzw));
  vec2 r = vec2(0.0);
  vec2 s = vec2(0.0);
  vec3 w = q;
  mat3 J = mat3(1.0);
  mat3 Jt = mat3(1.0);
  vec4 Ca = vec4(0.0);
  vec4 Cb = vec4(0.0);
  vec4 Sa = vec4(0.0);
  vec4 Sb = vec4(0.0);
  if (land.x > 0.0 || land.y > 0.0) {
    // (Whole for both, as checked above: one read each.)
    vec4 w0 = softFrom_(Q[1], ${f(LATTICES[7]!)}, pa);
    vec4 w1 = softFrom_(Q[2], ${f(LATTICES[7]!)}, pa);
    vec4 w2 = softFrom_(Q[3], ${f(LATTICES[7]!)}, pa);
    w = q + 2600.0 * (vec3(w0.x, w1.x, w2.x) - 0.5);
    J = mat3(1.0) + 2600.0 * transpose(mat3(w0.yzw, w1.yzw, w2.yzw));
    Jt = transpose(J);
  }
  vec4 W[5];
  readsW_(w, land, pm, W);
  if (land.x > 0.0 || land.y > 0.0) {
    if (land.y > 0.0) {
      vec4 Ra = W[0];
      vec4 Rb = W[1];
      vec4 aa = crestFrom_(Ra, ${f(LATTICES[8]!)}, pa, J);
      vec4 ab = crestFrom_(Ra, ${f(LATTICES[8]!)}, pb, J);
      vec4 ba = crestFrom_(Rb, ${f(LATTICES[9]!)}, pa, J);
      vec4 bb = crestFrom_(Rb, ${f(LATTICES[9]!)}, pb, J);
      h += land.y * 420.0 * (vec2(0.6 * aa.x + 0.4 * ba.x, 0.6 * ab.x + 0.4 * bb.x) - ${f(RIDGED)});
      sq += vec2(sq_(land.y * 420.0 * 0.6, Jt * aa.yzw) + sq_(land.y * 420.0 * 0.4, Jt * ba.yzw), sq_(land.y * 420.0 * 0.6, Jt * ab.yzw) + sq_(land.y * 420.0 * 0.4, Jt * bb.yzw));
    }
    if (land.x > 0.0) {
      vec4 Rc = W[2];
      Ca = crestFrom_(Rc, ${f(LATTICES[10]!)}, pa, J);
      Cb = crestFrom_(Rc, ${f(LATTICES[10]!)}, pb, J);
      r = vec2(Ca.x, Cb.x);
      h += land.x * 2500.0 * (0.17 + 0.38 * r * r);
      sq += vec2(sq_(land.x * 2500.0 * 0.76 * r.x, Jt * Ca.yzw), sq_(land.x * 2500.0 * 0.76 * r.y, Jt * Cb.yzw));
      vec4 Rs = W[3];
      Sa = crestFrom_(Rs, ${f(LATTICES[11]!)}, pa, J);
      Sb = crestFrom_(Rs, ${f(LATTICES[11]!)}, pb, J);
      s = vec2(Sa.x, Sb.x);
      vec2 k = vec2(held_(sq.x), held_(sq.y));
      vec2 sK = ${f(RIDGED)} + k * (s - ${f(RIDGED)});
      h += land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK;
      sq += vec2(
        sq_(land.x * 2500.0 * 0.25 * 0.7 * sK.x, Jt * Ca.yzw) + sq_(land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r.x) * k.x, Jt * Sa.yzw),
        sq_(land.x * 2500.0 * 0.25 * 0.7 * sK.y, Jt * Cb.yzw) + sq_(land.x * 2500.0 * 0.25 * (0.3 + 0.7 * r.y) * k.y, Jt * Sb.yzw));
    }
  }
  vec2 k = vec2(1.0);
  vec4 Ba;
  vec4 Bb;
  if (land.x > 0.0) {
    vec4 Rt = W[4];
    Ba = crestFrom_(Rt, ${f(LATTICES[12]!)}, pa, J);
    Bb = crestFrom_(Rt, ${f(LATTICES[12]!)}, pb, J);
    k = vec2(held_(sq.x), held_(sq.y));
    vec2 tK = ${f(RIDGED)} + k * (vec2(Ba.x, Bb.x) - ${f(RIDGED)});
    h += land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s) * tK;
    sq += vec2(
      sq_(land.x * 2500.0 * 0.14 * 0.8 * tK.x, Jt * Sa.yzw) + sq_(land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s.x) * k.x, Jt * Ba.yzw),
      sq_(land.x * 2500.0 * 0.14 * 0.8 * tK.y, Jt * Sb.yzw) + sq_(land.x * 2500.0 * 0.14 * (0.2 + 0.8 * s.y) * k.y, Jt * Bb.yzw));
  }
  vec4 Rh = Q[4];
  Ba = softFrom_(Rh, ${f(LATTICES[5]!)}, ha);
  Bb = softFrom_(Rh, ${f(LATTICES[5]!)}, hb);
  k = vec2(held_(sq.x), held_(sq.y));
  h += hk * 120.0 * k * (vec2(Ba.x, Bb.x) - 0.5);
  sq += vec2(sq_(hk * 120.0 * k.x, Ba.yzw), sq_(hk * 120.0 * k.y, Bb.yzw));
  if (land.x > 0.0) {
    vec4 Rf = Q[5];
    Ba = crestFrom_(Rf, ${f(LATTICES[13]!)}, pa, mat3(1.0));
    Bb = crestFrom_(Rf, ${f(LATTICES[13]!)}, pb, mat3(1.0));
    k = vec2(held_(sq.x), held_(sq.y));
    h += land.x * 2500.0 * 0.06 * (${f(RIDGED)} + k * (vec2(Ba.x, Bb.x) - ${f(RIDGED)}));
    sq += vec2(sq_(land.x * 2500.0 * 0.06 * k.x, Ba.yzw), sq_(land.x * 2500.0 * 0.06 * k.y, Bb.yzw));
  }
  vec4 Rg = Q[6];
  Ba = softFrom_(Rg, ${f(LATTICES[6]!)}, ha);
  Bb = softFrom_(Rg, ${f(LATTICES[6]!)}, hb);
  k = vec2(held_(sq.x), held_(sq.y));
  h += hk * 34.0 * k * (vec2(Ba.x, Bb.x) - 0.5);
  return h * byShore_;
}
// Its finest bumps, held by the slopes of the relief read last (reliefOf: relief.ts heldFine).
float fineOf(vec3 q, float px) {
  float k = held_(slopes_);
  return 2.0800000000000005 + k * (26.0 * (${soft_(0, 1, 'q', 'px')} - 0.5) + 9.0 * (${soft_(1, 2, 'q', 'px')} - 0.5) + 1.3 * (${soft_(2, 3, 'q', 'px')} - 0.5) + 0.12 * (${soft_(3, 4, 'q', 'px')} - 0.5));
}
// Frost-cracked ground (relief.ts cracks, frostAt: the same): how far from the nearest crack, in cells; how far its cracks lower the land, m, by its year's
// mean and its summer at its map's height, lost as a piece grows too coarse to hold them.
float edgeIn_(int i, mat3 m, vec3 q, int salt, float bend) {
  vec3 p = u_in[i] + m * q;
  if (bend > 0.0) p += bend * (vec3(lattice_(i, m, q, salt + 3), lattice_(i, m, q, salt + 4), lattice_(i, m, q, salt + 5)) - 0.5);
  vec3 cell = floor(p);
  ivec3 c = u_cell[i] + ivec3(cell);
  vec3 f = p - cell;
  float d1 = 9.0;
  float d2 = 9.0;
  for (int k = 0; k < 27 + u_zero; k++) {
    ivec3 o = ivec3(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
    vec3 a = vec3(o) + vec3(one3(c + o, salt), one3(c + o, salt + 1), one3(c + o, salt + 2)) - f;
    float d = dot(a, a);
    if (d < d1) {
      d2 = d1;
      d1 = d;
    } else if (d < d2) d2 = d;
  }
  return sqrt(d2) - sqrt(d1);
}
float cracks_(vec3 q) { return edgeIn_(${FROST.lattice}, R${FROST.lattice}_, q, ${FROST.salt}, 0.0); }
// Blanket peat's hags (relief.ts PEAT, peatAt: the same): how far its gullies lower the land, m, by its year's mean, its summer, its wets and its
// relief's slopes² (slopes_), lost as a piece grows too coarse to hold them.
float peatOf(vec3 q, float px, float mean, float summer, float wets, float sq) {
  float k = smoothstep(${f(PEAT.wet[0])}, ${f(PEAT.wet[1])}, wets) * (1.0 - smoothstep(${f(PEAT.summer[0])}, ${f(PEAT.summer[1])}, summer)) *
    smoothstep(${f(PEAT.thaw[0])}, ${f(PEAT.thaw[1])}, mean) * (1.0 - smoothstep(${f(PEAT.steep[0])}, ${f(PEAT.steep[1])}, sq));
  float gone = lost(px, ${f(LATTICES[PEAT.lattice]!)});
  if (k <= 0.0 || gone >= 1.0) return 0.0;
  float w = ${f(PEAT.wide / 2 / LATTICES[PEAT.lattice]!)};
  return -${f(PEAT.depth)} * k * (1.0 - gone) * (1.0 - smoothstep(w * ${f(1 - PEAT.wall)}, w, edgeIn_(${PEAT.lattice}, R${PEAT.lattice}_, q, ${PEAT.salt}, ${f(PEAT.bend)})));
}
float frostOf(vec3 q, float px, float mean, float summer) {
  float k = (1.0 - smoothstep(${f(FROST.mean[0])}, ${f(FROST.mean[1])}, mean)) * smoothstep(${f(FROST.ice[0])}, ${f(FROST.ice[1])}, summer);
  float gone = lost(px, ${f(LATTICES[FROST.lattice]!)});
  if (k <= 0.0 || gone >= 1.0) return 0.0;
  return -${f(FROST.depth)} * k * (1.0 - gone) * (1.0 - smoothstep(0.0, ${f(FROST.wide / LATTICES[FROST.lattice]!)}, cracks_(q)));
}
// Its craters (relief.ts cratersAt: the same): of the point q, its way out of the planet (up, the gate's frame), its ground so high over its sea, as a piece
// of spacing px sees them, its first so many lattices. (cratersOf2: as two spacings see them at once, each crater's draws read once: the pixel's and its
// mesh's, glTrial.ts; \`differ\`: only what they see apart, a lattice both see whole or both all gone left out of both, the same to their difference.)
vec2 cratersOf2(vec3 q, vec3 up, float over, float px, float px2, int levels, bool differ) {
  if (craterRule_.x <= 0.0) return vec2(0.0);
  float age = groundAge_(over);
  if (age <= 0.0) return vec2(0.0);
  vec2 h = vec2(0.0);
  for (int l = 0; l < levels + u_zero; l++) {
    int i = ${CRATERS} + l;
    float cellKm = SIZE_ALL_[i] / 1000.0;
    bool goneA = levelGone_(cellKm, px);
    bool goneB = levelGone_(cellKm, px2);
    if (differ && ((goneA && goneB) || (levelWhole_(cellKm, px) && levelWhole_(cellKm, px2)))) continue;
    vec2 hold = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) continue;
    float mean = goneA || goneB ? levelMean_(cellKm, hold, age) : 0.0;
    if (goneA && goneB) {
      h += vec2(mean);
      continue;
    }
    mat3 m = R_ALL_[i];
    vec3 p = u_in[i] + m * q;
    vec3 u = normalize(m * up);
    vec3 cell = floor(p);
    ivec3 c = u_cell[i] + ivec3(cell);
    vec3 f = p - cell;
    vec2 sum = vec2(0.0);
    for (int k = 0; k < 27 + u_zero; k++) {
      ivec3 o = ivec3(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      ivec3 at = c + o;
      if (one3(at, ${CRATER_SALTS.exists} + craterSalt_) >= hold.x) continue;
      vec3 off = f - vec3(o) - vec3(one3(at, ${CRATER_SALTS.mid} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 1} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 2} + craterSalt_));
      float v = dot(off, u);
      if (abs(v) >= 0.5) continue;
      float width = widthOf_(cellKm, hold.y, one3(at, ${CRATER_SALTS.width} + craterSalt_));
      float s = length(off - v * u) / (width / cellKm / 2.0);
      if (s >= 2.0) continue;
      float worn = one3(at, ${CRATER_SALTS.young} + craterSalt_) < seenYoung_(width, age) ? 1.0 : wornOf_(one3(at, ${CRATER_SALTS.worn} + craterSalt_));
      vec3 dr = depthsOf_(width, worn);
      bool complex = dr.z > 0.5;
      sum += vec2(goneA ? 0.0 : craterSeen_(s, dr.x, dr.y, complex, lost(px, ${SEEN_AT.toFixed(1)} * width)), goneB ? 0.0 : craterSeen_(s, dr.x, dr.y, complex, lost(px2, ${SEEN_AT.toFixed(1)} * width)));
    }
    h += sum + vec2(goneA ? mean : 0.0, goneB ? mean : 0.0);
  }
  return h;
}
#ifdef RELIEF_KEPT
// The same of three points at once, q and a step e m from it two ways, added to hs, only what the two spacings see apart (cratersOf2 differ): each cell's
// crater drawn once for the three. (A crater reaches its width from its middle, 0.8 of a cell at most: from a step of a fifth of a cell every one that reaches
// the other two is among those round q; a longer step against its cells, each point by its own. A cell farther than any of its craters reaches is not drawn.)
void cratersOf6(vec3 q, vec3 ex, vec3 ez, float e, vec3 up, float over, float px, float px2, inout vec2 hs[3]) {
  if (craterRule_.x <= 0.0) return;
  float age = groundAge_(over);
  if (age <= 0.0) return;
  for (int l = 0; l < ${CRATER_CELLS.length} + u_zero; l++) {
    int i = ${CRATERS} + l;
    float cellKm = SIZE_ALL_[i] / 1000.0;
    bool goneA = levelGone_(cellKm, px);
    bool goneB = levelGone_(cellKm, px2);
    if ((goneA && goneB) || (levelWhole_(cellKm, px) && levelWhole_(cellKm, px2))) continue;
    vec2 hold = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) continue;
    float mean = goneA || goneB ? levelMean_(cellKm, hold, age) : 0.0;
    mat3 m = R_ALL_[i];
    vec3 u = normalize(m * up);
    float step_ = e / SIZE_ALL_[i];
    bool once_ = step_ <= 0.2;
    float far_ = ${f(Math.hypot(CRATER_SPAN.widest, 0.5))} + (once_ ? step_ : 0.0) + 0.001;
    for (int b = 0; b < (once_ ? 1 : 3) + u_zero; b++) {
      vec3 p = u_in[i] + m * (b == 0 ? q : b == 1 ? q + ex : q + ez);
      vec3 cell = floor(p);
      ivec3 c = u_cell[i] + ivec3(cell);
      vec3 f = p - cell;
      for (int k = 0; k < 27 + u_zero; k++) {
        ivec3 o = ivec3(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
        vec3 out_ = max(max(vec3(o) - f, f - vec3(o) - 1.0), 0.0);
        if (dot(out_, out_) >= far_ * far_) continue;
        ivec3 at = c + o;
        if (one3(at, ${CRATER_SALTS.exists} + craterSalt_) >= hold.x) continue;
        vec3 mid = f - vec3(o) - vec3(one3(at, ${CRATER_SALTS.mid} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 1} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 2} + craterSalt_));
        if (dot(mid, mid) >= far_ * far_) continue;
        float width = widthOf_(cellKm, hold.y, one3(at, ${CRATER_SALTS.width} + craterSalt_));
        float worn = one3(at, ${CRATER_SALTS.young} + craterSalt_) < seenYoung_(width, age) ? 1.0 : wornOf_(one3(at, ${CRATER_SALTS.worn} + craterSalt_));
        vec3 dr = depthsOf_(width, worn);
        vec2 lost_ = vec2(lost(px, ${SEEN_AT.toFixed(1)} * width), lost(px2, ${SEEN_AT.toFixed(1)} * width));
        for (int t = once_ ? 0 : b; t < (once_ ? 3 : b + 1) + u_zero; t++) {
          vec3 off = once_ && t > 0 ? mid + m * (t == 1 ? ex : ez) : mid;
          float v = dot(off, u);
          if (abs(v) >= 0.5) continue;
          float s = length(off - v * u) / (width / cellKm / 2.0);
          if (s >= 2.0) continue;
          hs[t] += vec2(goneA ? 0.0 : craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.x), goneB ? 0.0 : craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.y));
        }
      }
    }
    for (int t = 0; t < 3; t++) hs[t] += vec2(goneA ? mean : 0.0, goneB ? mean : 0.0);
  }
}
#endif
float cratersOf(vec3 q, vec3 up, float over, float px) { return cratersOf2(q, up, over, px, px, ${CRATER_CELLS.length}, false).x; }
// How strewn with the blocks its fresh craters threw the ground is there, 0 to 1 (relief.ts craterBlocksAt: the same), on its old crust's age.
float craterBlocks(vec3 q, vec3 up) {
  if (craterRule_.x <= 0.0 || craterAges_.x <= 0.0) return 0.0;
  float age = craterAges_.x;
  float most = 0.0;
  for (int l = 0; l < ${CRATER_CELLS.length} + u_zero; l++) {
    int i = ${CRATERS} + l;
    float cellKm = SIZE_ALL_[i] / 1000.0;
    vec2 hold = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) continue;
    mat3 m = R_ALL_[i];
    vec3 p = u_in[i] + m * q;
    vec3 u = normalize(m * up);
    vec3 cell = floor(p);
    ivec3 c = u_cell[i] + ivec3(cell);
    vec3 f = p - cell;
    for (int k = 0; k < 27 + u_zero; k++) {
      ivec3 o = ivec3(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      ivec3 at = c + o;
      float young_ = one3(at, ${CRATER_SALTS.young} + craterSalt_);
      if (young_ >= ${FRESH.youngMost.toFixed(2)} || one3(at, ${CRATER_SALTS.exists} + craterSalt_) >= hold.x) continue;
      vec3 off = f - vec3(o) - vec3(one3(at, ${CRATER_SALTS.mid} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 1} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 2} + craterSalt_));
      float v = dot(off, u);
      if (abs(v) >= 0.5) continue;
      float across = length(off - v * u);
      if (across >= 1.0) continue;
      float wide_ = widthOf_(cellKm, hold.y, one3(at, ${CRATER_SALTS.width} + craterSalt_));
      float share = min(${FRESH.youngMost.toFixed(2)}, seenYoung_(wide_, age));
      if (young_ >= share) continue;
      float s = across / (wide_ / cellKm / 2.0);
      most = max(most, (1.0 - young_ / share) * (1.0 - smoothstep(0.8, 2.2, s)));
    }
  }
  return most;
}
// How fresh its ground is there, 0 to 1 (relief.ts FRESH: docs/CRATER_PLAN.md phase 4; rules 2.9, 2.11): of the young craters of its widest lattices, at
// most so many of those its draws make young (under the equilibrium every small one is young: all of them bright, the planets' session found on its rocks),
// each its bowl and its ejecta bright to some two of its radii, a few thin rays out along seeded ways, the younger the more; none past a cell from its
// middle (none cut where the cells meet); none smaller than a pixel.
float craterFresh(vec3 q, vec3 up, float over, float px) {
  if (craterRule_.x <= 0.0) return 0.0;
  float age = groundAge_(over);
  if (age <= 0.0) return 0.0;
  float bright = 0.0;
  for (int l = 0; l < ${FRESH.levels} + u_zero; l++) {
    int i = ${CRATERS} + l;
    float cellKm = SIZE_ALL_[i] / 1000.0;
    if (px >= 1000.0 * 0.8 * cellKm) break;
    vec2 hold = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) continue;
    mat3 m = R_ALL_[i];
    vec3 p = u_in[i] + m * q;
    vec3 u = normalize(m * up);
    vec3 cell = floor(p);
    ivec3 c = u_cell[i] + ivec3(cell);
    vec3 f = p - cell;
    for (int k = 0; k < 27 + u_zero; k++) {
      ivec3 o = ivec3(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      ivec3 at = c + o;
      // (Its youth first, the draw most cells fail: none young past so many.)
      float young_ = one3(at, ${CRATER_SALTS.young} + craterSalt_);
      if (young_ >= ${FRESH.youngMost.toFixed(2)} || one3(at, ${CRATER_SALTS.exists} + craterSalt_) >= hold.x) continue;
      vec3 off = f - vec3(o) - vec3(one3(at, ${CRATER_SALTS.mid} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 1} + craterSalt_), one3(at, ${CRATER_SALTS.mid + 2} + craterSalt_));
      float v = dot(off, u);
      if (abs(v) >= 0.5) continue;
      vec3 flat_ = off - v * u;
      float d = length(flat_);
      if (d >= 1.0) continue;
      float wide_ = widthOf_(cellKm, hold.y, one3(at, ${CRATER_SALTS.width} + craterSalt_));
      float share = min(${FRESH.youngMost.toFixed(2)}, seenYoung_(wide_, age));
      if (young_ >= share) continue;
      // (How young among the young: 1 just made, 0 as old as RAYS_LAST.)
      float youth = 1.0 - young_ / share;
      float r = wide_ / cellKm / 2.0;
      float s = d / r;
      bright = max(bright, youth * (1.0 - smoothstep(0.8, 2.2, s)));
      // (Its rays, in the ground's plane round it.)
      vec3 t1 = normalize(cross(u, vec3(one3(at, ${CRATER_SALTS.rays} + craterSalt_), one3(at, ${CRATER_SALTS.rays + 1} + craterSalt_), one3(at, ${CRATER_SALTS.rays + 2} + craterSalt_)) - 0.5));
      vec3 t2 = cross(u, t1);
      float a = atan(dot(flat_, t2), dot(flat_, t1));
      float far = min(1.0 / r, 9.0);
      float rays_ = 0.0;
      for (int n = 0; n < 7 + u_zero; n++) {
        float hx = one3(at, ${CRATER_SALTS.rays + 3} + 2 * n + craterSalt_);
        float hy = one3(at, ${CRATER_SALTS.rays + 4} + 2 * n + craterSalt_);
        float da = a - 6.2831853 * hx;
        da -= 6.2831853 * floor(da / 6.2831853 + 0.5);
        if (abs(da) > 1.5) continue;
        float side = s * sin(abs(da));
        float reach = min(3.0 + 6.0 * hy, far);
        rays_ = max(rays_, exp(-side * side / (0.06 + 0.03 * s)) * (1.0 - smoothstep(0.3 * reach, reach, s)) * smoothstep(1.0, 1.8, s));
      }
      bright = max(bright, 0.8 * youth * rays_ * (1.0 - smoothstep(0.7, 1.0, d)));
    }
  }
  return bright;
}
// The point under the way d on the sphere, as it is read with no cells set (the sky's flat land: not exact, nor needed there).
vec3 pointOf(vec3 d) { return vec3(R_ * d.x, -2.0 * R_ * pow(sinOf(0.5 * angleOf(length(d.xz), d.y)), 2.0), R_ * d.z) + vec3(${OWN_AT.map(f).join(', ')}); }
`;

// ------------------------------------------------------------------------------------- held to its angle (docs/LAND_UP_CLOSE_PLAN.md phase 2)

const held = (g: number[]) => 1 / (1 + HOLD.damp * g[3]!);
/** Value noise and its slope (globeMap.ts noise3, the same): at the lattice point p, into out (value, d/dp). */
function noiseD(x: number, y: number, z: number, n: number, out: number[]): void {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const [fx, fy, fz] = [x - ix, y - iy, z - iz];
  const [u, v, w] = [fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy), fz * fz * (3 - 2 * fz)];
  const [du, dv, dw] = [6 * fx * (1 - fx), 6 * fy * (1 - fy), 6 * fz * (1 - fz)];
  const a = hash3(ix, iy, iz, n);
  const b = hash3(ix + 1, iy, iz, n);
  const c = hash3(ix, iy + 1, iz, n);
  const d = hash3(ix + 1, iy + 1, iz, n);
  const e = hash3(ix, iy, iz + 1, n);
  const f_ = hash3(ix + 1, iy, iz + 1, n);
  const g = hash3(ix, iy + 1, iz + 1, n);
  const h = hash3(ix + 1, iy + 1, iz + 1, n);
  const [k1, k2, k3, k4, k5, k6, k7] = [b - a, c - a, e - a, a - b - c + d, a - c - e + g, a - b - e + f_, -a + b + c - d + e - f_ - g + h];
  out[0] = a + u * k1 + v * k2 + w * k3 + u * v * k4 + v * w * k5 + w * u * k6 + u * v * w * k7;
  out[1] = du * (k1 + v * k4 + w * k6 + v * w * k7);
  out[2] = dv * (k2 + w * k5 + u * k4 + w * u * k7);
  out[3] = dw * (k3 + u * k6 + v * k5 + u * v * k7);
}
const raw = [0, 0, 0, 0];
/** A lattice's noise at a point, spread as the flat noise is, and its slope per m, faded as a pixel of px m sees it: into out. */
function softD(q: V3, i: number, n: number, px: number, out: number[]): void {
  const p = at(q, i);
  noiseD(p[0], p[1], p[2], n, raw);
  const m = SCALED[i]!;
  const k = lost(px, LATTICES[i]!);
  const s = SPREAD * (1 - k);
  out[0] = 0.5 + s * (raw[0]! - 0.5);
  // (Its slope in the point's frame: the lattice's turn, its rows, taken back.)
  out[1] = s * (m[0]! * raw[1]! + m[3]! * raw[2]! + m[6]! * raw[3]!);
  out[2] = s * (m[1]! * raw[1]! + m[4]! * raw[2]! + m[7]! * raw[3]!);
  out[3] = s * (m[2]! * raw[1]! + m[5]! * raw[2]! + m[8]! * raw[3]!);
}
/** How far its climate rounds its crests where `heldRelief` reads them now, m either side (FORMED). */
let rounding = 0;
/** Its ridges, rounded as seen over px m (`CREASE`), and their slope (the sharp crest's): into out. Warped: q the warped point, its slope taken back. */
function crestD(q: V3, i: number, n: number, px: number, out: number[], warped = false): void {
  const p = at(q, i);
  noiseD(p[0], p[1], p[2], n, raw);
  const m = SCALED[i]!;
  const k = lost(px, LATTICES[i]!);
  const v = 0.5 + SPREAD * (raw[0]! - 0.5);
  const sign = 2 * v - 1 < 0 ? -1 : 1;
  // (Its noise's slope in the frame of the point it is read at, per m.)
  const [gx, gy, gz] = [m[0]! * raw[1]! + m[3]! * raw[2]! + m[6]! * raw[3]!, m[1]! * raw[1]! + m[4]! * raw[2]! + m[7]! * raw[3]!, m[2]! * raw[1]! + m[5]! * raw[2]! + m[8]! * raw[3]!];
  // (Rounded over px, as CREASE has it, along its slope at the point itself: a warped crest's taken back through the warp; its slope the sharp
  // crest's.)
  const [ux, uy, uz] = warped ? unwarp([gx, gy, gz], 0) : [gx, gy, gz];
  // (Or as its climate rounds it, FORMED: whichever is wider.)
  const a = roundedAbs(Math.abs(2 * v - 1), Math.max(rounding, Math.min(CREASE.px * px, CREASE.size * LATTICES[i]!)) * 2 * SPREAD * Math.hypot(ux, uy, uz));
  out[0] = 1 - a + (RIDGED - 1 + a) * k;
  const s = -2 * sign * SPREAD * (1 - k);
  out[1] = s * gx;
  out[2] = s * gy;
  out[3] = s * gz;
}
const N = () => [0, 0, 0, 0];
const [A, B, C, W0, W1, W2] = [N(), N(), N(), N(), N(), N()];
/** Its slope in the point's frame, of what is read at the warped point w: J^T g. */
const unwarp = (g: number[], o: number): [number, number, number] => [
  g[o]! + 2600 * (W0[1]! * g[o]! + W1[1]! * g[o + 1]! + W2[1]! * g[o + 2]!),
  g[o + 1]! + 2600 * (W0[2]! * g[o]! + W1[2]! * g[o + 1]! + W2[2]! * g[o + 2]!),
  g[o + 2]! + 2600 * (W0[3]! * g[o]! + W1[3]! * g[o + 1]! + W2[3]! * g[o + 2]!),
];
const add = (g: number[], k: number, v: readonly number[]) => {
  g[0]! += k * v[0]!;
  g[1]! += k * v[1]!;
  g[2]! += k * v[2]!;
  // (Each part's own slope², summed: what holds the finer ones.)
  g[3]! += k * k * (v[0]! * v[0]! + v[1]! * v[1]! + v[2]! * v[2]!);
};
/**
 * Its hills, uplands and massifs, as mountainous (up) and as cut (cut), seen over px m (its hills over hillsPx), each size held by the slope of
 * those coarser than it (`HOLD`); its slope (rise over run, in the point's frame) into g, its parts' slopes² summed as g[3], the rise of its sizes
 * under a kilometre about their means as g[4] (what a valley's floor smooths: `floored`), its uplands' valleys as g[5]; its crests as its climate
 * rounds them (`form`: FORMED; its feet worn back after, `footed`). GLSL reliefOf: the same.
 */
export function heldRelief(q: V3, up: number, cut: number, px: number, hillsPx: number, g: number[], form: Formed = UNFORMED): number {
  rounding = form.round;
  const t = Math.min(1, Math.max(0, up / 0.6));
  const hk = 0.45 + 0.55 * t * t * (3 - 2 * t);
  g[0] = g[1] = g[2] = g[3] = g[4] = g[5] = 0;
  softD(q, 4, 11, hillsPx, A);
  let h = hk * 400 * (A[0]! - 0.34);
  add(g, hk * 400, [A[1]!, A[2]!, A[3]!]);
  let r = 0;
  let s = 0;
  let w: V3 = q;
  if (up > 0 || cut > 0) {
    softD(q, 7, 18, px, W0);
    softD(q, 7, 19, px, W1);
    softD(q, 7, 20, px, W2);
    w = [q[0] + 2600 * (W0[0]! - 0.5), q[1] + 2600 * (W1[0]! - 0.5), q[2] + 2600 * (W2[0]! - 0.5)];
    if (cut > 0) {
      crestD(w, 8, 23, px, A, true);
      crestD(w, 9, 24, px, B, true);
      h += g[5] = cut * 420 * (0.6 * A[0]! + 0.4 * B[0]! - RIDGED);
      // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
      add(g, cut * 420 * 0.6, unwarp(A, 1));
      add(g, cut * 420 * 0.4, unwarp(B, 1));
    }
    if (up > 0) {
      crestD(w, 10, 14, px, C, true);
      r = C[0]!;
      h += up * 2500 * (0.17 + 0.38 * r * r);
      add(g, up * 2500 * 0.76 * r, unwarp(C, 1));
      crestD(w, 11, 15, px, A, true);
      s = A[0]!;
      const k = held(g);
      const sK = RIDGED + k * (s - RIDGED);
      h += up * 2500 * 0.25 * (0.3 + 0.7 * r) * sK;
      add(g, up * 2500 * 0.25 * 0.7 * sK, unwarp(C, 1));
      add(g, up * 2500 * 0.25 * (0.3 + 0.7 * r) * k, unwarp(A, 1));
    }
  }
  // (The finer sizes from the largest down, each held by those larger than it only: the 860 m crests, the 620 m hills, the 340 m crests, the
  // 210 m hills.)
  let k = 1;
  if (up > 0) {
    crestD(w, 12, 16, px, B, true);
    k = held(g);
    const tK = RIDGED + k * (B[0]! - RIDGED);
    h += up * 2500 * 0.14 * (0.2 + 0.8 * s) * tK;
    g[4]! += up * 2500 * 0.14 * (0.2 + 0.8 * s) * k * (B[0]! - RIDGED);
    add(g, up * 2500 * 0.14 * 0.8 * tK, unwarp(A, 1));
    add(g, up * 2500 * 0.14 * (0.2 + 0.8 * s) * k, unwarp(B, 1));
  }
  softD(q, 5, 12, hillsPx, B);
  k = held(g);
  h += hk * 120 * k * (B[0]! - 0.5);
  g[4]! += hk * 120 * k * (B[0]! - 0.5);
  add(g, hk * 120 * k, [B[1]!, B[2]!, B[3]!]);
  if (up > 0) {
    crestD(q, 13, 17, px, B);
    k = held(g);
    h += up * 2500 * 0.06 * (RIDGED + k * (B[0]! - RIDGED));
    g[4]! += up * 2500 * 0.06 * k * (B[0]! - RIDGED);
    add(g, up * 2500 * 0.06 * k, [B[1]!, B[2]!, B[3]!]);
  }
  softD(q, 6, 13, hillsPx, B);
  k = held(g);
  h += hk * 34 * k * (B[0]! - 0.5);
  g[4]! += hk * 34 * k * (B[0]! - 0.5);
  add(g, hk * 34 * k, [B[1]!, B[2]!, B[3]!]);
  return h;
}
/** Its finest bumps, held by the slope g of the relief under them (`heldRelief`'s), seen over px m. GLSL fineOf: the same. */
export function heldFine(q: V3, px: number, g: number[]): number {
  const k = held(g);
  softD(q, 0, 1, px, A);
  let sum = 26 * (A[0]! - 0.5);
  softD(q, 1, 2, px, A);
  sum += 9 * (A[0]! - 0.5);
  softD(q, 2, 3, px, A);
  sum += 1.3 * (A[0]! - 0.5);
  softD(q, 3, 4, px, A);
  sum += 0.12 * (A[0]! - 0.5);
  return 26 * (0.5 - 0.42) + k * sum;
}

// ------------------------------------------------------------------------------------- where it lies (docs/LAND_UP_CLOSE_PLAN.md phase 2)

/**
 * Where a place lies among its map's own land round it (its finer levels' valleys: valleys.ts), read `RING` m off it six ways (the planet's axes
 * laid on its ground there, each as long as it lies across it: never a way that turns at once): how far under their mean it is (a valley's floor
 * from `FLOOR` m, wholly from its second), over it (a ridge), and how deep a hollow closed all round it is, m. Its relief's sizes under a kilometre
 * kept to their means on a valley's floor, `KEEP` of their rise about them left there. (Not its larger ones: so much of a massif's rise times how much
 * of a floor it is, the card's 32 bits put metres between its land and the processor's; they go into the map's finer levels before their valleys are
 * cut, with the finer streams: docs/LAND_UP_CLOSE_PLAN.md phase 7.)
 */
export const SHAPE = { ring: 900, floor: [30, 230] as const, keep: 0.15 };
/** The axis (0: x, 2: z) the six ways round d are counted from, laid on the ground there: x, or z where x is too near straight up. */
export const ringAxis = (d: V3) => (Math.abs(d[0]) < 0.7 ? 0 : 2);
/** The six ways round d (a unit way, the gate's frame) on a planet of that radius (m). */
export function ringOf(d: V3, radius: number): V3[] {
  const k = SHAPE.ring / radius;
  const v: V3 = ringAxis(d) === 0 ? [1, 0, 0] : [0, 0, 1];
  const along = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
  const e = [v[0] - along * d[0], v[1] - along * d[1], v[2] - along * d[2]];
  const n_ = Math.hypot(e[0]!, e[1]!, e[2]!);
  const a: V3 = [e[0]! / n_, e[1]! / n_, e[2]! / n_];
  const b: V3 = [d[1] * a[2] - d[2] * a[1], d[2] * a[0] - d[0] * a[2], d[0] * a[1] - d[1] * a[0]];
  return HEX.map(([c, s_]) => {
    const w: V3 = [d[0] + k * (c * a[0] + s_ * b[0]), d[1] + k * (c * a[1] + s_ * b[1]), d[2] + k * (c * a[2] + s_ * b[2])];
    const n = Math.hypot(w[0], w[1], w[2]);
    return [w[0] / n, w[1] / n, w[2] / n];
  });
}
/** The ring's six ways round a place, a 60° step apart (cos, sin). GLSL ringStep: the same. */
const HEX = [0, 1, 2, 3, 4, 5].map((i) => [Math.cos((i * Math.PI) / 3), Math.sin((i * Math.PI) / 3)] as const);
const smooth_ = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/** From its map's height there (h) and round it (the six of `ringOf`): how much a valley's floor it is, a ridge, 0 to 1; a closed hollow's depth, m. */
export function shapeFrom(h: number, round: readonly number[]): [floor: number, ridge: number, hollow: number] {
  let [sum, low] = [0, Infinity];
  for (const v of round) [sum, low] = [sum + v, Math.min(low, v)];
  const under = sum / round.length - h;
  return [smooth_(SHAPE.floor[0], SHAPE.floor[1], under), smooth_(SHAPE.floor[0], SHAPE.floor[1], -under), Math.max(0, low - h)];
}
/** Its relief (h, its sizes under a kilometre rising `fine` about their means: heldRelief's g[4]) as a valley's floor (0 to 1) has it. GLSL floored: the same. */
export const floored = (h: number, floor: number, fine: number) => h - (1 - SHAPE.keep) * floor * fine;
/** GLSL: the same (needs R_). */
export const SHAPE_GLSL = `
// Where a place lies among its map's own land round it (relief.ts shapeFrom), by how far under the mean of the six heights round it its own is, and how far
// under the lowest of them (m): a valley's floor, a ridge (0 to 1), a closed hollow's depth (m).
vec3 shapeFrom(float under, float hollow) {
  return vec3(smoothstep(${SHAPE.floor[0].toFixed(1)}, ${SHAPE.floor[1].toFixed(1)}, under), smoothstep(${SHAPE.floor[0].toFixed(1)}, ${SHAPE.floor[1].toFixed(1)}, -under), max(0.0, hollow));
}
// From a place's point on the sphere to the six round it (relief.ts ringOf: a true hexagon, from a basis that never folds), the way d there, m.
const vec2 HEX_[6] = vec2[6](${HEX.map(([c, s]) => `vec2(${c.toFixed(8)}, ${s.toFixed(8)})`).join(', ')});
mat3 ringFrame(vec3 d) {
  vec3 v = abs(d.x) < 0.7 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 0.0, 1.0);
  vec3 a = normalize(v - dot(v, d) * d);
  return mat3(a, cross(d, a), d);
}
// (As far down as the sphere falls away over that far.)
vec3 ringStep(mat3 frame, int k) { return ${SHAPE.ring.toFixed(1)} * (HEX_[k].x * frame[0] + HEX_[k].y * frame[1]) - ${(SHAPE.ring ** 2 / 2).toFixed(1)} / R_ * frame[2]; }
float reliefMean(float up) { return (0.45 + 0.55 * smoothstep(0.0, 0.6, up)) * ${RELIEF_MEAN.hills.toFixed(1)} + max(0.0, up) * ${RELIEF_MEAN.massif.toFixed(1)}; }
float floored(float h, float floor_) { return h - ${(1 - SHAPE.keep).toFixed(3)} * floor_ * fineRise_; }
`;
