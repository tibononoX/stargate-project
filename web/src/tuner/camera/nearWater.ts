// Lakes, rivers and salt flats near whoever is there (docs/biomes-plan/12, the biomes plan's phase 4): from a map's tile's numbers at a place (globeMap.ts WET and
// NEAR), what its water makes of the land there. One rule for the land's height maker on the card (terrainGlsl.ts landAt: NEAR_WATER_GLSL) and the land
// walked on (land.ts landOf): how high its land stands over its own water, its sea or its lake; how far its own relief is let be beside a lake, a river, on a
// salt flat; a river's bed cut into it, its water in it; how deep its water is. What is drawn of it: nearWaterPaint.ts. Pure.

/**
 * A tile's water at a place (lod.ts `waterWhole`): globeMap.ts WET's four, read between its cells, how far its land's relief is let be (`CALM`), then each river near it (`RIVERS_AT`, six numbers each): how
 * far off its middle (m, signed), half its width, its bed, how much of a river it is there (0: none), its threads, and where it runs into another, which of these that is (1 on, 0: none; under 0: by its right).
 */
export type WaterHere = Float32Array;
export const SURFACE = 0;
export const SALT = 2;
export const GRAVEL = 3;
export const CALM = 4;
const [OFF, WIDE, BED, FULL, THREADS, MATE] = [0, 1, 2, 3, 4, 5];
/** How many rivers a place may have by it: of those its nine cells keep, each once (no more than `RIVERS_MET` looked among), the nearest. */
export const RIVERS_NEAR = 4;
export const RIVERS_MET = 8;
export const RIVER_NUMBERS = 6;
/** Where in it each begins. */
export const RIVERS_AT: readonly number[] = Array.from({ length: RIVERS_NEAR }, (_, k) => CALM + 1 + k * RIVER_NUMBERS);
export const WATER_NUMBERS = CALM + 1 + RIVERS_NEAR * RIVER_NUMBERS;
/** A river's half width there, as much of it as it is yet, 0 where none is; its threads (riverBends.ts). */
export const wideOf = (w: WaterHere, r: number) => w[r + WIDE]! * w[r + FULL]!;
export const threadsOf = (w: WaterHere, r: number) => w[r + THREADS]!;
/** None anywhere: dry land, its relief its own. */
export const NO_WATER_HERE: WaterHere = Float32Array.from({ length: WATER_NUMBERS }, (_, k) => (k === SURFACE ? -30_000 : k === CALM ? 1 : 0));

/**
 * A river near one, by half its width W (m): its water lies so far under its plain (`bank`: at least, more by W, at most) and is so deep in its middle
 * (`deep`, the same); its banks `steep` (rise over run). Where it braids, its bed so many times its width, bare gravel, its own thread so much narrower and
 * swinging so far off its middle (`swing`), another (`side`: so wide, so far off it at most, so deep) parting from it round a long bar and joining it again; a bar rises by `rise` a metre off
 * its water, at most `high` m (all of its half width; where each runs: riverBends.ts threadsAt). Where it runs in several channels, two more so far off at most, each so much narrower. Its plain is at its bed's height beside it, and from there goes
 * to its map's land over `plain` m or so many of its widths, or of what that stands over it (no valley's side a wall; never past the fourth, as far as it is told of); its hills rise again over `hills` m and so many of its widths, its finest bumps over `bumps`: a
 * brook runs in a valley as wide as a river's, never in a slot through a hill (and no further than it is told of: valleys.ts RIVERS_FELT); from its water the ground is told to rise by `falls` a metre off. A piece of the land too coarse to hold it has none of its bed: none
 * where W is under the first of `seen` of its spacings, all from the second. What is drawn of it there is each pixel's own, by how far off its middle it lies (riverPixels.ts): the same from any distance.
 */
export const RIVER = {
  bank: [0.5, 0.008, 2.5],
  deep: [0.5, 0.035, 12],
  steep: 0.35,
  braided: { wide: 1.5, thread: 0.58, swing: 0.45, side: { wide: 0.3, off: 1.7, deep: 1 }, rise: 0.06, high: 0.7 },
  branches: { off: 1.3, thread: 0.6 },
  plain: [450, 2, 1.3, 1900],
  hills: [800, 2],
  bumps: [120, 1],
  falls: 0.04,
  seen: [1.1, 2.8],
  meets: 220,
} as const;
/** A salt flat is flat: its land's relief gone from the first share of salt to the second: up its hollow's sides (globeMap.ts SALT_SIDES), its rim (`RIM`) as level as it. */
export const SALT_FLAT = [0, 0.1] as const;
/**
 * A salt flat's wet season (docs/biomes-plan/04): after its rains a hand's depth of still water lies on its crust. How wet it is now, 0 to 1: by when in the year
 * its rain falls (`term`: what its rain's season adds to its dry edge, climate.ts edgeOf: 0 its winter, `even` all year, twice that its summer) and how far into
 * its summer it is now (`turn`: 1 its middle, -1 its winter's); wet where that is over `from`, wholly from the second (its edge ragged by the land's look).
 */
export const FILM = { even: 0.14, from: [0.6, 0.8], ragged: 0.3 } as const;
export const filmNow = (term: number, turn: number) => 0.5 + 0.5 * turn * clamp((term - FILM.even) / FILM.even, -1, 1);
/** Over its water so far (m) its land is no longer by it: how deep (under 0: how high over it) is told down to this. */
export const CLEAR = -60;

/** Nothing grows nor lies where its water stands no lower than so much under its ground (m), nor where so much of it is salt or gravel (shares): its trees, its things, its grass. */
export const BARRED = { depth: -0.4, salt: 0.3, gravel: 0.45 } as const;
/** From so much salt (a share) up to where none grows (`BARRED`), its rim: glasswort alone, in a ring (docs/flora/16). */
export const RIM = 0.14;
export const rimmed = (w: { salt: number }) => w.salt > RIM;
export const barredBy = (w: { depth: number; salt: number; gravel: number }) => w.depth > BARRED.depth || w.salt > BARRED.salt || w.gravel > BARRED.gravel;

/**
 * Between a tile's cells each river is read by its number (lod.ts waterWhole, terrainGlsl.ts waterThere; docs/DETAIL_PLAN.md phase 1): its own numbers over the nine cells round the place (a quadratic
 * B-spline), over as many of the nine as know of it; and as much of a river as that is, all of it from `KNOWN`. So none is ever gone all at once from one cell to the next, with the valley it held:
 * before, each cell's two nearest were matched by how far off they were, and where three met the land tore, in walls to 750 m high.
 */
export const KNOWN = 0.5;
/** How much farther a river hardly known of counts as, m, as the nearest are chosen: it is the one to leave out. */
export const UNKNOWN_OFF = 3000;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));

/**
 * How high its land stands over its own water (m): its map's height `high` over its sea; by a lake, over that (its surface `s`, as far as its land is held
 * down to it, `calm`); in a dry hollow lower than the sea, as land so far over it. What its relief goes by near its shores (relief.ts shored).
 */
export function overWater(high: number, s: number, calm: number): number {
  const own = Math.min(high - s, Math.abs(high));
  return s > -1000 && calm < 1 ? (high - s) * (1 - calm) + own * calm : own;
}

/** What a place's water makes of its land, written by `waterOn`: its map's height there with its rivers' plains; how much of its relief is let be over its lowest, its hills' (`hilly`), and its finest bumps'; how much of its rolling land and of its hills, 0 at a lake (`mid`). */
export type Banks = { base: number; hills: number; bumps: number; mid: number };
export const BANKS: Banks = { base: 0, hills: 1, bumps: 1, mid: 1 };
/**
 * Its relief as its water lets it be, and what it rises about: down to about its lowest by a river and on a salt flat (relief.ts lowOf, `low`), down to nothing
 * by a lake district's lake, which lies at one level.
 */
export const hilly = (relief: number, about: number, low: number, b: Banks): [relief: number, about: number] => {
  const own = (low + (relief - low) * b.hills) * b.mid;
  return [own, own - (relief - about) * b.hills * b.mid];
};
/** Its map's height `high` there: before its relief. */
export function banksAt(w: WaterHere, high: number, out: Banks = BANKS): Banks {
  let base = high;
  let [hills, bumps] = [1, 1];
  for (const r of RIVERS_AT) {
    // (As much of it as it is yet, from its source down: its width, its plain, its valley. The lowest of their plains, whichever is read first.)
    const full = w[r + FULL]!;
    const W = w[r + WIDE]! * full;
    if (W <= 0) continue;
    const off = Math.abs(w[r]!) - bedOf(W, w[r + THREADS]!);
    const bank = bankOf(W) / RIVER.steep;
    base = Math.min(base, high + full * (1 - smooth(0, Math.max(RIVER.plain[0], RIVER.plain[1] * W, Math.min(RIVER.plain[3], RIVER.plain[2] * (high - w[r + BED]!))), off - bank)) * Math.min(0, w[r + BED]! - high));
    hills = Math.min(hills, 1 - full * (1 - smooth(0, RIVER.hills[0] + RIVER.hills[1] * W, off - bank)));
    bumps = Math.min(bumps, 1 - full * (1 - smooth(0, RIVER.bumps[0] + RIVER.bumps[1] * W, off - bank)));
  }
  const calm = w[CALM]!;
  const own = 1 - smooth(SALT_FLAT[0], SALT_FLAT[1], w[SALT]!);
  out.base = base;
  out.mid = calm;
  out.hills = own * hills;
  out.bumps = calm * own * bumps;
  return out;
}
/**
 * How much of a river's water is there beside the one it runs into (`MATE`): all of it on the side it comes by, up to the middle of the first of that one's threads it meets (`lies`: where they lie; none
 * given: to its middle), none on its far side: they meet and go on as one, they never cross (the owner, 2026-12-16). GLSL keepOf: the same.
 */
function keepOf(w: WaterHere, r: number, lies: readonly [number, number] | null = null): number {
  const mate = w[r + MATE]!;
  if (!mate) return 1;
  const m = RIVERS_AT[Math.abs(mate) - 1]!;
  return 1 - w[m + FULL]! * (1 - keepBy(Math.sign(mate), w[m]!, wideOf(w, m), w[m + THREADS]!, lies));
}
/** The same, by that one: on which side of it (`side`), how far off it, its half width, its threads; `foot`: how wide what looks is, m. */
export function keepBy(side: number, off: number, W: number, threads: number, lies: readonly [number, number] | null, foot = 0): number {
  if (W <= 0) return 1;
  const [braids, branches] = [Math.max(0, threads), Math.max(0, -threads)];
  let first = 0;
  if (lies) {
    const main = RIVER.braided.swing * braids * lies[0];
    first = branches > 0 ? Math.max(0, ...lies.map((l) => side * RIVER.branches.off * branches * l)) : Math.max(side * main, side * (main + (braids > 0 ? RIVER.braided.side.off * lies[1] : 0)));
  }
  return 1 - smooth(0, W * (1 - (lies ? RIVER.braided.thread * braids + RIVER.branches.thread * branches : 0)) + foot, first * W - side * off);
}
/** How far its water lies under its plain, m (`bank`): by the one it runs into, down to that one's over the last `meets` m, so that their waters are one. */
function bankBy(w: WaterHere, r: number, W: number): number {
  const mate = w[r + MATE]!;
  const own = bankOf(W);
  if (!mate) return own;
  const m = RIVERS_AT[Math.abs(mate) - 1]!;
  return own + (bankMet(own, w[m]!, wideOf(w, m), w[m + THREADS]!) - own) * w[m + FULL]!;
}
/** The same, by that one: how far off it, its half width, its threads. */
export const bankMet = (own: number, off: number, W: number, threads: number) => (W <= 0 ? own : own + (bankOf(W) - own) * (1 - smooth(0, RIVER.meets, Math.abs(off) - bedOf(W, threads))));
/** How deep a braided river's bed lies there under its water, m (under 0: how high its bar stands over it): `off` its own thread's edge, `a` off its other's middle, half as wide as `wide`. */
const barOf = (off: number, a: number, wide: number) => {
  const { side, rise, high } = RIVER.braided;
  return a < wide ? side.deep * (1 - (a / wide) ** 2) : Math.max(-high, -rise * Math.max(0, Math.min(off, a - wide)));
};
/** How much of a place is a braided river's bare gravel, 0 to 1: all its bed (its share of its map's cell says no more than that there is some near). */
export function bedGravel(w: WaterHere): number {
  let most = 0;
  for (const r of RIVERS_AT) {
    const [W, braids] = [wideOf(w, r), w[r + THREADS]!];
    if (W > 0 && braids > 0) most = Math.max(most, keepOf(w, r) * smooth(0.3, 0.6, braids) * (1 - smooth(-0.1 * W, bankOf(W) / RIVER.steep, Math.abs(w[r]!) - bedOf(W, braids))));
  }
  return most;
}
/** (Its least only from a brook's width on: where it begins, or is hardly known of, it is nought, and no slot opens all at once.) */
const of3 = (k: readonly [number, number, number], W: number) => Math.min(k[2], k[0] * Math.min(1, W / BROOK) + k[1] * W);
export const BROOK = 1.5;
export const bankOf = (W: number) => of3(RIVER.bank, W);
/** How deep it is in its middle, a thread so wide on either side. */
export const deepOf = (own: number) => of3(RIVER.deep, own);
/** Half the width of all of its bed: its water's, its bars' and its islands' between. */
export const bedOf = (W: number, threads: number) => W * (1 + RIVER.braided.wide * Math.max(0, threads) + RIVER.branches.off * Math.max(0, -threads));

/** How far under its plain a river's bed lies, m, `off` its middle (signed), half as wide as W, where its threads lie so, its water so far under that plain (`bank`). GLSL riverBed: the same. */
export function riverBed(off: number, W: number, threads: number, lies: readonly [number, number], bank: number): number {
  const [braids, branches] = [Math.max(0, threads), Math.max(0, -threads)];
  const s = Math.abs(off);
  const own = ownOf(W, threads);
  const at = (o: number) => Math.abs(off - o * W);
  const a = branches > 0 ? Math.min(s, at(RIVER.branches.off * branches * lies[0]), at(RIVER.branches.off * branches * lies[1])) : at(RIVER.braided.swing * braids * lies[0]);
  const wide = bank / RIVER.steep;
  // Its bed: its water's, deepest in its middle; its banks.
  const z = a < own ? bank + deepOf(own) * (1 - (a / own) ** 2) : Math.max(0, bank * (1 - (a - own) / wide));
  // (Its bars, bare gravel with threads of water between them.)
  if (braids <= 0) return z;
  return Math.max(z, (bank + barOf(a - own, at(RIVER.braided.swing * braids * lies[0] + RIVER.braided.side.off * lies[1]), RIVER.braided.side.wide * W) * braids) * clamp(1 - (s - bedOf(W, braids)) / wide, 0, 1) * Math.min(1, 2 * braids));
}
/** Half the width of its own water, one of its threads where it runs in several. */
export const ownOf = (W: number, threads: number) => W * (1 - RIVER.braided.thread * Math.max(0, threads) - RIVER.branches.thread * Math.max(0, -threads));

/** Its water at a place (`waterOn`): the ground under it (m, as `high`), its surface (far under where there is none), how deep it is there (m; under 0, how high the ground stands over it). */
export type Wet = { ground: number; surface: number; depth: number };
export const WETNESS: Wet = { ground: 0, surface: -30_000, depth: CLEAR };
/**
 * Its ground once its rivers' beds are cut into it, `h` so high before (its map's and its relief's, m over the sea), where the threads of a river in several lie `lies` (riverBends.ts threadsAt), as a
 * piece `px` m apart holds it; and its water there.
 */
export function waterOn(w: WaterHere, h: number, lies: readonly [number, number], px: number, out: Wet = WETNESS): Wet {
  let cut = 0;
  let deep = CLEAR;
  let surface = -30_000;
  for (const r of RIVERS_AT) {
    const W = wideOf(w, r);
    if (W <= 0) continue;
    const threads = w[r + THREADS]!;
    const held = smooth(RIVER.seen[0], RIVER.seen[1], W / Math.max(px, 1e-3));
    const s = Math.abs(w[r]!);
    const bank = bankBy(w, r, W);
    const wide = bank / RIVER.steep;
    let z = riverBed(w[r]!, W, threads, lies, bank);
    // (Past the one it runs into, neither its bed nor any word of its water: no reeds along a river that is not there.)
    const keep = keepOf(w, r, lies);
    z *= keep;
    const told = toldBy(held);
    const d = z - bank - 2 * (1 - told) * (bank + deepOf(ownOf(W, threads)) + 0.5) - RIVER.falls * Math.max(0, s - bedOf(W, threads) - wide) + CLEAR * (1 - keep);
    z *= held;
    if (z > cut) cut = z;
    if (d > deep) [deep, surface] = [d, h - bank];
  }
  const ground = h - cut;
  const still = w[SURFACE]! - ground;
  if (still >= deep) [deep, surface] = [still, w[SURFACE]!];
  out.ground = ground;
  out.depth = Math.max(CLEAR, deep);
  out.surface = out.depth > 0 ? surface : -30_000;
  // (Its sea's is its own, as ever: drawn and met by its level.)
  return out;
}
/** A river's water is told from a lake's by its share (riverPixels.ts) being no less than this (terrain.ts WATER_KEPT: three of its steps). */
export const RIVER_TOLD = 3 / 127;
/** Whether a river's bed comes within so far of a place, m: no grass in a square it runs through (land.ts coversAt). */
export const riverWithin = (w: WaterHere, reach: number): boolean =>
  RIVERS_AT.some((r) => wideOf(w, r) > 0 && keepOf(w, r) > 0.1 && Math.abs(w[r]!) < bedOf(wideOf(w, r), w[r + THREADS]!) + reach);
/** Whether a place is clear of its rivers' valleys (their plains, the hills that rise from them): its land its map's and its relief's alone, as a gate needs it (place.ts). `s`, `wide`, `full`: a river's off, its half width, how much of one it is yet. */
export const clearOfRiver = (s: number, wide: number, full: number, threads: number): boolean => {
  const W = wide * full;
  return W <= 0 || Math.abs(s) - bedOf(W, threads) - bankOf(W) / RIVER.steep >= RIVER.hills[0] + RIVER.hills[1] * W;
};
/** How far a river's water is told by its depth, its bed so far held by its piece. */
const toldBy = (held: number) => clamp(2 * held - 1, 0, 1);

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const of3Glsl = (k: readonly [number, number, number]) => `min(${f(k[2])}, ${f(k[0])} * min(1.0, W / ${f(BROOK)}) + ${f(k[1])} * W)`;
/** GLSL: a river's bed by itself (riverBed), its threads', its banks', where it ends in another (keepBy, bankMet): the land's maker's and each pixel's (riverPixels.ts). */
export const RIVER_BED_GLSL = `
float bankOf(float W) { return ${of3Glsl(RIVER.bank)}; }
float deepOf(float W) { return ${of3Glsl(RIVER.deep)}; }
float bedOf(float W, float threads) { return W * (1.0 + ${f(RIVER.braided.wide)} * max(0.0, threads) + ${f(RIVER.branches.off)} * max(0.0, -threads)); }
float ownOf(float W, float threads) { return W * (1.0 - ${f(RIVER.braided.thread)} * max(0.0, threads) - ${f(RIVER.branches.thread)} * max(0.0, -threads)); }
float barOf(float off, float a, float wide) {
  return a < wide ? ${f(RIVER.braided.side.deep)} * (1.0 - (a / wide) * (a / wide)) : max(${f(-RIVER.braided.high)}, ${f(-RIVER.braided.rise)} * max(0.0, min(off, a - wide)));
}
float riverBed(float off, float W, float threads, vec2 lies, float bank) {
  float braids = max(0.0, threads);
  float branches = max(0.0, -threads);
  float s = abs(off);
  float own = ownOf(W, threads);
  float a = branches > 0.0 ? min(s, min(abs(off - ${f(RIVER.branches.off)} * branches * lies.x * W), abs(off - ${f(RIVER.branches.off)} * branches * lies.y * W))) : abs(off - ${f(RIVER.braided.swing)} * braids * lies.x * W);
  float wide = bank / ${f(RIVER.steep)};
  float z = a < own ? bank + deepOf(own) * (1.0 - (a / own) * (a / own)) : max(0.0, bank * (1.0 - (a - own) / wide));
  if (braids > 0.0) z = max(z, (bank + barOf(a - own, abs(off - (${f(RIVER.braided.swing)} * braids * lies.x + ${f(RIVER.braided.side.off)} * lies.y) * W), ${f(RIVER.braided.side.wide)} * W) * braids) * clamp(1.0 - (s - bedOf(W, braids)) / wide, 0.0, 1.0) * min(1.0, 2.0 * braids));
  return z;
}
// How much of a river's water is there beside the one it runs into, that so far off, lies where its threads lie (known false: to its middle), foot how wide what looks is.
float keepBy(float side, float off, float W, float threads, vec2 lies, bool known, float foot) {
  if (W <= 0.0) return 1.0;
  float braids = known ? max(0.0, threads) : 0.0;
  float branches = known ? max(0.0, -threads) : 0.0;
  float main_ = ${f(RIVER.braided.swing)} * braids * lies.x;
  vec2 two = side * ${f(RIVER.branches.off)} * branches * lies;
  float first = branches > 0.0 ? max(0.0, max(two.x, two.y)) : max(side * main_, side * (main_ + (braids > 0.0 ? ${f(RIVER.braided.side.off)} * lies.y : 0.0)));
  return 1.0 - smoothstep(0.0, W * (1.0 - ${f(RIVER.braided.thread)} * braids - ${f(RIVER.branches.thread)} * branches) + foot, first * W - side * off);
}
float bankMet(float own, float off, float W, float threads) {
  return W <= 0.0 ? own : mix(own, bankOf(W), 1.0 - smoothstep(0.0, ${f(RIVER.meets)}, abs(off) - bedOf(W, threads)));
}`;
/**
 * GLSL: the same, from a tile's numbers there (`a`: WET's; `calm`; its rivers' off, half width as much of it as it is yet, bed and how much of a river, and their threads; which each is, `whose`), its heights all
 * less `from_` (m: terrainGlsl.ts u_high, so that 32 bits keep them).
 */
export const NEAR_WATER_GLSL = `
struct Water_ { vec4 a; float calm; vec4 r[${RIVERS_NEAR}]; float threads[${RIVERS_NEAR}]; float mate[${RIVERS_NEAR}]; vec4 whose; };
float overWater(float high, float s, float calm) {
  float own = min(high - s, abs(high));
  return s > -1000.0 && calm < 1.0 ? mix(high - s, own, calm) : own;
}
${RIVER_BED_GLSL}
// Its map's height there (less from_) with its rivers' plains; how much of its relief is let be: its rolling land's, its hills', its finest bumps'.
vec4 banksAt(Water_ w, float base, float from_) {
  vec2 rises = vec2(1.0);
  float high = base;
  for (int i = 0; i < ${RIVERS_NEAR} + u_zero; i++) {
    vec4 r = w.r[i];
    float W = r.y;
    if (W <= 0.0) continue;
    float bank = bankOf(W) / ${f(RIVER.steep)};
    float off = abs(r.x) - bedOf(W, w.threads[i]) - bank;
    base = min(base, high + r.w * (1.0 - smoothstep(0.0, max(max(${f(RIVER.plain[0])}, ${f(RIVER.plain[1])} * W), min(${f(RIVER.plain[3])}, ${f(RIVER.plain[2])} * (high + from_ - r.z))), off)) * min(0.0, r.z - from_ - high));
    rises = min(rises, 1.0 - r.w * (1.0 - smoothstep(vec2(0.0), vec2(${f(RIVER.hills[0])}, ${f(RIVER.bumps[0])}) + vec2(${f(RIVER.hills[1])}, ${f(RIVER.bumps[1])}) * W, vec2(off))));
  }
  float own = 1.0 - smoothstep(${f(SALT_FLAT[0])}, ${f(SALT_FLAT[1])}, w.a.z);
  return vec4(base, w.calm, own * rises.x, w.calm * own * rises.y);
}
// Its relief as its water lets it be, and what it rises about (banks: banksAt's).
vec2 hilly(float relief, float about, float low, vec4 banks) {
  float own = (low + (relief - low) * banks.z) * banks.y;
  return vec2(own, own - (relief - about) * banks.z * banks.y);
}
// How much of a river's water is there beside the one it runs into (keepOf), lies where that one's threads lie (known false: to its middle).
float keepOf(Water_ w, int i, vec2 lies, bool known) {
  float mate = w.mate[i];
  if (mate == 0.0) return 1.0;
  int m = int(abs(mate)) - 1;
  return 1.0 - w.r[m].w * (1.0 - keepBy(sign(mate), w.r[m].x, w.r[m].y, w.threads[m], lies, known, 0.0));
}
float bankBy(Water_ w, int i, float W) {
  float own = bankOf(W);
  if (w.mate[i] == 0.0) return own;
  int m = int(abs(w.mate[i])) - 1;
  return mix(own, bankMet(own, w.r[m].x, w.r[m].y, w.threads[m]), w.r[m].w);
}
// How much of a place is a braided river's bare gravel (bedGravel).
float bedGravel(Water_ w) {
  float most = 0.0;
  for (int i = 0; i < ${RIVERS_NEAR} + u_zero; i++) {
    float W = w.r[i].y;
    float braids = w.threads[i];
    if (W > 0.0 && braids > 0.0) most = max(most, keepOf(w, i, vec2(0.0), false) * smoothstep(0.3, 0.6, braids) * (1.0 - smoothstep(-0.1 * W, bankOf(W) / ${f(RIVER.steep)}, abs(w.r[i].x) - bedOf(W, braids))));
  }
  return most;
}
// Its ground once its rivers' beds are cut into it; its water's surface (far under where none); how deep it is there (all less from_); 1 where that is a river's.
vec4 waterOn(Water_ w, float h, vec2 lies, float px, float from_) {
  float cut = 0.0;
  float deep = ${f(CLEAR)};
  float surface = -30000.0;
  float river = 0.0;
  for (int i = 0; i < ${RIVERS_NEAR} + u_zero; i++) {
    vec4 r = w.r[i];
    float W = r.y;
    if (W <= 0.0) continue;
    float threads = w.threads[i];
    float held = smoothstep(${f(RIVER.seen[0])}, ${f(RIVER.seen[1])}, W / max(px, 1e-3));
    float s = abs(r.x);
    float bank = bankBy(w, i, W);
    float wide = bank / ${f(RIVER.steep)};
    float z = riverBed(r.x, W, threads, lies, bank);
    float keep = keepOf(w, i, lies, true);
    z *= keep;
    float d = z - bank - 2.0 * (1.0 - clamp(2.0 * held - 1.0, 0.0, 1.0)) * (bank + deepOf(ownOf(W, threads)) + 0.5) - ${f(RIVER.falls)} * max(0.0, s - bedOf(W, threads) - wide) - ${f(-CLEAR)} * (1.0 - keep);
    cut = max(cut, z * held);
    if (d > deep) {
      deep = d;
      surface = h - bank;
      river = 1.0;
    }
  }
  float ground = h - cut;
  float level = w.a.x - from_;
  if (level - ground >= deep) {
    deep = level - ground;
    surface = level;
    river = 0.0;
  }
  deep = max(${f(CLEAR)}, deep);
  return vec4(ground, deep > 0.0 ? surface : -30000.0, deep, river);
}`;
