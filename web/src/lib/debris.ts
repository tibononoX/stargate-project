// What a violent world's storm tears loose and throws past (the owner, 2026-12-07: "it's still not enough, not scary, not impressive enough, and
// the gusts need to be more obvious, both in sound and visuals"): leaves, strips of palm frond, twigs, straw, grit, whatever grows or lies there,
// tumbling across the view in front of the gate with each squall, hardly any in the lulls. Heard too (lib/ambience/score.ts TEMPEST_HITS). Nothing
// of it in an ordinary world's gale. Where each is at a moment is worked out here; lib/glDebris.ts draws them, flat and crisp. Pure.
import type { Biome, LandCover, Rgb } from '@stargate/shared';

/** What flies: a leaf, a strip of frond, a twig, a straw, a bit of grit or ice. (Their numbers in the shader.) */
export const DEBRIS_KINDS = ['leaf', 'frond', 'twig', 'straw', 'grit'] as const;
export type DebrisKind = (typeof DEBRIS_KINDS)[number];

/** A world's: what flies there and in what colours (as lit), how much of it (0 to 1), the way the wind blows across the view (-1 or 1), the ground's far edge and the horizon (px). */
export type DebrisLook = { kinds: readonly DebrisKind[]; plant: Rgb; dry: Rgb; stone: Rgb; amount: number; way: -1 | 1; ground: number; horizon: number; view: { width: number; height: number } };

/** The most of them in the air at once, and the numbers of each the shader reads. */
export const MOST_DEBRIS = 72;
export const DEBRIS_NUMBERS = 8;

const FRONDS: readonly DebrisKind[] = ['frond', 'straw', 'leaf', 'twig', 'frond', 'straw', 'leaf'];
const LEAVES: readonly DebrisKind[] = ['leaf', 'leaf', 'twig', 'leaf', 'straw'];
const STRAWS: readonly DebrisKind[] = ['straw', 'straw', 'leaf', 'twig'];
const GRIT: readonly DebrisKind[] = ['grit'];

/** What a storm finds to throw there. */
export const debrisOf = (biome: Biome, cover: LandCover['cover']): readonly DebrisKind[] =>
  biome === 'beach' || biome === 'jungle' ? FRONDS : biome === 'savanna' || biome === 'plains' ? STRAWS : cover === 'forest' ? LEAVES : cover === 'grass' ? STRAWS : GRIT;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
/** A number of its own for each pair of whole ones, 0 to 1. */
const own = (a: number, b: number) => {
  let h = Math.imul(a, 374761393) ^ Math.imul(b, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** The share of them the wind of the moment (`gust`: 1 the mean) sets flying: hardly any in a lull, all in a big squall. */
export const flying = (gust: number) => clamp((gust - 0.9) / 0.6, 0.03, 1);

/** The debris in the air: each one's flight begun or not as its turn came, by the wind then. */
export class Debris {
  private readonly turns = new Int32Array(MOST_DEBRIS).fill(-1);
  private readonly up = new Uint8Array(MOST_DEBRIS);
  readonly numbers = new Float32Array(MOST_DEBRIS * DEBRIS_NUMBERS);

  /**
   * Those in the air at `t` (s), in a wind at `gust` of its mean: how many, their numbers in `numbers`: where (px), half length (px), its turn (radians); how much of its
   * face shows (-1 to 1), its kind, its shade (0.75 to 1.2), how near its middle of the view it is drawn whole (its opacity).
   */
  at(look: DebrisLook, t: number, gust: number): number {
    const { width, height } = look.view;
    let n = 0;
    for (let i = 0; i < MOST_DEBRIS; i++) {
      // How far off (m): most a few metres, a few so near that they flash past.
      const z = 2.6 + 9 * own(i, 1) ** 1.2;
      // (As fast as the eye can still follow: a storm's own 40 m/s would cross the view in two frames.)
      const pace = 1250 + 4300 / z + 500 * own(i, 2);
      const turn = (width + 500) / pace + 0.1 + 0.3 * own(i, 3);
      const x = t / turn + own(i, 4);
      const nth = Math.floor(x) % 65536;
      if (this.turns[i] !== nth) {
        this.turns[i] = nth;
        this.up[i] = own(i + 100, nth) < look.amount * flying(gust) ? 1 : 0;
      }
      if (!this.up[i]) continue;
      const gone = (x - Math.floor(x)) * turn;
      const across = (gone * pace) / (width + 500);
      if (across > 1) continue;
      const of = (k: number) => own(i + 1000 * k, nth);
      // Near the ground it bounds along; higher it rides the eddies.
      const floor = clamp(look.horizon + 1500 / z, look.ground, height + 60);
      const low = of(1) < 0.45;
      const base = low ? floor : floor - (0.15 + 0.85 * of(2)) * 0.85 * height;
      const y = low ? base - (40 + 260 * of(2)) * Math.abs(Math.sin(Math.PI * (across * (1.2 + 2.3 * of(3)) + of(4)))) ** 0.8 * Math.min(1, 4 / z) : base + (30 + 130 * of(3)) * Math.sin(2 * Math.PI * (across * (0.7 + 1.4 * of(4)) + of(5)));
      const kind = look.kinds[Math.floor(of(6) * look.kinds.length) % look.kinds.length]!;
      const metres = { leaf: 0.045, frond: 0.24, twig: 0.17, straw: 0.13, grit: 0.016 }[kind] * (0.7 + 0.8 * of(7));
      const spin = (of(8) < 0.5 ? -1 : 1) * (4 + 12 * of(9)) * (kind === 'frond' || kind === 'twig' ? 0.6 : 1);
      this.numbers.set(
        [look.way > 0 ? -250 + across * (width + 500) : width + 250 - across * (width + 500), y, clamp((metres * 800) / z, 2.5, 85), 6.28 * of(10) + look.way * Math.abs(spin) * gone, Math.cos(6.28 * of(11) + 0.8 * spin * gone), DEBRIS_KINDS.indexOf(kind), 0.75 + 0.45 * of(12), 1],
        n * DEBRIS_NUMBERS,
      );
      n++;
    }
    return n;
  }
}
