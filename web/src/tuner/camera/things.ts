// What lies and grows on the trial's land among its trees (thingPlaces.ts; the trees are ../trees/'s: forest.ts), made by code: bushes, ferns, flowers, mushrooms,
// logs, as the game's 2D scene draws them (lib/shapes.ts, lib/flora.ts), all round; its rocks and its stones are ../rocks/'s, each world's its own. A metre big
// each. `thingMesh`: the model; `farMesh`: a bush in fewer faces, for the sun's far shadows. Drawn by glThings.ts. Pure.
import { seededRandom } from '@stargate/shared';
import { BALLS, BROKEN, FORMS, STONES, WORN, type Form } from '../rocks/make.ts';
import { KINDS as FLORA, makeKind, type KindName } from '../trees/kinds.ts';
import { STRIDE, type Tree } from '../trees/make.ts';

/** (The rocks' forms side by side, worn then broken, and the stones': one is told by how many it comes after the first, thingPlaces.ts formOf; the flora's
 * plants after them, phases 2 to 5 of the biomes plan; the ground's own shapes last, part 10: 64 kinds, six bits, thingPlaces.ts KIND_BITS.) */
export const KINDS = ['bush', ...WORN, ...BROKEN, 'log', 'stump', 'fern', ...STONES, 'tuft', 'yellow', 'orange', 'white', 'mushroom', 'berry', 'lichen', 'cushion', 'spike', 'thorn', 'mound', 'greyShrub', 'tussock', 'paddle', 'heart', 'drift', 'cotton', 'feather', 'hummock', 'tipMound', 'bracken', 'heather', 'gorse', 'glasswort', 'lily', 'reed', 'cattail', 'papyrus', 'iris', 'pencils'] as const;
export type Kind = (typeof KINDS)[number];
/** What is rock: its model each world's own (../rocks/quarry.ts), the ball it fills the same in all of them. */
export const isRock = (kind: Kind): kind is Form => (FORMS as readonly Kind[]).includes(kind);
/** What is made here: the same in every world but for its colours. */
export type Grown = Exclude<Kind, Form>;
/**
 * The plants among them, the flora's kinds (trees/kinds.ts; the biomes plan's phase 2): drawn with the flora's models, their materials and their year, as the
 * forest's trees are (plantsGlsl.ts), each its grown one at the size today's was (SCALES); the berry shrub, the pale lichen, the cushion plant and the spike
 * of flowers new with them. Today's own models (thingMesh) stay for the rest.
 */
export const PLANTS = {
  bush: 'bush', log: 'log', stump: 'stump', fern: 'fern', yellow: 'flowerCup', orange: 'flowerGlobe', white: 'flowerUmbel', mushroom: 'mushroom',
  berry: 'dwarfShrub', lichen: 'palePuff', cushion: 'cushion', spike: 'flowerSpike',
  // (The savanna's thorn bushes and termite mounds, a desert's grey shrubs, the tussocks of a savanna and of a desert without cacti: phase 3.)
  thorn: 'thornBush', mound: 'termiteMound', greyShrub: 'greyShrub', tussock: 'tussock',
  // (A jungle's big leaves, in its gaps and on its banks: phase 5.)
  paddle: 'bigPaddle', heart: 'bigHeart',
  // (A beach's driftwood. The tundra's cotton grass, the steppe's feather grass: phase 6.)
  drift: 'driftwood', cotton: 'cottonGrass', feather: 'featherGrass',
  // (The ground's own shapes: a tundra's and a moor's earth hummocks, an old wood's windthrow mounds: part 10.)
  hummock: 'earthHummock', tipMound: 'tipMound',
  // (The evergreen forest's bracken on its dry side: phase 7.)
  bracken: 'bracken',
  // (The mediterranean's lavender and thyme, the heath's heather: phase 7.)
  heather: 'heather',
  // (A heath's gorse: phase 7.)
  gorse: 'gorse',
  // (The salt's ring of glasswort: phase 4.)
  glasswort: 'glasswort',
  // (Wet ground's, zone by zone out of its water: phase 8, wetGround.ts.)
  lily: 'lilyPad', reed: 'reed', cattail: 'cattail', papyrus: 'papyrus', iris: 'iris', pencils: 'pencilRoots',
} as const satisfies Partial<Record<Kind, KindName>>;
/** The plants new with the flora, none of today's in their place: their models a metre to their grown height (scaleOf). */
export const NEW_PLANTS: readonly Kind[] = ['berry', 'lichen', 'cushion', 'spike', 'thorn', 'mound', 'greyShrub', 'tussock', 'paddle', 'heart', 'drift', 'cotton', 'feather', 'hummock', 'tipMound', 'bracken', 'heather', 'gorse', 'glasswort', 'lily', 'reed', 'cattail', 'papyrus', 'iris', 'pencils'];
export type Plant = keyof typeof PLANTS;
export const isPlant = (kind: Kind): kind is Plant => kind in PLANTS;
const plants = new Map<Plant, Tree>();
/** A plant's model, the flora's grown one, in metres (made once: the twelve take some 30 ms). */
export function plantOf(kind: Plant): Tree {
  let tree = plants.get(kind);
  if (!tree) plants.set(kind, (tree = makeKind(PLANTS[kind], 1)));
  return tree;
}
/** How far up a model reaches (a log: how long it is), its corners so many numbers each. */
const reachOf = (corners: Float32Array, stride: number, along: boolean) => {
  let [low, high] = [Infinity, -Infinity];
  for (let i = 0; i < corners.length; i += stride) [low, high] = [Math.min(low, corners[i + (along ? 0 : 1)]!), Math.max(high, corners[i + (along ? 0 : 1)]!)];
  return along ? high - low : high;
};
const scales = new Map<Plant, number>();
/**
 * How many times smaller a plant's model is drawn than the flora makes it, as a thing's model is (some metre big, its size SIZED's): as high as today's was
 * (a log as long), a new one its grown height a metre; a bush a third higher, as broad then as today's round one (`FULLER`).
 */
const FULLER: Partial<Record<Plant, number>> = { bush: 1.3 };
export function scaleOf(kind: Plant): number {
  let s = scales.get(kind);
  if (s === undefined) {
    const own = plantOf(kind).full;
    const along = kind === 'log';
    const was = NEW_PLANTS.includes(kind) ? 1 : reachOf(thingMesh(kind), 9, along);
    scales.set(kind, (s = ((FULLER[kind] ?? 1) * was) / (along ? reachOf(own, STRIDE, true) : FLORA[PLANTS[kind]].high[1])));
  }
  return s;
}
/** What throws a shadow far off too. */
export const TALL: readonly Kind[] = ['bush', ...WORN, ...BROKEN];

type V3 = readonly [number, number, number];
/** The world's colours a thing takes (u_tints), by number; under them, how light. */
const [LEAF, LEAF2, ROCK, GRASS, MOSS, BARK] = [-1, -2, -3, -4, -5, -6];
const paint = (tint: number, light = 1): V3 => [tint, light, 0];
/** The number a rock's corners are told by (../rocks/make.ts rockMesh). */
export const ROCK_TINT = ROCK;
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
const BUSH = [[0, 0.3, 0, 0.42], [0.42, 0.2, 0.1, 0.3], [-0.34, 0.22, 0.2, 0.32], [0.06, 0.2, -0.36, 0.28]] as const;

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

/** Each kind's own draws begin here: where it stood among the kinds as they first were (kinds of trees and rocks between them, gone since): their shapes as they were. */
const DRAWS: Partial<Record<Grown, number>> = { bush: 4, log: 7, stump: 8, fern: 9, tuft: 11, yellow: 12, orange: 13, white: 14, mushroom: 15 };
export function thingMesh(kind: Grown): Float32Array {
  const f = new Faces();
  const random = seededRandom(77, DRAWS[kind] ?? 0);
  if (kind === 'bush') leafy(f, BUSH, [0, 0.05, 0], 0.1, 34, random);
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

/** The ball that holds what of a thing is over its ground: its middle, its radius (what it is seen as from afar is as wide: thingsGlsl.ts). */
export type Ball = { centre: readonly [number, number, number]; radius: number };
export const ballOf = (kind: Kind): Ball => (isRock(kind) ? { centre: [0, BALLS[kind].high, 0], radius: BALLS[kind].radius } : modelOf(kind));
/** A model, its corners nine numbers each, kept once made. */
export type Model = Ball & { corners: Float32Array };
const models = new Map<Grown, Model>();
export function modelOf(kind: Grown): Model {
  const kept = models.get(kind);
  if (kept) return kept;
  const corners = isPlant(kind) ? plantCorners(kind) : thingMesh(kind);
  const [low, high] = [[Infinity, 0, Infinity], [-Infinity, 0, -Infinity]] as [number[], number[]];
  const each = (visit: (p: V3) => void) => {
    for (let i = 0; i < corners.length; i += 9) visit([corners[i]!, Math.max(0, corners[i + 1]!), corners[i + 2]!]);
  };
  each((p) => p.forEach((v, k) => ((low[k] = Math.min(low[k]!, v)), (high[k] = Math.max(high[k]!, v)))));
  const centre = mid(low as unknown as V3, high as unknown as V3);
  let radius = 0;
  each((p) => (radius = Math.max(radius, Math.hypot(...less(p, centre)))));
  const made = { corners, centre, radius };
  models.set(kind, made);
  return made;
}

/** A plant's model as a thing's is kept (place, way out, colour: its own, none of the world's), at its size: what its ball is reckoned from. */
function plantCorners(kind: Plant): Float32Array {
  const [own, s] = [plantOf(kind).full, scaleOf(kind)];
  const out = new Float32Array((own.length / STRIDE) * 9);
  for (let i = 0, o = 0; i < own.length; i += STRIDE, o += 9) {
    for (let k = 0; k < 3; k++) [out[o + k], out[o + 3 + k], out[o + 6 + k]] = [own[i + k]! * s, own[i + 3 + k]!, 1];
  }
  return out;
}

/** A bush in as few faces as its outline takes. */
export function farMesh(): Float32Array {
  const f = new Faces();
  leafy(f, BUSH.slice(0, 3), [0, 0.05, 0], 0.16, 5, seededRandom(78, DRAWS.bush!), false);
  return new Float32Array(f.out);
}
