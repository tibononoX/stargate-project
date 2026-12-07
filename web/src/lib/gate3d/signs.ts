// The gate's signs, drawn for this game: the show's constellations, each in strokes cut as with a chisel, straight from point to point,
// fine, broader where they end. One drawing for whoever needs it (the gate's ring now; the DHD, the keyboard and the address book could
// take it in place of the font). In a square 100 units wide, y down, upright as at the gate's top. Pure.

type P = readonly [number, number];
/** A stroke through these points (`bent`: in one curve): its ends broad (`!`), plain (`-`), or lost in another stroke (`.`): first, then last; `o`: closed on itself. */
type Stroke = { to: readonly P[]; ends: string; w?: number; bent?: true };
/** A sign: its strokes, and its solid pieces. */
type Sign = { strokes?: readonly Stroke[]; solid?: readonly (readonly P[])[] };

const s = (ends: string, ...xy: number[]): Stroke => ({ ends, to: pairs(xy) });
const wide = (w: number, stroke: Stroke): Stroke => ({ ...stroke, w });
const bent = (stroke: Stroke): Stroke => ({ ...stroke, bent: true });
const mix = (a: number, b: number, k: number) => a + (b - a) * k;
const pairs = (xy: readonly number[]): P[] => Array.from({ length: xy.length / 2 }, (_, i): P => [xy[2 * i]!, xy[2 * i + 1]!]);
const p = (...xy: number[]) => pairs(xy);
const dot = (x: number, y: number, r: number, sides = 8) => Array.from({ length: sides }, (_, i): P => [x + r * Math.sin(((i + 0.5) / sides) * Math.PI * 2), y - r * Math.cos(((i + 0.5) / sides) * Math.PI * 2)]);
const hoop = (x: number, y: number, r: number): Stroke => ({ ends: 'o', to: dot(x, y, r, 20) });

/** By the glyph's letter (shared glyphs.ts). */
export const SIGNS: Readonly<Record<string, Sign>> = {
  // Earth, Crater, Virgo, Bootes, Centaurus
  A: { strokes: [hoop(50, 17, 10.5), s('.!', 50, 30, 17, 90), s('.!', 50, 30, 83, 90)], solid: [dot(50, 17, 3, 8)] },
  B: { strokes: [s('o', 40, 47, 41, 11, 82, 13, 69, 47), s('.!', 40, 47, 29, 66, 33, 90), s('.!', 69, 47, 80, 67, 79, 90)] },
  C: { strokes: [s('-.', 64, 9, 43, 11, 27, 25, 33, 42), s('o', 33, 42, 47, 45, 44, 60, 31, 58), s('.!', 47, 45, 86, 15), s('.!', 44, 60, 76, 80), s('.!', 31, 58, 14, 89)] },
  D: { strokes: [s('-!', 57, 28, 24, 86), wide(6, s('--', 53, 12, 86, 45))] },
  E: { strokes: [s('!!', 78, 9, 69, 52, 77, 91), s('.!', 69, 52, 33, 44), wide(6, s('--', 36, 75, 55, 62))], solid: [p(14, 78, 31, 78, 31, 94)] },
  // Libra, Serpens Caput, Norma, Scorpio, Corona Australis
  F: { strokes: [s('.!', 31, 20, 64, 18, 82, 11), s('.!', 33, 84, 58, 65, 89, 64)], solid: [p(29, 16, 10, 53, 31, 93, 37, 82, 35, 24)] },
  G: { strokes: [s('!.', 9, 64, 38, 47, 57, 53), s('.!', 55, 53, 76, 53, 91, 35)], solid: [p(37, 43, 62, 44, 56, 60)] },
  H: { strokes: [s('o', 79, 23, 91, 48, 62, 44), s('o', 37, 63, 47, 90, 15, 87)] },
  I: { strokes: [bent(s('..', 18, 71, 36, 68, 50, 57, 57, 38, 60, 11)), s('.!', 59.5, 12, 88, 13, 91, 32, 81, 46), s('!!', 18, 46, 17, 91)] },
  J: { strokes: [wide(6.5, bent(s('.-', 60, 32, 78, 41, 87, 58, 82, 78, 70, 89, 46, 89)))], solid: [p(72, 7, 77, 34, 52, 34), p(23, 58, 37, 86, 7, 86)] },
  // Scutum, Sagittarius, Aquila, Microscopium, Capricorn
  K: { strokes: [s('.!', 53, 58, 88, 35), wide(5.5, s('--', 32, 47, 55, 41))], solid: [p(5, 62, 52, 53, 60, 59, 56, 76)] },
  L: { strokes: [s('.-', 43, 26, 43, 45, 49, 57, 34, 69, 41, 87, 82, 84, 87, 60), s('..', 43, 47, 24, 55)], solid: [p(22, 6, 66, 12, 86, 31, 43, 31), p(26, 36, 5, 68, 27, 60)] },
  M: { strokes: [s('!.', 12, 29, 36, 72), s('.!', 36, 72, 56, 28, 94, 36)], solid: [p(31, 66, 42, 66, 47, 80, 27, 81)] },
  N: { strokes: [s('!!', 22, 10, 15, 83, 93, 72)], solid: [p(56, 27, 78, 41, 54, 50)] },
  O: { strokes: [s('o', 21, 36, 77, 13, 82, 38, 80, 82), s('.!', 80, 80, 84, 94), s('.-', 24, 35, 10, 39)] },
  // Piscis Austrinus, Equuleus, Aquarius, Pegasus, Sculptor
  P: { strokes: [s('o', 50, 11, 57, 27, 59, 50, 67, 70, 67, 82, 55, 88, 36, 78, 33, 58, 40, 18)] },
  Q: { strokes: [s('!!', 39, 12, 12, 66, 86, 73, 87, 38)] },
  R: { strokes: [s('!.', 10, 74, 31, 55, 31, 40, 42, 27, 54, 29), s('.!', 52, 29, 62, 27, 91, 53), s('.-', 31, 41, 15, 35), s('.!', 54, 28, 57, 46, 53, 66)] },
  S: { strokes: [s('-!', 27, 42, 46, 41, 82, 31, 88, 12), s('.!', 36, 42, 50, 58, 85, 53, 92, 34), s('.!', 50, 57, 31, 86)], solid: [p(9, 54, 16, 67, 4, 69)] },
  T: { strokes: [s('!.', 84, 11, 64, 74)], solid: [p(8, 70, 60, 70, 71, 78, 24, 94)] },
  // Pisces, Andromeda, Triangulum, Aries, Perseus
  U: { strokes: [bent(s('..', 59, 20, 59, 44, 64, 64, 86, 91)), s('..', 86, 89, 28, 85)], solid: [p(59, 5, 69, 13, 68, 25, 55, 26, 49, 17), p(6, 84, 38, 75, 34, 86, 23, 94)] },
  V: { strokes: [s('!!', 36, 7, 40, 30, 43, 53, 49, 72, 65, 88, 62, 44)] },
  W: { strokes: [wide(5.5, s('o', 29, 14, 74, 81, 25, 89))] },
  X: { strokes: [s('!!', 81, 9, 47, 42, 20, 91)] },
  Y: { strokes: [wide(5.5, s('-.', 36, 93, 24, 88, 26, 53, 38, 27, 66, 13))], solid: [p(59, 20, 69, 6, 69, 28, 83, 78, 60, 73, 63, 58)] },
  // Cetus, Taurus, Auriga, Eridanus, Orion
  Z: { strokes: [s('o', 23, 39, 59, 44, 64, 79, 36, 89), bent(s('.!', 59, 44, 73, 28, 76, 6))] },
  a: { strokes: [s('!!', 6, 49, 93, 40), bent(s('.!', 44, 46, 70, 59, 94, 63))] },
  b: { strokes: [s('!.', 92, 28, 42, 33, 18, 38), s('.!', 16, 36, 16, 62, 54, 75)], solid: [p(22, 20, 42, 28, 21, 43, 5, 36), p(83, 45, 95, 53, 83, 61)] },
  c: { strokes: [s('!!', 6, 28, 25, 28, 39, 39, 48, 53, 58, 45, 83, 54, 89, 80)], solid: [p(22, 34, 40, 40, 44, 58)] },
  d: { strokes: [s('!!', 14, 26, 14, 68), s('.-', 14, 34, 28, 38, 43, 40), s('.-', 14, 62, 30, 56, 46, 55), s('!!', 86, 23, 84, 77), s('.-', 86, 29, 63, 39), s('.-', 84, 71, 63, 60)], solid: [dot(53, 38, 4), dot(55, 47.5, 4), dot(55, 57, 4)] },
  // Canis Minor, Monoceros, Gemini, Hydra, Lynx
  e: { strokes: [s('o', 51, 12, 18, 34, 49, 49), s('o', 51, 51, 83, 67, 49, 88)] },
  f: { strokes: [s('!.', 28, 8, 37, 20, 50, 57), s('.!', 12, 57, 50, 58, 86, 58, 84, 93)], solid: [p(7, 33, 8, 61, 47, 61)] },
  g: { strokes: [s('o', 36, 28, 82, 57, 72, 77, 26, 46), s('.!', 36, 28, 35, 13), s('.!', 26, 46, 8, 57), s('.-', 82, 57, 95, 50)] },
  h: { strokes: [s('-!', 8, 28, 10, 21, 21, 18, 48, 42), s('--', 58, 86, 60, 73, 70, 71, 77, 84, 95, 84)], solid: [p(41, 49, 41, 67, 30, 58), dot(48, 70, 5.5, 4)] },
  i: { strokes: [bent(s('!!', 6, 28, 30, 31, 50, 47, 66, 71, 96, 73))] },
  // Cancer, Sextans, Leo Minor, Leo; Abydos
  j: { strokes: [bent(s('!!', 6, 34, 34, 37, 49, 50, 59, 74))], solid: [p(87, 45, 96, 55, 82, 57)] },
  k: { strokes: [s('!!', 8, 19, 60, 31), wide(6, s('--', 61, 46, 72, 62))], solid: [p(80, 70, 95, 81, 80, 93)] },
  l: { strokes: [bent(s('!!', 11, 81, 29, 57, 52, 39, 94, 23))] },
  m: { strokes: [s('!!', 13, 14, 25, 34, 38, 33, 46, 18, 58, 11, 83, 93), s('.!', 39, 32, 58, 74)] },
  n: { strokes: [s('!.', 51, 7, 51, 50), s('.!', 51, 48, 14, 85), s('.!', 51, 48, 88, 85)], solid: [p(15, 45, 31, 41, 27, 60), p(87, 45, 71, 41, 75, 60)] },
};

/** A stroke's width, how broad its broad ends get, and over what length. */
const WIDTH = 5.8;
const BROAD = 12.5;
const FLARE = 13;

/** A piece of a sign: places on its two sides, facing each other, from one end to the other; `loop`: the last joins the first. */
export type Piece = { left: P[]; right: P[]; loop: boolean };

/** Points on the curve through these (Catmull-Rom). */
function curve(to: readonly P[]): P[] {
  const at = (i: number) => to[Math.min(to.length - 1, Math.max(0, i))]!;
  const all: P[] = [to[0]!];
  for (let i = 0; i < to.length - 1; i++)
    for (const t of [0.25, 0.5, 0.75, 1]) {
      const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
      const on = (k: 0 | 1) => 0.5 * (2 * b[k] + (c[k] - a[k]) * t + (2 * a[k] - 5 * b[k] + 4 * c[k] - d[k]) * t * t + (3 * b[k] - a[k] - 3 * c[k] + d[k]) * t * t * t);
      all.push([on(0), on(1)]);
    }
  return all;
}

/** A stroke as a strip, `more` units broader all round. */
function strip({ to, ends, w = WIDTH, bent }: Stroke, more: number): Piece {
  const loop = ends === 'o';
  const half = w / 2;
  let line = (bent ? curve(to) : to).map(([x, y]) => ({ x, y, half }));
  if (!loop) {
    const end = (at: 'first' | 'last') => {
      const kind = ends[at === 'first' ? 0 : 1];
      const list = at === 'first' ? line : [...line].reverse();
      // (A curve's short steps, as far as the broad end goes, taken as one.)
      while (kind === '!' && list.length > 2 && Math.hypot(list[1]!.x - list[0]!.x, list[1]!.y - list[0]!.y) < FLARE) list.splice(1, 1);
      const [a, b] = [list[0]!, list[1]!];
      const far = Math.hypot(b.x - a.x, b.y - a.y);
      const along = (k: number, half_: number) => ({ x: a.x + ((b.x - a.x) * k) / far, y: a.y + ((b.y - a.y) * k) / far, half: half_ });
      const made = kind === '!' ? [along(-more, BROAD / 2), along(Math.min(FLARE, far * 0.6) / 2, mix(BROAD / 2, half, 0.72)), along(Math.min(FLARE, far * 0.6), half)] : [along(kind === '-' ? -more : 0, half)];
      const rest = [...made, ...list.slice(1)];
      line = at === 'first' ? rest : rest.reverse();
    };
    end('first');
    end('last');
  }
  const left: P[] = [];
  const right: P[] = [];
  const n = line.length;
  line.forEach((q, i) => {
    const way = (a: number, b: number): P => {
      const [u, v] = [line[(a + n) % n]!, line[(b + n) % n]!];
      const d = Math.hypot(v.x - u.x, v.y - u.y) || 1;
      return [(v.x - u.x) / d, (v.y - u.y) / d];
    };
    const before = loop || i > 0 ? way(i - 1, i) : way(i, i + 1);
    const after = loop || i < n - 1 ? way(i, i + 1) : before;
    // Across the corner, as far out as keeps both sides as wide (a sharp one cut short).
    const across: P = [-(before[1] + after[1]), before[0] + after[0]];
    const size = Math.hypot(...across) || 1;
    const k = ((q.half + more) / size) * Math.min(2.6, 2 / size);
    left.push([q.x + across[0] * k, q.y + across[1] * k]);
    right.push([q.x - across[0] * k, q.y - across[1] * k]);
  });
  return { left, right, loop };
}

/** A solid piece (no hollows in it), grown by `more`, as a strip from its first side to the opposite one. */
function block(points: readonly P[], more: number): Piece {
  const n = points.length;
  const turn = Math.sign(points.reduce((sum, [x, y], i) => sum + x * points[(i + 1) % n]![1] - y * points[(i + 1) % n]![0], 0));
  const grown = points.map((q, i): P => {
    const normal = (a: P, b: P): P => {
      const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1;
      return [((b[1] - a[1]) / d) * turn, (-(b[0] - a[0]) / d) * turn];
    };
    const [u, v] = [normal(points[(i + n - 1) % n]!, q), normal(q, points[(i + 1) % n]!)];
    const size2 = (u[0] + v[0]) ** 2 + (u[1] + v[1]) ** 2;
    const k = (2 * more) / Math.max(0.5, size2);
    return [q[0] + (u[0] + v[0]) * k, q[1] + (u[1] + v[1]) * k];
  });
  const left: P[] = [];
  const right: P[] = [];
  for (let i = 0, j = n - 1; i <= j; i++, j--) {
    left.push(grown[i]!);
    right.push(grown[j]!);
  }
  return { left, right, loop: false };
}

/**
 * How each lies on the gate's ring: turned so far clockwise (degrees) from how it stands upright in the address book. Found by laying these over the
 * ring's in today's drawing, which the owner finds accurate; but never mirrored, as Bootes, Eridanus, Hydra and Sextans fit it
 * best: the production's drawing of the DHD, and our DHD's keys, have them this way round.
 */
const TURN: Readonly<Record<string, number>> = {
  ...{ A: 0, B: 0, C: 75, D: 81, E: 225, F: 0, G: 144, H: 252, I: 3, J: 0, K: 96, L: 291, M: 252, N: 267, O: 315, P: 270, Q: 69, R: 141, S: 189, T: 12 },
  ...{ U: 276, V: 102, W: 318, X: 231, Y: 150, Z: 279, a: 6, b: 234, c: 144, d: 255, e: 243, f: 321, g: 0, h: 313, i: 312, j: 270, k: 174, l: 240, m: 321, n: 0 },
};

/** A sign's pieces, `more` units broader all round (its dark edge); `laid`: as it lies on the ring. */
export function piecesOf(letter: string, more = 0, laid = false): Piece[] {
  const sign = SIGNS[letter];
  if (!sign) return [];
  const pieces = [...(sign.strokes ?? []).map((st) => strip(st, more)), ...(sign.solid ?? []).map((b) => block(b, more))];
  if (!laid) return pieces;
  const a = ((TURN[letter] ?? 0) * Math.PI) / 180;
  const lay = ([x, y]: P): P => {
    const [u, v] = [x - 50, y - 50];
    return [50 + u * Math.cos(a) - v * Math.sin(a), 50 + u * Math.sin(a) + v * Math.cos(a)];
  };
  return pieces.map((q) => ({ left: q.left.map(lay), right: q.right.map(lay), loop: q.loop }));
}

/** The box round a sign as it lies on the ring. */
export function signBox(letter: string): { x: number; y: number; w: number; h: number } {
  const all = piecesOf(letter, 0, true).flatMap((q) => [...q.left, ...q.right]);
  const [x0, x1] = [Math.min(...all.map((q) => q[0])), Math.max(...all.map((q) => q[0]))];
  const [y0, y1] = [Math.min(...all.map((q) => q[1])), Math.max(...all.map((q) => q[1]))];
  return { x: x0, y: y0, w: x1 - x0, h: y1 - y0 };
}

/** The ring's letters by slot, clockwise: Earth's point of origin in the first (shared glyphs.ts `ringSlot`). */
export const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklm';
