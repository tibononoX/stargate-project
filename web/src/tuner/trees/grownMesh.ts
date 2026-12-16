// A grown skeleton (growth.ts) made a tree: its thick wood one smooth surface, its thin wood tubes, its last shoots twig cards, its leaves cards on them,
// lit a clump at a time, as the hand-made trees' (make.ts). Its middle level from the same skeleton: the same wood coarser, its leaves fewer and bigger.
import { add, cross, dot, mul, stream, sub, unit, type Skeleton, type V3 } from './growth.ts';
import { card, limb, MAT, Mesh, midNow, ownLeaf, treeOf, type Seg, type Tree } from './make.ts';
import { skin } from './wood.ts';

/** What a species is made of: its bark, its leaves and their two colours, its bare twigs. */
export type Matter = {
  bark: V3;
  barkMat: number;
  leafMat: number;
  cols: [V3, V3];
  twigCol: V3;
  /** A card of its leaves (nine of them), m long; how much of them over each square metre its crown covers (from above and from the side), m²; how far they hang (0 to 1). */
  leafLong: number;
  thick: number;
  hang: number;
};
/**
 * The most triangles a tree may have, whatever grew (the owner, 2026-12-16: "we might need a poly limit for each tree"): young, grown, old, in full and at
 * its middle level. Held to by its making: its wood, coarser until it fits its share, then as many leaves as are left, each bigger for those missing.
 */
export const LIMITS = [[3600, 1300], [12000, 4000], [15000, 5000]] as const;
const WOOD_SHARE = 0.42;
/** Its twig cards' share of its limit. */
const TWIG_SHARE = 0.035;
/**
 * How big a thing may be drawn at a height, against its size low down: a tree is seen from the ground (the same day: "their bottom part can be more detailed
 * than their top"), so what stands 20 m up is never nearer than 18 m, and as big again looks the same. From above, flying, it is seen from further still.
 */
const coarseAt = (high: number) => Math.min(1.6, Math.max(0.85, 0.85 + (high - 5) / 24));

/** The tree of a skeleton, in full and at its middle level. */
export const treeFrom = (t: Skeleton, o: Matter, seed: number, age = 1): Tree => treeOf(() => mesh(t, o, seed, age), true, true);

function mesh(t: Skeleton, o: Matter, seed: number, age: number): Mesh {
  const MID = midNow(), limit = LIMITS[age]![MID ? 1 : 0];
  // Its wood, coarser and coarser until it is within its share: at the first try for nearly all.
  let m = new Mesh();
  for (let coarse = 1; coarse < 80; coarse *= coarse < 4 ? 1.3 : 1.8) {
    m = new Mesh();
    m.bark = o.bark;
    wood(m, t, o, seed, MID, coarse);
    if (m.out.length / 36 <= limit * WOOD_SHARE) break;
  }
  leaves(m, t, o, stream(seed, 42), MID, limit);
  return m;
}

/** Its trunk, its roots and its boughs; `coarse`: so many times simpler. */
function wood(m: Mesh, t: Skeleton, o: Matter, seed: number, MID: boolean, coarse: number) {
  const { joints } = t;
  const foot = joints[0]!.r;
  // Its wood: what the grid holds one surface, the rest tubes of few sides, bent less often the further out.
  const cell = Math.min(0.15, Math.max(0.045, foot * 0.28)) * (MID ? 1.9 : 1) * Math.sqrt(coarse);
  const thin = Math.max(cell * 1.13, foot * 0.4);
  const segs: Seg[] = [];
  let chain = 0;
  joints.forEach((j, i) => {
    if (j.parent >= 0 && joints[j.parent]!.main === i) return;
    const line = j.parent >= 0 ? [j.parent, i] : [i];
    for (let k = i; joints[k]!.main >= 0; ) line.push((k = joints[k]!.main));
    // (A side bough as thick where it leaves as it is after, not as its stem.)
    const rad = (k: number) => (k === 0 && j.parent >= 0 ? j.r * 1.08 : joints[line[k]!]!.r);
    const at = (k: number): V3 => (line[k] === 0 ? [0, -0.3, 0] : joints[line[k]!]!.p);
    let k = 0;
    for (; k + 1 < line.length && rad(k + 1) >= thin; k++) segs.push({ chain, a: at(k), b: at(k + 1), ra: rad(k), rb: rad(k + 1) });
    chain++;
    // (Its last joint is its twig card's.)
    const last = Math.max(k + 1, line.length - (MID ? 2 : 1));
    if (last >= line.length && line.length - k < 2) return;
    const rest = line.map((_, q) => q).slice(k, last + 1 > line.length ? line.length : last + 1);
    // (Fewer bends and sides the higher it is.)
    const up = coarseAt(at(k)[1]) * coarse;
    const every = MID ? Math.round(4 * coarse) : Math.round((rad(k) > 0.03 ? 2 : 3) * up);
    const kept = rest.filter((_, q) => q === 0 || q === rest.length - 1 || q % every === 0);
    // (The thinnest left to the twig cards: at the middle level, and the more the simpler it must be.)
    if (kept.length < 2 || rad(k) < (MID ? 0.012 : 0.005) * coarse) return;
    // (Begun a little inside the wood it goes on from, so no gap shows.)
    const pts = kept.map(at);
    if (k) pts[0] = add(pts[0]!, mul(sub(at(k - 1), at(k)), 0.3));
    limb(m, pts, rad(k), joints[line[kept.at(-1)!]!]!.r, MID || rad(k) < 0.03 * up ? 3 : rad(k) < 0.06 * up ? 4 : 5, o.bark, o.barkMat, 0, 0, () => 0.5, kept.map((q, n) => rad(q) * (n ? 1 : 0.96)));
  });
  roots(segs, foot, stream(seed, 41));
  skin(m, segs, o.barkMat, cell, MID, coarse);
}

/** Its roots, flaring into the ground. */
function roots(segs: Seg[], r0: number, r: () => number) {
  for (let i = 0; i < 5; i++) {
    const a = (i / 5) * 6.28 + r() * 0.8, out: V3 = [Math.cos(a), 0, Math.sin(a)], far = r0 * (1.7 + 0.5 * r());
    const at = (k: number): V3 => {
      const u = k / 4;
      return add(mul(out, r0 * 0.3 + (far - r0 * 0.3) * u), [0, r0 * 1.4 * (1 - u) ** 1.5 - 0.12 * u, 0]);
    };
    for (let k = 0; k < 4; k++) segs.push({ chain: 9000 + i, a: at(k), b: at(k + 1), ra: r0 * (0.46 - 0.075 * k), rb: r0 * (0.46 - 0.075 * (k + 1)) });
  }
}

/** Its leaves, on its last shoots; its bare twigs there, seen in winter and through its gaps. */
function leaves(m: Mesh, t: Skeleton, o: Matter, r: () => number, MID: boolean, limit: number) {
  const { joints } = t;
  const young = joints.flatMap((j, i) => (j.far <= 2 && j.parent >= 0 && (j.order > 0 || j.far <= 2) ? [i] : []));
  if (!young.length) return;
  // Each shoot's clump: the bough it is on, some joints back; lit round its middle, and a little round the whole crown's.
  const clumpOf = (i: number) => {
    let k = i;
    while (joints[k]!.parent > 0 && joints[k]!.far < 5) k = joints[k]!.parent;
    return k;
  };
  const clumps = new Map<number, { at: V3; n: number }>();
  const [lo, hi]: [V3, V3] = [[1e9, 1e9, 1e9], [-1e9, -1e9, -1e9]];
  const on = young.map((i) => {
    const key = clumpOf(i), p = joints[i]!.p;
    const c = clumps.get(key) ?? { at: [0, 0, 0] as V3, n: 0 };
    clumps.set(key, { at: add(c.at, p), n: c.n + 1 });
    for (let k = 0; k < 3; k++) [lo[k], hi[k]] = [Math.min(lo[k]!, p[k]!), Math.max(hi[k]!, p[k]!)];
    return key;
  });
  for (const c of clumps.values()) c.at = mul(c.at, 1 / c.n);
  const crown = mul(add(lo, hi), 0.5);
  // (As much seen from above as from the side: a column's leaves are up its side.)
  const across = (hi[0] - lo[0] + hi[2] - lo[2]) / 2 + 1;
  const covers = ((Math.PI / 4) * across * across + 0.8 * across * (hi[1] - lo[1] + 1)) / 2;
  const size = o.leafLong * 1.18;
  const spray = 1.5 * Math.hypot(...sub(joints[young[0]!]!.p, joints[joints[young[0]!]!.parent]!.p));
  // (A card's leaves fill some 0.84 of its length squared: its width's two halves, 0.42 each.)
  // So many on each shoot that they cover as much wherever they are: bigger and fewer the higher.
  const twigs = Math.floor(limit * TWIG_SHARE);
  const want = Math.max(90, (o.thick * covers) / (0.84 * size * size));
  const share = young.map((i) => coarseAt(joints[i]!.p[1]) ** -2);
  const each = want / young.length;
  const asked = share.reduce((s, k) => s + k * each, 0) * (MID ? 0.3 : 1);
  const most = limit - m.out.length / 36 - 2 * twigs - 2;
  const cards = Math.floor(Math.min(most / 2, asked));
  const bigger = (MID ? 1.55 : 1) * Math.min(1.35, Math.sqrt(asked / cards));
  // (The shoot each card is on, evenly along their shares.)
  const whole = share.reduce((s, k) => s + k, 0);
  const ends_: number[] = [];
  share.reduce((s, k, i) => (ends_[i] = s + k), 0);
  const wayOf = (i: number): V3 => unit(sub(joints[i]!.p, joints[joints[i]!.parent]!.p));
  let on_ = 0;
  for (let n = 0; n < cards; n++) {
    // (In turn over all its shoots, so none is bare and none is heaped; a spot along the shoot.)
    const along = ((n + r()) * whole) / cards;
    while (on_ < young.length - 1 && ends_[on_]! < along) on_++;
    const pick = on_;
    const i = young[pick]!, j = joints[i]!, way = wayOf(i), c = clumps.get(on[pick]!)!.at;
    const back = r(), jitter: V3 = [r() - 0.5, r() - 0.5, r() - 0.5], turn = r() * 6.28, L = size * (0.8 + 0.4 * r()) * bigger * coarseAt(joints[i]!.p[1]), shade = r(), light = r();
    const aside = unit(cross(way, Math.abs(way[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
    const across = add(mul(aside, Math.cos(turn)), mul(cross(way, aside), Math.sin(turn)));
    // (On a short side shoot of its own, out round the shoot it is on, so a clump is round and full: its wood its twig card's.)
    const spot = add(add(add(j.p, mul(sub(joints[j.parent]!.p, j.p), back)), mul(add(mul(across, 1), mul(way, 0.5)), spray * Math.sqrt(r()))), mul(jitter, size * 0.4));
    const out = unit(add(mul(unit(sub(spot, c)), 0.7), mul(unit(sub(spot, crown)), 0.5)));
    const to = unit(add(add(mul(way, 0.45), mul(across, 0.75)), add(mul(out, 0.45), [0, -(0.15 + o.hang), 0])));
    const a = add(spot, mul(to, -L * 0.3));
    const deep = dot(sub(spot, c), sub(spot, c)) < 0.25 * size * size ? 0.8 : 1;
    const col = mul(add(mul(o.cols[0], shade), mul(o.cols[1], 1 - shade)), (0.94 + 0.13 * light) * deep);
    const face = unit(add(out, [0, 0.6, 0]));
    card(m, [a, add(a, mul(to, L))], () => 0.42 * L, () => face, col, ownLeaf(o.leafMat), (p) => unit(add(add(mul(unit(sub(p, c)), 0.75), mul(unit(sub(p, crown)), 0.4)), [0, 0.12, 0])));
  }
  // Its twigs: a card a shoot's end, from some joints back, spread over them all.
  const ends = young.filter((i) => joints[i]!.main < 0);
  const s = stream(ends.length, 43);
  const every = Math.max(1, ends.length / twigs);
  for (let k = 0; k < ends.length; k += every) {
    const i = ends[Math.floor(k)]!;
    let from = i;
    for (let b = 0; b < 2 && joints[from]!.parent > 0; b++) from = joints[from]!.parent;
    const [a, b] = [joints[from]!.p, add(joints[i]!.p, mul(wayOf(i), 0.35 * size))];
    const long = Math.hypot(...sub(b, a));
    const up = unit(cross(sub(b, a), [s() - 0.5, s() - 0.5, s() - 0.5]));
    const look = unit(sub(joints[i]!.p, crown));
    card(m, [a, b], () => long * (MID ? 0.5 : 0.4), () => up, o.twigCol, MAT.twig, () => look);
  }
}
