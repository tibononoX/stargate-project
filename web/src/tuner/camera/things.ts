// What stands and lies on the trial's land (land.ts), made by code: firs with drooping boughs, leafy crowns, bushes, ferns, flowers, mushrooms, stones, logs, as the
// game's 2D scene draws them (lib/shapes.ts, lib/flora.ts), all round. A metre big each (trees: a metre tall). `thingMesh`: near; `farMesh`: the trees and rocks further off. Pure.
import { seededRandom } from '@stargate/shared';

export const KINDS = ['fir', 'fir2', 'tree', 'tree2', 'bush', 'rock', 'rock2', 'log', 'stump', 'fern', 'stone', 'tuft', 'yellow', 'orange', 'white', 'mushroom'] as const;
export type Kind = (typeof KINDS)[number];
/** Seen from afar: the rest is drawn only near. */
export const TALL: readonly Kind[] = ['fir', 'fir2', 'tree', 'tree2', 'bush', 'rock', 'rock2'];

type V3 = readonly [number, number, number];
/** The world's colours a thing takes (u_tints), by number; under them, how light. */
const [LEAF, LEAF2, ROCK, GRASS, MOSS, BARK] = [-1, -2, -3, -4, -5, -6];
const paint = (tint: number, light = 1): V3 => [tint, light, 0];
const PALE: V3 = [0.62, 0.5, 0.35];

const unit = (v: V3): V3 => {
  const n = Math.hypot(...v) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
const less = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mid = (a: V3, b: V3, t = 0.5): V3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** Triangles: place, way out, colour. */
class Faces {
  readonly out: number[] = [];
  /** Flat, facing away from `from`; or each corner facing as `round` says: one smooth mass, however many pieces it is made of. */
  face(a: V3, b: V3, c: V3, color: V3 | ((up: number) => V3), from: V3 = [0, 0, 0], round?: (p: V3) => V3) {
    let n = unit(cross(less(b, a), less(c, a)));
    if (dot(n, less(mid(mid(a, b), c, 1 / 3), from)) < 0) n = [-n[0], -n[1], -n[2]];
    const tint = typeof color === 'function' ? color(n[1]) : color;
    for (const p of [a, b, c]) this.out.push(...p, ...(round?.(p) ?? n), ...tint);
  }
}

const T = (1 + Math.sqrt(5)) / 2;
const CORNERS: readonly V3[] = ([[-1, T, 0], [1, T, 0], [-1, -T, 0], [1, -T, 0], [0, -1, T], [0, 1, T], [0, -1, -T], [0, 1, -T], [T, 0, -1], [T, 0, 1], [-T, 0, -1], [-T, 0, 1]] as V3[]).map(unit);
const SIDES = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]] as const;
/** A rough ball, of 80 faces or 20. */
function ball(f: Faces, at: V3, r: V3, color: V3 | ((up: number) => V3), rough: number, random: () => number, fine = true, round?: (p: V3) => V3) {
  const points = [...CORNERS];
  let faces = SIDES.map((s) => [...s] as [number, number, number]);
  if (fine) {
    const made = new Map<string, number>();
    const middle = (a: number, b: number) => {
      const key = a < b ? `${a},${b}` : `${b},${a}`;
      if (!made.has(key)) made.set(key, points.push(unit(mid(points[a]!, points[b]!))) - 1);
      return made.get(key)!;
    };
    faces = faces.flatMap(([a, b, c]) => {
      const [x, y, z] = [middle(a, b), middle(b, c), middle(c, a)];
      return [[a, x, z], [b, y, x], [c, z, y], [x, y, z]] as [number, number, number][];
    });
  }
  const worn = points.map((p): V3 => {
    const k = 1 + rough * (random() - 0.5);
    return [at[0] + p[0] * r[0] * k, at[1] + p[1] * r[1] * k, at[2] + p[2] * r[2] * k];
  });
  for (const [a, b, c] of faces) f.face(worn[a]!, worn[b]!, worn[c]!, color, at, round);
}
/** A trunk, or any round piece from one place to another. */
function stick(f: Faces, a: V3, b: V3, r0: number, r1: number, sides: number, color: V3, end?: V3) {
  const way = unit(less(b, a));
  const u = unit(cross(way, Math.abs(way[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]));
  const v = cross(way, u);
  const at = (p: V3, r: number, i: number): V3 => {
    const t = (i / sides) * 2 * Math.PI;
    return [0, 1, 2].map((k) => p[k]! + r * (Math.cos(t) * u[k]! + Math.sin(t) * v[k]!)) as unknown as V3;
  };
  const m = mid(a, b);
  for (let i = 0; i < sides; i++) {
    f.face(at(a, r0, i), at(a, r0, i + 1), at(b, r1, i), color, m);
    f.face(at(a, r0, i + 1), at(b, r1, i + 1), at(b, r1, i), color, m);
    if (end) for (const [p, r] of [[a, r0], [b, r1]] as const) f.face(at(p, r, i), at(p, r, i + 1), p, end, m);
  }
}

/** A fir: rounds of boughs, each a ridge that droops to its tip, fringed; narrow or broad. */
function fir(f: Faces, random: () => number, broad: number) {
  stick(f, [0, -0.04, 0], [0, 0.5, 0], 0.021, 0.011, 6, paint(BARK));
  const ROUNDS = 15;
  for (let k = 0; k < ROUNDS; k++) {
    const t = k / (ROUNDS - 1);
    const y = 0.1 + 0.85 * t ** 0.95;
    const long = broad * (0.2 * (1 - t) ** 0.9 + 0.02);
    const boughs = Math.round(7 - 3 * t);
    const turned = k * 2.4;
    for (let i = 0; i < boughs; i++) {
      const a = turned + ((i + 0.35 * (random() - 0.5)) / boughs) * 2 * Math.PI;
      const l = long * (0.82 + 0.34 * random());
      const [c, s] = [Math.cos(a), Math.sin(a)];
      const at = (out: number, aside: number, up: number): V3 => [c * out - s * aside, y + up, s * out + c * aside];
      const wide = l * 0.36;
      const [root, ridge, tip] = [at(0, 0, 0.055), at(l * 0.55, 0, 0.004), at(l, 0, -0.36 * l)];
      // (Lit as the whole tree's side is, a little as the bough itself.)
      const round = (p: V3) => unit([p[0] * 1.2 + 0.02 * c, 0.1 * long + 0.015, p[2] * 1.2 + 0.02 * s]);
      const dark = paint(k % 2 ? LEAF : LEAF2, 0.86 + 0.24 * random());
      for (const side of [-1, 1]) {
        const edge = at(l * 0.6, side * wide, -0.2 * l - 0.008);
        const back = at(l * 0.2, side * wide * 0.75, -0.04 * l);
        f.face(root, back, ridge, dark, [0, y - 1, 0], round);
        f.face(back, edge, ridge, dark, [0, y - 1, 0], round);
        f.face(ridge, edge, tip, dark, [0, y - 1, 0], round);
        // (Its fringe: fingers of needles off its edge, hanging.)
        for (const [a0, a1, from, to, out, aside, down] of [[back, edge, 0, 0.55, 0.42, 1.25, 0.3], [back, edge, 0.5, 1, 0.68, 1.35, 0.42], [edge, tip, 0, 0.5, 0.88, 0.98, 0.46], [edge, tip, 0.45, 0.95, 1.04, 0.5, 0.5]] as const) f.face(mid(a0, a1, from), mid(a0, a1, to), at(l * out, side * wide * aside, -down * l), paint(dark[0], dark[1] * 0.92), [0, y - 1, 0], round);
      }
    }
  }
  for (let i = 0; i < 4; i++) f.face([Math.cos(i * 1.571) * 0.014, 0.9, Math.sin(i * 1.571) * 0.014], [Math.cos(i * 1.571 + 1.571) * 0.014, 0.9, Math.sin(i * 1.571 + 1.571) * 0.014], [0, 1.02, 0], paint(LEAF), [0, 0.9, 0]);
}

/** Heaps of leaves, lit as one, leaves sticking out all over their edges. */
function leafy(f: Faces, lobes: readonly (readonly [number, number, number, number])[], middle: V3, leaf: number, each: number, random: () => number, fine = true) {
  for (const [x, y, z, r] of lobes) {
    const at: V3 = [x, y, z];
    const round = (p: V3) => {
      const [own, all] = [unit(less(p, at)), unit(less(p, middle))];
      return unit([0.55 * own[0] + all[0], 0.55 * own[1] + all[1], 0.55 * own[2] + all[2]]);
    };
    const tint = paint(random() < 0.6 ? LEAF : LEAF2, 0.92 + 0.16 * random());
    // (Each its own shape, rough: heaps of leaves, never balls.)
    const [wide, deep] = [0.86 + 0.34 * random(), 0.86 + 0.34 * random()];
    ball(f, at, [r * wide, r * 0.78, r * deep], tint, fine ? 0.34 : 0.22, random, fine, round);
    for (let i = 0; i < each; i++) {
      const [up, a] = [1 - 1.7 * random(), random() * 2 * Math.PI];
      const flat = Math.sqrt(Math.max(0, 1 - up * up));
      const out: V3 = [Math.cos(a) * flat, up, Math.sin(a) * flat];
      const side = unit(cross(out, unit([random() - 0.5, random() - 0.5, random() - 0.5])));
      const p = (k: number, s: number): V3 => [0, 1, 2].map((n) => at[n]! + out[n]! * r * [wide, 0.78, deep][n]! * k + side[n]! * leaf * s) as unknown as V3;
      const o = 1 + (leaf * 1.1) / r;
      f.face(p(0.9, -0.8), p(0.9, 0.8), p(o, 0.5), paint(tint[0], tint[1] * (0.86 + 0.36 * random())), at, round);
    }
  }
}
const OAK = [[0.02, 0.8, 0.01, 0.17], [0.2, 0.63, 0.07, 0.16], [-0.19, 0.66, 0.04, 0.17], [0.03, 0.6, -0.21, 0.16], [-0.05, 0.56, 0.2, 0.15], [0.12, 0.78, -0.1, 0.13], [-0.12, 0.8, 0.1, 0.12], [0.15, 0.52, -0.1, 0.11], [0, 0.66, 0, 0.2], [-0.2, 0.52, -0.1, 0.11]] as const;
const TALLER = [[0.01, 0.87, 0, 0.1], [0.09, 0.71, 0.05, 0.12], [-0.09, 0.75, -0.02, 0.12], [0.03, 0.56, -0.1, 0.13], [-0.06, 0.53, 0.1, 0.13], [0.11, 0.46, 0.05, 0.1], [0, 0.66, 0, 0.14], [-0.1, 0.42, -0.06, 0.09]] as const;
const BUSH = [[0, 0.3, 0, 0.42], [0.42, 0.2, 0.1, 0.3], [-0.34, 0.22, 0.2, 0.32], [0.06, 0.2, -0.36, 0.28]] as const;
const stony = (up: number): V3 => (up > 0.72 ? paint(MOSS) : paint(ROCK));

function flower(f: Faces, color: V3, petals: number, size: number, random: () => number) {
  for (let i = 0; i < 4; i++) {
    const [x, z] = [(random() - 0.5) * 0.9, (random() - 0.5) * 0.9];
    const up = 0.55 + 0.45 * random();
    const [lx, lz] = [(random() - 0.5) * 0.3, (random() - 0.5) * 0.3];
    const top: V3 = [x + lx, up, z + lz];
    f.face([x - 0.02, -0.05, z], [x + 0.02, -0.05, z], top, paint(LEAF2), [0, -9, 0]);
    for (let p = 0; p < petals; p++) {
      const [a, b] = [(p / petals) * 2 * Math.PI, ((p + 0.82) / petals) * 2 * Math.PI];
      f.face(top, [top[0] + Math.cos(a) * size, up + size * 0.45, top[2] + Math.sin(a) * size], [top[0] + Math.cos(b) * size, up + size * 0.45, top[2] + Math.sin(b) * size], color, [0, -9, 0], () => [0, 1, 0]);
    }
  }
}

export function thingMesh(kind: Kind): Float32Array {
  const f = new Faces();
  const random = seededRandom(77, KINDS.indexOf(kind));
  if (kind === 'fir' || kind === 'fir2') fir(f, random, kind === 'fir' ? 1.05 : 0.8);
  else if (kind === 'tree') {
    stick(f, [0, -0.04, 0], [0, 0.6, 0], 0.032, 0.017, 7, paint(BARK));
    for (const [x, y, z] of OAK.slice(1, 5)) stick(f, [0, 0.36, 0], [x * 0.8, y, z * 0.8], 0.014, 0.006, 4, paint(BARK));
    leafy(f, OAK, [0, 0.6, 0], 0.04, 44, random);
  } else if (kind === 'tree2') {
    stick(f, [0, -0.04, 0], [0.01, 0.62, 0], 0.02, 0.011, 6, paint(BARK, 1.5));
    leafy(f, TALLER, [0, 0.6, 0], 0.034, 40, random);
  } else if (kind === 'bush') leafy(f, BUSH, [0, 0.05, 0], 0.1, 34, random);
  else if (kind === 'rock') ball(f, [0, 0.12, 0], [0.62, 0.42, 0.5], stony, 0.42, random);
  else if (kind === 'rock2') {
    ball(f, [0, 0.2, 0], [0.4, 0.5, 0.36], stony, 0.5, random);
    ball(f, [0.42, 0.04, 0.2], [0.26, 0.2, 0.22], stony, 0.5, random, false);
  } else if (kind === 'stone') for (const [x, z, r] of [[0, 0, 0.3], [0.5, 0.25, 0.15], [-0.35, 0.4, 0.11]] as const) ball(f, [x, r * 0.15, z], [r, r * 0.55, r * 0.8], paint(ROCK, 0.85 + 0.3 * random()), 0.4, random, false);
  else if (kind === 'log') {
    stick(f, [-0.5, 0.05, 0], [0.5, 0.065, 0.03], 0.075, 0.06, 9, paint(BARK, 1.1), PALE);
    stick(f, [0.16, 0.06, 0.01], [0.27, 0.2, 0.1], 0.02, 0.011, 5, paint(BARK, 1.1), PALE);
    for (const [x, r] of [[-0.3, 0.06], [-0.1, 0.07], [0.3, 0.05]] as const) ball(f, [x, 0.1, 0.005], [r * 1.5, 0.035, r * 0.8], paint(MOSS), 0.4, random, false);
  } else if (kind === 'stump') {
    stick(f, [0, -0.1, 0], [0, 0.6, 0], 0.5, 0.36, 10, paint(BARK, 1.1), PALE);
    for (let i = 0; i < 5; i++) stick(f, [Math.cos(i * 1.3) * 0.3, 0.14, Math.sin(i * 1.3) * 0.3], [Math.cos(i * 1.3) * 0.85, -0.1, Math.sin(i * 1.3) * 0.85], 0.15, 0.05, 5, paint(BARK, 1.1));
  } else if (kind === 'fern')
    for (let i = 0; i < 8; i++) {
      const a = ((i + 0.5 * random()) / 8) * 2 * Math.PI;
      const [c, s, long] = [Math.cos(a), Math.sin(a), 0.75 + 0.35 * random()];
      const at = (t: number, aside: number): V3 => [c * t * long * 0.85 - s * aside, 1.15 * t * long * (1 - 0.62 * t) * 0.95 - Math.abs(aside) * 0.25, s * t * long * 0.85 + c * aside];
      // (Its leaflets: a comb down each side, shorter towards its tip.)
      for (let k = 1; k <= 8; k++)
        for (const side of [-1, 1]) {
          const t = k / 9;
          f.face(at(t - 0.05, 0), at(t + 0.05, 0), at(t + 0.06, side * 0.24 * Math.sin(Math.PI * (0.16 + 0.84 * t)) ** 0.8), paint(side > 0 ? GRASS : LEAF2, side > 0 ? 0.8 : 1.15), [0, -3, 0], (p) => unit([p[0], 1.2, p[2]]));
        }
    }
  else if (kind === 'mushroom')
    for (const [x, z, h, r] of [[0, 0, 0.8, 0.36], [0.5, 0.2, 0.5, 0.24], [0.2, -0.45, 0.36, 0.18]] as const) {
      stick(f, [x, -0.1, z], [x, h, z], 0.07, 0.05, 5, [0.82, 0.76, 0.64]);
      for (let i = 0; i < 8; i++) {
        const p = (k: number, out: number, up: number): V3 => [x + Math.cos((k / 8) * 2 * Math.PI) * out, h + up, z + Math.sin((k / 8) * 2 * Math.PI) * out];
        const cap: V3 = [0.6, 0.4, 0.24];
        f.face(p(i, r, -0.06), p(i + 1, r, -0.06), p(i, r * 0.6, 0.15), cap, [x, h - 0.1, z]);
        f.face(p(i + 1, r, -0.06), p(i + 1, r * 0.6, 0.15), p(i, r * 0.6, 0.15), cap, [x, h - 0.1, z]);
        f.face(p(i, r * 0.6, 0.15), p(i + 1, r * 0.6, 0.15), [x, h + 0.22, z], cap, [x, h - 0.1, z]);
        f.face(p(i, r, -0.06), p(i + 1, r, -0.06), [x, h, z], [0.8, 0.72, 0.58], [x, h + 1, z]);
      }
    }
  else if (kind === 'yellow') flower(f, [0.93, 0.76, 0.18], 5, 0.13, random);
  else if (kind === 'orange') flower(f, [0.92, 0.42, 0.2], 4, 0.14, random);
  else if (kind === 'white') flower(f, [0.9, 0.9, 0.86], 6, 0.12, random);
  else
    for (let i = 0; i < 26; i++) {
      const [a, lean, up] = [i * 2.4, 0.1 + 0.42 * random(), 0.45 + 0.6 * random()];
      const [c, s] = [Math.cos(a), Math.sin(a)];
      const at = (out: number, aside: number, h: number): V3 => [c * out - s * aside, h, s * out + c * aside];
      const tint = paint(GRASS, 0.64 + 0.22 * random());
      const root = 0.16 * random();
      f.face(at(root, -0.016, -0.05), at(root, 0.016, -0.05), at(root + lean * 0.4, 0.012, up * 0.7), tint, [0, -3, 0], () => [0, 1, 0]);
      f.face(at(root, -0.016, -0.05), at(root + lean * 0.4, 0.012, up * 0.7), at(root + lean, 0, up), tint, [0, -3, 0], () => [0, 1, 0]);
    }
  return new Float32Array(f.out);
}

/** The same from some way off: their outline, in as few faces as that takes. */
export function farMesh(kind: Kind): Float32Array {
  const f = new Faces();
  const random = seededRandom(78, KINDS.indexOf(kind));
  if (kind === 'fir' || kind === 'fir2') {
    const broad = kind === 'fir' ? 1.05 : 0.8;
    stick(f, [0, -0.04, 0], [0, 0.2, 0], 0.021, 0.018, 3, paint(BARK));
    for (let k = 0; k < 5; k++) {
      const [y, r] = [0.07 + 0.165 * k, broad * (0.2 * (1 - k / 5.4) ** 0.9 + 0.01)];
      const at = (i: number): V3 => {
        const a = (i / 14) * 2 * Math.PI + k;
        const out = r * (i % 2 ? 1.12 : 0.62);
        return [Math.cos(a) * out, y - (i % 2 ? 0.02 : -0.02), Math.sin(a) * out];
      };
      for (let i = 0; i < 14; i++) f.face(at(i), at((i + 1) % 14), [0, y + 0.29 - 0.018 * k, 0], paint(k % 2 ? LEAF : LEAF2, 0.97), [0, y, 0], (p) => unit([p[0], 0.07, p[2]]));
    }
  } else if (kind === 'tree' || kind === 'tree2') {
    stick(f, [0, -0.04, 0], [0, 0.6, 0], kind === 'tree' ? 0.03 : 0.018, 0.014, 3, paint(BARK));
    leafy(f, kind === 'tree' ? OAK.slice(0, 6) : TALLER.slice(0, 5), [0, 0.6, 0], 0.06, 8, random, false);
  } else if (kind === 'bush') leafy(f, BUSH.slice(0, 3), [0, 0.05, 0], 0.16, 5, random, false);
  else ball(f, kind === 'rock' ? [0, 0.12, 0] : [0, 0.2, 0], kind === 'rock' ? [0.62, 0.42, 0.5] : [0.4, 0.5, 0.36], stony, 0.4, random, false);
  return new Float32Array(f.out);
}
