// The plants among what lies round the eye (things.ts PLANTS: bushes, ferns, flowers, berry shrubs, lichen, cushions, dead wood), their year as the forest's
// trees have theirs (treeYear.ts): each kind's look now in each half of the planet, for its models (plantsGlsl.ts, a draw a kind) and for its pictures far off
// (thingsGlsl.ts speckVs, u_plantLooks). The biomes plan's phase 2. Pure.
import { KINDS as FLORA, type Look } from '../trees/kinds.ts';
import { LEAVES, MAT, STRIDE } from '../trees/make.ts';
import { lookNow, type LookNow } from './treeYear.ts';
import type { Forms } from './forms.ts';
import { isPlant, KINDS, PLANTS, plantOf, type Plant } from './things.ts';

type V3 = [number, number, number];
/** The flowers' heads (glTrees.ts FLORA_GLSL `head`): coloured by their year, not leaves. */
const HEADS: readonly number[] = [MAT.cup, MAT.spike, MAT.umbel, MAT.globe];
/** Those whose pictures far off are seen only while they flower, as much as they then do. */
export const FLOWERING: readonly Plant[] = ['yellow', 'orange', 'white', 'spike'];
/** A bare plant's twigs far off. */
export const BARE_TWIGS: readonly [number, number, number] = [0.3, 0.26, 0.22];

const means = new Map<Plant, V3>();
/** The mean of a plant's leaves' colours as its corners have them, by their area: its leaves far off, before its year tints them. */
export function meanLeafOf(kind: Plant): readonly [number, number, number] {
  let mean = means.get(kind);
  if (mean) return mean;
  const m = plantOf(kind).full;
  const sum = [0, 0, 0, 0];
  for (let i = 0; i < m.length; i += 3 * STRIDE) {
    const mat = Math.round(m[i + 9]!);
    if (!LEAVES.includes(mat) || HEADS.includes(mat)) continue;
    const at = (k: number, c: number) => m[i + k * STRIDE + c]!;
    const [u, v] = [[0, 1, 2].map((c) => at(1, c) - at(0, c)), [0, 1, 2].map((c) => at(2, c) - at(0, c))] as [number[], number[]];
    const area = 0.5 * Math.hypot(u[1]! * v[2]! - u[2]! * v[1]!, u[2]! * v[0]! - u[0]! * v[2]!, u[0]! * v[1]! - u[1]! * v[0]!);
    for (let c = 0; c < 3; c++) sum[c]! += area * (at(0, c + 6) + at(1, c + 6) + at(2, c + 6)) / 3;
    sum[3]! += area;
  }
  means.set(kind, (mean = sum[3] ? ([0, 1, 2].map((c) => sum[c]! / sum[3]!) as V3) : [0.3, 0.4, 0.2]));
  return mean;
}

/** Which of a world's flowers' colours each flowering plant takes (forms.ts BLOOMS: the globe flowers' and the spikes' one, their drifts one colour). */
const BLOOM_OF: Partial<Record<Plant, keyof Forms['blooms']>> = { yellow: 'cup', orange: 'globe', white: 'umbel', spike: 'globe' };
/** Its year, its flowers in its world's colour (`blooms`: forms.ts; none: the flora's). */
function yearOf(kind: Plant, blooms?: Forms['blooms']): readonly Look[] {
  const year: readonly Look[] = FLORA[PLANTS[kind]].year;
  const of = BLOOM_OF[kind];
  return blooms && of ? year.map((l) => (l.bloom ? { ...l, bloom: { ...l.bloom, colour: [...blooms[of]] as [number, number, number] } } : l)) : year;
}
/** The look its picture is painted in: its year's most in flower, else its summer's. */
export function pictureLook(kind: Plant, blooms?: Forms['blooms']): Look {
  const year = yearOf(kind, blooms);
  return year.reduce((best, l) => ((l.bloom?.share ?? 0) > (best.bloom?.share ?? 0) ? l : best), year[1]!);
}

/** Each plant's look at `phase` of its year (0 its spring's equinox). */
export function plantLooks(phase: number, blooms?: Forms['blooms']): Record<Plant, LookNow> {
  return Object.fromEntries((Object.keys(PLANTS) as Plant[]).map((k) => [k, lookNow(yearOf(k, blooms), phase)])) as Record<Plant, LookNow>;
}

/**
 * Their pictures' looks, four numbers each, a kind's north's then its south's (KINDS' order; 1 but for a plant): its leaves' colour now, bare as many as have
 * fallen; whether it is seen (a flower while it flowers, as much as its year's most).
 */
export function speckLooks(north: Record<Plant, LookNow>, south: Record<Plant, LookNow>, out: Float32Array = new Float32Array(KINDS.length * 8)): Float32Array {
  KINDS.forEach((k, i) => {
    for (const [h, looks] of [[0, north], [1, south]] as const) {
      const o = (i * 2 + h) * 4;
      if (!isPlant(k)) {
        out.set([1, 1, 1, 1], o);
        continue;
      }
      const [l, mean] = [looks[k], meanLeafOf(k)];
      for (let c = 0; c < 3; c++) out[o + c] = BARE_TWIGS[c]! + (mean[c]! * 0.5 * (l.toneA[c]! + l.toneB[c]!) - BARE_TWIGS[c]!) * l.leaves;
      const most = Math.max(...(FLORA[PLANTS[k]].year as readonly Look[]).map((y) => y.bloom?.share ?? 0));
      out[o + 3] = FLOWERING.includes(k) && most > 0 ? Math.min(1, l.bloom[3] / most) : 1;
    }
  });
  return out;
}
