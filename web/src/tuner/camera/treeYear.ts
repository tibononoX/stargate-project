// The forest's trees through their year: each kind's look now, its species' own (worldTrees.ts; trees/species.ts `lookOf`): its leaves opening, turning and gone by the warmth and the water of
// where it grows, in its own colours, its north's and its south's half a year apart. No longer a tint against its woods' paint (docs/seeded-trees-plan/09): the land painted as woods far off
// takes its colour from the trees (canopy.ts coverCrowns). Read by the forest's models, a draw a kind, and by its impostors, a tree at a time (camera/forest.ts). Pure.
import { KINDS, type Look } from '../trees/kinds.ts';
import { inWorld } from '../trees/pigment.ts';
import { lookOf } from '../trees/species.ts';
import { FOREST_KINDS, type ForestKind } from './treePlaces.ts';
import type { WorldTrees } from './worldTrees.ts';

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

const meanTone = (l: LookNow): V3 => mix3(l.toneA, l.toneB, 0.5);
const still = (l: Look): LookNow => lookNow([l, l, l, l], 0);
/** How long the small blossoming trees stand in flower, of their year: their flowers before their leaves, on their buds; how many of their leaves' places are flowers at the most. */
const FLOWERS = { middle: 0.02, wide: 0.055, share: 0.5 } as const;
const LEAF: V3 = [0.228, 0.353, 0.173];

/**
 * Each kind's look at `phase` (0 its spring's equinox, a quarter its summer's middle, as warm as it gets): its species' own; a kind the world has not, nothing that is ever read; the two that are
 * no trees (worldTrees.ts HAND_MADE), their makers' year in their world's pigment. The blossoming tree's flowers in its world's colour (forms.ts).
 */
export function forestLooks(phase: number, trees: WorldTrees | null, blossom: readonly [number, number, number] = [0.93, 0.91, 0.86]): Record<ForestKind, LookNow> {
  const tint = trees ? inWorld(LEAF, trees.world).map((v, k) => v / LEAF[k]!) : [1, 1, 1];
  return Object.fromEntries(
    FOREST_KINDS.map((n) => {
      const own = trees?.species[n];
      if (!own) {
        const l = lookNow(KINDS[n].year, phase);
        return [n, { ...l, toneA: l.toneA.map((v, k) => v * tint[k]!) as V3, toneB: l.toneB.map((v, k) => v * tint[k]!) as V3 }];
      }
      const look = still(lookOf(own, phase));
      if (n !== 'blossom') return [n, look];
      const off = Math.abs(((((phase - FLOWERS.middle + 0.5) % 1) + 1) % 1) - 0.5) / FLOWERS.wide, share = FLOWERS.share * Math.max(0, 1 - off * off);
      return [n, { ...look, bloom: [...blossom, share], buds: share > 0 ? 1 : 0 }];
    }),
  ) as Record<ForestKind, LookNow>;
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

/** The impostors' looks: for each kind, its north's then its south's, its mean tone and how many of its leaves are on it. 2 × kinds × 4 numbers. */
export function impostorLooks(north: Record<ForestKind, LookNow>, south: Record<ForestKind, LookNow>, out: Float32Array = new Float32Array(FOREST_KINDS.length * 8)): Float32Array {
  FOREST_KINDS.forEach((name, i) => [north, south].forEach((looks, h) => out.set([...meanTone(looks[name]), looks[name].leaves], (i * 2 + h) * 4)));
  return out;
}
