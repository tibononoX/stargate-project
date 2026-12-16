// Lakes, rivers and salt flats near whoever is there (docs/biomes-plan/12, the biomes plan's phase 4): from a map's tile's numbers at a place (globeMap.ts WET and
// NEAR), what its water makes of the land there. One rule for the land's height maker on the card (terrainGlsl.ts landAt: NEAR_WATER_GLSL) and the land
// walked on (land.ts landOf): how high its land stands over its own water, its sea or its lake; how far its own relief is let be beside a lake, a river, on a
// salt flat; a river's bed cut into it, its water in it; how deep its water is. What is drawn of it: nearWaterPaint.ts. Pure.

/** A tile's water at a place (lod.ts `waterWhole`): globeMap.ts WET's four, then NEAR's eight, read between its cells, then how much of a river each of its two is yet (`YET`). A river whose width is 0: none. */
export type WaterHere = Float32Array;
export const SURFACE = 0;
export const SALT = 2;
export const GRAVEL = 3;
export const CALM = 7;
const THREADS = 11;
export const YET = 12;
/** Where in it its threads are, and its two rivers' half widths (riverBends.ts). */
export const THREADS_AT = THREADS;
export const WIDE_AT = [5, 9] as const;
/** A river's three numbers in it: how far off its middle (m, signed), half its width, its bed. */
const RIVERS = [4, 8] as const;
/** None anywhere: dry land, its relief its own. */
export const NO_WATER_HERE: WaterHere = Float32Array.from([-30_000, 0, 0, 0, 1e6, 0, 0, 1, 1e6, 0, 0, 0, 0, 0]);

/**
 * A river near one, by half its width W (m): its water lies so far under its plain (`bank`: at least, more by W, at most) and is so deep in its middle
 * (`deep`, the same); its banks `steep` (rise over run). Where it braids, its bed so many times its width, bare gravel, its own thread so much narrower and
 * swinging so far off its middle (`swing`), another (`side`: so wide, so far off it at most, so deep) parting from it round a long bar and joining it again; a bar rises by `rise` a metre off
 * its water, at most `high` m (all of its half width; where each runs: riverBends.ts threadsAt). Where it runs in several channels, two more so far off at most, each so much narrower. Its plain is at its bed's height beside it, and from there goes
 * to its map's land over `plain` m or so many of its widths; its hills rise again over `hills` m and so many of its widths, its finest bumps over `bumps`: a
 * brook runs in a valley as wide as a river's, never in a slot through a hill (and no further than it is told of: valleys.ts RIVERS_FELT); from its water the ground is told to rise by `falls` a metre off. A piece of the land too coarse to hold it has none of its bed: none
 * where W is under the first of `seen` of its spacings, all from the second; till then its water is told as so much of the land there (`riverSeen`), not by its
 * depth, or its points in it and out of it made beads of it, seen from high up.
 */
export const RIVER = {
  bank: [0.5, 0.008, 2.5],
  deep: [0.5, 0.035, 12],
  steep: 0.35,
  braided: { wide: 1.5, thread: 0.58, swing: 0.45, side: { wide: 0.3, off: 1.7, deep: 1 }, rise: 0.06, high: 0.7 },
  branches: { off: 1.3, thread: 0.6 },
  plain: [450, 2],
  hills: [800, 2],
  bumps: [120, 1],
  falls: 0.04,
  seen: [1.1, 2.8],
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
 * Between a tile's cells a river is followed from one to the next (lod.ts waterWhole, terrainGlsl.ts waterThere): a cell's same one of its two, unless
 * its other's off is nearer to the middle cell's by `SWAPS` of a cell (a third river by them changes which of the two each is); and the middle's own where that is
 * further than a river's off may change from one cell to the next (so many cells; its meanders' bends with it). Else where another river went out of reach, the blend from its off to this one's went through nought, and dug a channel where none runs.
 */
export const FOLLOWS = 2.7;
export const SWAPS = 0.5;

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
  for (let k = 0; k < 2; k++) {
    // (As much of it as it is yet, from its source down: its width, its plain, its valley.)
    const [r, full] = [RIVERS[k]!, w[YET + k]!];
    const W = w[r + 1]! * full;
    if (W <= 0) continue;
    const off = Math.abs(w[r]!) - bedOf(W, w[THREADS]!);
    const bank = bankOf(W) / RIVER.steep;
    base += full * (1 - smooth(0, Math.max(RIVER.plain[0], RIVER.plain[1] * W), off - bank)) * Math.min(0, w[r + 2]! - base);
    hills = Math.min(hills, 1 - full * (1 - smooth(0, RIVER.hills[0] + RIVER.hills[1] * W, off - bank)));
    bumps = Math.min(bumps, smooth(0, RIVER.bumps[0] + RIVER.bumps[1] * W, off - bank));
  }
  const calm = w[CALM]!;
  const own = 1 - smooth(SALT_FLAT[0], SALT_FLAT[1], w[SALT]!);
  out.base = base;
  out.mid = calm;
  out.hills = own * hills;
  out.bumps = calm * own * bumps;
  return out;
}
/** How deep a braided river's bed lies there under its water, m (under 0: how high its bar stands over it): `off` its own thread's edge, `a` off its other's middle, half as wide as `wide`. */
const barOf = (off: number, a: number, wide: number) => {
  const { side, rise, high } = RIVER.braided;
  return a < wide ? side.deep * (1 - (a / wide) ** 2) : Math.max(-high, -rise * Math.max(0, Math.min(off, a - wide)));
};
/** How much of a place is a braided river's bare gravel, 0 to 1: all its bed (its share of its map's cell says no more than that there is some near). */
export function bedGravel(w: WaterHere): number {
  const braids = Math.max(0, w[THREADS]!);
  let most = 0;
  if (braids > 0)
    for (let k = 0; k < 2; k++) {
      const W = w[RIVERS[k]! + 1]! * w[YET + k]!;
      if (W > 0) most = Math.max(most, smooth(0.3, 0.6, braids) * (1 - smooth(-0.1 * W, bankOf(W) / RIVER.steep, Math.abs(w[RIVERS[k]!]!) - bedOf(W, braids))));
    }
  return most;
}
const of3 = (k: readonly [number, number, number], W: number) => Math.min(k[2], k[0] + k[1] * W);
const bankOf = (W: number) => of3(RIVER.bank, W);
/** Half the width of all of its bed: its water's, its bars' and its islands' between. */
const bedOf = (W: number, threads: number) => W * (1 + RIVER.braided.wide * Math.max(0, threads) + RIVER.branches.off * Math.max(0, -threads));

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
  const threads = w[THREADS]!;
  for (let k = 0; k < 2; k++) {
    const r = RIVERS[k]!;
    const W = w[r + 1]! * w[YET + k]!;
    if (W <= 0) continue;
    const held = smooth(RIVER.seen[0], RIVER.seen[1], W / Math.max(px, 1e-3));
    const [braids, branches] = [Math.max(0, threads), Math.max(0, -threads)];
    const s = Math.abs(w[r]!);
    const own = W * (1 - RIVER.braided.thread * braids - RIVER.branches.thread * branches);
    const at = (off: number) => Math.abs(w[r]! - off * W);
    const a = branches > 0 ? Math.min(s, at(RIVER.branches.off * branches * lies[0]), at(RIVER.branches.off * branches * lies[1])) : at(RIVER.braided.swing * braids * lies[0]);
    const bank = bankOf(W);
    const wide = bank / RIVER.steep;
    // Its bed: its water's, deepest in its middle; its banks.
    let z = a < own ? bank + of3(RIVER.deep, own) * (1 - (a / own) ** 2) : Math.max(0, bank * (1 - (a - own) / wide));
    // (Its bars, bare gravel with threads of water between them.)
    const bars = bedOf(W, braids);
    if (braids > 0) z = Math.max(z, (bank + barOf(a - own, at(RIVER.braided.swing * braids * lies[0] + RIVER.braided.side.off * lies[1]), RIVER.braided.side.wide * W) * braids) * clamp(1 - (s - bars) / wide, 0, 1) * Math.min(1, 2 * braids));
    const told = toldBy(held);
    const d = z - bank - 2 * (1 - told) * (bank + of3(RIVER.deep, own) + 0.5) - RIVER.falls * Math.max(0, s - bedOf(W, threads) - wide);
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
/** A river's water is told from a lake's by its share (`riverSeen`) being no less than this (terrain.ts WATER_KEPT: three of its steps). */
export const RIVER_TOLD = 3 / 127;
/** Whether a river's bed comes within so far of a place, m: no grass in a square it runs through (land.ts coversAt). */
export const riverWithin = (w: WaterHere, reach: number): boolean =>
  RIVERS.some((r, k) => w[r + 1]! * w[YET + k]! > 0 && Math.abs(w[r]!) < bedOf(w[r + 1]! * w[YET + k]!, w[THREADS]!) + reach);
/** Whether a place is clear of its rivers' valleys (their plains, the hills that rise from them): its land its map's and its relief's alone, as a gate needs it (place.ts). `s`, `wide`, `full`: a river's off, its half width, how much of one it is yet. */
export const clearOfRiver = (s: number, wide: number, full: number, threads: number): boolean => {
  const W = wide * full;
  return W <= 0 || Math.abs(s) - bedOf(W, threads) - bankOf(W) / RIVER.steep >= RIVER.hills[0] + RIVER.hills[1] * W;
};
/** How much of a piece's point a river covers that it is too coarse to hold (`waterOn` `held`), 0 to 1: what is drawn of it there. */
export function riverSeen(w: WaterHere, px: number): number {
  let most = 0;
  for (let k = 0; k < 2; k++) {
    const r = RIVERS[k]!;
    const W = w[r + 1]! * w[YET + k]!;
    if (W <= 0) continue;
    const s = Math.abs(w[r]!);
    const share = clamp((Math.min(s + px / 2, W) - Math.max(s - px / 2, -W)) / px, 0, 1);
    most = Math.max(most, share * Math.min(1, 3 * (1 - toldBy(smooth(RIVER.seen[0], RIVER.seen[1], W / Math.max(px, 1e-3))))));
  }
  return most;
}
/** How far a river's water is told by its depth, its bed so far held by its piece. */
const toldBy = (held: number) => clamp(2 * held - 1, 0, 1);

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const of3Glsl = (k: readonly [number, number, number]) => `min(${f(k[2])}, ${f(k[0])} + ${f(k[1])} * W)`;
/**
 * GLSL: the same, from a tile's three blocks of numbers there (`a`: WET's; `b`, `c`: NEAR's), its heights all less `from_` (m: terrainGlsl.ts u_high, so that 32
 * bits keep them).
 */
export const NEAR_WATER_GLSL = `
struct Water_ { vec4 a; vec4 b; vec4 c; vec2 full; };
float overWater(float high, float s, float calm) {
  float own = min(high - s, abs(high));
  return s > -1000.0 && calm < 1.0 ? mix(high - s, own, calm) : own;
}
float bankOf(float W) { return ${of3Glsl(RIVER.bank)}; }
float bedOf(float W, float threads) { return W * (1.0 + ${f(RIVER.braided.wide)} * max(0.0, threads) + ${f(RIVER.branches.off)} * max(0.0, -threads)); }
// Its map's height there (less from_) with its rivers' plains; how much of its relief is let be: its rolling land's, its hills', its finest bumps'.
vec4 banksAt(Water_ w, float base, float from_) {
  vec2 rises = vec2(1.0);
  for (int i = 0; i < 2 + u_zero; i++) {
    vec3 r = i == 0 ? w.b.xyz : w.c.xyz;
    float full = i == 0 ? w.full.x : w.full.y;
    float W = r.y * full;
    if (W <= 0.0) continue;
    float bank = bankOf(W) / ${f(RIVER.steep)};
    float off = abs(r.x) - bedOf(W, w.c.w) - bank;
    base += full * (1.0 - smoothstep(0.0, max(${f(RIVER.plain[0])}, ${f(RIVER.plain[1])} * W), off)) * min(0.0, r.z - from_ - base);
    rises = min(rises, 1.0 - vec2(full, 1.0) * (1.0 - smoothstep(vec2(0.0), vec2(${f(RIVER.hills[0])}, ${f(RIVER.bumps[0])}) + vec2(${f(RIVER.hills[1])}, ${f(RIVER.bumps[1])}) * W, vec2(off))));
  }
  float own = 1.0 - smoothstep(${f(SALT_FLAT[0])}, ${f(SALT_FLAT[1])}, w.a.z);
  return vec4(base, w.b.w, own * rises.x, w.b.w * own * rises.y);
}
// Its relief as its water lets it be, and what it rises about (banks: banksAt's).
vec2 hilly(float relief, float about, float low, vec4 banks) {
  float own = (low + (relief - low) * banks.z) * banks.y;
  return vec2(own, own - (relief - about) * banks.z * banks.y);
}
float barOf(float off, float a, float wide) {
  return a < wide ? ${f(RIVER.braided.side.deep)} * (1.0 - (a / wide) * (a / wide)) : max(${f(-RIVER.braided.high)}, ${f(-RIVER.braided.rise)} * max(0.0, min(off, a - wide)));
}
// How much of a place is a braided river's bare gravel (bedGravel).
float bedGravel(Water_ w) {
  float braids = max(0.0, w.c.w);
  float most = 0.0;
  for (int i = 0; i < 2 + u_zero; i++) {
    float W = i == 0 ? w.b.y * w.full.x : w.c.y * w.full.y;
    if (W > 0.0 && braids > 0.0) most = max(most, smoothstep(0.3, 0.6, braids) * (1.0 - smoothstep(-0.1 * W, bankOf(W) / ${f(RIVER.steep)}, abs(i == 0 ? w.b.x : w.c.x) - bedOf(W, braids))));
  }
  return most;
}
// Its ground once its rivers' beds are cut into it; its water's surface (far under where none); how deep it is there (all less from_); 1 where that is a river's.
vec4 waterOn(Water_ w, float h, vec2 lies, float px, float from_) {
  float cut = 0.0;
  float deep = ${f(CLEAR)};
  float surface = -30000.0;
  float river = 0.0;
  float threads = w.c.w;
  float braids = max(0.0, threads);
  float branches = max(0.0, -threads);
  for (int i = 0; i < 2 + u_zero; i++) {
    vec3 r = i == 0 ? w.b.xyz : w.c.xyz;
    float W = r.y * (i == 0 ? w.full.x : w.full.y);
    if (W <= 0.0) continue;
    float held = smoothstep(${f(RIVER.seen[0])}, ${f(RIVER.seen[1])}, W / max(px, 1e-3));
    float s = abs(r.x);
    float own = W * (1.0 - ${f(RIVER.braided.thread)} * braids - ${f(RIVER.branches.thread)} * branches);
    float a = branches > 0.0 ? min(s, min(abs(r.x - ${f(RIVER.branches.off)} * branches * lies.x * W), abs(r.x - ${f(RIVER.branches.off)} * branches * lies.y * W))) : abs(r.x - ${f(RIVER.braided.swing)} * braids * lies.x * W);
    float bank = bankOf(W);
    float wide = bank / ${f(RIVER.steep)};
    float z = a < own ? bank + min(${f(RIVER.deep[2])}, ${f(RIVER.deep[0])} + ${f(RIVER.deep[1])} * own) * (1.0 - (a / own) * (a / own)) : max(0.0, bank * (1.0 - (a - own) / wide));
    if (braids > 0.0) z = max(z, (bank + barOf(a - own, abs(r.x - (${f(RIVER.braided.swing)} * braids * lies.x + ${f(RIVER.braided.side.off)} * lies.y) * W), ${f(RIVER.braided.side.wide)} * W) * braids) * clamp(1.0 - (s - bedOf(W, braids)) / wide, 0.0, 1.0) * min(1.0, 2.0 * braids));
    float d = z - bank - 2.0 * (1.0 - clamp(2.0 * held - 1.0, 0.0, 1.0)) * (bank + min(${f(RIVER.deep[2])}, ${f(RIVER.deep[0])} + ${f(RIVER.deep[1])} * own) + 0.5) - ${f(RIVER.falls)} * max(0.0, s - bedOf(W, threads) - wide);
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
}
float riverSeen(Water_ w, float px) {
  float most = 0.0;
  for (int i = 0; i < 2 + u_zero; i++) {
    vec3 r = i == 0 ? w.b.xyz : w.c.xyz;
    float W = r.y * (i == 0 ? w.full.x : w.full.y);
    if (W <= 0.0) continue;
    float s = abs(r.x);
    most = max(most, clamp((min(s + px / 2.0, W) - max(s - px / 2.0, -W)) / px, 0.0, 1.0) * min(1.0, 3.0 - 3.0 * clamp(2.0 * smoothstep(${f(RIVER.seen[0])}, ${f(RIVER.seen[1])}, W / max(px, 1e-3)) - 1.0, 0.0, 1.0)));
  }
  return most;
}`;
