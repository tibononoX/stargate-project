// Trees whose leaves stand in one tuft at the end of a stem (docs/seeded-trees-plan/08-every-kind-of-tree.md): a palm, a tree fern (one stem, or several from a foot, never a bough),
// and the forked ones, a tuft at the end of each fork (a dragon tree, a screw pine): after a flowering each stem divides in two or three, again and again, so that it
// ends as an umbrella of tufts. After what is measured of real ones (docs/flora/11, `palm`, `fanPalm`, `treeFern`, `screwPine`). Their skeletons; their leaves are fronds.ts's. Pure.
import { add, cross, finished, mul, stream, unit, type Genes, type Joint, type Node, type Skeleton, type V3 } from './growth.ts';

/** A palm's stem: how far its top leans off its foot, a share of its height; how much its foot is swollen. */
export type Plume = { lean: number; swell: number };
/** A forked tree: how many times it has divided, where the first time (a share of its height), in how many each time; how wide its forks open, radians; each length against the one before. */
export type Forked = { forks: number; first: number; split: number; spread: number; shorter: number };

/** A palm: its stem as thick all along, its tuft on top; its other stems, if it has some, shorter, each leaning its own way. */
export function growPlume(seed: number, g: Genes, s: Plume): Skeleton {
  const r = stream(seed, 7), joints: Joint[] = [], a0 = r() * 6.28, stems = Math.max(1, Math.round(g.stems));
  const push = (p: V3, thick: number, parent: number, main: boolean) => {
    const i = joints.push({ p, r: thick, parent, main: -1, sides: [], order: 0, far: 0 }) - 1;
    if (parent >= 0) {
      if (main) joints[parent]!.main = i;
      else joints[parent]!.sides.push(i);
    }
    return i;
  };
  const root = push([0, 0, 0], g.foot * (1 + s.swell), -1, true);
  for (let k = 0; k < stems; k++) {
    const high = g.tall * (k ? 0.45 + 0.45 * r() : 1), lean = (k ? 0.1 + 0.14 * r() : s.lean) * high, a = a0 + (k ? (6.28 * (k + 0.5 * r())) / stems : 0), n = Math.max(2, Math.round(high / 0.55)), wave = 0.03 * high * (r() - 0.5);
    let at = root;
    for (let j = 1; j <= n; j++) {
      // (Out from its foot, then up to the light: the more upright the higher.)
      const u = j / n, x = lean * Math.sin(u * 1.5) + (stems > 1 ? 0.25 * g.foot + 0.12 * Math.min(1, 3 * u) : 0), side = wave * Math.sin(3.1 * u);
      at = push([Math.cos(a) * x - Math.sin(a) * side, high * u, Math.sin(a) * x + Math.cos(a) * side], g.foot * (1 + s.swell * Math.exp(-u * 7)) * (1 - 0.18 * u) * (k ? 0.85 : 1), at, j > 1 || !k);
    }
    joints[at]!.head = k ? 0.85 : 1;
  }
  for (let i = joints.length - 1; i > 0; i--) joints[joints[i]!.parent]!.far = Math.max(joints[joints[i]!.parent]!.far, joints[i]!.far + 1);
  return { joints, top: joints.reduce((m, j) => Math.max(m, j.p[1]), 0), base: g.tall, full: 1, ends: stems, off: 0, reach: 1, emptiest: 1, back: 0 };
}

export function growForked(seed: number, g: Genes, s: Forked): Skeleton {
  const r = stream(seed, 7), N: Node[] = [], heads = new Set<number>();
  const joint = (p: V3, way: V3, parent: number, order: number) => N.push({ p, way, parent, order, born: 0, main: -1, sides: [], tip: true, buds: [], dead: false, q: 0, lit: 0, ends: 0 }) - 1;
  const on = (parent: number, p: V3, way: V3, order: number, main: boolean) => {
    const i = joint(p, way, parent, order);
    if (main) N[parent]!.main = i;
    else N[parent]!.sides.push(i);
    return i;
  };
  // (What its forks add up to, so that its top comes where it is asked.)
  const lengths = Array.from({ length: s.forks }, (_, k) => s.shorter ** k), all = lengths.reduce((a, b) => a + b, 0) || 1, bare = s.forks ? g.tall * s.first : g.tall, left = (g.tall - bare) / (all * 0.86);
  const line = (from: number, way: V3, long: number, order: number, main: boolean, bend: number): [number, V3] => {
    const n = Math.max(1, Math.round(long / 0.5));
    let [at, w] = [from, way];
    for (let k = 0; k < n; k++) {
      w = unit(add(w, [(r() - 0.5) * 0.18 + g.crook * Math.cos(bend), 0.1, (r() - 0.5) * 0.18 + g.crook * Math.sin(bend)]));
      at = on(at, add(N[at]!.p, mul(w, long / n)), w, order, k > 0 || main);
    }
    return [at, w];
  };
  const root = joint([0, 0, 0], [0, 1, 0], -1, 0);
  const fork = (from: number, way: V3, level: number, order: number) => {
    // (Not every end divides each time: the older the more uneven.)
    if (level >= s.forks || (level > 1 && r() < 0.14)) return void heads.add(from);
    const many = s.split + (r() < 0.3 ? 1 : 0), a = r() * 6.28, u = unit(cross(way, Math.abs(way[1]) < 0.95 ? [0, 1, 0] : [1, 0, 0])), v = cross(way, u), open = s.spread * (0.8 + 0.4 * r()) * (level ? 0.85 : 1);
    for (let k = 0; k < many; k++) {
      const b = a + (6.28 * k) / many, out = unit(add(mul(way, Math.cos(open)), mul(add(mul(u, Math.cos(b)), mul(v, Math.sin(b))), Math.sin(open))));
      const [end, w] = line(from, out, left * lengths[level]! * (0.85 + 0.3 * r()), k ? order + 1 : order, !k, b);
      fork(end, w, level + 1, k ? order + 1 : order);
    }
  };
  const [top, way] = line(root, [0, 1, 0], Math.max(0.3, bare), 0, true, r() * 6.28);
  fork(top, way, 0, 0);
  // (`finished` keeps the joints' order: none is dead.)
  const t = finished(N, g, 1);
  for (const i of heads) t.joints[i]!.head = 1;
  return t;
}
/** What is wrong with one, in words. */
export function plumeFaults(t: Skeleton, g: Genes): string[] {
  const out: string[] = [];
  if (!t.joints.some((j) => j.head)) out.push('no leaves');
  if (t.top < 0.7 * g.tall || t.top > 1.35 * g.tall) out.push('not its height');
  return out;
}
