// How a patch's trees stand, in numbers (docs/seeded-trees-plan/07-how-they-stand.md): how many to the hectare, storey by storey; how evenly (Clark and Evans's R: the mean
// way to the nearest tree over what chance gives: 1 by chance, over 1 evenly apart, under 1 in clumps); how many stand close by another; how many have their own
// kind for nearest neighbour. To hold a rule to what is measured of real woods. Pure.
import { ANCIENT, isDead } from './ageing.ts';
import type { Stands } from './patch.ts';

export type Measures = { /** Trees a hectare: all, the roof's, under it; ancient, dead. */ many: number; roof: number; under: number; ancient: number; dead: number; /** R of them all, of the roof's alone. */ R: number; roofR: number; /** Of a hundred trees, those with another's trunk within `TOGETHER` m. */ together: number; /** Of a hundred of the roof's, those whose nearest is their own kind; and what chance would give. */ kin: number; chance: number };
/** Two trunks so near stand together, m. */
export const TOGETHER = 3;

/** Of points in a square so wide, those at least `rim` from its sides (what is past the sides is not known). */
export function measuresOf(stands: readonly Stands[], side: number, rim = 15): Measures {
  const hectares = side ** 2 / 1e4, inner = (s: Stands) => Math.max(Math.abs(s.at[0]), Math.abs(s.at[1])) < side / 2 - rim;
  const bins = (of: readonly Stands[]) => {
    const at = new Map<string, Stands[]>();
    for (const s of of) {
      const key = `${Math.floor(s.at[0] / 10)},${Math.floor(s.at[1] / 10)}`;
      at.set(key, [...(at.get(key) ?? []), s]);
    }
    return at;
  };
  /** Each one's nearest among `of`. */
  const nearest = (of: readonly Stands[]) => {
    const at = bins(of);
    return of.filter(inner).map((s) => {
      let [best, far]: [Stands | null, number] = [null, 25];
      const [i, j] = [Math.floor(s.at[0] / 10), Math.floor(s.at[1] / 10)];
      for (let ring = 0; ring <= 2 && far > (ring - 1) * 10; ring++)
        for (let a = -ring; a <= ring; a++)
          for (let b = -ring; b <= ring; b++) {
            if (Math.max(Math.abs(a), Math.abs(b)) !== ring) continue;
            for (const o of at.get(`${i + a},${j + b}`) ?? []) {
              const d = o === s ? Infinity : Math.hypot(o.at[0] - s.at[0], o.at[1] - s.at[1]);
              if (d < far) [best, far] = [o, d];
            }
          }
      return { s, best, far };
    });
  };
  const evenness = (near: readonly { far: number }[], n: number) => (near.length ? (near.reduce((a, x) => a + x.far, 0) / near.length) * 2 * Math.sqrt(n / side ** 2) : 0);
  const roof = stands.filter((s) => !s.under && !isDead(s.age)), all = nearest(stands), top = nearest(roof);
  const share = new Map<number, number>();
  for (const s of roof) share.set(s.who, (share.get(s.who) ?? 0) + 1 / Math.max(1, roof.length));
  return {
    many: stands.length / hectares,
    roof: roof.length / hectares,
    under: stands.filter((s) => s.under).length / hectares,
    ancient: stands.filter((s) => s.age === ANCIENT).length / hectares,
    dead: stands.filter((s) => isDead(s.age)).length / hectares,
    R: evenness(all, stands.length),
    roofR: evenness(top, roof.length),
    together: (100 * all.filter((x) => x.far < TOGETHER).length) / Math.max(1, all.length),
    kin: (100 * top.filter((x) => x.best?.who === x.s.who).length) / Math.max(1, top.length),
    chance: 100 * [...share.values()].reduce((a, v) => a + v * v, 0),
  };
}
