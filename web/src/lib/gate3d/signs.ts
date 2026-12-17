// The signs on our own gate's ring: those on the DHD's keys, redrawn by hand as the prop's ring has them (the owner's request, 2026-12-07): slim bars, all as
// broad, straight from joint to joint, their ends spread into small feet, with a few flat plates, all of them as big as one another. (The DHD's are outlines of
// such bars; those in the owner's pictures of the show are carved so.) Drawn upright, in a square 100 units wide, y down. Pure.
import { OWN_ORIGIN, glyphById, originOf, ringOf, type GateSymbols } from '@stargate/shared';

type P = readonly [number, number];
/** A bar through these places (`bent`: in one curve); its ends, the first, then the last: a foot (`!`), cut straight (`-`), lost in another bar (`.`); `o`: closed on itself. */
type Bar = { to: readonly P[]; ends: string; w?: number; bent?: true };
/** A sign: its bars, its plates; `small`: so much smaller than the others, as on the prop. */
type Sign = { bars?: readonly Bar[]; plates?: readonly (readonly P[])[]; small?: number };
/** One edge of a piece of a sign: its corners, in order round it; `hole`: what is inside it is empty. */
export type Edge = { at: readonly P[]; hole: boolean };

/** How broad a bar is, how broad its foot, how far up the bar that goes, how hollow its sole. */
const BAR = { wide: 6, foot: 13.5, long: 11, hollow: 1.4 } as const;
/** How big a sign is as it lies on the ring: from corner to corner of its box, and its height at most, units. */
export const SIZE = { across: 117, tall: 88 } as const;

const p = (...xy: number[]): P[] => Array.from({ length: xy.length / 2 }, (_, i): P => [xy[2 * i]!, xy[2 * i + 1]!]);
const s = (ends: string, ...xy: number[]): Bar => ({ ends, to: p(...xy) });
const wide = (w: number, bar: Bar): Bar => ({ ...bar, w });
const bent = (bar: Bar): Bar => ({ ...bar, bent: true });
const dot = (x: number, y: number, r: number, sides = 8): P[] => Array.from({ length: sides }, (_, i): P => [x + r * Math.sin(((i + 0.5) / sides) * Math.PI * 2), y - r * Math.cos(((i + 0.5) / sides) * Math.PI * 2)]);

/** By the glyph's letter (shared glyphs.ts). */
export const SIGNS: Readonly<Record<string, Sign>> = {
  // Earth, Crater, Virgo, Bootes, Centaurus
  A: { bars: [{ ends: 'o', to: dot(50, 20, 10.5, 18) }, s('..', 22, 85, 50, 39.5, 78, 85)], plates: [p(8, 94, 20, 82, 26, 83.5, 33, 94), p(92, 94, 80, 82, 74, 83.5, 67, 94)] },
  B: { bars: [s('..', 35, 45, 24, 64, 29, 84), s('..', 63, 45, 76, 69, 76.5, 84)], plates: [p(31, 7, 80, 9, 67, 47, 32, 47), p(16, 94, 26, 82, 32, 82, 40, 94), p(65, 94, 73.5, 82, 79.5, 82, 90, 94)] },
  C: { bars: [s('..', 31.5, 41, 28, 25, 42, 12, 56, 11), s('o', 31, 41, 50, 42, 47, 62, 28, 60), s('.!', 50, 42, 88, 12), s('.!', 47, 62, 79, 79), s('.!', 28, 60, 15, 91)], plates: [p(48, 8.5, 69, 8, 54, 20, 47, 14)] },
  D: { bars: [s('-!', 59, 28, 27, 85), s('--', 52, 9, 87, 46)] },
  E: { bars: [s('!!', 78, 8, 69, 52, 76, 92), s('.!', 69, 52, 32, 45), s('--', 36, 75, 56, 62)], plates: [p(14, 77, 31, 76, 31, 93)] },
  // Libra, Serpens Caput, Norma, Scorpio, Corona Australis
  F: { bars: [s('.!', 31, 21, 64, 19.5, 79, 9), s('.!', 31, 85, 58, 65, 90, 64.5)], plates: [p(28, 16, 35, 24, 35, 79, 30, 92, 10, 52)] },
  G: { bars: [s('!.', 10, 64, 37, 46, 46, 47), s('.!', 54, 52, 73, 53, 90, 34)], plates: [p(36, 43.5, 61, 43.5, 54, 59)] },
  H: { plates: [p(60, 33, 89, 38.5, 78, 11), p(10, 86, 39, 90.5, 28, 63)], small: 0.82 },
  I: { bars: [bent(s('..', 18, 70, 32, 68, 43, 62, 51, 53, 56, 42, 59, 28, 61, 14)), s('.!', 60.5, 14.5, 86, 15, 89, 30, 77, 43), s('!!', 19, 41, 17, 92)] },
  J: { bars: [wide(6.6, bent(s('.-', 66, 33, 78, 39.5, 85.5, 49, 87, 61, 82, 73, 73, 82, 61, 86.5, 45, 87)))], plates: [p(72, 7, 77, 34, 53, 35), p(22, 61, 34, 85, 10, 85)] },
  // Scutum, Sagittarius, Aquila, Microscopium, Capricorn
  K: { bars: [s('.!', 55, 56, 88, 34), s('--', 31, 47, 57, 40)], plates: [p(6, 61, 50, 53, 59, 59, 56, 74)] },
  L: { bars: [s('.!', 43, 28, 43, 47, 48, 57, 34, 71, 41, 88, 80, 84, 86, 58), s('..', 43, 47, 24, 53)], plates: [p(22, 8, 66, 13, 84, 30.5, 41, 30.5), p(27, 37, 7, 66, 27, 60)] },
  M: { bars: [s('!.', 16, 27, 38, 65), s('.!', 38, 65, 54.5, 28, 93, 35), s('.!', 38, 62, 38, 79)] },
  N: { bars: [s('!!', 23.5, 12, 14, 79, 93, 70)], plates: [p(56, 29, 75, 40, 54.5, 48)] },
  O: { bars: [s('o', 24, 32.5, 78, 12, 80, 47, 79.5, 80), s('.!', 26, 32, 9, 37.5), s('.!', 79.5, 78, 83, 93)] },
  // Piscis Austrinus, Equuleus, Aquarius, Pegasus, Sculptor
  P: { bars: [s('o', 49.5, 10, 41, 17, 34.5, 56, 37, 77, 55, 87.5, 66.5, 80, 66, 69, 57.5, 48, 56, 25)] },
  Q: { bars: [s('!!', 40, 27, 14.5, 64, 82.5, 70.5, 84, 40)] },
  R: { bars: [s('!!', 10, 72, 30, 53, 30, 41, 41, 27, 51, 30, 60, 28, 89, 56), s('.!', 57, 30, 53, 44, 55, 63)], plates: [p(14.5, 35, 38, 24.5, 31, 43)] },
  S: { bars: [s('-!', 27, 41, 46, 41.5, 81, 31.5, 86, 14), s('.!', 38, 41.5, 48.5, 57.5, 84, 51, 91, 36), s('.!', 48.5, 57.5, 29, 83)], plates: [p(4, 68, 17, 63, 9.5, 52.5)] },
  T: { bars: [s('.!', 62, 72, 82, 10)], plates: [p(10, 70, 60, 70, 67, 76, 24, 92)] },
  // Pisces, Andromeda, Triangulum, Aries, Perseus
  U: { bars: [bent(s('..', 59, 21, 59.5, 40, 63, 60, 72, 74.5, 86, 89)), s('..', 86, 89, 31, 84.5)], plates: [p(59, 7, 68, 13.5, 67.5, 23.5, 54.5, 24, 50, 16.5), p(9, 83, 36, 76, 34, 86, 23, 92.5)] },
  V: { bars: [s('!!', 37, 7, 40.5, 24, 45.5, 52, 50.5, 71, 65, 88, 61.5, 62, 63, 43)], plates: [p(41, 17, 47.5, 22, 43.5, 29), p(47, 43, 53.5, 50, 49.5, 58), p(43, 45, 39, 51, 44, 57)] },
  W: { bars: [wide(7.6, s('o', 29, 17, 24.5, 88.5, 73, 79))] },
  X: { bars: [s('!!', 79, 10.5, 47.5, 40.5, 22.5, 90)] },
  Y: { bars: [s('-.', 36, 92, 24, 86, 26, 53, 38, 28, 67, 13), s('..', 66, 12, 65, 45)], plates: [p(62, 40, 68, 36, 81, 75, 60, 72)] },
  // Cetus, Taurus, Auriga, Eridanus, Orion
  Z: { bars: [s('o', 24, 47, 59, 50, 64, 80, 36.5, 87), bent(s('.!', 59, 50, 68, 42.5, 73, 33, 75.5, 21, 75.5, 6))] },
  a: { bars: [s('!!', 6.5, 49, 93, 39.5), bent(s('.!', 45, 46, 59, 53.5, 73, 58.5, 94, 62))] },
  b: { bars: [s('.!', 33, 32, 75.5, 28), s('.!', 16, 40, 16, 62.5, 53, 75)], plates: [p(22, 21, 39, 28, 34, 35.5, 20, 42, 11.5, 42, 7, 36), p(81, 46, 94, 53.5, 81, 61)] },
  c: { bars: [s('!!', 5.5, 29, 23, 29.5, 36, 39, 44.5, 54, 57, 46.5, 81.5, 55, 87.5, 79)], plates: [p(11, 31, 23, 31, 18.5, 40.5), p(27, 36, 39, 44, 31.5, 50)] },
  d: { bars: [s('!!', 10, 26, 16, 36, 16, 60, 9.5, 69), s('.-', 15, 35.5, 32, 39, 46, 40.5), s('.-', 15, 60.5, 33, 55.5, 48, 55), s('!!', 91, 23, 84, 33, 83, 66, 86.5, 78), s('.-', 84, 32, 61, 40), s('.-', 83, 66, 62, 57.5)], plates: [dot(52, 38, 3.6), dot(54.5, 47.5, 3.6), dot(55.5, 57, 3.6)] },
  // Canis Minor, Monoceros, Gemini, Hydra, Lynx
  e: { plates: [p(53, 9, 14, 34, 51, 51.5), p(50, 49.5, 86, 68, 48.5, 91)], small: 0.82 },
  f: { bars: [s('!.', 24, 11, 40, 22, 50.5, 58), s('.!', 30, 58.3, 85, 58.5, 82.5, 94)], plates: [p(11, 38, 44, 55.5, 44, 61, 11, 58)] },
  g: { bars: [s('o', 36, 28, 84, 58, 75, 77.5, 24, 46), s('.!', 36, 30, 36, 14), s('.!', 25.5, 45, 9, 57), s('.!', 83, 58.5, 97, 53)] },
  h: { bars: [s('-!', 11.5, 30, 13.5, 20, 21, 18, 48.5, 41), s('!-', 53.5, 77, 68.5, 69.5, 76, 82.5, 94, 82.5)], plates: [p(29, 57.5, 41, 50, 41, 66), dot(47.5, 67, 5, 4)] },
  i: { bars: [bent(s('!!', 7, 29, 25.5, 32, 39.5, 38, 51, 46.5, 59, 58, 67, 69.5, 80, 71.5, 95, 70))] },
  // Cancer, Sextans, Leo Minor, Leo; Abydos
  j: { bars: [bent(s('!!', 7, 34, 28, 40, 44, 49.5, 59.5, 75))], plates: [p(79, 46.5, 94, 45, 84, 33.5)] },
  k: { bars: [s('!!', 6, 18.5, 59, 31), s('--', 61, 46, 70.5, 62)], plates: [p(78, 71, 94, 79, 78, 88)] },
  l: { bars: [bent(s('!!', 12.5, 79, 28.5, 59, 45, 44.5, 65.5, 32, 92, 25.5))] },
  m: { bars: [s('!!', 14, 16, 26, 34, 37.5, 33, 44, 20, 57, 13, 83.5, 89), s('.!', 37.5, 33, 56, 74)] },
  n: { bars: [s('!.', 51, 6, 51, 52), s('!!', 12, 88, 51, 51, 90, 88)], plates: [p(15.5, 45, 31, 41, 28, 59), p(86.5, 45, 71, 41, 74, 59)] },
};

const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** Places on the curve through these (Catmull-Rom). */
function curve(to: readonly P[]): P[] {
  const at = (i: number) => to[Math.min(to.length - 1, Math.max(0, i))]!;
  const all: P[] = [to[0]!];
  for (let i = 0; i < to.length - 1; i++)
    for (const t of [1 / 3, 2 / 3, 1]) {
      const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
      const on = (k: 0 | 1) => 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t);
      all.push([on(0), on(1)]);
    }
  return all;
}

/** A bar's edges: one all round it, or, closed on itself, one on each side. */
function edgesOf({ to, ends, w = BAR.wide, bent: curved }: Bar): Edge[] {
  type Place = { x: number; y: number; half: number };
  const loop = ends === 'o';
  let line: Place[] = (curved ? curve(to) : to).map(([x, y]) => ({ x, y, half: w / 2 }));
  const spread = (list: Place[], kind: string): Place[] => {
    if (kind !== '!') return list;
    // (A curve's short steps, as far as the foot goes, taken as one.)
    const [end, ...rest] = list as [Place, ...Place[]];
    while (rest.length > 1 && curved && Math.hypot(rest[0]!.x - end.x, rest[0]!.y - end.y) < BAR.long) rest.shift();
    const far = Math.hypot(rest[0]!.x - end.x, rest[0]!.y - end.y);
    const long = Math.min(BAR.long, far * 0.75);
    const along = (d: number, half: number): Place => ({ x: mix(end.x, rest[0]!.x, d / far), y: mix(end.y, rest[0]!.y, d / far), half });
    return [along(0, BAR.foot / 2), along(0.42 * long, mix(w / 2, BAR.foot / 2, 0.4)), along(long, w / 2), ...rest];
  };
  if (!loop) {
    line = spread(line, ends[0]!);
    line = spread([...line].reverse(), ends[1]!).reverse();
  }
  const n = line.length;
  const way = (a: number, b: number): P => {
    const [u, v] = [line[(a + n) % n]!, line[(b + n) % n]!];
    const d = Math.hypot(v.x - u.x, v.y - u.y) || 1;
    return [(v.x - u.x) / d, (v.y - u.y) / d];
  };
  // Across each joint, as far out as keeps the bar as broad (a sharp one's point cut short).
  const sides = line.map((q, i): [P, P] => {
    const before = loop || i > 0 ? way(i - 1, i) : way(i, i + 1);
    const after = loop || i < n - 1 ? way(i, i + 1) : before;
    const across: P = [-(before[1] + after[1]), before[0] + after[0]];
    const size = Math.hypot(...across) || 1;
    const k = (q.half / size) * Math.min(3, 2 / size);
    return [[q.x + across[0] * k, q.y + across[1] * k], [q.x - across[0] * k, q.y - across[1] * k]];
  });
  const [left, right] = [sides.map((q) => q[0]), sides.map((q) => q[1])];
  if (loop) {
    const area = (r: readonly P[]) => Math.abs(r.reduce((sum, [x, y], i) => sum + x * r[(i + 1) % n]![1] - y * r[(i + 1) % n]![0], 0));
    return area(left) > area(right) ? [{ at: left, hole: false }, { at: right, hole: true }] : [{ at: right, hole: false }, { at: left, hole: true }];
  }
  const sole = (kind: string, end: Place, [x, y]: P): P[] => (kind === '!' ? [[end.x + x * BAR.hollow, end.y + y * BAR.hollow]] : []);
  return [{ hole: false, at: [...left, ...sole(ends[1]!, line[n - 1]!, way(n - 1, n - 2)), ...right.reverse(), ...sole(ends[0]!, line[0]!, way(0, 1))] }];
}

/**
 * How each lies on the gate's ring: turned so far clockwise (degrees) from how it stands upright in the address book. Found by laying them over the
 * ring's in today's drawing, which the owner finds accurate; but never mirrored, as Bootes, Eridanus, Hydra and Sextans fit it
 * best: the production's drawing of the DHD, and our DHD's keys, have them this way round.
 */
const TURN: Readonly<Record<string, number>> = {
  ...{ A: 0, B: 0, C: 75, D: 81, E: 225, F: 0, G: 144, H: 252, I: 3, J: 0, K: 96, L: 291, M: 252, N: 267, O: 315, P: 270, Q: 69, R: 141, S: 189, T: 12 },
  ...{ U: 276, V: 102, W: 318, X: 231, Y: 150, Z: 279, a: 6, b: 234, c: 144, d: 255, e: 243, f: 321, g: 0, h: 313, i: 312, j: 270, k: 174, l: 240, m: 321, n: 0 },
};

/** The box round some pieces: its middle, its size. */
function boxOf(pieces: readonly (readonly Edge[])[]) {
  const all = pieces.flat().flatMap((e) => e.at);
  const ends = (k: 0 | 1) => [Math.min(...all.map((q) => q[k])), Math.max(...all.map((q) => q[k]))] as const;
  const [[x0, x1], [y0, y1]] = [ends(0), ends(1)];
  return { x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 };
}

/** A sign's pieces as it lies on the ring, each with its edges, its middle at 0, 0: as big as the others are, its bars as broad. */
export function signOf(letter: string): Edge[][] {
  const sign = SIGNS[letter];
  if (!sign) return [];
  const a = ((TURN[letter] ?? 0) * Math.PI) / 180;
  const made = (k: number): Edge[][] => {
    const lay = ([x, y]: P): P => [k * ((x - 50) * Math.cos(a) - (y - 50) * Math.sin(a)), k * ((x - 50) * Math.sin(a) + (y - 50) * Math.cos(a))];
    return [...(sign.bars ?? []).map((bar) => edgesOf({ ...bar, to: bar.to.map(lay) })), ...(sign.plates ?? []).map((plate): Edge[] => [{ hole: false, at: plate.map(lay) }])];
  };
  // (Its bars and feet don't grow with it: a few tries.)
  let k = 1;
  for (let i = 0; i < 4; i++) {
    const { w, h } = boxOf(made(k));
    k *= Math.min((SIZE.across * (sign.small ?? 1)) / Math.hypot(w, h), SIZE.tall / h);
  }
  const pieces = made(k);
  const { x, y } = boxOf(pieces);
  return pieces.map((edges) => edges.map((e) => ({ ...e, at: e.at.map(([u, v]): P => [u - x, v - y]) })));
}

/** An edge with so much more stone all along it, units (less: below 0), its corners kept one for one (a sharp one's cut short). */
export function grown({ at, hole }: Edge, by: number): Edge {
  const n = at.length;
  const way = Math.sign(at.reduce((sum, [x, y], i) => sum + x * at[(i + 1) % n]![1] - y * at[(i + 1) % n]![0], 0)) * (hole ? -1 : 1);
  const out = (a: P, b: P): P => {
    const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
    return [((b[1] - a[1]) / d) * way, (-(b[0] - a[0]) / d) * way];
  };
  return {
    hole,
    at: at.map((q, i): P => {
      const [u, v] = [out(at[(i + n - 1) % n]!, q), out(q, at[(i + 1) % n]!)];
      const k = (2 * by) / Math.max(0.7, (u[0] + v[0]) ** 2 + (u[1] + v[1]) ** 2);
      return [q[0] + (u[0] + v[0]) * k, q[1] + (u[1] + v[1]) * k];
    }),
  };
}

/** How wide and tall a sign is as it lies on the ring. */
export function signBox(letter: string): { w: number; h: number } {
  const { w, h } = boxOf(signOf(letter));
  return { w, h };
}

/** How much is taken off each side of a point of origin's strokes, units: they come down to about the other signs' bars. */
const OWN_THIN = 1.7;
/** A gate's own point of origin (shared origin.ts) as it lies on the ring: as big as the other signs. */
export function originSign(address: string): Edge[][] {
  const pieces = originOf(address).map(({ at, hole }): Edge[] => [{ at, hole: false }, ...(hole ? [{ at: hole, hole: true }] : [])]);
  const { x, y, w, h } = boxOf(pieces);
  const k = Math.min(SIZE.across / Math.hypot(w, h), SIZE.tall / h);
  return pieces.map((edges) => edges.map((e) => grown({ ...e, at: e.at.map(([u, v]): P => [k * (u - x), k * (v - y)]) }, -OWN_THIN)));
}

/** A gate's signs by slot, clockwise from the top at rest, its point of origin the first (shared ring.ts). */
export const ringSigns = (gate: GateSymbols): Edge[][][] => ringOf(gate).map((id) => (id === OWN_ORIGIN ? originSign(gate.address) : signOf(glyphById(id)!.letter)));
