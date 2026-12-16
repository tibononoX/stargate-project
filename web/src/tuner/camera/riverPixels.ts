// A river as each pixel draws it, the same from its bank as from 10 km up (docs/DETAIL_PLAN.md phase 2; the owner, 2026-12-16: "Switching LODs should be as discreet as possible"). The land's pieces
// held its water as how deep it is at each of their points: where those lie farther apart than the river is wide, it was told as a share of each, so that a brook of 8 m of water was a stain of 13
// from 800 m up, and a braided river a string of beads. Now each piece keeps how far off its rivers' middles its points are (signed: evenly from one to the next, whatever the river's width), and each
// pixel works out from that where its water, its threads and its gravel lie (nearWater.ts riverBed), and how much of itself they take. Kept at the mesh's own points, the two nearest rivers of each,
// in the one number of its slopes' atlas no world used (glTerrain.ts). TypeScript for the tests; GLSL for the maker (RIVER_KEPT_GLSL, terrainGlsl.ts) and the pixels (RIVER_PIXEL_GLSL,
// glLandOnce.ts SLOPES_AT_GLSL): A CHANGE TO ONE IS A CHANGE TO THE OTHER. Pure.
import { GRID } from './quadtree.ts';
import { RIVERS_BY_BIT } from './terrain.ts';
import { bankOf, bedOf, CLEAR, deepOf, ownOf, RIVER, RIVER_BED_GLSL, riverBed, RIVER_TOLD } from './nearWater.ts';

/**
 * A river at a point, in 32 bits: how far off its middle, in its half widths (finest by its banks, an 80th there; never past `most`); its half width (`wide`: the least and the most, m, in even shares: to a 14th);
 * which it is (one of 31, 0: none; its last three bits here, its first two with the point's water: `WHOSE_BIT`); its threads (-1 to 1, in thirds); one of the two numbers its threads lie by (riverBends.ts threadsAt); whether it runs into the
 * other of the two, and by which side.
 */
export const SLOT = { most: 4000, wide: [0.25, 1500], ids: 31 } as const;
/** Where a point's water (terrain.ts WATER_KEPT: its river's bits, three at most) has the rest of which its two rivers are, two bits each; next to it whether any is by it (RIVERS_BY_BIT). */
export const WHOSE_BIT = 14;
const OFFS = 1023;
const K = Math.asinh(SLOT.most) / OFFS;
const WIDTHS = Math.log(SLOT.wide[1] / SLOT.wide[0]) / 63;
/** (0: not; 1: by its left; 2: by its right.) */
export type Runs = 0 | 1 | 2;
export type Slot = { off: number; wide: number; id: number; threads: number; lie: number; runs: Runs };
const clamp = (v: number, a: number, b: number) => Math.min(b, Math.max(a, v));
const smooth = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a), 0, 1);
  return t * t * (3 - 2 * t);
};
export const slotPacked = (s: Slot): number => {
  // (In its half width as it is kept, so that how far off it is comes back whole.)
  const wide = Math.floor(clamp(Math.log(s.wide / SLOT.wide[0]) / WIDTHS, 0, 63) + 0.5);
  return (Math.floor(clamp(Math.asinh(s.off / (SLOT.wide[0] * Math.exp(wide * WIDTHS))) / K, -OFFS, OFFS) + 1024.5) | (wide << 11) | ((s.id & 7) << 17) | (Math.floor(s.threads * 3 + 3.5) << 20) | (Math.floor(clamp(s.lie, -1, 1) * 63 + 63.5) << 23) | (s.runs << 30)) >>> 0;
};
export function slotFrom(v: number): Slot {
  const wide = SLOT.wide[0] * Math.exp(((v >>> 11) & 63) * WIDTHS);
  return { off: Math.sinh(((v & 2047) - 1024) * K) * wide, wide, id: (v >>> 17) & 7, threads: (((v >>> 20) & 7) - 3) / 3, lie: ((v >>> 23) & 127) / 63 - 1, runs: ((v >>> 30) & 3) as Runs };
}
/** Where the second river of a piece's point lies beside the first in its slopes' atlas (twice as fine as its points: the first at 2p): one on; at the last of a row, in the odd places of its first two. */
export const secondAt = (i: number, j: number): [number, number] => (i < GRID ? [2 * i + 1, 2 * j] : [2 * (j % GRID) + 1, j < GRID ? 1 : 3]);

/** How much of itself a water `deep` in its middle hides of its bed, on the whole from bank to bank (nearWaterPaint.ts waterOver: 1 - exp(-1.6 deep), its bed a bow). */
export const hides = (deep: number) => {
  const d = HIDES * deep;
  return 1 - 1 / (1 + 0.67 * d + 0.14 * d * d);
};
export const HIDES = 1.6;
/** How much of a braided river's threads' width is left where they cross one another, on the whole. */
export const LAPPED = { braided: 0.86, branches: 0.8 } as const;
/** How wide a pixel is, of a river's half width, from where its threads begin to run into one another in it, to where they are no more than so much of its bed. */
export const THREADS_SEEN = [0.3, 1] as const;
/** How far past what it shows round it a river is worked out by each pixel, m off its bed: its banks, its gravel, its reeds. */
export const RIVER_BY = 220;
/** How much more than they are apart two places may be off a river, its bends between them, m at most. */
export const BENT = 250;
/** From so many of its piece's steps to its half width its bed is its piece's own points', to where it is all so: nearer, they tell it finer than a pixel needs. */
export const BY_PIECE = [2.8, 6] as const;

const over = (x: number, w: number, c: number, h: number) => clamp((Math.min(x + w / 2, c + h) - Math.max(x - w / 2, c - h)) / w, 0, 1);
/** Of a pixel `w` wide, `x` off a river's middle, what the water of a thread hides: `c` off it, `h` its half width, `deep` in its middle. */
function thread(x: number, w: number, c: number, h: number, deep: number): number {
  const share = over(x, w, c, h);
  if (share <= 0) return 0;
  const t = ((Math.max(x - w / 2, c - h) + Math.min(x + w / 2, c + h)) / 2 - c) / h;
  const here = 1 - Math.exp(-HIDES * deep * Math.max(0, 1 - t * t));
  return share * (here + (hides(deep) - here) * smooth(0.3, 1.5, w / h));
}
/**
 * A river in a pixel: how deep its water is there (m; under 0: how high its ground stands over it), how much of the pixel it hides and how much it covers, how much of it is its bare bed (a braided one's). `off`: the pixel's
 * middle off its own, m; `w`: how wide the pixel is across it, m; `keep`: how much of it is there beside the one it runs into.
 */
export type Look = { depth: number; share: number; cover: number; bare: number };
export function riverLook(off: number, w: number, W: number, threads: number, lies: readonly [number, number], bank = bankOf(W), keep = 1): Look {
  const [braids, branches] = [Math.max(0, threads), Math.max(0, -threads)];
  const [own, bed] = [ownOf(W, threads), bedOf(W, threads)];
  const side = RIVER.braided.side;
  const deep = deepOf(own);
  const far = Math.abs(off) - bed;
  const depth = riverBed(off, W, threads, lies, bank) * keep - bank - RIVER.falls * Math.max(0, far - bank / RIVER.steep) + CLEAR * (1 - keep);
  const c = RIVER.braided.swing * braids * lies[0] * W;
  let [share, cover] = [thread(off, w, c, own, deep), over(off, w, c, own)];
  const also = (at: number, h: number, d: number) => void ([share, cover] = [Math.max(share, thread(off, w, at, h, d)), Math.max(cover, over(off, w, at, h))]);
  // (Its other thread, as far as it is parted yet.)
  const parted = braids * side.deep - bank * (1 - braids);
  const half = parted > 0 ? side.wide * W * Math.sqrt(parted / (braids * side.deep)) : 0;
  if (half > 0) also(c + side.off * lies[1] * W, half, parted);
  if (branches > 0) for (const l of lies) also(RIVER.branches.off * branches * l * W, own, deep);
  if (threads !== 0) {
    const lapped = braids > 0 ? 1 + (LAPPED.braided - 1) * braids : (1 + 2 * branches) * (1 + (LAPPED.branches - 1) * branches);
    const [seen, taken] = [smooth(THREADS_SEEN[0], THREADS_SEEN[1], w / W), (lapped / bed) * over(off, w, 0, bed)];
    share += ((own * hides(deep) + half * hides(Math.max(0, parted))) * taken - share) * seen;
    cover += ((own + half) * taken - cover) * seen;
  }
  // (Its bare bed as nearWater.ts bedGravel has it, as much of it as a pixel takes in.)
  const near = 1 - smooth(-0.1 * W, bank / RIVER.steep, far);
  const bare = smooth(0.3, 0.6, braids) * (near + (over(off, w, 0, bed + (bank / RIVER.steep - 0.1 * W) / 2) - near) * smooth(0.1, 0.4, w / bed));
  return { depth: shownDepth(depth, w, share * keep, cover * keep, bank, braids), share: share * keep, cover: cover * keep, bare: bare * keep };
}
/**
 * How deep a pixel takes its water to be (its ground, what grows on it and its shore go by that): where nearly all of it is water, so deep that it hides what it does; else how high the rest of it stands over
 * it: its middle's own, or where a pixel is wider than its banks, what most of it is: their top and on, a bar's for a braided one. Never in between: a brook was a line of reeds from 4 km up.
 */
export function shownDepth(depth: number, w: number, share: number, cover: number, bank: number, braids: number): number {
  if (cover >= ALL_WATER) return -Math.log(Math.max(1e-4, 1 - share)) / HIDES;
  const most = braids > 0.5 ? -BARS.over : -bank - (RIVER.falls * w) / 4;
  return depth + (Math.min(depth, most) - depth) * smooth(0.3, 1, w / (braids > 0.5 ? BARS.across : bank / RIVER.steep));
}
/** How much of a pixel is water where it is told as that alone: nearly all (at half, a brook no wider than a pixel was a row of dots from 10 km up). */
export const ALL_WATER = 0.85;
/** How high its bars stand over its water, on the whole, m; how wide their wet edge is. */
export const BARS = { over: 0.35, across: 5 } as const;

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
/** GLSL: the two rivers a piece's point keeps (the land's maker's, after NEAR_WATER_GLSL), and, laid with its water's number (`z`), the rest of which they are and whether any is near enough for its pixels to draw: `apart` its points, m. */
export const RIVER_KEPT_GLSL = `
// (One of 31: which it is.)
uint whoseOf(float W, float whose) { return W < ${f(SLOT.wide[0])} ? 0u : 1u + uint(whose + 0.5) % ${SLOT.ids}u; }
uint slotPacked(float off, float W, float whose, float threads, float lie, uint runs) {
  if (W < ${f(SLOT.wide[0])}) return 0u;
  uint wide = uint(clamp(log(W / ${f(SLOT.wide[0])}) / ${WIDTHS}, 0.0, 63.0) + 0.5);
  return uint(clamp(asinh(off / (${f(SLOT.wide[0])} * exp(float(wide) * ${WIDTHS}))) / ${K}, ${f(-OFFS)}, ${f(OFFS)}) + 1024.5) | (wide << 11) | ((whoseOf(W, whose) & 7u) << 17)
    | (uint(threads * 3.0 + 3.5) << 20) | (uint(clamp(lie, -1.0, 1.0) * 63.0 + 63.5) << 23) | (runs << 30);
}
uvec3 riversKept(Water_ w, vec2 lies, float apart) {
  uint one = slotPacked(w.r[0].x, w.r[0].y, w.whose.x, w.threads[0], lies.x, abs(w.mate[0]) == 2.0 ? (w.mate[0] > 0.0 ? 1u : 2u) : 0u);
  uint two = slotPacked(w.r[1].x, w.r[1].y, w.whose.y, w.threads[1], lies.y, abs(w.mate[1]) == 1.0 ? (w.mate[1] > 0.0 ? 1u : 2u) : 0u);
  // (Where its threads lie goes with them both, whether there is a second.)
  if (one != 0u && two == 0u) two = uint(clamp(lies.y, -1.0, 1.0) * 63.0 + 63.5) << 23;
  float by = min(one == 0u ? 1e9 : abs(w.r[0].x) - bedOf(w.r[0].y, w.threads[0]), w.r[1].y < ${f(SLOT.wide[0])} ? 1e9 : abs(w.r[1].x) - bedOf(w.r[1].y, w.threads[1]));
  uvec2 whose = uvec2(whoseOf(w.r[0].y, w.whose.x), whoseOf(w.r[1].y, w.whose.y)) >> 3;
  return uvec3(one, two, ((by < ${f(RIVER_BY)} + 3.0 * apart ? 1u : 0u) << ${RIVERS_BY_BIT}) | ((whose.x | (whose.y << 2)) << ${WHOSE_BIT}));
}`;

/**
 * GLSL: a piece's rivers read at a pixel and what they make of its water there (after SLOPES_AT_GLSL's samplers; `read`: how a point's two numbers, and its water's, are read from the atlas): `pieceWater_` made anew (glLandOnce.ts),
 * as its piece keeps it before (terrain.ts WATER_KEPT: how deep, how much a river hides, its salt, its gravel).
 */
export const RIVER_PIXEL_GLSL = (read: string) => `${RIVER_BED_GLSL}
// The two rivers at the four points round a place of a piece: how far off each, m, its half width, its threads, which it is, whether it runs into the other; where the place lies between them.
struct Four_ { vec4 u[2]; vec4 W[2]; vec4 t[2]; uvec4 id[2]; uvec4 runs[2]; vec2 lies; vec2 at; };
float between_(vec4 v, vec2 at) { return mix(mix(v.x, v.y, at.x), mix(v.z, v.w, at.x), at.y); }
Four_ fourAt(int slot, vec2 g) {
  Four_ q;
  g = clamp(g, 0.0, ${f(GRID)});
  ivec2 i = min(ivec2(g), ivec2(${GRID - 1}));
  q.at = g - vec2(i);
  uvec3 p0 = ${read}(slot, i);
  uvec3 p1 = ${read}(slot, i + ivec2(1, 0));
  uvec3 p2 = ${read}(slot, i + ivec2(0, 1));
  uvec3 p3 = ${read}(slot, i + 1);
  uvec4 a = uvec4(p0.x, p1.x, p2.x, p3.x);
  uvec4 b = uvec4(p0.y, p1.y, p2.y, p3.y);
  uvec4 rest = uvec4(p0.z, p1.z, p2.z, p3.z) >> ${WHOSE_BIT};
  for (int k = 0; k < 2; k++) {
    uvec4 v = k == 0 ? a : b;
    q.W[k] = ${f(SLOT.wide[0])} * exp(vec4((v >> 11) & 63u) * ${WIDTHS});
    q.u[k] = sinh((vec4(v & 2047u) - 1024.0) * ${K}) * q.W[k];
    q.t[k] = (vec4((v >> 20) & 7u) - 3.0) / 3.0;
    q.id[k] = ((v >> 17) & 7u) | (((k == 0 ? rest : rest >> 2) & 3u) << 3);
    q.runs[k] = v >> 30;
  }
  q.lies = vec2(between_(vec4((a >> 23) & 127u), q.at), between_(vec4((b >> 23) & 127u), q.at)) / 63.0 - 1.0;
  return q;
}
// One of them, by which it is: how far off (x), how that changes along the piece's two ways (y, z), its half width (w), all m, its threads; how far it is known there. Its points so far apart,
// off how far off it is at one of them (j; under 0: at a place among them): where another is farther from that than it can be, its bends and all, that is another river of the same number (one was drawn along
// the ridge between two, 2026-12-16).
struct River_ { vec4 r; float t; float known; };
River_ riverIn(Four_ q, uint id, float off, int j, float apart) {
  vec4 a = vec4(equal(q.id[0], uvec4(id)));
  vec4 b = vec4(equal(q.id[1], uvec4(id))) * (1.0 - a);
  vec4 u = a * q.u[0] + b * q.u[1];
  vec4 W = a * q.W[0] + b * q.W[1];
  vec4 t = a * q.t[0] + b * q.t[1];
  vec4 from = apart * (j < 0 ? vec4(1.4143) : j == 0 ? vec4(0.0, 1.0, 1.0, 1.4143) : j == 1 ? vec4(1.0, 0.0, 1.4143, 1.0) : j == 2 ? vec4(1.0, 1.4143, 0.0, 1.0) : vec4(1.4143, 1.0, 1.0, 0.0));
  vec4 k = (a + b) * step(abs(u - off), 1.1 * from + min(0.5 * from, vec4(${f(BENT)})) + 0.03 * abs(off) + 0.1 * W + 0.1);
  float n = dot(k, vec4(1.0));
  if (id == 0u || n < 0.5) return River_(vec4(1e7, 0.0, 0.0, 0.0), 0.0, 0.0);
  // (A point that does not keep it, by the three that do; by fewer, farther off it than they are: two others are nearer there.)
  float m = dot(k, u) / n;
  u = mix(n > 2.5 ? vec4(u.y + u.z - u.w, u.x + u.w - u.z, u.x + u.w - u.y, u.y + u.z - u.x) : vec4(m + (m < 0.0 ? -1.0 : 1.0) * apart), u, k);
  W = mix(vec4(dot(k, W) / n), W, k);
  t = mix(vec4(dot(k, t) / n), t, k);
  float known = n > 2.5 ? 1.0 : smoothstep(0.0, 0.5, between_(k, q.at));
  return River_(vec4(between_(u, q.at), mix(u.y - u.x, u.w - u.z, q.at.y), mix(u.z - u.x, u.w - u.y, q.at.x), between_(W, q.at)), between_(t, q.at), known);
}
float hides_(float deep) { float d = ${f(HIDES)} * deep; return 1.0 - 1.0 / (1.0 + 0.67 * d + 0.14 * d * d); }
float over_(float x, float w, float c, float h) { return clamp((min(x + 0.5 * w, c + h) - max(x - 0.5 * w, c - h)) / w, 0.0, 1.0); }
float thread_(float x, float w, float c, float h, float deep) {
  float share = over_(x, w, c, h);
  if (share <= 0.0) return 0.0;
  float t = (0.5 * (max(x - 0.5 * w, c - h) + min(x + 0.5 * w, c + h)) - c) / h;
  return share * mix(1.0 - exp(${f(-HIDES)} * deep * max(0.0, 1.0 - t * t)), hides_(deep), smoothstep(0.3, 1.5, w / h));
}
// A river in a pixel (riverLook, shownDepth): how deep, how much of it its water hides, how much is its bare bed.
vec3 riverLook(float off, float w, float W, float threads, vec2 lies, float bank, float keep) {
  float braids = max(0.0, threads);
  float branches = max(0.0, -threads);
  float own = ownOf(W, threads);
  float bed = bedOf(W, threads);
  float deep = deepOf(own);
  float far = abs(off) - bed;
  float depth = riverBed(off, W, threads, lies, bank) * keep - bank - ${f(RIVER.falls)} * max(0.0, far - bank / ${f(RIVER.steep)}) - ${f(-CLEAR)} * (1.0 - keep);
  float c = ${f(RIVER.braided.swing)} * braids * lies.x * W;
  vec2 share = vec2(thread_(off, w, c, own, deep), over_(off, w, c, own));
  float parted = braids * ${f(RIVER.braided.side.deep)} - bank * (1.0 - braids);
  float half_ = parted > 0.0 ? ${f(RIVER.braided.side.wide)} * W * sqrt(parted / max(1e-3, braids * ${f(RIVER.braided.side.deep)})) : 0.0;
  if (half_ > 0.0) {
    float at = c + ${f(RIVER.braided.side.off)} * lies.y * W;
    share = max(share, vec2(thread_(off, w, at, half_, parted), over_(off, w, at, half_)));
  }
  if (branches > 0.0)
    for (int k = 0; k < 2; k++) {
      float at = ${f(RIVER.branches.off)} * branches * (k == 0 ? lies.x : lies.y) * W;
      share = max(share, vec2(thread_(off, w, at, own, deep), over_(off, w, at, own)));
    }
  if (threads != 0.0) {
    float lapped = braids > 0.0 ? 1.0 - ${f(Number((1 - LAPPED.braided).toFixed(4)))} * braids : (1.0 + 2.0 * branches) * (1.0 - ${f(Number((1 - LAPPED.branches).toFixed(4)))} * branches);
    share = mix(share, vec2(own * hides_(deep) + half_ * hides_(max(0.0, parted)), own + half_) * lapped / bed * over_(off, w, 0.0, bed), smoothstep(${f(THREADS_SEEN[0])}, ${f(THREADS_SEEN[1])}, w / W));
  }
  float bare = mix(1.0 - smoothstep(-0.1 * W, bank / ${f(RIVER.steep)}, far), over_(off, w, 0.0, bed + 0.5 * (bank / ${f(RIVER.steep)} - 0.1 * W)), smoothstep(0.1, 0.4, w / bed));
  share *= keep;
  if (share.y >= ${f(ALL_WATER)}) depth = -log(max(1e-4, 1.0 - share.x)) / ${f(HIDES)};
  else depth = mix(depth, min(depth, braids > 0.5 ? ${f(-BARS.over)} : -bank - ${f(RIVER.falls / 4)} * w), smoothstep(0.3, 1.0, w / (braids > 0.5 ? ${f(BARS.across)} : bank / ${f(RIVER.steep)})));
  return vec3(depth, share.x, smoothstep(0.3, 0.6, braids) * bare * keep);
}
// What its rivers make of a piece's water at a pixel (pieceWater_, as its points have it before). slot, ab: its piece and where on it (its points); parent, abp, k: its parent, the same there, how far it has turned into it;
// dx, dy: how far ab moves in a pixel; apart: how far apart its points are, m.
void riversOver(int slot, vec2 ab, int parent, vec2 abp, float k, vec2 dx, vec2 dy, float apart) {
  Four_ q = fourAt(slot, ab);
  int j = (q.at.x > 0.5 ? 1 : 0) + (q.at.y > 0.5 ? 2 : 0);
  uint id0 = q.id[0][j];
  uint id1 = q.id[1][j];
  if (id0 + id1 == 0u) return;
  River_ one = riverIn(q, id0, q.u[0][j], j, apart);
  River_ two = riverIn(q, id1 == id0 ? 0u : id1, q.u[1][j], j, apart);
  vec2 lies = q.lies;
  if (parent >= 0 && k > 0.0) {
    Four_ p = fourAt(parent, abp);
    River_ a = riverIn(p, id0, one.r.x, -1, 2.0 * apart);
    River_ b = riverIn(p, id1 == id0 ? 0u : id1, two.r.x, -1, 2.0 * apart);
    // (As far as its parent knows of it.)
    one = River_(vec4(mix(one.r.x, a.r.x, k * a.known), one.r.yz, mix(one.r.w, a.r.w, k * a.known)), mix(one.t, a.t, k * a.known), one.known * mix(1.0, a.known, k));
    two = River_(vec4(mix(two.r.x, b.r.x, k * b.known), two.r.yz, mix(two.r.w, b.r.w, k * b.known)), mix(two.t, b.t, k * b.known), two.known * mix(1.0, b.known, k));
    lies = mix(lies, p.lies, k);
  }
  vec2 off = vec2(one.r.x, two.r.x);
  vec2 foot = vec2(length(vec2(dot(one.r.yz, dx), dot(one.r.yz, dy))), length(vec2(dot(two.r.yz, dx), dot(two.r.yz, dy)))) + 1e-4;
  float depth = -60.0;
  float share = 0.0;
  float bare = 0.0;
  float held = 0.0;
  float wide = 1.0;
  for (int i = 0; i < 2; i++) {
    float W = i == 0 ? one.r.w : two.r.w;
    float known = i == 0 ? one.known : two.known;
    if (known <= 0.0 || W <= 0.0) continue;
    float t = i == 0 ? one.t : two.t;
    uint runs = q.runs[i][j];
    float bank = bankOf(W);
    float keep = 1.0;
    float other = i == 0 ? two.known : one.known;
    if (runs > 0u && other > 0.0) {
      float M = i == 0 ? two.r.w : one.r.w;
      float tm = i == 0 ? two.t : one.t;
      float om = i == 0 ? off.y : off.x;
      keep = mix(1.0, keepBy(runs == 1u ? 1.0 : -1.0, om, M, tm, lies, true, i == 0 ? foot.y : foot.x), other);
      bank = mix(bank, bankMet(bank, om, M, tm), other);
    }
    float x = i == 0 ? off.x : off.y;
    float w = i == 0 ? foot.x : foot.y;
    vec3 look = riverLook(x, w, W, t, lies, bank, keep);
    look.x -= 3.0 * (1.0 - known);
    look.yz *= known;
    if (look.x > depth) {
      depth = look.x;
      held = smoothstep(${f(BY_PIECE[0])}, ${f(BY_PIECE[1])}, 2.0 * W / apart);
    }
    if (look.z > bare) wide = w / bedOf(W, t);
    share = max(share, look.y);
    bare = max(bare, look.z);
  }
  vec4 was = pieceWater_;
  // (None of it in a lake's water, over it.)
  float lake = was.y <= 0.0 ? smoothstep(0.0, 0.3, was.x - max(depth, 0.0)) : 0.0;
  pieceWater_.x = mix(max(was.x, depth), was.x, held);
  pieceWater_.y = ${RIVER_TOLD.toFixed(6)} * (depth >= was.x ? 1.0 : min(1.0, was.y / ${RIVER_TOLD.toFixed(6)})) + ${(1 - RIVER_TOLD).toFixed(6)} * share * (1.0 - held) * (1.0 - lake);
  // (Its bare bed as its gravel is painted, by how much of the pixel it takes: nearWaterPaint.ts gravelK_.)
  float stones = bare > 0.0 ? mix(bare, 0.2 + 0.3 * (0.5 - sin(asin(1.0 - 2.0 * min(1.0, bare)) / 3.0)), smoothstep(0.1, 0.4, wide)) : 0.0;
  bool dry = was.w < -0.5;
  float g = max(dry ? -1.0 - was.w : was.w, stones);
  pieceWater_.w = dry ? -1.0 - g : g;
}`;
