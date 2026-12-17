// The woods' crowns as one sees them all together (docs/land-up-close-plan/12-the-trees.md, part 10's phase 4, R4): the light on a leaf, shared by the trees and
// the land painted as woods, so that past where trees are drawn one by one (detail.ts `trees`) their woods go on in the same colour; and the season's leaves.
// The crowns' own mean colour and lie are read off the impostors' pictures once they are painted (forest.ts): a tree made anew, the paint follows. Pure.
import { COVERS, FIRS, N_COVERS, TAIGA_FIRS, TONES_EACH, WOODED, type Cover } from './cover.ts';
import { isDead } from '../trees/ageing.ts';
import { CONIFERS, EVERGREEN, FOREST_KINDS, GROVES, KINDS_BY, ONE_KIND, POOL, type ForestKind } from './treePlaces.ts';
import type { LookNow } from './treeYear.ts';

const f = (n: number) => (Number.isInteger(n) ? n.toFixed(1) : String(n));
/** GLSL: how much of the sun a face turned so to it has (facing: the cosine), a leaf's wrapped softly round, wood's less. */
export const FACING_GLSL = `float litFacing(float facing, float foliage) { return foliage > 0.5 ? smoothstep(-0.25, 0.75, facing) : smoothstep(-0.05, 0.6, facing); }`;
/** GLSL: a tree's lit colour a little richer. */
export const RICHER_GLSL = `vec3 richer(vec3 c) { return max(mix(vec3(dot(c, vec3(0.3, 0.59, 0.11))), c, 1.1), 0.0); }`;
/**
 * GLSL: the light on a colour of a tree: facing, how much it faces the sun; up, the sky; through, how much the sun is behind it; foliage 1 a leaf, 0 wood; ao,
 * how much light is left in the crown there; open_, how much of the sun reaches it. The sky's in the shade, the sun's wrapped softly round, its leaves
 * warmer and yellower where it falls, lit through from behind, the sunlit ground's under them. Needs u_direct, u_ambient, u_groundLight, u_sunTo.
 */
export const LIT_BY_GLSL = `
// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
#ifndef LIGHT_DIRECT
#define LIGHT_DIRECT u_direct
#define LIGHT_AMBIENT u_ambient
#define LIGHT_GROUND u_groundLight
#endif
// (Before its colour is made a little richer: as many times brighter as col is, each of its three numbers apart.)
// (d: how much of the sun it has by how it faces it, litFacing.)
${FACING_GLSL}
vec3 litLight(vec3 col, float d, float up, float foliage, float ao, float through, float open_) {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  float boost = 0.8;
  vec3 light = LIGHT_AMBIENT * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + LIGHT_DIRECT * d * open_ * boost * mix(0.75, 1.0, ao);
  vec3 c = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3(1.12, 1.14, 0.7) + col * LIGHT_DIRECT * vec3(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * LIGHT_DIRECT * open_ * foliage * 0.45 * through * through * through * vec3(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * LIGHT_GROUND * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}
${RICHER_GLSL}
vec3 litBy(vec3 col, float facing, float up, float foliage, float ao, float through, float open_) { return richer(litLight(col, litFacing(facing, foliage), up, foliage, ao, through, open_)); }`;

/**
 * The shade trees throw on one another, past the sun's shadow maps (some hundreds of metres): the lower the sun over the ground they stand on, the less of each
 * crown it reaches, its top alone in the end; a hillside turned to it is lighter, one turned away darker, level woods between: a wooded hill keeps its form.
 * Towards the sun the first tree in the way is `least` m away or more (treePlaces.ts APART), `apart` on the whole in a thick wood, farther in a thin one, each
 * tree's its own chance. Of the crowns seen together, the sun reaches 1 - exp(-sun √(`above`² + (`along` / eye)²)), both as steep as they come over the
 * ground (tangents, over how thick the wood is): what those trees add up to, worked out over crowns 9 m deep seen from every height and fitted (2026-12-12;
 * within 0.05 of it where it matters, test/canopy.test.ts).
 */
export const SHADE = { least: 4, apart: 7.7, above: 2.1, along: 1.15 } as const;
/** How much of what is seen of a thick wood's crowns the sun reaches, it and the eye so steeply over them (tangents). GLSL: crownsLit. */
export const crownsLit = (sun: number, eye: number) => 1 - Math.exp(-sun * Math.hypot(SHADE.above, SHADE.along / Math.max(0.02, eye)));
export const SHADE_GLSL = `
// How steeply a way goes up over ground whose own way up is n (its tangent).
float steepOn(vec3 n, vec3 to) { float s = clamp(dot(n, to), 0.0, 0.999); return s / sqrt(1.0 - s * s); }
// A tree: how far under its top its neighbours' shade begins, m (n: its ground's way up; thick: how thick its wood is, 0 to 1; chance: its own, 0 to 1).
float shadeUnder(vec3 n, float thick, float chance) {
  return steepOn(n, u_sunTo) * (${f(SHADE.least)} - (${f(SHADE.apart)} / max(thick, 0.02) - ${f(SHADE.least)}) * log(1.0 - 0.999 * chance));
}
// A wood's crowns together, seen that way (to the eye), the sun that way: how much of what is seen of them it reaches.
float crownsLit(vec3 n, float thick, vec3 eye, vec3 sun) {
  float k = 1.0 / max(thick, 0.02);
  return 1.0 - exp(-k * steepOn(n, sun) * length(vec2(${f(SHADE.above)}, ${f(SHADE.along)} / max(0.02, k * steepOn(n, eye)))));
}`;

/** The heights of the eye the crowns' means are kept at: so many, even in how high it is over the level (the sine), 0 to 1. */
export const CROWN_VIEWS = 4;
/**
 * The crowns seen together from each of these heights: the firs' first, then the broadleaves' (as many of each as their woods have, treePlaces.ts KINDS_BY):
 * their mean colour and how much light is left in them (four numbers); how far their faces turn up the picture and to the eye (two). And each kind's own
 * (FOREST_KINDS' order, its shapes together): its mean colour and light from each height (`kinds`, four numbers), how much of a picture it covers on the
 * whole, times its crown's size (`areas`: none, a kind its world does not grow).
 */
export type Crowns = { tones: Float32Array; ways: Float32Array; kinds?: Float32Array; areas?: Float32Array };
/** Before the pictures are painted: as they were read on 2026-12-12 (forest.ts), from the level up. */
export const CROWNS_FIRST: Crowns = {
  tones: new Float32Array([0.185, 0.254, 0.128, 0.74, 0.187, 0.258, 0.13, 0.74, 0.19, 0.262, 0.132, 0.75, 0.194, 0.268, 0.135, 0.78, 0.295, 0.38, 0.223, 0.66, 0.292, 0.382, 0.217, 0.7, 0.284, 0.381, 0.205, 0.76, 0.278, 0.379, 0.195, 0.81]),
  ways: new Float32Array([0.17, 0.985, 0.09, 0.996, -0.105, 0.994, -0.21, 0.978, 0.164, 0.987, 0.13, 0.991, 0.08, 0.997, 0.04, 0.999]),
};
/**
 * Those means, from the impostors' pictures small: each tree of the pool's colours and surfaces (forest.ts's two atlases, a side of `frames` pictures of
 * `px` pixels, four bytes each, as glTrees.ts bakeImpostor leaves them: times their cover), and the height of the eye each picture is seen from (frameAt's
 * way's y).
 */
export function crownsOf(colours: readonly Uint8Array[], surfaces: readonly Uint8Array[], radii: readonly number[], frames: number, px: number, highOf: (i: number, j: number) => number, layerOf: ArrayLike<number> = POOL.map((_, i) => i)): Crowns {
  const sums = Array.from({ length: 2 * CROWN_VIEWS }, () => new Float64Array(8));
  const own = Array.from({ length: FOREST_KINDS.length * CROWN_VIEWS }, () => new Float64Array(5));
  // (The firs' crowns the spruce's, the broadleaves' by their shares; the others, where they stand, hardly count: alone where a world has none of those.)
  const shares: Partial<Record<string, number>> = { spruce: 1, oak: KINDS_BY.oaks, beech: KINDS_BY.beeches - KINDS_BY.oaks, birch: 1 - KINDS_BY.beeches };
  const often = FOREST_KINDS.map((n) => shares[n] ?? 1e-4);
  // (Each of the pool's trees its world grows, its pictures at its layer: forest.ts.)
  // (The dead bear no crown: left out.)
  POOL.forEach(({ name, age }, tree) => {
    const layer = layerOf[tree]!;
    if (layer < 0 || isDead(age)) return;
    const kind = FOREST_KINDS.indexOf(name);
    const group = CONIFERS.includes(name) ? 0 : CROWN_VIEWS;
    for (let j = 0; j < frames; j++)
      for (let i = 0; i < frames; i++) {
        // (Between the two heights round its own.)
        const at = Math.min(1, Math.max(0, highOf(i, j))) * (CROWN_VIEWS - 1);
        const low = Math.min(CROWN_VIEWS - 2, Math.floor(at));
        const area = radii[tree]! ** 2 / (px * px);
        const big = often[kind]! * area;
        for (let y = j * px; y < (j + 1) * px; y++)
          for (let x = i * px; x < (i + 1) * px; x++) {
            const k = (y * frames * px + x) * 4;
            const cover = colours[layer]![k + 3]! / 255;
            if (!cover) continue;
            const [c, s] = [colours[layer]!, surfaces[layer]!];
            for (const [view, share] of [[low, 1 - (at - low)], [low + 1, at - low]] as const) {
              const its = own[kind * CROWN_VIEWS + view]!;
              for (let n = 0; n < 3; n++) its[n]! += (area * share * c[k + n]!) / 255;
              its[3]! += (area * share * s[k + 3]!) / 255;
              its[4]! += area * share * cover;
              const sum = sums[group + view]!;
              const w = big * share;
              for (let n = 0; n < 3; n++) sum[n]! += (w * c[k + n]!) / 255;
              // (Its faces: along its picture's right and up, half over a half each; its shade: leaves' from a quarter up.)
              sum[3]! += (w * s[k + 3]!) / 255;
              sum[4]! += w * ((2 * s[k]!) / 255 - cover);
              sum[5]! += w * ((2 * s[k + 1]!) / 255 - cover);
              sum[6]! += w * cover;
            }
          }
      }
  });
  const out: Crowns = { tones: new Float32Array(8 * CROWN_VIEWS), ways: new Float32Array(4 * CROWN_VIEWS), kinds: new Float32Array(FOREST_KINDS.length * CROWN_VIEWS * 4), areas: new Float32Array(FOREST_KINDS.length) };
  const shapes = FOREST_KINDS.map((n) => POOL.filter((p, tree) => p.name === n && layerOf[tree]! >= 0 && !isDead(p.age)).length);
  own.forEach((s, k) => {
    const n = Math.max(1e-9, s[4]!);
    const kind = Math.floor(k / CROWN_VIEWS);
    out.kinds!.set([s[0]! / n, s[1]! / n, s[2]! / n, Math.min(1, Math.max(0, (s[3]! / n - 0.25) / 0.75))], 4 * k);
    if (shapes[kind]) out.areas![kind]! += s[4]! / shapes[kind]! / (frames * frames);
  });
  sums.forEach((s, k) => {
    // (A world without one sort or the other: none is ever painted of it.)
    if (s[6]! < 1e-9) {
      out.tones.set(CROWNS_FIRST.tones.subarray(4 * k, 4 * k + 4), 4 * k);
      out.ways.set(CROWNS_FIRST.ways.subarray(2 * k, 2 * k + 2), 2 * k);
      return;
    }
    const n = Math.max(1e-9, s[6]!);
    out.tones.set([s[0]! / n, s[1]! / n, s[2]! / n, Math.min(1, Math.max(0, (s[3]! / n - 0.25) / 0.75))], 4 * k);
    const [x, y] = [s[4]! / n, s[5]! / n];
    out.ways.set([y, Math.sqrt(Math.max(0, 1 - x * x - y * y))], 2 * k);
  });
  return out;
}

/**
 * The canopies' tones the trees' models were painted for: a world's whose star is like the Sun, in summer (cover.ts tonesNow: its woods', its taiga's). On
 * another world, round a cooler star or a hotter one, or in another season, leaves are theirs times how its tones are over these: every tree of a world its own
 * plants' colours, as the ground round them has them.
 */
export const LEAF_OF = { woods: [0.228, 0.353, 0.173], taiga: [0.197, 0.305, 0.15] } as const;
/**
 * Every wood's leaves now, three numbers each (GROVES' order, the north's then the south's; then a fir's, EVERGREEN, its own summer's all year): `tones` the
 * covers' now (cover.ts tonesNow), `summer` in summer.
 */
export function leavesNow(tones: Float32Array, summer: Float32Array, out: Float32Array = new Float32Array((EVERGREEN + 1) * 3)): Float32Array {
  const canopy = (of: Float32Array, h: number, cover: (typeof GROVES)[number], k: number) => of[((h * N_COVERS + COVERS.indexOf(cover)) * TONES_EACH + 1) * 3 + k]!;
  for (let k = 0; k < 3; k++) {
    for (let h = 0; h < 2; h++) GROVES.forEach((g, i) => (out[(h * GROVES.length + i) * 3 + k] = canopy(tones, h, g, k) / LEAF_OF.woods[k]!));
    out[EVERGREEN * 3 + k] = canopy(summer, 0, 'taiga', k) / LEAF_OF.taiga[k]!;
  }
  return out;
}

const cw = (...names: Cover[]) => names.map((n) => `cw${COVERS.indexOf(n)}_`).join(' + ');

/**
 * Each wooded cover's own trees, how often each stands there: their crowns' colour painted on its land past where trees are drawn (`crownsHere`, the owner's
 * rule: what grows the same at every distance, terrain rule 9). Measured on 2026-12-14 at world 3000's test places of each (treePlaces.test.ts's and phase 7's,
 * two tiles each, some 700 to 11,000 trees); a heath's from its rule (treePlaces.ts heathOf: a hawthorn, drawn by the blossoming tree, a birch, a juniper,
 * drawn by the cypress), its place's trees its rainforest neighbours'. A beach's, the few trees it has, as the woods' (CROWNS_FIRST's groups).
 */
export const CROWN_SHARES = {
  taiga: { spruce: 0.87, birch: 0.13 },
  woods: { beech: 0.44, birch: 0.32, oak: 0.19, spruce: 0.05 },
  savanna: { acacia: 0.86, bushTree: 0.14 },
  jungle: { canopyTree: 0.47, palm: 0.38, treeFern: 0.13, giant: 0.02 },
  'evergreen forest': { laurel: 0.75, gum: 0.25 },
  mediterranean: { olive: 0.36, laurel: 0.3, stonePine: 0.24, cypress: 0.1 },
  'heath and moor': { blossom: 0.4, birch: 0.3, cypress: 0.3 },
  'temperate rainforest': { spruce: 0.6, giantFir: 0.34, mossMaple: 0.06 },
  // (Phase 8, from their rule, treePlaces.ts wetTreeOf: each half its cool lands', half its hot ones'; a marsh's and a mangrove's, narrow belts, as the woods'.)
  'swamp forest': { swampCypress: 0.7, canopyTree: 0.2, palm: 0.1 },
  'green ribbon': { poplar: 0.45, willow: 0.25, palm: 0.28, acacia: 0.02 },
} as const satisfies Partial<Record<Cover, Partial<Record<ForestKind, number>>>>;
export const CROWN_COVERS = Object.keys(CROWN_SHARES) as (keyof typeof CROWN_SHARES)[];
const C = CROWN_COVERS.length;
/** Each cover's crowns now (`coverCrowns`): its broadleaves' and its conifers' colour from each height, the north's then the south's; their flowers; its conifers' share. */
export type CoverCrowns = { tones: Float32Array; blooms: Float32Array; firs: Float32Array };
/** A bare crown's colour seen from afar (its leaves' 0.16, 0.22, 0.1): its branches, grey-brown. */
export const BARE_CROWN = [0.17, 0.15, 0.13] as const;
const meanOf = (l: LookNow) => [0, 1, 2].map((k) => (l.toneA[k]! + l.toneB[k]!) / 2);
/**
 * Each cover's crowns now, from its trees' own (`crowns`, Forest's: their pictures in full leaf) by how often each stands there (CROWN_SHARES) and how much of a
 * picture it covers, each as its species' year has it now (`looks`, the north's and the south's: treeYear.ts forestLooks), its bare boughs where its leaves are gone; their
 * flowers' colour and share; its conifers' share. Worked out once a season's beat (forest.ts).
 */
export function coverCrowns(crowns: Crowns, looks: readonly [Record<ForestKind, LookNow>, Record<ForestKind, LookNow>], out: CoverCrowns = { tones: new Float32Array(2 * C * 2 * CROWN_VIEWS * 4), blooms: new Float32Array(2 * C * 4), firs: new Float32Array(C) }): CoverCrowns {
  const { kinds, areas } = crowns;
  CROWN_COVERS.forEach((cover, ci) => {
    const shares = Object.entries(CROWN_SHARES[cover]) as [ForestKind, number][];
    const w = shares.map(([n, s]) => s * (areas?.[FOREST_KINDS.indexOf(n)] ?? 0));
    const all = w.reduce((a, b) => a + b, 0);
    out.firs[ci] = all ? shares.reduce((a, [n], j) => a + (CONIFERS.includes(n) ? w[j]! : 0), 0) / all : 0;
    looks.forEach((of, h) => {
      for (let g = 0; g < 2; g++)
        for (let v = 0; v < CROWN_VIEWS; v++) {
          const sum = [0, 0, 0, 0];
          shares.forEach(([n], j) => {
            if (CONIFERS.includes(n) !== (g === 1) || !w[j] || !kinds) return;
            const k = FOREST_KINDS.indexOf(n);
            const tint = meanOf(of[n]), on = of[n].leaves;
            // (Their light's mean, tree by tree: their squares'.)
            for (let c = 0; c < 3; c++) sum[c]! += w[j]! * (on * kinds[(k * CROWN_VIEWS + v) * 4 + c]! * tint[c]! + (1 - on) * BARE_CROWN[c]!) ** 2;
            sum[3]! += w[j]!;
          });
          // (None of its kinds of that group: the woods' as they are, its share none.)
          const tone = sum[3] ? sum.slice(0, 3).map((t) => Math.sqrt(t / sum[3]!)) : crowns.tones.slice(4 * ((g ? 0 : CROWN_VIEWS) + v), 4 * ((g ? 0 : CROWN_VIEWS) + v) + 3);
          out.tones.set([...tone, 0], (((h * C + ci) * 2 + g) * CROWN_VIEWS + v) * 4);
        }
      let [r, gr, b, share] = [0, 0, 0, 0];
      shares.forEach(([n], j) => {
        const [br, bg, bb, ba] = of[n].bloom;
        const k = (w[j]! * ba) / Math.max(all, 1e-9);
        [r, gr, b, share] = [r + k * br, gr + k * bg, b + k * bb, share + k];
      });
      out.blooms.set(share ? [r / share, gr / share, b / share, share] : [1, 1, 1, 0], (h * C + ci) * 4);
    });
  });
  return out;
}
/**
 * Each wooded cover's crowns from straight above over its canopy's own tone (cover.ts tonesNow), for what has no pictures of its trees to read them off: the planet viewer
 * (system/surface.ts). As the game had them in its summer, read on 2026-12-16 (world 3000's north); any other's the woods'. And a fir's, its woods' firs' (cover.ts firShare).
 */
export const CROWNS_OVER: Partial<Record<Cover, readonly [number, number, number]>> = {
  taiga: [0.94, 0.78, 0.88],
  woods: [1.3, 1.08, 1.22],
  savanna: [1.26, 0.9, 1.22],
  jungle: [1.18, 1.04, 0.93],
  'evergreen forest': [0.92, 0.77, 1.01],
  mediterranean: [1.12, 0.81, 1.05],
  'heath and moor': [1.18, 1.01, 1.08],
  'temperate rainforest': [1.06, 0.78, 0.75],
  'swamp forest': [1.84, 1.58, 1.17],
  'green ribbon': [1.41, 1.11, 1.18],
};
export const FIR_CROWN = [0.17, 0.225, 0.12] as const;
/** The wooded covers with no trees of their own listed (a beach's): painted as the woods' groups. */
const OTHER_WOODS = COVERS.filter((c) => WOODED[c] > 0 && !(CROWN_COVERS as readonly string[]).includes(c));
/**
 * GLSL, the land's (glTrial.ts): its woods painted as their trees are seen (`crownsHere`: how many firs are among them there, then their colour, their light).
 * After cover.ts COVER_GLSL (its shares), LIT_BY_GLSL.
 */
export const CANOPY_GLSL = `
uniform vec4 u_crowns[${2 * CROWN_VIEWS}];
uniform vec2 u_crownWays[${2 * CROWN_VIEWS}];
// Every wood's leaves now (leavesNow): a fir's the last.
uniform vec3 u_leaves[${EVERGREEN + 1}];
// Each wooded cover's own trees' crowns now (coverCrowns, CROWN_COVERS' order): their broadleaves' and conifers' colour from each height, the north's then
// the south's; their flowers' colour and share; its conifers' share. And how much of the north's a place has (the land's, glTrial.ts).
uniform vec4 u_coverCrowns[${2 * C * 2 * CROWN_VIEWS}];
uniform vec4 u_coverBlooms[${2 * C}];
uniform float u_coverFirs[${C}];
float crownNorth_ = 1.0;
// The eye's height over the level there (its sine); how many firs among its trees; its crowns' colour; how much of what is painted there is crowns.
float crownUp_ = 0.0;
float firs_ = 0.0;
vec3 crown_ = vec3(0.0);
float canopy_ = 0.0;
// How much of the place is wooded covers' (none: its crowns have no colour); its crowns' light.
float crownedBy_ = 0.0;
vec3 crownLit_ = vec3(0.0);
vec4 crownTone(int g) {
  float x = crownUp_ * ${f(CROWN_VIEWS - 1)};
  int i = min(int(x), ${CROWN_VIEWS - 2});
  return mix(u_crowns[g + i], u_crowns[g + i + 1], x - float(i));
}
vec3 coverCrown(int cover, int g) {
  float x = crownUp_ * ${f(CROWN_VIEWS - 1)};
  int i = min(int(x), ${CROWN_VIEWS - 2});
  int n = (cover * 2 + g) * ${CROWN_VIEWS} + i, s = n + ${2 * C * CROWN_VIEWS};
  return mix(mix(u_coverCrowns[s].rgb, u_coverCrowns[s + 1].rgb, x - float(i)), mix(u_coverCrowns[n].rgb, u_coverCrowns[n + 1].rgb, x - float(i)), crownNorth_);
}
vec4 coverBloom(int cover) { return mix(u_coverBlooms[cover + ${C}], u_coverBlooms[cover], crownNorth_); }
vec2 crownWay(int g) {
  float x = crownUp_ * ${f(CROWN_VIEWS - 1)};
  int i = min(int(x), ${CROWN_VIEWS - 2});
  return mix(u_crownWays[g + i], u_crownWays[g + i + 1], x - float(i));
}
// Two colours side by side, too small to tell apart (k: the second's share): their light's mean, not their screen's numbers', darker by far where one is dark.
vec3 among(vec3 a, vec3 b, float k) { return sqrt(mix(a * a, b * b, k)); }
// Its crowns' colour: as many firs as its woods have there (firs: cover.ts firShare; the taiga's TAIGA_FIRS), stand by stand (groves: the noise there; three
// trees in four their stand's kind, treePlaces.ts ONE_KIND), lost into their share as a pixel grows too big to see them (fine 1 to 0); none in the jungle
// and the savanna (treePlaces.ts kindOf).
float firsBy(float share, float groves, float fine) {
  float stood = 1.0 - smoothstep(share - 0.02, share + 0.02, smoothstep(${ONE_KIND.even.map(f).join(', ')}, groves));
  return mix(share, ${f(1 - ONE_KIND.mixed)} * stood + ${f(ONE_KIND.mixed)} * share, fine);
}
// Each wooded cover its own trees (CROWN_SHARES, coverCrowns), in their own colours now, its flowers over them.
vec3 crownsHere(float firs, float groves, float fine) {
  float some = firsBy(clamp(firs, ${FIRS.few}, ${1 - FIRS.few}), groves, fine);
  vec3 broad = vec3(0.0), con = vec3(0.0), bloom = vec3(0.0);
  float all = 0.0, fir = 0.0, blooms = 0.0;
${CROWN_COVERS.map((c, i) => `  { float w = ${cw(c)}; if (w > 0.0) { float s = ${c === 'taiga' ? `firsBy(${f(TAIGA_FIRS)}, groves, fine)` : c === 'woods' ? 'some' : `u_coverFirs[${i}]`}; vec3 b_ = coverCrown(${i}, 0), c_ = coverCrown(${i}, 1); broad += w * (1.0 - s) * b_ * b_; con += w * s * c_ * c_; fir += w * s; all += w; vec4 b = coverBloom(${i}); bloom += w * b.a * b.rgb * b.rgb; blooms += w * b.a; } }`).join('\n')}
${OTHER_WOODS.length ? `  { float w = ${cw(...OTHER_WOODS)}; vec3 b_ = coverCrown(${CROWN_COVERS.indexOf('woods')}, 0), c_ = coverCrown(${CROWN_COVERS.indexOf('woods')}, 1); broad += w * (1.0 - some) * b_ * b_; con += w * some * c_ * c_; fir += w * some; all += w; }` : ''}
  crownedBy_ = all;
  all = max(all, 1e-4);
  firs_ = fir / all;
  // (Their light's mean, as among's: summed as their squares.)
  crown_ = (broad + con) / all;
  crown_ = sqrt(mix(crown_, bloom / max(blooms, 1e-4), blooms / all));
  return crown_;
}
// Their light, over their colour: as a far tree is lit (forest.ts dotFs), by its crown's mean face to the eye (way: from the eye there; sun: the way to it), as
// the ground there has its axes.
vec3 crownLight(vec3 way, vec3 sun, float open_) {
  float ao = mix(crownTone(${CROWN_VIEWS}).a, crownTone(0).a, firs_);
  vec2 n = mix(crownWay(${CROWN_VIEWS}), crownWay(0), firs_);
  float flat_ = sqrt(max(1e-4, 1.0 - crownUp_ * crownUp_));
  float to = -dot(way, sun);
  float facing = n.x * (sun.y - crownUp_ * to) / flat_ + n.y * to;
  // (Their faces round, not one flat: some turned more to the sun than the whole, some less.)
  float d = (litFacing(0.8 * facing - 0.4, 1.0) + litFacing(0.8 * facing, 1.0) + litFacing(0.8 * facing + 0.4, 1.0)) / 3.0;
  return richer(litLight(crown_, d, n.x * flat_ + n.y * crownUp_, 1.0, ao, max(-to, 0.0), open_)) / max(crown_, vec3(0.02));
}`;
