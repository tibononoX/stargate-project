// A grown skeleton (growth.ts) made a tree: its thick wood one smooth surface, its thin wood tubes, its last shoots twig cards, its leaves cards on them,
// lit a clump at a time, as the hand-made trees' (make.ts). Its middle level from the same skeleton: the same wood coarser, its leaves fewer and bigger.
import { add, cross, dot, mul, stream, sub, unit, type Skeleton, type V3 } from './growth.ts';
import { card, limb, MAT, Mesh, midNow, ownLeaf, treeOf, type Seg, type Tree } from './make.ts';
import { GROWN } from './ageing.ts';
import { barkNumbers, type Bark } from './bark.ts';
import { frondNumbers, fronds, type Frond } from './fronds.ts';
import { leafNumbers, leafOn, sprayFor, type Leaf, type Spray } from './foliage.ts';
import { woodOf, type Wood } from './wood.ts';

/** What a species is made of: its bark (bark.ts), its leaves' two colours, its bare twigs, its leaf (foliage.ts). */
export type Matter = {
  bark: Bark;
  cols: [V3, V3];
  twigCol: V3;
  leaf: Leaf;
  /** Never bare (an evergreen): its end twigs are not drawn, always under its leaves; its leaves have their triangles. */
  kept?: boolean;
  /** Leaves in tufts, in place of any other (a palm's, a tree fern's, a dragon tree's). */
  frond?: Frond;
};
/**
 * The most triangles a tree may have, whatever grew (the owner, 2026-12-16: "we might need a poly limit for each tree"): young, half-grown, grown, old, ancient, dead, ancient dead, in full and at
 * its middle level. Held to by its making: its wood, coarser until it fits its share, then as many leaves as are left, each bigger for those missing.
 */
export const LIMITS = [[3600, 1300], [7200, 2500], [12000, 4000], [15000, 5000], [15000, 5000], [5000, 1800], [7000, 2400]] as const;
const WOOD_SHARE = 0.34;
/** Its twig cards' share of its limit, at most. */
const TWIG_SHARE = 0.16;
/**
 * How big a thing may be drawn at a height, against its size low down: a tree is seen from the ground (the same day: "their bottom part can be more detailed
 * than their top"), so what stands 20 m up is never nearer than 18 m, and as big again looks the same. From above, flying, it is seen from further still.
 */
const coarseAt = (high: number) => Math.min(1.6, Math.max(0.85, 0.85 + (high - 5) / 24));

/** The tree of a skeleton, in full and at its middle level. */
export function treeFrom(t: Skeleton, o: Matter, seed: number, age = GROWN): Tree {
  // (Its thick wood worked out once, for both its levels: full first, as treeOf asks.)
  const once: { wood?: Wood | null } = {};
  const tree = treeOf(() => mesh(t, o, seed, age, once), true, true);
  return { ...tree, leaf: o.frond ? frondNumbers(o.frond) : leafNumbers(o.leaf, sprayOf(t, o), cardFor(t, o)), barks: barkNumbers(o.bark) };
}

function mesh(t: Skeleton, o: Matter, seed: number, age: number, once: { wood?: Wood | null }): Mesh {
  const MID = midNow(), limit = LIMITS[age]![MID ? 1 : 0];
  // Its thin wood, coarser and coarser until it is within its part of the wood's share: at the first try for nearly all. Its thick wood has the rest, folded down to it.
  const share = limit * WOOD_SHARE, m = new Mesh(), long = t.twigs || o.frond ? 0 : cardFor(t, o);
  m.bark = o.bark.col;
  let laid: Laid | null = null, thin = 0;
  for (let coarse = 1; coarse < 80; coarse *= coarse < 4 ? 1.25 : 1.6) {
    laid = layWood(t, MID, coarse, long);
    thin = laid.tubes.reduce((s, u) => s + 2 * (u.pts.length - 1) * u.sides, 0) + 2 * laid.cards.filter((c) => c.bears).length;
    if (thin <= (laid.segs.length ? 0.62 : 1) * share) break;
  }
  wood(m, t, o, seed, MID, laid!, Math.max(MID ? 60 : 180, share - thin), once);
  if (o.frond) fronds(m, t, o.frond, o.cols, seed, MID, limit);
  else (t.twigs ? boughs : leaves)(m, t, laid!.cards, o, stream(seed, 42), MID, limit);
  if (t.joints[0]!.bare) settle(m);
  return m;
}

/**
 * A dead tree's loose ends taken away: a break can cut a thin limb off what bore it, and it then hung in the air (the owner, 2026-12-16: "flying roots"). Its pieces, each of triangles
 * that share corners, reached from the ground on, each from one its box touches; what is never reached goes.
 */
function settle(m: Mesh) {
  const F = 12, T = 3 * F, n = m.out.length / T, ids = new Map<string, number>(), up: number[] = [];
  const root = (i: number): number => {
    while (up[i] !== i) i = up[i] = up[up[i]!]!;
    return i;
  };
  const corner = (o: number) => {
    const key = `${Math.round(m.out[o]! * 1e3)},${Math.round(m.out[o + 1]! * 1e3)},${Math.round(m.out[o + 2]! * 1e3)}`;
    let i = ids.get(key);
    if (i === undefined) ids.set(key, (i = up.push(up.length) - 1));
    return i;
  };
  const of = Array.from({ length: n }, (_, t) => {
    const [a, b, c] = [corner(t * T), corner(t * T + F), corner(t * T + 2 * F)];
    up[root(b)] = root(a);
    up[root(c)] = root(a);
    return a;
  });
  const boxes = new Map<number, number[]>();
  of.forEach((a, t) => {
    const r = root(a), b = boxes.get(r) ?? [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    for (let c = 0; c < 3; c++)
      for (let k = 0; k < 3; k++) {
        const v = m.out[t * T + c * F + k]!;
        b[k] = Math.min(b[k]!, v);
        b[k + 3] = Math.max(b[k + 3]!, v);
      }
    boxes.set(r, b);
  });
  const left = new Set(boxes.keys()), reached = [...left].filter((r) => boxes.get(r)![1]! < 0.1);
  for (const r of reached) left.delete(r);
  for (let r = reached.pop(); r !== undefined && left.size; r = reached.pop()) {
    const a = boxes.get(r)!;
    for (const q of left) {
      const b = boxes.get(q)!;
      if ([0, 1, 2].some((k) => b[k]! > a[k + 3]! + 0.015 || b[k + 3]! < a[k]! - 0.015)) continue;
      left.delete(q);
      reached.push(q);
    }
  }
  if (left.size) m.out = of.flatMap((a, t) => (left.has(root(a)) ? [] : m.out.slice(t * T, (t + 1) * T)));
}

/** A twig card: from where to where, how thick its wood is there, m; whether others leave from it. */
export type TwigCard = { a: V3; b: V3; r: number; bears: boolean };
/** Its wood as it is to be drawn: its thick limbs (one smooth surface), the rest tubes, the thinnest a card each, as each end is; where each joint is on it. */
export type Laid = { segs: Seg[]; tubes: { pts: V3[]; radii: number[]; sides: number }[]; cards: TwigCard[]; on: (V3 | null)[]; cell: number };

/**
 * Every limb laid from its foot on: a bough drawn with fewer bends than it grew with leaves its side shoots behind, so each shoot starts where the wood
 * it is on was drawn, not where it grew (the owner saw them float at the middle level, 2026-12-16). None is ever left out, or what it bears would float,
 * or its twigs be stretched over its place (the spikes they saw next): one too thin for a tube is one flat card from its foot to its end, as thick as it is.
 * `size`: how far a card goes on past its end, for its last leaves. `coarse`: so many times simpler.
 */
export function layWood({ joints, cuts, lies: fallen, twigs, slim }: Skeleton, MID: boolean, coarse: number, size = 0.5): Laid {
  const foot = joints[0]!.r;
  // (Never so coarse a grid that its trunk's own foot is lost in it. As a surface only what is well thicker than that: thinner, it was cut into pieces.)
  // (Finer where it is broken: its splinters are no wider.)
  // (The same at both levels, however simple its thin wood: one surface for both. A seedling's is all thin.)
  const cell = Math.min(foot * 0.55, cuts?.length ? Math.min(0.13, Math.max(0.035, foot * 0.19)) : Math.min(0.15, Math.max(0.045, foot * 0.28)));
  const thin = foot < SEEDLING ? Infinity : Math.max(cell * 1.13, (slim ?? foot) * 0.4);
  const out: Laid = { segs: [], tubes: [], cards: [], on: joints.map(() => null), cell };
  // (How many shoots' ends each joint bears.)
  const ends = joints.map((j) => (j.main < 0 ? 1 : 0));
  for (let i = joints.length - 1; i > 0; i--) ends[joints[i]!.parent]! += ends[i]!;
  let chain = 0;
  joints.forEach((j, i) => {
    if (j.parent >= 0 && joints[j.parent]!.main === i) return;
    const from = j.parent >= 0 ? out.on[j.parent]! : null;
    if (j.parent >= 0 && !from) return;
    const line = j.parent >= 0 ? [j.parent, i] : [i];
    for (let k = i; joints[k]!.main >= 0; ) line.push((k = joints[k]!.main));
    // (A side bough as thick where it leaves as it is after, not as its stem.)
    const rad = (k: number) => (k === 0 && j.parent >= 0 ? j.r * 1.08 : joints[line[k]!]!.r);
    const at = (k: number): V3 => (k === 0 && from ? from : line[k] === 0 && !fallen ? [0, -0.3, 0] : joints[line[k]!]!.p);
    const lies = (k: number, p: V3) => {
      if (k || !from) out.on[line[k]!] = p;
    };
    let k = 0;
    for (; k + 1 < line.length && rad(k + 1) >= thin; k++) {
      out.segs.push({ chain, a: at(k), b: at(k + 1), ra: rad(k), rb: rad(k + 1) });
      lies(k, at(k));
      lies(k + 1, at(k + 1));
    }
    chain++;
    const end = line.length - 1, tip = joints[line[end]!]!;
    const beyond = unit(sub(tip.p, joints[line[end - 1] ?? line[end]!]!.p));
    // A thin one that bears few others: a card, straight from its foot to its end; what leaves it leaves from there.
    if (!k && from && ((twigs && j.order >= twigs) || (rad(0) < (MID ? 0.016 : 0.005) * coarse && ends[i]! <= (MID ? 4 : 2) * coarse))) {
      const way = sub(tip.p, from), long = Math.hypot(...way) || 0.1;
      for (let q = 1; q <= end; q++) out.on[line[q]!] = add(from, mul(way, q / end));
      out.cards.push({ a: from, b: add(from, mul(way, tip.broke ? 1 : 1 + (0.45 * size) / long)), r: rad(0), bears: ends[i]! > 1 });
      return;
    }
    // (A tube's end is a card of its own, from some joints back on it.)
    const tipCard = () => {
      const back = Math.max(0, end - 2), a = out.on[line[back]!] ?? from ?? tip.p;
      if (end && !tip.broke) out.cards.push({ a, b: add(tip.p, mul(beyond, 0.45 * size)), r: rad(back), bears: false });
    };
    let last = end;
    if (MID && last > k + 1 && !tip.sides.length && !tip.broke) last--;
    if (last <= k) return tipCard();
    // (Fewer bends and sides the higher it is.)
    const up = coarseAt(at(k)[1]) * coarse;
    const every = Math.max(1, Math.round(MID ? 4 * coarse : (rad(k) > 0.03 ? 2 : 3) * up));
    const kept: number[] = [];
    for (let q = k; q < last; q += every) kept.push(q);
    // (A snapped one as thick as it is to its last joint, then its blunt end.)
    if (tip.broke && last === end && last > k && kept.at(-1) !== last - 1) kept.push(last - 1);
    kept.push(last);
    for (let n = 1; n < kept.length; n++) {
      const [a, b] = [kept[n - 1]!, kept[n]!], [pa, pb] = [at(a), at(b)];
      for (let q = a; q <= b; q++) lies(q, add(pa, mul(sub(pb, pa), (q - a) / (b - a))));
    }
    // (Begun a little inside the wood it goes on from, so no gap shows.)
    const pts = kept.map(at);
    if (k) pts[0] = add(pts[0]!, mul(sub(at(k - 1), at(k)), 0.3));
    out.tubes.push({ pts, radii: kept.map((q, n) => rad(q) * (n ? 1 : 0.96)), sides: MID ? (rad(k) > 0.09 ? 5 : rad(k) > 0.045 ? 4 : 3) : rad(k) < 0.03 * up ? 3 : rad(k) < 0.06 * up ? 4 : 5 });
    tipCard();
  });
  return out;
}

/** A stem thinner than this at its foot, m, is a tube: a surface that fine was a million cells for a sapling a hand's breadth of wood in all. */
const SEEDLING = 0.035;

/** Its trunk, its roots and its boughs, in so many triangles or so for its thick ones. */
function wood(m: Mesh, t: Skeleton, o: Matter, seed: number, MID: boolean, laid: Laid, most: number, once: { wood?: Wood | null }) {
  for (const { pts, radii, sides } of laid.tubes) limb(m, pts, radii[0]!, radii.at(-1)!, sides, o.bark.col, MAT.bark, 0, 0, () => 0.5, radii);
  if (once.wood === undefined) {
    const segs = [...laid.segs];
    if (segs.length) roots(segs, t.joints[0]!.r, stream(seed, 41), t.lies && { ...t.lies, least: 1.15 * laid.cell });
    once.wood = woodOf(segs, laid.cell, t.cuts);
  }
  once.wood?.lay(m, MAT.bark, MID ? 1 : 0, most);
  if (t.props && !t.lies) props(m, t, o, stream(seed, 46), MID);
}

/**
 * What holds it up where the ground is soft: props arching down from its trunk into the mud (a mangrove's, a screw pine's), or planks, walls of wood from high up its trunk far out over the ground (a
 * jungle giant's), more of them on one side, each winding a little.
 */
function props(m: Mesh, t: Skeleton, o: Matter, r: () => number, MID: boolean) {
  const { stilts, planks } = t.props!, foot = t.slim ?? t.joints[0]!.r, a0 = r() * 6.28;
  /** Its trunk's middle so high. */
  const at = (y: number): V3 => {
    let i = 0;
    while (t.joints[i]!.main >= 0 && t.joints[t.joints[i]!.main]!.p[1] < y) i = t.joints[i]!.main;
    return [t.joints[i]!.p[0], y, t.joints[i]!.p[2]];
  };
  if (stilts > 0)
    for (let k = 0, n = MID ? 6 : 10; k < n; k++) {
      const high = stilts * (0.28 + 0.72 * ((k * 0.618) % 1)), far = 0.35 + high * (0.5 + 0.3 * r()), a = a0 + (6.28 * k) / n + 0.5 * (r() - 0.5), from = at(high), thick = foot * (0.2 + 0.12 * r()), steps = MID ? 3 : 6;
      const pts = Array.from({ length: steps + 1 }, (_, i): V3 => {
        const u = i / steps, x = far * u ** 0.75 * (from[1] > 0 ? 1 : 0);
        return [from[0] + Math.cos(a) * x, high * (1 + 0.1 * Math.sin(Math.PI * u) - u ** 1.9) - (0.25 + 0.45 * far) * u ** 6, from[2] + Math.sin(a) * x];
      });
      limb(m, pts, thick, 0.8 * thick, MID ? 3 : 5, o.bark.col, MAT.bark, 0, 0, () => 0.5);
    }
  if (planks > 0.4)
    for (let k = 0, n = 4 + Math.floor(2 * r()); k < n; k++) {
      // (Deep enough to stand on a slope. A wall: its top edge falls from the trunk in a hollow curve, its two faces as far apart as it is thick.)
      const big = 0.55 + 0.45 * Math.max(0, Math.cos((6.28 * k) / n)) + 0.2 * (r() - 0.5), high = planks * big, far = (0.62 * high + 2 * foot) * (0.65 + 0.7 * r()), thick = 0.035 + 0.03 * Math.min(2, foot), steps = MID ? 3 : 7, a = a0 + (6.28 * k) / n + 0.4 * (r() - 0.5), wind = 0.9 * (r() - 0.5);
      const edge = (i: number): { top: V3; low: V3; side: V3 } => {
        const u = i / steps, b = a + wind * u * u, x = 0.5 * foot + (far - 0.5 * foot) * u, c: V3 = [Math.cos(b) * x, 0, Math.sin(b) * x];
        return { top: [c[0], high * (1 - u) ** 3.1 + 0.16 * (1 - u) + 0.02, c[2]], low: [c[0], -0.3 - 0.45 * x, c[2]], side: [-Math.sin(b), 0, Math.cos(b)] };
      };
      for (let i = 0; i < steps; i++) {
        const [p, q] = [edge(i), edge(i + 1)], w = (i1: number) => thick * (1 - (0.45 * i1) / steps), put = (v: V3, s: V3, k1: number) => add(v, mul(s, k1)), run: V3 = unit(sub(q.top, p.top)), up: V3 = [0, 1, 0];
        for (const s of [-1, 1]) {
          const n1 = mul(p.side, s), n2 = mul(q.side, s);
          m.quad(put(p.top, p.side, s * w(i)), put(p.low, p.side, 1.5 * s * w(i)), put(q.low, q.side, 1.5 * s * w(i + 1)), put(q.top, q.side, s * w(i + 1)), [0, 0], [0, 0], [0, 0], [0, 0], run[1] < 0 ? mul(run, -1) : run, MAT.bark, [n1, n1, n2, n2]);
        }
        m.quad(put(p.top, p.side, -w(i)), put(p.top, p.side, w(i)), put(q.top, q.side, w(i + 1)), put(q.top, q.side, -w(i + 1)), [0, 0], [0, 0], [0, 0], [0, 0], run[1] < 0 ? mul(run, -1) : run, MAT.bark, [up, up, up, up]);
      }
    }
}

/** Its roots, flaring into the ground; a fallen one's (`lies`) torn out with it, more of them, broken short, round its upturned foot, never thinner than `least`, or the grid would leave bits of them in the air. */
function roots(segs: Seg[], r0: number, r: () => number, lies?: { at: V3; up: V3; least: number }) {
  const many = lies ? 10 : 5, up = lies?.up ?? [0, 1, 0], e1 = unit(cross(up, Math.abs(up[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0])), e2 = cross(up, e1);
  const thick = (k: number) => Math.max(lies?.least ?? 0, r0 * (0.46 - (lies ? 0.06 : 0.075) * k));
  const put = (p: V3): V3 => (lies ? add(lies.at, add(add(mul(e1, p[0]), mul(up, p[1])), mul(e2, p[2]))) : p);
  for (let i = 0; i < many; i++) {
    const a = (i / many) * 6.28 + r() * 0.8, out: V3 = [Math.cos(a), 0, Math.sin(a)], far = r0 * (1.7 + (lies ? 1.5 : 0.5) * r());
    const at = (k: number): V3 => {
      const u = k / 4;
      return add(mul(out, r0 * 0.3 + (far - r0 * 0.3) * u), [0, r0 * (lies ? 0.4 * (1 - u) + 0.25 * u * Math.cos(5 * a) : 1.4 * (1 - u) ** 1.5) - (lies ? 0 : 0.12 * u), 0]);
    };
    for (let k = 0; k < 4; k++) segs.push({ chain: 9000 + i, a: put(at(k)), b: put(at(k + 1)), ra: thick(k), rb: thick(k + 1) });
  }
}

/** How long a card is, m: by its shoots' own reach and its leaves. */
function cardFor({ joints }: Skeleton, { leaf }: Matter): number {
  const step = joints[1] ? Math.hypot(...sub(joints[1].p, joints[0]!.p)) : 0.5;
  return Math.min(1, Math.max(0.36, 0.85 * step + 0.9 * leaf.long + 0.2));
}
/** Its spray: each leaf up to twice as long as in life, the smallest more (a crown of real ones would be all gaps, or cost too much). */
const sprayOf = (t: Skeleton, o: Matter): Spray => sprayFor(o.leaf, Math.max(2 * o.leaf.long, 0.085), cardFor(t, o));

/** A crown's masses of leaves: every bough bearing at least so much of its last shoots is one, lit as one round heap (some 12 to 30 a tree). */
const MASS = 1 / 16;
type Heap = { at: V3; n: number; wide: number; tone: number };

/** Its leaves, in flat sprays on its last shoots, lit a mass at a time; its bare twigs there, seen in winter and through its gaps. */
function leaves(m: Mesh, t: Skeleton, all: readonly TwigCard[], o: Matter, r: () => number, MID: boolean, limit: number) {
  const { joints } = t, { leaf } = o;
  const young = joints.flatMap((j, i) => (j.far <= 2 && j.parent >= 0 && !j.bare ? [i] : []));
  if (!young.length) return twigsOn(m, all, o, mul(joints.reduce((s, j) => add(s, j.p), [0, 0, 0] as V3), 1 / joints.length), all.length, MID);
  // Which mass each shoot is in: its bough's, from where that bears enough of them, never its stem's.
  const bears = joints.map(() => 0);
  for (const i of young) bears[i] = 1;
  for (let i = joints.length - 1; i > 0; i--) bears[joints[i]!.parent]! += bears[i]!;
  const enough = young.length * MASS;
  const heaps = new Map<number, Heap>();
  const [lo, hi]: [V3, V3] = [[1e9, 1e9, 1e9], [-1e9, -1e9, -1e9]];
  const on = young.map((i) => {
    let k = i;
    while (bears[k]! < enough && joints[k]!.parent > 0 && (joints[joints[k]!.parent]!.order > 0 || joints[k]!.order === 0)) k = joints[k]!.parent;
    const p = joints[i]!.p, c = heaps.get(k) ?? { at: [0, 0, 0] as V3, n: 0, wide: 0, tone: 0 };
    heaps.set(k, c);
    c.at = add(c.at, p);
    c.n++;
    for (let q = 0; q < 3; q++) [lo[q], hi[q]] = [Math.min(lo[q]!, p[q]!), Math.max(hi[q]!, p[q]!)];
    return c;
  });
  const tones = stream(young.length, 44);
  for (const c of heaps.values()) {
    c.at = mul(c.at, 1 / c.n);
    c.tone = tones();
  }
  young.forEach((i, k) => (on[k]!.wide = Math.max(on[k]!.wide, Math.hypot(...sub(joints[i]!.p, on[k]!.at)))));
  for (const c of heaps.values()) {
    c.wide = Math.max(0.5, c.wide);
    c.at = [c.at[0], c.at[1] - 0.45 * c.wide, c.at[2]];
  }
  const crown = mul(add(lo, hi), 0.5);
  // (A quarter of its crown's skin: a round one's shadow at noon; a column's leaves are up its sides.)
  const span = (hi[0] - lo[0] + hi[2] - lo[2]) / 2 + 1, covers = (Math.PI / 4) * (0.3 * span * span + 0.7 * span * (hi[1] - lo[1] + 1));

  const size = cardFor(t, o), spray = sprayOf(t, o);
  // So many that they lie as deep as its leaves over its ground, six at most, as many wherever they are: bigger and fewer the higher.
  // (A third more than in life: its sprays lie over each other, and a crown one sees through is a drawing of twigs.)
  const layers = Math.min(6, 1.35 * leaf.area);
  // (All its twig cards others leave from; of the rest as many as its share has room for, evenly.)
  const [bearing, bare] = [all.filter((c) => c.bears), all.filter((c) => !c.bears)];
  const room = o.kept ? 0 : Math.max(0, Math.floor((limit * TWIG_SHARE) / 2) - bearing.length), every = Math.max(1, bare.length / Math.max(1, room));
  const twigs = room ? [...bearing, ...bare.filter((_, k) => Math.floor(k / every) !== Math.floor((k - 1) / every))] : bearing;
  // (Never so few that a shoot is seen through: a narrow crown's are soon counted.)
  const want = Math.max(20 * young.length * Math.min(1, layers / 5), (layers * covers) / (leafOn(leaf, spray) * size * size));
  const share = young.map((i) => coarseAt(joints[i]!.p[1]) ** -2);
  const whole = share.reduce((s, k) => s + k, 0);
  const asked = (whole / young.length) * want * (MID ? 0.36 : 1);
  const cards = Math.floor(Math.min((limit - m.out.length / 36 - 2 * twigs.length - 2) / 2, asked));
  const bigger = (MID ? 1.5 : 1) * Math.min(1.35, Math.sqrt(asked / cards));

  const wayOf = (i: number): V3 => unit(sub(joints[i]!.p, joints[joints[i]!.parent]!.p));
  // (How far its short side twigs, too thin to draw, hold its sprays out: half way to the next shoot.)
  const held = 1.25 * Math.hypot(...sub(joints[1]!.p, joints[0]!.p));
  let [pick, till, nth] = [0, share[0]!, 0];
  for (let n = 0; n < cards; n++) {
    // (In turn over all its shoots, evenly along their shares: none bare, none heaped.)
    const along = ((n + r()) * whole) / cards;
    while (pick < young.length - 1 && till < along) {
      till += share[++pick]!;
      nth = 0;
    }
    const i = young[pick]!, j = joints[i]!, heap = on[pick]!, k = nth++;
    const [back, aside, lean, lift, tall, shade] = [r(), r() - 0.5, r() - 0.5, r() - 0.5, r(), r()];
    const L = size * (0.82 + 0.36 * tall) * bigger * coarseAt(j.p[1]);
    // The plane its leaves lie in: near level low down and inside, steeper on top and outside, leaning out; its spray turned about it, out from the bough.
    const from = sub(j.p, crown), far = Math.hypot(from[0], from[2]);
    const high = Math.min(1, Math.max(0, 0.5 * ((j.p[1] - lo[1]) / (hi[1] - lo[1] + 0.1)) + (0.5 * far) / (0.5 * span)));
    const round = Math.atan2(from[2], from[0]) + aside * 1.2;
    const hung = k % 3 === 2;
    const tilt = hung ? 1.25 : ((18 + (leaf.tilt - 18) * high) * Math.PI) / 180 + lean * 0.35;
    const out: V3 = [Math.cos(round), 0, Math.sin(round)];
    const N = unit(add(mul(out, Math.sin(tilt)), [0, Math.cos(tilt), 0]));
    const flat = (v: V3) => unit(sub(v, mul(N, dot(v, N))));
    const w = flat(add(wayOf(i), mul(out, 0.45)));
    const side = cross(N, w);
    // (Straight on at its end, then to one side and the other, fanned; one in three hangs, out and down.)
    const turn = k === 0 ? aside * 0.3 : (k % 2 ? 1 : -1) * (0.4 + 0.75 * back);
    const spread = add(mul(w, Math.cos(turn)), mul(side, Math.sin(turn)));
    const to = unit(add(hung ? flat(add(mul(out, 0.5), [0, -1, 0])) : spread, [0, -(0.06 + 0.7 * leaf.hang), 0]));
    // (Three sprays to a side twig, the twigs round the shoot by the golden angle, the first on its own end.)
    const twig = Math.floor(k / 3), a1 = twig * 2.39996 + i, way = wayOf(i);
    const u = unit(cross(way, Math.abs(way[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
    const reach = twig ? held * (0.55 + 0.45 * ((twig * 0.618) % 1)) : 0;
    // (Out and up from the shoot: the leaves in front, the wood behind them, as a crown is seen; inside and under it as they come.)
    const lies = 0.22 * L * high, off = add(mul(add(add(mul(u, Math.cos(a1)), mul(cross(way, u), Math.sin(a1))), mul(out, 0.35)), reach), [out[0] * lies, 0.75 * lies, out[2] * lies]);
    const foot = add(add(add(j.p, off), mul(sub(joints[j.parent]!.p, j.p), k === 0 ? 0.1 : back)), mul(N, lift * 0.4 * L));
    const a = add(foot, mul(to, -0.06 * L)), tip = add(a, mul(to, L));
    // Its colour mostly its mass's, darker under it.
    const under = Math.min(1, Math.max(0, (sub(mul(add(a, tip), 0.5), heap.at)[1] / heap.wide + 0.35) / 1.1));
    const tone = 0.65 * heap.tone + 0.35 * shade;
    const col = mul(add(mul(o.cols[0], tone), mul(o.cols[1], 1 - tone)), 0.66 + 0.4 * under);
    card(m, [a, tip], () => spray.half * L, () => N, col, ownLeaf(MAT.spray), (p) => unit(add(add(mul(unit(sub(p, heap.at)), 0.8), mul(unit(sub(p, crown)), 0.3)), mul(N, 0.14))));
  }
  twigsOn(m, twigs, o, crown, all.length, MID);
}

/**
 * A spire's needles: a spray on each side twig, lying with its bough where its twigs are spread, edge down where they hang; one after the other along each bough, its last
 * reaching past it; a few round its top. Lit a bough at a time, lighter on its upper side: storeys, not one green cone. Where its share has no room for all, every so
 * many of them, each bigger; where it has more, a second one across the first.
 */
function boughs(m: Mesh, t: Skeleton, all: readonly TwigCard[], o: Matter, r: () => number, MID: boolean, limit: number) {
  const { joints } = t, spray = sprayOf(t, o), living = (j: Skeleton['joints'][number]) => !j.bare && j.order > 0 && j.parent >= 0;
  type Spot = { a: V3; b: V3; N: V3; bough: number; stalk: boolean };
  const spots: Spot[] = [], of = joints.map((_, i) => i), wayTo = (i: number): V3 => unit(sub(joints[i]!.p, joints[joints[i]!.parent]!.p));
  joints.forEach((j, i) => {
    if (j.parent >= 0 && joints[j.parent]!.order > 0) of[i] = of[j.parent]!;
    if (!living(j)) return;
    const from = joints[j.parent]!.p, way = wayTo(i);
    // (The stalk's own: flat along it; a twig's: in the plane it makes with its bough.)
    const stalk = j.order === 1, along = stalk ? ([0, 1, 0] as V3) : cross(way, wayTo(j.parent));
    const up = stalk ? cross(unit(cross(way, along)), way) : along, N = unit(up[1] < 0 ? mul(up, -1) : up);
    // (Its inner third bare of them where the next joint has no twigs: the light is gone there.)
    if (stalk && j.main >= 0 && !j.sides.length) return;
    spots.push({ a: stalk ? from : add(from, mul(sub(j.p, from), 0.05)), b: add(j.p, mul(way, (stalk ? (j.main < 0 ? 0.3 : 0.12) : 0.14) + 0.1 * r())), N, bough: of[i]!, stalk });
  });
  const top = joints.reduce((s, j) => (j.p[1] > s[1] && j.order === 0 ? j.p : s), [0, -1, 0] as V3), bare = joints.some((j) => j.order === 0 && j.bare && j.main < 0);
  if (!bare) for (let k = 0; k < 5; k++) spots.push({ a: sub(top, [0, 0.5 - 0.09 * k, 0]), b: add(top, [0.22 * Math.cos(k * 2.4), 0.05 + 0.06 * k, 0.22 * Math.sin(k * 2.4)]), N: [Math.sin(k * 2.4), 0.2, -Math.cos(k * 2.4)], bough: 0, stalk: true });
  const crown = joints.reduce((s, j) => Math.max(s, j.order > 0 ? Math.hypot(j.p[0], j.p[2]) : 0), 0.5);
  const twigs = all.filter((c) => c.bears), bareOnes = all.filter((c) => !c.bears), room = Math.max(0, Math.floor((limit * TWIG_SHARE) / 2) - twigs.length), every = Math.max(1, bareOnes.length / Math.max(1, room));
  if (room) twigs.push(...bareOnes.filter((_, k) => Math.floor(k / every) !== Math.floor((k - 1) / every)));
  const cards = Math.max(0, Math.floor((limit - m.out.length / 36 - 2 * twigs.length - 2) / 2)), each = cards / Math.max(1, spots.length), bigger = Math.min(1.9, Math.max(1, each < 1 ? 1 / Math.sqrt(each) : 1)), tones = stream(spots.length, 44), tone = new Map<number, number>();
  const put = (s: Spot, roll: number) => {
    const way = unit(sub(s.b, s.a)), long = Math.hypot(...sub(s.b, s.a)) * (0.94 + 0.12 * r()) * (s.stalk ? 1 : 0.5 + 0.5 * bigger), N = unit(add(mul(s.N, Math.cos(roll)), mul(cross(way, s.N), Math.sin(roll)))), b = add(s.a, mul(way, long));
    if (!tone.has(s.bough)) tone.set(s.bough, tones());
    const mid = mul(add(s.a, b), 0.5), out: V3 = unit([mid[0], 0.001, mid[2]]), far = Math.min(1, Math.hypot(mid[0], mid[2]) / crown);
    // (Darker within, and under: a hanging twig by how far it hangs.)
    const col = mul(add(mul(o.cols[0], 0.6 * tone.get(s.bough)! + 0.4 * r()), mul(o.cols[1], 1 - 0.6 * tone.get(s.bough)! - 0.4 * r())), 0.62 + 0.28 * far + 0.16 * Math.max(0, N[1]) - 0.14 * Math.max(0, -way[1]));
    const look = unit(add(add(mul(out, 0.62), [0, 0.5 + 0.25 * N[1], 0]), mul(N, 0.2)));
    card(m, [s.a, b], () => Math.min(0.62, spray.half * 1.06) * long * (s.stalk ? 1 : 0.6 + 0.4 * bigger) * bigger ** 0.5, () => N, col, ownLeaf(MAT.spray), () => look);
  };
  let done = 0;
  spots.forEach((s, k) => {
    if (Math.floor((k + 1) * Math.min(1, each)) === Math.floor(k * Math.min(1, each))) return;
    put(s, 0.5 * (r() - 0.5));
    done++;
  });
  // (As many again as there is room for, each turned round its twig: brushes, not plates.)
  const more = Math.min(cards - done, Math.round(2.4 * spots.length));
  for (let k = 0; k < more; k++) put(spots[Math.floor((((k * 0.618) % 1) * spots.length))]!, (k % 2 ? 1 : -1) * (0.75 + 0.5 * r()));
  twigsOn(m, twigs, o, [0, 0.6 * top[1], 0], all.length, MID);
}

/** Its twigs, last of all (glTrees.ts twigsFrom): each as thick as its wood, whatever its card's length (its number, `k` of a card as long as one is drawn for). */
function twigsOn(m: Mesh, twigs: readonly TwigCard[], o: Matter, crown: V3, salt: number, MID: boolean) {
  const s = stream(salt, 43);
  for (const { a, b, r: thick } of twigs) {
    const long = Math.hypot(...sub(b, a)) || 0.1;
    const up = unit(cross(sub(b, a), [s() - 0.5, s() - 0.5, s() - 0.5]));
    // (Round and thin, they are lit from every side: mostly from above, their own side of the crown a little.)
    const look = unit(add(mul(unit(sub(b, crown)), 0.45), [0, 0.8, 0]));
    const k = Math.min(0.99, Math.max(0.12, (1.5 * thick) / (0.014 * long)));
    card(m, [a, b], () => long * (MID ? 0.46 : 0.4), () => up, o.twigCol, MAT.twig + 0.449 * k, () => look);
  }
}
