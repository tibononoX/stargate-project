// A conifer in whorls, grown from numbers (docs/seeded-trees-plan/08-every-kind-of-tree.md): one straight stem, each year a ring of boughs, long low down and short at its top, a few
// small ones between; each bough a curve (near the top it rises, half way it is level, low down it sags, its last metre turned up), side twigs along it, spread flat to
// either side or hanging from it as a comb's teeth. After photographs of spruces, firs and larches (docs/flora/06, `spruce` "Built", `larch`). Its skeleton alone, as growth.ts's: its wood, its
// ages and its breaks are any tree's. Pure.
import { add, cross, finished, mul, stream, unit, type Genes, type Node, type Skeleton, type V3 } from './growth.ts';

/** A spire's own numbers; its height, its width at its foot, its bare stem, its trunk are its genes' (growth.ts). */
export type Spire = {
  /** Between two rings, m; how many boughs in one; how many small ones between two rings, for each of theirs. */
  gap: number;
  many: number;
  between: number;
  /** How its boughs leave the stem at its foot and at its top, radians over level; how much they sag by the metre; how far their ends turn up. */
  low: number;
  high: number;
  sag: number;
  tips: number;
  /** Its outline: 1 a straight cone, less a fuller one, more a thin spike. */
  taper: number;
  /** How far its twigs hang (0 flat to either side, 1 straight down); how ragged it is (0 a drawn cone, 1 a storm's leavings). */
  hang: number;
  ragged: number;
};

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export function growSpire(seed: number, g: Genes, s: Spire): Skeleton {
  const r = stream(seed, 7), N: Node[] = [];
  const joint = (p: V3, way: V3, parent: number, order: number) => N.push({ p, way, parent, order, born: 0, main: -1, sides: [], tip: true, buds: [], dead: false, q: 0, lit: 0, ends: 0 }) - 1;
  const on = (parent: number, p: V3, way: V3, order: number, main: boolean) => {
    const i = joint(p, way, parent, order);
    if (main) N[parent]!.main = i;
    else N[parent]!.sides.push(i);
    N[parent]!.tip = false;
    return i;
  };
  const half = g.wide / 2, y0 = Math.max(0.12, g.tall * g.base), crown = g.tall - y0;
  /** How long a bough is there, `t` up its crown: a little less at its foot, where the light is gone. */
  const reach = (t: number) => half * (1 - t) ** s.taper * (0.78 + 0.22 * Math.min(1, t / 0.16)) + 0.05 * half;
  const bent = r() * 6.28;

  // A bough from a joint of the stem: so long, so many twigs.
  const bough = (from: number, t: number, a: number, long: number, thin: boolean) => {
    const up0 = lerp(s.low, s.high, t ** 0.85) + 0.16 * (r() - 0.5), n = Math.max(2, Math.min(7, Math.round(long / 0.42))), step = long / n, turn = 0.16 * (r() - 0.5);
    let [at, p] = [from, N[from]!.p];
    for (let k = 1; k <= n; k++) {
      const u = k / n, up = up0 - s.sag * long * Math.sin(Math.min(1, u * 1.15) * 1.9) * 0.5 + s.tips * Math.max(0, (u - 0.55) / 0.45) ** 1.5, b = a + turn * k;
      const way: V3 = [Math.cos(b) * Math.cos(up), Math.sin(up), Math.sin(b) * Math.cos(up)];
      p = add(p, mul(way, step));
      if (p[1] < 0.12) p = [p[0], 0.12, p[2]];
      at = on(at, p, way, 1, k > 1);
      // Its twigs, to both sides, longest along its middle: the inner ones gone on an old bough, its stalk bare there.
      if (k === n || (thin && k < n - 1) || u < 0.16 + 0.25 * s.ragged * r()) continue;
      const side = unit(cross(way, [0, 1, 0]));
      for (const way2 of [-1, 1]) {
        if (r() < 0.06 + 0.25 * s.ragged) continue;
        const l = long * lerp(0.46, 0.16, Math.abs(u - 0.36) / 0.64) * (0.75 + 0.5 * r()), fold = s.hang * (0.75 + 0.4 * r()) * 1.35, open = 0.95 - 0.25 * u;
        const out = add(mul(way, Math.cos(open)), mul(add(mul(side, way2 * Math.cos(fold)), [0, -Math.sin(fold), 0]), Math.sin(open)));
        const end = add(p, mul(unit(out), Math.min(1.25, Math.max(0.16, l))));
        on(at, [end[0], Math.max(0.08, end[1]), end[2]], unit(out), 2, false);
      }
    }
  };

  let at = joint([0, 0, 0], [0, 1, 0], -1, 0), y = 0;
  const straight = (to: number): V3 => {
    const u = to / g.tall, b = g.crook * 0.5 * g.tall * Math.sin(2.6 * u) * 0.12;
    return [Math.cos(bent) * b + (r() - 0.5) * 0.02, to, Math.sin(bent) * b + (r() - 0.5) * 0.02];
  };
  const climb = (to: number) => {
    while (y < to - 1e-6) {
      const next = Math.min(to, y + 0.75);
      at = on(at, straight(next), [0, 1, 0], 0, true);
      y = next;
    }
  };
  climb(y0);
  for (let ring = 0, to = y0; ; ring++) {
    const t = (to - y0) / crown;
    if (t > 0.965) break;
    climb(to);
    const turn = ring * 2.4 + r() * 0.5, long = reach(t), many = Math.max(3, Math.round(s.many + (r() - 0.5) * 1.6));
    for (let k = 0; k < many; k++) {
      if (r() < (0.04 + 0.3 * s.ragged) * (1.3 - t)) continue;
      bough(at, t, turn + (6.28 * (k + 0.3 * (r() - 0.5))) / many, long * (1 + (0.2 + 0.5 * s.ragged) * (r() - 0.5) * 1.4), false);
    }
    const gap = s.gap * lerp(1, 0.62, t) * (0.85 + 0.3 * r());
    if (t < 0.9 && s.between > 0) {
      climb(to + gap * 0.5);
      for (let k = 0; k < many; k++) if (r() < s.between) bough(at, t, turn + 0.6 + (6.28 * (k + r())) / many, long * (0.32 + 0.3 * r()), true);
    }
    to += gap;
  }
  climb(g.tall);
  return { ...finished(N, g, 1), twigs: 2 };
}

/** What is wrong with a grown spire, in words. */
export function spireFaults(t: Skeleton, g: Genes): string[] {
  const out: string[] = [];
  if (t.ends < 40) out.push('hardly any boughs');
  if (t.top < 0.9 * g.tall || t.top > 1.15 * g.tall) out.push('not its height');
  if (t.reach < 0.6) out.push('too narrow');
  return out;
}
