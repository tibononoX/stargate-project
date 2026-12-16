// A tree grown from its seed and its species' numbers (docs/SEEDED_TREES_PLAN.md): year after year its buds reach for the free room in their crown's
// outline, the vigour of the whole shared out among them from its foot (Borchert and Honda), boughs left without light dropped, its wood as thick as
// what it carries asks (the pipe model): Palubicki's way (2009), written from the published rules. Its skeleton alone: grownMesh.ts makes it a tree.
// For plants as a whole, not trees only. Pure; some tenth of a second: in treeWorker.ts.

import type { Cut } from './breaks.ts';

export type V3 = [number, number, number];
export const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(a[0], a[1], a[2]) || 1));
export const rot = (v: V3, axis: V3, a: number): V3 => {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1 - c)));
};
/** Numbers from 0 to 1, the same ever after for a seed and a `salt` (each use its own stream). */
export function stream(seed: number, salt = 0): () => number {
  let a = (Math.imul(seed | 0, 0x9e3779b1) ^ Math.imul(salt + 1, 0x85ebca77)) >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A species' shape in numbers: what its seed and its climate choose (species.ts), what the tool's sliders change. Lengths in metres. */
export type Genes = {
  /** Its height, its crown's width, the bare share of its height under its crown, its trunk's radius at its foot. */
  tall: number;
  wide: number;
  base: number;
  foot: number;
  /** Its crown's outline: how far up it is widest (0 to 1), how full under that and over it (1 a cone, 3 a box); `flat`, 0 to 1, an umbrella instead. */
  widest: number;
  under: number;
  over: number;
  flat: number;
  /** How much its leader wins over its side shoots (0.5: neither; more, one straight stem; less, it divides early). */
  lead: number;
  /** The angle a side shoot leaves at, radians. */
  angle: number;
  /** How much a shoot turns to the free room, and up (less than 0: down), its side shoots apart. */
  space: number;
  rise: number;
  riseSide: number;
  /** How little light a bough may have on its ends before it falls (0 to 1). */
  shed: number;
  /** How many trunks leave its one foot: one tree still, one crown over them all (two to four; 1 for most). */
  stems: number;
  /** How far its trunk is swollen with water (a baobab's, 1: some six times a usual one, narrowing at once into its limbs); how high it stands on props, how high plank roots climb it (0 none to 1). */
  bottle: number;
  stilts: number;
  planks: number;
  /** How it wanders from shoot to shoot; how bent its trunk is; how lopsided its crown. */
  wander: number;
  crook: number;
  lop: number;
  /** How many years it grows, how much it has to give each year. */
  years: number;
  vigour: number;
};

/** A place where its wood bends, forks or ends: where, how thick, its parent, the next on its own line, the shoots that leave there. */
export type Joint = { p: V3; r: number; parent: number; main: number; sides: number[]; order: number; /** How many joints on to its farthest end. */ far: number; /** Dead wood, no leaf on it; broken off there (ageing.ts). */ bare?: boolean; broke?: boolean; /** A tuft of leaves at its end, so big against the biggest (plume.ts, fronds.ts). */ head?: number };
export type Skeleton = {
  joints: Joint[];
  /** Its trunk's radius as other trees' go, where it is swollen; its props, its plank roots (growth.ts Genes). */
  slim?: number;
  props?: { stilts: number; planks: number };
  /** A spire's (spire.ts): from this order on its shoots are twigs, hung with needles. */
  twigs?: number;
  /** Where its thick wood is broken (breaks.ts); if it lies, where its foot is, and the way its trunk goes from there. */
  cuts?: Cut[];
  lies?: { at: V3; up: V3 };
  /** A dead one's: where a young tree may have taken root on it, torn wood or the top of a log. */
  perch?: V3;
  /** How far what lies of it goes: its far end. */
  end?: V3;
  /** How high it stands, its crown's foot, m. */
  top: number;
  base: number;
  /** For the check: how much of its room it fills, its shoots' ends, how far its crown leans off its foot and how wide it is (shares of what was asked),
   * the emptiest of its crown's three middle fifths against its share, its boughs that turn back on themselves (a share). */
  full: number;
  ends: number;
  off: number;
  reach: number;
  emptiest: number;
  back: number;
};

/** How far out its crown's outline reaches at `t` up it (0 to 1), a share of half its width. */
export function outlineAt(g: Pick<Genes, 'widest' | 'under' | 'over' | 'flat'>, t: number): number {
  const low = t < g.widest;
  const u = low ? (g.widest - t) / Math.max(0.05, g.widest) : (t - g.widest) / Math.max(0.05, 1 - g.widest);
  const egg = Math.max(0.02, 1 - u ** (low ? g.under : g.over)) ** 0.6;
  return g.flat ? egg * (1 - g.flat) + (0.12 + 0.88 * t ** (1 + 1.6 * g.flat)) * g.flat : egg;
}

/** A joint as it grows: what `finished` takes of it is its place, its line and what leaves it (the spires', the palms': spire.ts, plume.ts). */
export type Node = { p: V3; way: V3; parent: number; order: number; main: number; sides: number[]; tip: boolean; buds: (V3 | null)[]; born: number; dead: boolean; q: number; lit: number; ends: number };
type Bud = { i: number; way: V3; side: number; toward: V3; q: number };
const GOLDEN = 2.39996;
/** The most a shoot turns from one joint to the next, radians: a bough bends, it doesn't loop. */
const TURN = 0.42;
/** The most room looked at; the most joints a tree may have: past that it stops growing, whatever its numbers ask. */
const MOST_ROOM = 26000;
const MOST_JOINTS = 3600;

/** How long one joint is, m: finer for a small tree and a narrow crown. */
export const stepOf = (g: Pick<Genes, 'tall' | 'wide'>) => Math.min(0.7, Math.max(0.1, Math.min(g.tall / 38, g.wide / 10)));

export function grow(seed: number, g: Genes): Skeleton {
  const r = stream(seed, 7);
  const step = stepOf(g);
  // (Its shoots end some way past the last room they reached, its leaves past them.)
  const [high, half, y0] = [g.tall - step, Math.max(step * 1.5, g.wide / 2 - 1.6 * step), g.tall * g.base];
  const led = g.lead > 0.52;
  const most = led ? 2 : 5;
  // The free room: points in its outline, in cells; lopsided its own way.
  const cell = 4 * step;
  const key = (x: number, y: number, z: number) => (x + 512) * 1048576 + (y + 512) * 1024 + (z + 512);
  const cells = new Map<number, number[]>();
  const room: V3[] = [];
  const lop = [r() * 6.28, 0.25 * g.lop, r() * 6.28, 0.15 * g.lop] as const;
  const want = Math.min(MOST_ROOM, Math.round(((Math.PI * half * half * (high - y0) * 0.5) / step ** 3) * 1.6));
  for (let tries = 0; room.length < want && tries < want * 8; tries++) {
    const [x, z, t] = [(r() * 2 - 1) * half * 1.4, (r() * 2 - 1) * half * 1.4, r()];
    const a = Math.atan2(z, x);
    if (Math.hypot(x, z) > half * outlineAt(g, t) * (1 + lop[1] * Math.cos(a - lop[0]) + lop[3] * Math.cos(2 * (a - lop[2]) + 5 * t))) continue;
    const y = y0 + t * (high - y0);
    const k = key(Math.floor(x / cell), Math.floor(y / cell), Math.floor(z / cell));
    const c = cells.get(k);
    if (c) c.push(room.length);
    else cells.set(k, [room.length]);
    room.push([x, y, z]);
  }
  const at3 = new Float64Array(room.length * 3);
  room.forEach((p, m) => at3.set(p, m * 3));
  let taken = 0;
  /** Each free point of the room within `far` of p: which, how far it is each way and in all. A cell's points leave it as they are taken. */
  const near = (p: V3, far: number, f: (m: number, x: number, y: number, z: number, l2: number) => boolean) => {
    const [x1, y1, z1] = [Math.floor((p[0] + far) / cell), Math.floor((p[1] + far) / cell), Math.floor((p[2] + far) / cell)];
    const far2 = far * far;
    for (let cx = Math.floor((p[0] - far) / cell); cx <= x1; cx++)
      for (let cy = Math.floor((p[1] - far) / cell); cy <= y1; cy++)
        for (let cz = Math.floor((p[2] - far) / cell); cz <= z1; cz++) {
          const c = cells.get(key(cx, cy, cz));
          if (!c) continue;
          for (let i = c.length - 1; i >= 0; i--) {
            const m = c[i]!, x = at3[m * 3]! - p[0], y = at3[m * 3 + 1]! - p[1], z = at3[m * 3 + 2]! - p[2], l2 = x * x + y * y + z * z;
            if (l2 > far2 || !f(m, x, y, z, l2)) continue;
            c[i] = c[c.length - 1]!;
            c.pop();
            taken++;
          }
        }
  };
  const bestFar = new Float64Array(room.length), bestBud = new Int32Array(room.length);

  const N: Node[] = [];
  const joint = (p: V3, way: V3, parent: number, order: number, born: number) => N.push({ p, way, parent, order, born, main: -1, sides: [], tip: true, buds: [], dead: false, q: 0, lit: 0, ends: 0 }) - 1;
  let turn = r() * 6.28;
  const bud = (i: number) => {
    const n = N[i]!;
    turn += GOLDEN * (0.9 + 0.2 * r());
    const s0 = unit(cross(n.way, Math.abs(n.way[1]) < 0.95 ? [0, 1, 0] : [1, 0, 0]));
    n.buds.push(unit(rot(n.way, rot(unit(cross(n.way, s0)), n.way, turn), g.angle * (0.8 + 0.4 * r()))));
  };
  const wild = (k: number): V3 => [(r() - 0.5) * k, (r() - 0.5) * k, (r() - 0.5) * k];
  // Its bare stem first, up to its crown, bent its own way.
  // (Several trunks: each leans out of the one foot its own way round, and up again: they share the room over them, so each bears its own side of one crown.)
  const root = joint([0, 0, 0], [0, 1, 0], -1, 0, 0), stems = Math.max(1, Math.min(4, Math.round(g.stems)));
  const bent = r() * 6.28;
  const bare = Math.max(stems > 1 ? 3 : 1, Math.round(y0 / step));
  for (let s = 0; s < stems; s++) {
    let at = root;
    const a = bent + (6.28 * (s + (s ? 0.5 * (r() - 0.5) : 0))) / stems, lean = stems > 1 ? Math.min(0.62, (0.5 * half) / Math.max(2 * step, y0)) * (s ? 0.75 + 0.5 * r() : 1) : 0;
    if (lean) N[root]!.way = unit([Math.cos(a) * lean, 1, Math.sin(a) * lean]);
    for (let k = 0; k < bare; k++) {
      const b = g.crook * Math.cos((3.1 * k) / bare) + 0.35 * lean;
      const w = wild(g.wander * 0.6);
      const way = unit(add(N[at]!.way, [w[0] + Math.cos(a) * b, 0.35, w[2] + Math.sin(a) * b]));
      const i = joint(add(N[at]!.p, mul(way, step)), way, at, 0, 0);
      if (at === root && s) N[root]!.sides.push(i);
      else N[at]!.main = i;
      N[at]!.tip = false;
      at = i;
      if (k >= bare - 2) bud(i);
    }
  }

  const see = 4 * step, wideOpen = Math.cos(1.15), shadeCell = 1.6 * step;
  const cellOf = (p: V3) => [Math.floor(p[0] / shadeCell), Math.floor(p[1] / shadeCell), Math.floor(p[2] / shadeCell)] as const;
  // (Several trunks share what one would have: some years more, to reach as high.)
  for (let year = 0; year < g.years + 3 * (stems - 1); year++) {
    // The room taken by what grew last year; then what each bud sees of the rest, each point given to the nearest bud that sees it.
    for (const n of N)
      if (!n.dead && n.born === year)
        near(n.p, 2 * step, () => true);
    const B: Bud[] = [];
    N.forEach((n, i) => {
      if (n.dead) return;
      if (n.tip) B.push({ i, way: n.way, side: -1, toward: [0, 0, 0], q: 0 });
      n.buds.forEach((way, side) => way && B.push({ i, way, side, toward: [0, 0, 0], q: 0 }));
    });
    bestFar.fill(Infinity);
    B.forEach((b, k) => {
      const [wx, wy, wz] = b.way;
      near(N[b.i]!.p, see, (m, x, y, z, l2) => {
        const ahead = x * wx + y * wy + z * wz;
        if (l2 < bestFar[m]! && ahead > 0 && ahead * ahead >= wideOpen * wideOpen * l2) {
          bestFar[m] = l2;
          bestBud[m] = k;
        }
        return false;
      });
    });
    for (let m = 0; m < room.length; m++) {
      if (bestFar[m] === Infinity) continue;
      const b = B[bestBud[m]!]!, p = N[b.i]!.p, l = Math.sqrt(bestFar[m]!) || 1;
      b.q = 1;
      b.toward[0] += (at3[m * 3]! - p[0]) / l;
      b.toward[1] += (at3[m * 3 + 1]! - p[1]) / l;
      b.toward[2] += (at3[m * 3 + 2]! - p[2]) / l;
    }
    // How much room there is for all that stands on each joint, down to the foot; then the vigour back up, more to the leader (`lead`).
    const own = N.map((): Bud[] => []);
    for (const n of N) n.q = 0;
    for (const b of B) {
      own[b.i]!.push(b);
      N[b.i]!.q += b.q;
    }
    for (let i = N.length - 1; i > 0; i--) if (!N[i]!.dead) N[N[i]!.parent]!.q += N[i]!.q;
    const V = new Float64Array(N.length);
    V[0] = g.vigour * N[0]!.q;
    const grown: [Bud, number][] = [];
    N.forEach((n, i) => {
      if (n.dead || !V[i]) return;
      if (i === root && stems > 1) {
        // (Several trunks: each has its own roots. By its room alone, the one ahead took all and left the others bare sticks at its foot.)
        const trunks = [n.main, ...n.sides].filter((c) => N[c]!.q);
        for (const c of trunks) V[c] = V[i]! * (0.7 / trunks.length + (0.3 * N[c]!.q) / n.q);
        return;
      }
      const lead = n.order === 0 || !led ? g.lead : 0.5;
      const main = n.main >= 0 ? N[n.main]!.q : own[i]!.reduce((s, b) => s + (b.side < 0 ? b.q : 0), 0);
      const side = n.sides.reduce((s, c) => s + N[c]!.q, 0) + own[i]!.reduce((s, b) => s + (b.side >= 0 ? b.q : 0), 0);
      const all = lead * main + (1 - lead) * side;
      if (!all) return;
      const vMain = (V[i]! * lead * main) / all, vSide = V[i]! - vMain;
      if (n.main >= 0) V[n.main] = vMain;
      for (const c of n.sides) V[c] = side ? (vSide * N[c]!.q) / side : 0;
      for (const b of own[i]!) {
        if (!b.q) continue;
        const v = Math.max(b.side < 0 ? vMain : side ? (vSide * b.q) / side : 0, led && (n.order === 0 || b.side < 0) ? 1 : 0);
        if (v >= 1) grown.push([b, Math.min(most, Math.floor(v))]);
      }
    });
    if (!grown.length || N.length > MOST_JOINTS) break;
    for (const [b, long] of grown) {
      const from = N[b.i]!, order = from.order + (b.side < 0 ? 0 : 1), to = unit(b.toward);
      let [on, way] = [b.i, b.way];
      for (let s = 0; s < long; s++) {
        const was = way;
        way = unit(add(add(add(way, mul(to, g.space)), [0, order ? g.riseSide : g.rise, 0]), wild(g.wander)));
        // (Never round in a loop: so much a joint at most, and a bough never back towards its stem.)
        const c = dot(way, was);
        if ((s || b.side < 0) && c < Math.cos(TURN)) way = unit(add(mul(was, Math.cos(TURN)), mul(unit(sub(way, mul(was, c))), Math.sin(TURN))));
        const p = add(N[on]!.p, mul(way, step));
        if (p[1] < Math.min(0.6, high * 0.1)) break;
        const i = joint(p, way, on, order, year + 1);
        if (s === 0 && b.side >= 0) N[on]!.sides.push(i);
        else {
          N[on]!.main = i;
          N[on]!.tip = false;
        }
        on = i;
        bud(i);
      }
      if (b.side >= 0) from.buds[b.side] = null;
    }
    // Its shade: each shoot's end darkens a widening pyramid of cells under it; boughs whose ends are left in the dark fall.
    const shade = new Map<number, number>();
    for (const n of N) {
      if (n.dead || n.main >= 0 || n.order === 0) continue;
      const [x, y, z] = cellOf(n.p);
      for (let d = 1; d <= 5; d++)
        for (let a = -d; a <= d; a++)
          for (let b = -d; b <= d; b++) {
            const k = key(x + a, y - d, z + b);
            shade.set(k, (shade.get(k) ?? 0) + 0.2 * 1.7 ** -d);
          }
    }
    for (const n of N) n.lit = n.ends = 0;
    for (let i = N.length - 1; i > 0; i--) {
      const n = N[i]!;
      if (n.dead) continue;
      if (n.main < 0) {
        n.ends++;
        n.lit += Math.max(0, 1 - (shade.get(key(...cellOf(n.p))) ?? 0));
      }
      N[n.parent]!.lit += n.lit;
      N[n.parent]!.ends += n.ends;
    }
    for (let i = 1; i < N.length; i++) {
      const n = N[i]!;
      if (!n.dead && n.order > N[n.parent]!.order && year - n.born > 2 && n.lit / (n.ends || 1) < g.shed) fell(N, i);
    }
  }
  // (What hangs on alone low on its trunk once it is grown, and long boughs all but bare: gone, as in any wood.)
  const bears = N.map(() => 1);
  for (let i = N.length - 1; i > 0; i--) if (!N[i]!.dead) bears[N[i]!.parent]! += bears[i]!;
  // (Against what this tree's boughs bear on the whole: an umbrella's are long and bare.)
  const usual = bears[0]! / (N[0]!.ends || 1);
  N.forEach((n, i) => {
    if (n.dead || !i || n.order === N[n.parent]!.order) return;
    const alone = n.order === 1 && n.p[1] < y0 + 0.14 * (high - y0) && n.ends < 0.045 * (N[0]!.ends || 1);
    if (alone || (bears[i]! > 8 && bears[i]! > (g.flat > 0.3 ? 1.7 : 1.35) * usual * n.ends)) fell(N, i);
  });
  // (Of several trunks, one that came to nothing, or has lost all it bore: a stick at the foot of the others.)
  if (N[root]!.sides.length) {
    const left = N.map((n) => Number(!n.dead));
    for (let i = N.length - 1; i > 0; i--) if (!N[i]!.dead) left[N[i]!.parent]! += left[i]!;
    // (The first of them too: the one that bears most is its main line.)
    const all = [N[root]!.main, ...N[root]!.sides].filter((i) => i >= 0).sort((a, b) => left[b]! - left[a]!);
    N[root]!.main = all[0]!;
    N[root]!.sides = all.slice(1);
    for (const i of all.slice(1)) if (left[i]! < (0.3 / stems) * left[root]!) fell(N, i);
  }
  return finished(N, g, taken / (room.length || 1));
}

/** A bough and all it bears, off its tree. */
function fell(N: Node[], i: number) {
  const on = N[N[i]!.parent]!;
  on.sides = on.sides.filter((c) => c !== i);
  const left = [i];
  for (let j = left.pop(); j !== undefined; j = left.pop()) {
    const n = N[j]!;
    n.dead = true;
    if (n.main >= 0) left.push(n.main);
    left.push(...n.sides);
  }
}

/** Its living joints alone: its lines eased (old wood fills its bends), their thickness by what each bears (the pipe model), its foot as its species' is. */
export function finished(N: Node[], g: Genes, full: number): Skeleton {
  const places = new Map<number, number>();
  N.forEach((n, i) => !n.dead && places.set(i, places.size));
  const living = N.filter((n) => !n.dead);
  const joints: Joint[] = living.map((n) => ({ p: [...n.p], r: 0, parent: n.parent < 0 ? -1 : places.get(n.parent)!, main: n.main < 0 ? -1 : places.get(n.main)!, sides: n.sides.map((s) => places.get(s)!), order: n.order, far: 0 }));
  // (Each joint's way the mean of its neighbours' on its own line, then laid again from its foot: the same lengths, gentler bends.)
  const ways = living.map((n, i) => (i ? sub(n.p, N[n.parent]!.p) : ([0, 1, 0] as V3)));
  const line = (i: number, by: number): number => (by < 0 ? (joints[i]!.parent >= 0 && joints[joints[i]!.parent]!.main === i ? joints[i]!.parent : -1) : joints[i]!.main);
  const eased = ways.map((w, i) => {
    let sum = mul(w, 1);
    for (const by of [-1, 1]) {
      let j = i;
      // (Far along its line: a limb is one curve, not a chain of straight lengths.)
      for (const k of [0.95, 0.8, 0.6, 0.4, 0.2]) {
        j = line(j, by);
        if (j < 1) break;
        sum = add(sum, mul(ways[j]!, k));
      }
    }
    return mul(unit(sum), Math.hypot(...w));
  });
  for (let i = 1; i < joints.length; i++) joints[i]!.p = add(joints[joints[i]!.parent]!.p, eased[i]!);

  const PIPE = 2.35;
  for (let i = joints.length - 1; i >= 0; i--) {
    const j = joints[i]!;
    j.r = j.main < 0 && !j.sides.length ? 1 : j.r ** (1 / PIPE);
    if (j.parent < 0) continue;
    const on = joints[j.parent]!;
    on.r += j.r ** PIPE;
    on.far = Math.max(on.far, j.far + 1);
  }
  const top = joints.reduce((s, j) => Math.max(s, j.p[1]), 0);
  const base = g.tall * g.base;
  const k = (g.foot * Math.min(1.1, top / g.tall) ** 1.5) / joints[0]!.r;
  for (const j of joints) j.r = Math.max(0.006, j.r * k * (j.order === 0 && j.p[1] < base ? 0.82 + 0.18 * (1 - j.p[1] / base) ** 1.5 : 0.82));

  // A swollen trunk: fullest half way up, narrowing at once where its limbs leave it, they thick for some way.
  if (g.bottle > 0)
    for (const j of joints) {
      const u = j.p[1] / Math.max(0.5, base);
      if (j.order === 0 && u <= 1) j.r = g.foot * (1 + 5.2 * g.bottle) * (u < 0.62 ? 0.9 + 0.12 * Math.sin((Math.PI * u) / 0.62) : 0.9 - 0.42 * ((u - 0.62) / 0.38) ** 1.6);
      else j.r *= 1 + 2.4 * g.bottle * Math.exp(-Math.max(0, j.p[1] - base) / (0.09 * g.tall)) * Math.exp(-Math.max(0, j.order - 1));
    }

  // What its check reads.
  let [ends, x, z, reach, back, boughs] = [0, 0, 0, 0, 0, 0];
  const fifths = [0, 0, 0, 0, 0];
  for (const [at, j] of joints.entries()) {
    if (j.main >= 0) continue;
    ends++;
    x += j.p[0];
    z += j.p[2];
    const d = Math.hypot(j.p[0], j.p[2]);
    reach = Math.max(reach, d);
    fifths[Math.min(4, Math.max(0, Math.floor((5 * (j.p[1] - base)) / (top - base))))]!++;
    // (A bough's line that ends nearer its stem than half its length out: turned back.)
    let [i, long] = [at, 0];
    while (joints[i]!.parent >= 0 && joints[joints[i]!.parent]!.main === i) [i, long] = [joints[i]!.parent, long + 1];
    if (j.order === 1 && long > 4) {
      boughs++;
      if (d < Math.hypot(joints[i]!.p[0], joints[i]!.p[2])) back++;
    }
  }
  const asked = [0, 1, 2, 3, 4].map((f) => outlineAt(g, (f + 0.5) / 5) ** 2 + 0.05);
  const sum = asked.reduce((s, a) => s + a, 0);
  return { joints, top, base, ...(g.bottle > 0 ? { slim: g.foot } : {}), ...(g.stilts > 0 || g.planks > 0 ? { props: { stilts: g.stilts * Math.min(base, 5), planks: g.planks * Math.min(0.22 * g.tall, 0.8 * base, 7.5) } } : {}), full, ends, off: Math.hypot(x, z) / (ends || 1) / (g.wide / 2), reach: reach / (g.wide / 2), emptiest: Math.min(...[1, 2, 3].map((f) => fifths[f]! / (ends || 1) / (asked[f]! / sum))), back: back / (boughs || 1) };
}

/** What is wrong with a grown tree, in words; nothing: it may stand. */
export function faults(t: Skeleton, g: Genes): string[] {
  const out: string[] = [];
  if (t.ends < 40) out.push('hardly any shoots');
  if (t.full < 0.45) out.push('its crown half empty');
  else if (t.emptiest < 0.12) out.push('a hole in its crown');
  if (t.off > 0.45) out.push('leaning off its foot');
  if (t.top < 0.8 * g.tall) out.push('too low');
  if (t.top > 1.25 * g.tall) out.push('too high');
  if (t.reach < 0.6) out.push('too narrow');
  // (Read from the middle of its foot: of several trunks, each leaning out, the inner boughs always point to it.)
  if (t.back > 0.3 && g.stems < 2) out.push('boughs turned back');
  if (Math.round(g.stems) > 1 && !t.joints[0]!.sides.length) out.push('one trunk alone');
  return out;
}
