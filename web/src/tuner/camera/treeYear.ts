// The forest's trees through their year (the biomes plan's phase 2: "leaves in their own colour each season with the paint under them, bare branches
// in winter"): each kind's look now (trees/kinds.ts `year`, its four moments), blended between them as its year goes, its north's and its south's. Its
// leaves' tint is its own against the woods' (the same moment's mean of the forest's broadleaves): the covers' paint (cover.ts tonesNow, canopy.ts
// leavesNow) keeps the woods' colour near and far, and each kind turns its own way within it. Read by the forest's models, a draw a kind, and by its
// impostors, a tree at a time (camera/forest.ts). Pure.
import { KINDS, type Look } from '../trees/kinds.ts';
import { VARIANTS } from '../trees/make.ts';
import { FOREST_KINDS, LEAFLESS, OWN_TINT, TURNING, type ForestKind } from './treePlaces.ts';

type V3 = [number, number, number];
/** A look as the shaders read it: its two tones, how many of its leaves are on it, its flowers and its fruit (colour and share), whether they are its buds. */
export type LookNow = { toneA: V3; toneB: V3; leaves: number; bloom: [number, number, number, number]; fruit: [number, number, number, number]; buds: number };

const mix = (a: number, b: number, t: number) => a + (b - a) * t;
const mix3 = (a: readonly number[], b: readonly number[], t: number): V3 => [mix(a[0]!, b[0]!, t), mix(a[1]!, b[1]!, t), mix(a[2]!, b[2]!, t)];
/** A flower or a fruit blended: its colour the one there is (or both blended), its share each side's (none where it has none). */
const bit = (a: Look['bloom'], b: Look['bloom'], t: number): [number, number, number, number] => {
  const [ca, cb] = [a?.colour ?? b?.colour ?? [1, 1, 1], b?.colour ?? a?.colour ?? [1, 1, 1]];
  return [...mix3(ca, cb, t), mix(a?.share ?? 0, b?.share ?? 0, t)];
};

/**
 * Its look at `phase` of its year: 0 its spring's equinox, a quarter its summer's solstice, a half its autumn's equinox (its four moments, kinds.ts
 * SEASONS, `cold`), each moment's look blended into the next's.
 */
export function lookNow(year: readonly Look[], phase: number): LookNow {
  const p = (((phase % 1) + 1) % 1) * 4;
  const k = Math.floor(p) % 4;
  const [a, b, t] = [year[k]!, year[(k + 1) % 4]!, p - Math.floor(p)];
  return {
    toneA: mix3(a.tone[0], b.tone[0], t),
    toneB: mix3(a.tone[1], b.tone[1], t),
    leaves: mix(a.leaves, b.leaves, t),
    bloom: bit(a.bloom, b.bloom, t),
    fruit: bit(a.fruit, b.fruit, t),
    buds: (t < 0.5 ? a : b).onBuds ? 1 : 0,
  };
}

/** The woods' broadleaves: whose mean tint the woods' paint stands for (the blossoming trees at their edges are too few). */
export const BROADLEAVES: readonly ForestKind[] = ['oak', 'beech', 'birch'];
const meanTone = (l: LookNow): V3 => mix3(l.toneA, l.toneB, 0.5);

/**
 * Each kind's look at `phase`, its tones against its woods' mean then; an evergreen's against its own (its paint, the taiga's summer, is its); the larch's
 * its own, as it is (its needles gold in autumn, then gone: its paint is the evergreens').
 */
export function forestLooks(phase: number, blossom?: readonly [number, number, number]): Record<ForestKind, LookNow> {
  const looks = Object.fromEntries(FOREST_KINDS.map((n) => [n, lookNow(KINDS[n].year, phase)])) as Record<ForestKind, LookNow>;
  // (The blossoming tree's flowers in its world's colour: forms.ts.)
  if (blossom) looks.blossom.bloom = [...blossom, looks.blossom.bloom[3]];
  const tones = BROADLEAVES.map((n) => meanTone(looks[n]));
  const mean = [0, 1, 2].map((c) => tones.reduce((s, t) => s + t[c]!, 0) / tones.length);
  for (const n of FOREST_KINDS) {
    const by = TURNING.includes(n) || LEAFLESS.includes(n) ? [1, 1, 1] : OWN_TINT.includes(n) ? meanTone(looks[n]) : mean;
    const l = looks[n];
    l.toneA = [0, 1, 2].map((c) => l.toneA[c]! / Math.max(0.05, by[c]!)) as V3;
    l.toneB = [0, 1, 2].map((c) => l.toneB[c]! / Math.max(0.05, by[c]!)) as V3;
  }
  return looks;
}

/**
 * Each kind's flowers and its fruit now (FOREST_KINDS' order), its north's then its south's: their colour and their share, for its impostors and its dots
 * (YEAR_PIXEL_GLSL: so many of its leaves' pixels flowers, so many fruit, as its models have them, the same moment). 2 × kinds × 8 numbers.
 */
export function kindYears(north: Record<ForestKind, LookNow>, south: Record<ForestKind, LookNow>, out: Float32Array = new Float32Array(FOREST_KINDS.length * 16)): Float32Array {
  FOREST_KINDS.forEach((name, i) => [north, south].forEach((looks, h) => out.set([...looks[name].bloom, ...looks[name].fruit], (i * 2 + h) * 8)));
  return out;
}
/** GLSL: what a kind's year (kindYears, `u_kindYears`, set a draw) makes of one of its leaves' pixels, by its own number `k` (0 to 1): 2 a fruit, 1 a
 * flower, 0 a leaf, -1 fallen; as its models' leaves (trees/glTrees.ts yearOf); `at` its kind's place by its half of the planet, `leaves` how many of
 * its leaves are on it. And the colour of a flower or a fruit, as the models paint them. */
export const YEAR_PIXEL_GLSL = `uniform vec4 u_kindYears[${FOREST_KINDS.length * 4}];
int yearPixel(int at, float k, float leaves) {
  vec4 bloom = u_kindYears[at * 2], fruit = u_kindYears[at * 2 + 1];
  if (k < fruit.a) return 2;
  if (k < fruit.a + bloom.a) return 1;
  return k < leaves ? 0 : -1;
}
vec3 yearColour(int at, int is, float k) { return is == 2 ? u_kindYears[at * 2 + 1].rgb * (0.82 + 0.36 * fract(k * 97.3)) : u_kindYears[at * 2].rgb * (0.86 + 0.2 * fract(k * 61.7)); }
// Its leaves' colour with its flowers and its fruit among them, on the whole, as it is seen from where none is told from the next: each a pixel alone, they were
// white specks over the far crowns (the owner's video, 2026-12-15).
vec3 yearMean(int at, vec3 leaf, float leaves) {
  vec4 bloom = u_kindYears[at * 2], fruit = u_kindYears[at * 2 + 1];
  float on = fruit.a + bloom.a;
  float all = max(max(leaves, on), 1e-3);
  return (leaf * (all - on) + bloom.rgb * bloom.a * 0.96 + fruit.rgb * fruit.a) / all;
}
// How much light is left on a far tree's stem and its boughs, under its own crown (near, the sun's maps shade them).
const float STEM_AO = 0.55;`;

/**
 * The impostors' looks: for each tree of the forest's pool (treePlaces.ts POOL: its names, each in VARIANTS shapes), its north's then its south's,
 * its mean tone (against its woods') and how many of its leaves are on it. 2 × pool × 4 numbers.
 */
export function impostorLooks(north: number, south: number, out: Float32Array = new Float32Array(FOREST_KINDS.length * VARIANTS * 8), blossom?: readonly [number, number, number]): Float32Array {
  const [n, s] = [forestLooks(north, blossom), forestLooks(south, blossom)];
  FOREST_KINDS.forEach((name, i) => {
    for (let v = 0; v < VARIANTS; v++)
      [n, s].forEach((looks, h) => {
        const l = looks[name];
        out.set([...meanTone(l), l.leaves], ((i * VARIANTS + v) * 2 + h) * 4);
      });
  });
  return out;
}
