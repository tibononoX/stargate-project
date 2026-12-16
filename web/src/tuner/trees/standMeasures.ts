// How a patch's trees stand, in numbers (docs/seeded-trees-plan/07-how-they-stand.md): how many to the hectare, storey by storey; how evenly (Clark and Evans's R: the mean
// way to the nearest tree over what chance gives: 1 by chance, over 1 evenly apart, under 1 in clumps); how many stand with their crown in another's; how many have their own
// kind for nearest neighbour. To hold a rule to what is measured of real woods. Pure.
import { ANCIENT, isDead } from './ageing.ts';
import type { Stands } from './patch.ts';

export type Measures = { /** Trees a hectare: all, the roof's, under it; ancient, dead. */ many: number; roof: number; under: number; ancient: number; dead: number; /** R of them all, of the roof's alone, of those under it. */ R: number; roofR: number; underR: number; /** Of a hundred trees, those whose crown stands mostly in another's of its own storey: drawn for nothing. */ stacked: number; /** Of a hundred of the roof's, those whose nearest is their own kind; and what chance would give. */ kin: number; chance: number };
/** How much of a smaller crown lies over a wider one, seen from above, their trunks so far apart, 0 to 1. */
export function lapOf(wide: number, small: number, d: number): number {
  if (d >= wide + small) return 0;
  if (d <= wide - small) return 1;
  const a = Math.acos((d * d + small * small - wide * wide) / (2 * d * small)), b = Math.acos((d * d + wide * wide - small * small) / (2 * d * wide));
  return (small * small * (a - Math.sin(2 * a) / 2) + wide * wide * (b - Math.sin(2 * b) / 2)) / (Math.PI * small * small);
}
/** A crown so much in another's stands mostly in it. */
const MOSTLY = 0.7;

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
  const low = stands.filter((s) => s.under);
  const stackedIn = (of: readonly Stands[]) => of.filter((s) => of.some((o) => o !== s && o.reach >= s.reach && lapOf(o.reach, s.reach, Math.hypot(o.at[0] - s.at[0], o.at[1] - s.at[1])) > MOSTLY)).length;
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
    underR: evenness(nearest(low), low.length),
    stacked: (100 * [roof, low].reduce((n, of) => n + stackedIn(of), 0)) / Math.max(1, stands.length),
    kin: (100 * top.filter((x) => x.best?.who === x.s.who).length) / Math.max(1, top.length),
    chance: 100 * [...share.values()].reduce((a, v) => a + v * v, 0),
  };
}
