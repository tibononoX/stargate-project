// The leaves of trees that bear them in tufts (plume.ts): fronds, each a curve of its own with its leaflets hanging in two rows (a palm's feather, a tree fern's lace), fans on stalks,
// swords (a dragon tree's). Real surfaces, not pictures of a tuft: few of them, big, seen one by one. What cuts a surface into leaflets is glTrees.ts PLUME_GLSL, by `frondNumbers`. Pure.
import { add, cross, mul, stream, sub, unit, type Skeleton, type V3 } from './growth.ts';
import { MAT, ownLeaf, type Mesh } from './make.ts';

/**
 * A tuft: what its leaves are; how many, how long, m, the new ones' lift over level and the old ones', radians; how far each arches over; how far its leaflets droop (0 level, 1
 * hanging), how long they are against it (a sword's width, a fan's breadth); how many dead ones hang under it.
 */
export type Frond = { make: 'feather' | 'lace' | 'fan' | 'sword'; many: number; long: number; up: number; low: number; arch: number; droop: number; wide: number; skirt: number };

const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
/** How far out its leaflets reach along a frond (its stalk bare first), a share of the longest. */
const reachAt = (u: number, lace: boolean) => (u < 0.1 ? 0 : Math.sin(Math.PI * Math.min(1, ((u - 0.1) / 0.9) ** (lace ? 0.8 : 0.62))) ** (lace ? 0.75 : 0.55) * (lace ? 1 - 0.25 * u : 1));
const DEAD: V3 = [0.37, 0.27, 0.16];

/** Every tuft's leaves, within the triangles left; `cols` its two tones. */
export function fronds(m: Mesh, t: Skeleton, f: Frond, cols: readonly [V3, V3], seed: number, MID: boolean, limit: number) {
  const heads = t.joints.flatMap((j, i) => (j.head && !j.bare ? [i] : [])), r = stream(seed, 45);
  if (!heads.length) return;
  const each = { feather: MID ? 4 * 2 * 2 : 7 * 2 * 2 * 2 + 4 * 6, lace: MID ? 4 * 2 * 2 : 6 * 2 * 2 * 2 + 4 * 6, fan: MID ? 6 * 2 + 6 : 12 * 2 * 2 + 12, sword: MID ? 3 : 5 }[f.make];
  const room = Math.floor((limit - m.out.length / 36) / heads.length / each), all = f.many + f.skirt, share = Math.min(1, room / all);
  // (Fewer, each broader, where there is no room for all.)
  const [many, skirt, broad] = [Math.max(3, Math.floor(f.many * share)), Math.floor(f.skirt * share), Math.min(1.8, 1 / Math.sqrt(share))];
  for (const h of heads) {
    const j = t.joints[h]!, up = j.parent >= 0 ? unit(sub(j.p, t.joints[j.parent]!.p)) : ([0, 1, 0] as V3), e1 = unit(cross(up, Math.abs(up[1]) < 0.95 ? [0, 1, 0] : [1, 0, 0])), e2 = cross(up, e1), a0 = r() * 6.28, size = j.head!;
    for (let k = 0; k < many + skirt; k++) {
      const dead = k >= many, q = dead ? 1 : (k + 0.5) / many, a = a0 + k * 2.39996 + 0.3 * (r() - 0.5);
      const out = add(mul(e1, Math.cos(a)), mul(e2, Math.sin(a))), lift = dead ? -1.05 - 0.4 * r() : lerp(f.up, f.low, q ** 0.9) + 0.14 * (r() - 0.5), long = f.long * size * (dead ? 0.75 : 0.86 + 0.28 * r()) * (q < 0.12 ? 0.7 : 1);
      const tone = 0.35 * q + 0.65 * r(), col: V3 = dead ? mul(DEAD, 0.8 + 0.4 * r()) : add(mul(cols[0], 1 - tone), mul(cols[1], tone)), mat = ownLeaf(MAT.plume);
      const foot = add(j.p, add(mul(out, 0.7 * j.r), mul(up, dead ? -0.12 * f.long * ((k - many) / Math.max(1, skirt)) * (1 + r()) : 0.04 * (1 - q))));
      // Its line: from its lift, arching over by its own weight.
      const way = (u: number): V3 => {
        const e = Math.max(-1.5, lift - (dead ? 0.15 : f.arch) * u ** 1.25 * (0.55 + 0.45 * Math.cos(lift)));
        return unit(add(mul(out, Math.cos(e)), mul(up, Math.sin(e))));
      };
      if (f.make === 'sword') sword(m, foot, way, long, f.wide * long * broad, col, mat, MID);
      else if (f.make === 'fan') fan(m, foot, way, long, f.wide * f.long * size * broad, f.droop, col, mat, MID, r);
      else feather(m, foot, way, long, f.wide * long * (dead ? 0.55 : broad), dead ? 1.25 : f.droop, f.make === 'lace', col, mat, MID);
    }
  }
}

/** A stalk: three sides, the frond's own green, paler. */
function stalk(m: Mesh, pts: readonly V3[], thick: number, col: V3, mat: number) {
  const pale = add(mul(col, 0.9), [0.05, 0.045, 0.015]);
  const rings = pts.map((p, i) => {
    const w = unit(sub(pts[Math.min(i + 1, pts.length - 1)]!, pts[Math.max(i - 1, 0)]!)), u = unit(cross(w, Math.abs(w[1]) < 0.95 ? [0, 1, 0] : [1, 0, 0])), v = cross(w, u), rr = thick * (1 - (0.85 * i) / (pts.length - 1));
    return [0, 1, 2].map((k): [V3, V3] => {
      const n = add(mul(u, Math.cos(k * 2.094)), mul(v, Math.sin(k * 2.094)));
      return [add(p, mul(n, rr)), n];
    });
  });
  for (let i = 1; i < rings.length; i++)
    for (let k = 0; k < 3; k++) {
      const [a, b, c, d] = [rings[i - 1]![k]!, rings[i - 1]![(k + 1) % 3]!, rings[i]![(k + 1) % 3]!, rings[i]![k]!];
      m.quad(a[0], b[0], c[0], d[0], [0.5, 0], [0.5, 0], [0.5, 0], [0.5, 0], pale, mat, [a[1], b[1], c[1], d[1]]);
    }
}

function feather(m: Mesh, foot: V3, way: (u: number) => V3, long: number, wide: number, droop: number, lace: boolean, col: V3, mat: number, MID: boolean) {
  const n = MID ? 4 : lace ? 6 : 7, rows = MID ? 1 : 2, line: V3[] = [foot];
  for (let i = 1; i <= n; i++) line.push(add(line[i - 1]!, mul(way((i - 0.5) / n), long / n)));
  const frames = line.map((p, i) => {
    const w = way(i / n), s = unit(cross(w, Math.abs(w[1]) < 0.98 ? [0, 1, 0] : [1, 0, 0])), up = cross(s, w), far = wide * Math.max(0.02, reachAt(i / n, lace));
    // (Each row from its rib out, forwards and down, the outer one hanging more.)
    const edge = (side: number) => {
      const at: V3[] = [p];
      for (let k = 0; k < rows; k++) {
        const d = droop * (rows === 1 ? 0.85 : k ? 1.35 : 0.45), o = add(add(mul(s, side * Math.cos(d)), mul(up, -Math.sin(d))), mul(w, lace ? 0.12 : 0.42));
        at.push(add(at[k]!, mul(unit(o), far / rows)));
      }
      return at;
    };
    return { w, up: up[1] < 0 ? mul(up, -1) : up, s, sides: [edge(-1), edge(1)] };
  });
  for (let i = 0; i < n; i++)
    for (const side of [0, 1])
      for (let k = 0; k < rows; k++) {
        const [f, g] = [frames[i]!, frames[i + 1]!], look = (x: typeof f, q: number) => unit(add(add(mul(x.up, 0.9), mul(x.s, (side ? 0.5 : -0.5) * q)), [0, 0.35, 0]));
        const [a, b, c, d] = [f.sides[side]![k]!, f.sides[side]![k + 1]!, g.sides[side]![k + 1]!, g.sides[side]![k]!];
        m.quad(a, b, c, d, [i / n, k / rows], [i / n, (k + 1) / rows], [(i + 1) / n, (k + 1) / rows], [(i + 1) / n, k / rows], mul(col, k ? 0.96 : 1.04), mat, [look(f, k / rows), look(f, (k + 1) / rows), look(g, (k + 1) / rows), look(g, k / rows)]);
      }
  if (!MID) stalk(m, [0, Math.floor(0.3 * n), Math.floor(0.6 * n), n - 1].map((i) => line[i]!), Math.max(0.008, 0.0065 * long), col, mat);
}

function fan(m: Mesh, foot: V3, way: (u: number) => V3, long: number, wide: number, droop: number, col: V3, mat: number, MID: boolean, r: () => number) {
  const mid = add(foot, mul(way(0.2), 0.5 * long)), hand = add(mid, mul(way(0.7), 0.5 * long)), w = way(1), s = unit(cross(w, Math.abs(w[1]) < 0.98 ? [0, 1, 0] : [1, 0, 0])), up0 = cross(s, w), up = up0[1] < 0 ? mul(up0, -1) : up0;
  stalk(m, [foot, mid, hand], Math.max(0.007, 0.011 * long), col, mat);
  // A disc open towards its stalk, a little folded, its points drooping.
  const n = MID ? 6 : 12, open = 2.35, fold = 0.14 + 0.12 * r();
  const at = (i: number, q: number): V3 => {
    const a = lerp(-open, open, i / n), flat = add(mul(w, Math.cos(a)), mul(s, Math.sin(a)));
    return add(hand, add(mul(flat, wide * q * (1 - 0.12 * Math.cos(a))), mul(up, wide * (fold * Math.abs(Math.sin(a)) * q - droop * 0.55 * q ** 3))));
  };
  const look = (i: number): V3 => unit(add(add(up, mul(s, 0.5 * Math.sin(lerp(-open, open, i / n)))), [0, 0.3, 0]));
  for (let i = 0; i < n; i++) {
    const steps = MID ? [0, 1] : [0, 0.55, 1];
    for (let k = 1; k < steps.length; k++) m.quad(at(i, steps[k - 1]!), at(i, steps[k]!), at(i + 1, steps[k]!), at(i + 1, steps[k - 1]!), [i / n, steps[k - 1]!], [i / n, steps[k]!], [(i + 1) / n, steps[k]!], [(i + 1) / n, steps[k - 1]!], col, mat, [look(i), look(i), look(i + 1), look(i + 1)]);
  }
}

function sword(m: Mesh, foot: V3, way: (u: number) => V3, long: number, wide: number, col: V3, mat: number, MID: boolean) {
  const n = MID ? 2 : 3, line: V3[] = [foot];
  for (let i = 1; i <= n; i++) line.push(add(line[i - 1]!, mul(way((i - 0.5) / n), long / n)));
  const s = unit(cross(way(0), Math.abs(way(0)[1]) < 0.98 ? [0, 1, 0] : [1, 0, 0])), half = [0.5, 0.95, 0.7, 0].map((k) => 0.5 * wide * k), up = (i: number): V3 => {
    const u = cross(s, way(i / n));
    return unit(add(u[1] < 0 ? mul(u, -1) : u, [0, 0.3, 0]));
  };
  const w = (i: number) => (MID ? [0.75, 0.95, 0][i]! * 0.5 * wide : half[i]!);
  for (let i = 0; i < n - 1; i++) {
    const [a, b, c, d] = [add(line[i]!, mul(s, -w(i))), add(line[i]!, mul(s, w(i))), add(line[i + 1]!, mul(s, w(i + 1))), add(line[i + 1]!, mul(s, -w(i + 1)))];
    m.quad(a, b, c, d, [i / n, -1], [i / n, 1], [(i + 1) / n, 1], [(i + 1) / n, -1], col, mat, [up(i), up(i), up(i + 1), up(i + 1)]);
  }
  const l = n - 1;
  m.tri([add(line[l]!, mul(s, -w(l))), add(line[l]!, mul(s, w(l))), line[n]!], [[l / n, -1], [l / n, 1], [1, 0]], col, mat, [up(l), up(l), up(n)]);
}

/** The numbers glTrees.ts reads of a tuft's leaves (three vec4; the last says they are such): which, how many leaflets to a frond's length, how broad each is in its own room. */
export const frondNumbers = (f: Frond): number[] => [{ feather: 1, lace: 2, fan: 3, sword: 4 }[f.make], f.make === 'fan' ? 20 : f.make === 'lace' ? 24 : Math.min(70, Math.max(24, f.long / 0.06)), f.make === 'feather' ? 0.62 : 0.9, f.make === 'lace' ? 0.6 : 1.6, 0, 0, 0, 0, 0, 0, 0, 5];
/** How far from its stem a tuft reaches, m. */
export const reachOf = (f: Frond) => f.long * (f.make === 'sword' ? 0.85 : Math.max(0.55, 0.92 - 0.28 * f.arch));
