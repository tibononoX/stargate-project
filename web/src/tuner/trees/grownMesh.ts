// A grown skeleton (growth.ts) made a tree: its thick wood one smooth surface, its thin wood tubes, its last shoots twig cards, its leaves cards on them,
// lit a clump at a time, as the hand-made trees' (make.ts). Its middle level from the same skeleton: the same wood coarser, its leaves fewer and bigger.
import { add, cross, dot, mul, stream, sub, unit, type Skeleton, type V3 } from './growth.ts';
import { card, limb, MAT, Mesh, midNow, ownLeaf, treeOf, type Seg, type Tree } from './make.ts';
import { leafNumbers, leafOn, sprayFor, type Leaf, type Spray } from './foliage.ts';
import { skin } from './wood.ts';

/** What a species is made of: its bark, its leaves' two colours, its bare twigs, its leaf (foliage.ts). */
export type Matter = {
  bark: V3;
  barkMat: number;
  cols: [V3, V3];
  twigCol: V3;
  leaf: Leaf;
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
export function treeFrom(t: Skeleton, o: Matter, seed: number, age = 1): Tree {
  const tree = treeOf(() => mesh(t, o, seed, age), true, true);
  return { ...tree, leaf: leafNumbers(o.leaf, sprayOf(t, o)) };
}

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
function leaves(m: Mesh, t: Skeleton, o: Matter, r: () => number, MID: boolean, limit: number) {
  const { joints } = t, { leaf } = o;
  const young = joints.flatMap((j, i) => (j.far <= 2 && j.parent >= 0 ? [i] : []));
  if (!young.length) return;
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
  const layers = Math.min(6, leaf.area);
  const twigs = Math.floor(limit * TWIG_SHARE);
  // (Never so few that a shoot is seen through: a narrow crown's are soon counted.)
  const want = Math.max(20 * young.length * Math.min(1, layers / 5), (layers * covers) / (leafOn(leaf, spray) * size * size));
  const share = young.map((i) => coarseAt(joints[i]!.p[1]) ** -2);
  const whole = share.reduce((s, k) => s + k, 0);
  const asked = (whole / young.length) * want * (MID ? 0.36 : 1);
  const cards = Math.floor(Math.min((limit - m.out.length / 36 - 2 * twigs - 2) / 2, asked));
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
    const off = mul(add(add(mul(u, Math.cos(a1)), mul(cross(way, u), Math.sin(a1))), mul(out, 0.35)), reach);
    const foot = add(add(add(j.p, off), mul(sub(joints[j.parent]!.p, j.p), k === 0 ? 0.1 : back)), mul(N, lift * 0.4 * L));
    const a = add(foot, mul(to, -0.06 * L)), tip = add(a, mul(to, L));
    // Its colour mostly its mass's, darker under it.
    const under = Math.min(1, Math.max(0, (sub(mul(add(a, tip), 0.5), heap.at)[1] / heap.wide + 0.35) / 1.1));
    const tone = 0.65 * heap.tone + 0.35 * shade;
    const col = mul(add(mul(o.cols[0], tone), mul(o.cols[1], 1 - tone)), 0.66 + 0.4 * under);
    card(m, [a, tip], () => spray.half * L, () => N, col, ownLeaf(MAT.spray), (p) => unit(add(add(mul(unit(sub(p, heap.at)), 0.8), mul(unit(sub(p, crown)), 0.3)), mul(N, 0.14))));
  }
  // Its twigs: a card a shoot's end, from some joints back, spread over them all.
  const ends = young.filter((i) => joints[i]!.main < 0);
  const s = stream(ends.length, 43);
  const every = Math.max(1, ends.length / twigs);
  for (let k = 0; k < ends.length; k += every) {
    const i = ends[Math.floor(k)]!;
    let from = i;
    for (let b = 0; b < 2 && joints[from]!.parent > 0; b++) from = joints[from]!.parent;
    const [a, b] = [joints[from]!.p, add(joints[i]!.p, mul(wayOf(i), 0.45 * size))];
    const long = Math.hypot(...sub(b, a));
    const up = unit(cross(sub(b, a), [s() - 0.5, s() - 0.5, s() - 0.5]));
    const look = unit(sub(joints[i]!.p, crown));
    card(m, [a, b], () => long * (MID ? 0.5 : 0.4), () => up, o.twigCol, MAT.twig, () => look);
  }
}
