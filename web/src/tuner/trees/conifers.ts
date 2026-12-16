// Which of a place's species are conifers, of what build, and with what needles (docs/seeded-trees-plan/08-every-kind-of-tree.md): nearly all where the good season is short, one in
// five of a mild wood's, hardly any in the hot wet. Spires in whorls (spruces, firs, larches), pines (a crown grown bud by bud as any broad tree's, brushes of needles at
// its ends; flat-topped on warm open ground), columns of scales (cypresses). Pure.
import type { Needles } from './foliage.ts';
import { stream } from './growth.ts';
import type { Spire } from './spire.ts';
import { meanOf, moistOf, type TreePlace, type WorldMark } from './world.ts';

const clamp = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export type Conifer = {
  as: 'spire' | 'pine' | 'cypress';
  needles: Needles;
  /** Whether it sheds them all for the cold, as a larch does. */
  sheds: boolean;
  /** How high its kind stands there on the whole, m, and its width over that. */
  tall: number;
  slim: number;
  flat: number;
  /** A pine's: its bare stem, a share of its height; how wide its crown, against its height; whether its leader wins to the end. */
  bare: number;
  wide: number;
  led: boolean;
  spire: Spire;
};
/** Of a place's species, how many are conifers. */
export function coniferShare(p: TreePlace): number {
  const mean = meanOf(p.warmth), dry = clamp((0.95 - moistOf(p)) / 0.5);
  return clamp(0.02 + 0.18 * clamp((23 - mean) / 7) + 0.72 * clamp((11 - mean) / 6.5) + 0.12 * dry * clamp((25 - mean) / 8) * clamp((mean - 8) / 5), 0, 0.92);
}
/** A species' conifer, or null: by its own draws. */
export function coniferOf(seed: number, p: TreePlace, mark: WorldMark, gravity: number, open: number, want?: 'spire' | 'larch' | 'pine' | 'cypress'): Conifer | null {
  const r = stream(seed, 24);
  if (r() >= coniferShare(p) && !want) return null;
  const [which, size, slim, long, close, a, b, c, d, e, f, g] = Array.from({ length: 12 }, r) as [number, number, number, number, number, number, number, number, number, number, number, number];
  const mean = meanOf(p.warmth), winter = Math.min(...p.warmth), moist = moistOf(p), cool = clamp((13 - mean) / 9), snow = clamp((3 - winter) / 12), wind = clamp((p.wind - 2.5) / 5.5);
  const wet = clamp(0.66 * Math.sqrt(moist)), warm = clamp((mean + 2) / 25);
  const spires = clamp(0.42 + 0.4 * cool - 0.3 * open * (1 - cool), 0.12, 0.85), cypresses = 0.16 * clamp((mean - 9) / 5) * clamp((1.3 - moist) / 0.4);
  const as = want ? (want === 'larch' ? 'spire' : want) : which < spires ? 'spire' : which < spires + cypresses ? 'cypress' : 'pine';
  // (Larches: some in any cold land, most where winters are hardest, on frozen ground.)
  const sheds = want ? want === 'larch' : as === 'spire' && a < 0.05 + 0.1 * cool + 0.5 * clamp((-8 - winter) / 20);
  const needles: Needles = sheds
    ? { make: 'knot', needle: lerp(0.02, 0.035, long), thick: lerp(0.3, 0.6, close) }
    : as === 'spire'
      ? { make: 'comb', needle: lerp(0.011, 0.028, long), thick: lerp(0.55, 1, close) }
      : as === 'cypress'
        ? { make: 'cord', needle: 0.003, thick: 1 }
        : { make: 'tuft', needle: lerp(0.04, 0.09, long) * lerp(0.8, 1.9, clamp((mean - 8) / 14) * close), thick: lerp(0.4, 0.9, close) };
  const tall = lerp(7, 34, wet ** 0.7 * (0.55 + 0.45 * warm)) * lerp(0.78, 1.28, size) * (1 - 0.35 * wind) * (1 - 0.25 * open) * mark.height;
  return {
    as,
    needles,
    sheds,
    tall,
    slim: as === 'spire' ? lerp(0.2, 0.4, slim) * lerp(1, 0.68, snow) * (1 + 0.35 * open) : 0,
    bare: lerp(0.28, 0.58, slim) * (1 - 0.45 * open),
    wide: lerp(0.3, 0.52, a) * (1 + 0.5 * open),
    led: b < 0.4,
    flat: as === 'pine' && mean > 9 && f < 0.25 + 0.4 * open ? lerp(0.35, 0.85, g) : 0,
    spire: {
      gap: lerp(0.5, 1.05, b) * clamp((tall / 22) ** 0.5, 0.6, 1.25) * (sheds ? 1.1 : 1),
      many: Math.round(lerp(3.6, 6.4, c)),
      between: sheds ? 0.1 : clamp(1.1 * d - 0.25),
      low: lerp(-0.3, 0.12, e),
      high: lerp(0.5, 0.95, g),
      sag: lerp(0.04, 0.17, f) * gravity ** 0.5,
      tips: lerp(0.15, 0.7, c),
      taper: lerp(0.72, 1.12, d),
      hang: clamp(lerp(0, 1, b) * (1 - 0.7 * snow) + (sheds ? 0.15 : 0)),
      ragged: clamp(0.04 + 0.16 * a + 0.22 * wind),
    },
  };
}
