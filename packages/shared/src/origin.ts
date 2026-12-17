// A gate's own point of origin, drawn from its address (the owner, 2026-12-17: each gate its own, "closer to the styling of the original ones", as in the show: then no address holds
// it, and every gate reaches every other). In a square 100 wide, in the glyphs' own style: of the 40, 27 are of one piece, of one to four strokes, lopsided, leaning, uneven in
// thickness, their ends flared: a few stars joined up. So a path that bends, an arc, a path with a branch, a loop with a tail, a line broken, a long ring, two side by side, a frame as
// a bone, wedges alone (`starsOf`); one in six has a small piece apart; one in twenty-five is of a rarer kind, more of a picture (`partsOf`). Drawn again while too like one of the 40
// (originGlyphs.ts), any way round, or a cross with bent arms. How it was settled: docs/point-of-origin/. Pure: the same number, the same symbol, on the server and in the browser.
import { ORIGIN_GLYPHS } from './originGlyphs.js';

type P = [number, number];
/** A piece of a symbol, in a square 100 wide, y down: its outline, and that of the hole in it. */
export type OriginShape = { at: P[]; hole?: P[] };
type Part = { line: P[]; ends: number; closed: boolean; wide: number } | { area: P[] } | { disc: [number, number, number] } | { ring: [number, number, number, number] };
type Stroke = { path?: P[]; ends?: number; closed?: boolean; full?: P[] };
/** A stroke's end spread out: from so far back, to so far past it, so much to each side, cut so much aslant. */
type Flare = { back: number; out: number; big: number; lean: number };
type Piece = readonly [P, P];
type Random = () => number;

const far = (a: P, b: P) => Math.hypot(a[0] - b[0], a[1] - b[1]);
const on = (p: P, way: number, long: number): P => [p[0] + Math.cos(way) * long, p[1] + Math.sin(way) * long];
const wayOf = (a: P, b: P) => Math.atan2(b[1] - a[1], b[0] - a[0]);
const pieces = (path: readonly P[], closed = false): Piece[] => path.slice(closed ? 0 : 1).map((p, i) => [path.at(closed ? i - 1 : i)!, p]);
/** How far a piece of a stroke is from another. */
function gap(a: Piece, b: Piece): number {
  let least = 1e9;
  for (let i = 0; i <= 6; i++) for (let j = 0; j <= 6; j++) { const [s, t] = [i / 6, j / 6]; least = Math.min(least, Math.hypot(a[0][0] + (a[1][0] - a[0][0]) * s - b[0][0] - (b[1][0] - b[0][0]) * t, a[0][1] + (a[1][1] - a[0][1]) * s - b[0][1] - (b[1][1] - b[0][1]) * t)); }
  return least;
}
/** What these places take: left, top, right, bottom. */
function boxOf(paths: readonly (readonly P[])[]): [number, number, number, number] {
  const box: [number, number, number, number] = [1e9, 1e9, -1e9, -1e9];
  for (const path of paths) for (const [x, y] of path) { box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y); box[2] = Math.max(box[2], x); box[3] = Math.max(box[3], y); }
  return box;
}

/** A stroke along a path, so wide at each of its places, its corners come to their point: one outline (closed, with a hole), so that it has no seams. */
function strokeOf(path: readonly P[], wide: readonly number[], closed: boolean, first: Flare | null, last: Flare | null): OriginShape {
  const n = path.length, at = (i: number) => path[closed ? (i + n) % n : Math.min(n - 1, Math.max(0, i))]!;
  const sides = path.map((p, i): Piece => {
    const [a, b] = [at(i - 1), at(i + 1)], w1 = a === p ? wayOf(p, b) : wayOf(a, p), w2 = b === p ? wayOf(a, p) : wayOf(p, b);
    const half = Math.atan2(Math.sin(w2 - w1), Math.cos(w2 - w1)) / 2, m = w1 + half + Math.PI / 2, long = wide[i]! / 2 / Math.max(0.3, Math.cos(half));
    return [on(p, m, long), on(p, m, -long)];
  });
  const [left, right] = [sides.map((s) => s[0]), sides.map((s) => s[1])];
  if (closed) { const size = (l: P[]) => { const [x0, y0, x1, y1] = boxOf([l]); return (x1 - x0) * (y1 - y0); }; return size(left) > size(right) ? { at: left, hole: right } : { at: right, hole: left }; }
  /** An end's corners, going out, from the side that is on its left, or the stroke's own cut. */
  const end = (f: Flare | null, p: P, q: P, w: number, v: number, cut: P[]): P[] => {
    if (!f) return cut;
    const out = wayOf(q, p), long = far(p, q), back = Math.min(f.back, long * 0.6), b = on(p, out, -back), held = (w + ((v - w) * back) / long) / 2;
    return [on(b, out + Math.PI / 2, held), on(on(p, out, f.out + f.lean), out + Math.PI / 2, f.big), on(on(p, out, f.out - f.lean), out - Math.PI / 2, f.big), on(b, out - Math.PI / 2, held)];
  };
  const tail = end(last, path[n - 1]!, path[n - 2]!, wide[n - 1]!, wide[n - 2]!, [left[n - 1]!, right[n - 1]!]);
  const head = end(first, path[0]!, path[1]!, wide[0]!, wide[1]!, [right[0]!, left[0]!]);
  return { at: [...left.slice(1, -1), ...tail, ...right.slice(1, -1).reverse(), ...head] };
}

const round = (x: number, y: number, r: number): P[] => Array.from({ length: 20 }, (_, i) => on([x, y], (i * Math.PI) / 10, r));
/** A part of the rarer kind's as shapes, each place moved so. */
function shapesOf(p: Part, move: (p: P) => P): OriginShape[] {
  if ('area' in p) return [{ at: p.area.map(move) }];
  if ('disc' in p) return [{ at: round(...p.disc).map(move) }];
  if ('ring' in p) { const [x, y, r, w] = p.ring; return [{ at: round(x, y, r + w / 2).map(move), hole: round(x, y, r - w / 2).map(move) }]; }
  const s = p.wide / WIDE, flare: Flare = { back: 12 * s, out: 3 * s, big: 9 * s, lean: 0 };
  return [strokeOf(p.line.map(move), p.line.map(() => p.wide), p.closed, p.ends & 1 ? flare : null, p.ends & 2 ? flare : null)];
}
const WIDE = 9.5;
/** The rarer kind: of the parts it is made of, a line's `ends` are those flared (1 the first, 2 the last). */
function partsOf(r: Random): { kind: string; shapes: OriginShape[] } {
  const parts: Part[] = [];
  const pick = <T>(l: readonly T[]): T => l[Math.floor(r() * l.length)]!, near = (v: number, by: number) => v + (r() - 0.5) * 2 * by;
  const line = (at: P[], ends = 3, closed = false, wide: number = WIDE) => parts.push({ line: at, ends, closed, wide });
  const arc = (x: number, y: number, R: number, from: number, to: number, n = 10): P[] => Array.from({ length: n + 1 }, (_, i): P => { const a = ((from + ((to - from) * i) / n) * Math.PI) / 180; return [x + R * Math.cos(a), y + R * Math.sin(a)]; });
  const moon = (x: number, y: number, s: number, up: boolean) => parts.push({ area: [...arc(x, y, 11 * s, up ? 180 : 0, up ? 360 : 180, 10), ...arc(x, y + (up ? 7 : -7) * s, 13 * s, up ? -32 : 32, up ? -148 : 148, 10)] });
  const marks: Record<string, (x: number, y: number) => unknown> = {
    sun: (x, y) => parts.push({ disc: [x, y, 9] }),
    ring: (x, y) => parts.push({ ring: [x, y, 8, 5.5] }),
    moon: (x, y) => moon(x, y, 1, false),
    arch: (x, y) => moon(x, y, 1, true),
    wedge: (x, y) => parts.push({ area: [[x - 9, y - 7], [x + 9, y - 7], [x, y + 10]] }),
    peak: (x, y) => parts.push({ area: [[x - 9, y + 7], [x + 9, y + 7], [x, y - 10]] }),
    gem: (x, y) => parts.push({ area: [[x, y - 10], [x + 8, y], [x, y + 10], [x - 8, y]] }),
    block: (x, y) => parts.push({ area: [[x - 7, y - 7], [x + 7, y - 7], [x + 7, y + 7], [x - 7, y + 7]] }),
    bar: (x, y) => parts.push({ area: [[x - 10, y - 3.5], [x + 10, y - 3.5], [x + 10, y + 3.5], [x - 10, y + 3.5]] }),
    bars: (x, y) => [-5.5, 5.5].forEach((d) => parts.push({ area: [[x - 9, y + d - 2.8], [x + 9, y + d - 2.8], [x + 9, y + d + 2.8], [x - 9, y + d + 2.8]] })),
    dots: (x, y) => [-8.5, 8.5].forEach((d) => parts.push({ disc: [x + d, y, 5] })),
  };
  const [j, k, l] = [near(0, 7), near(0, 6), near(0, 6)];
  // Each draws its strokes and gives the places it leaves free (two together: the same mark on both sides).
  const shapes: Record<string, () => P[][]> = {
    peak: () => (line([[18, 88], [50 + j, 36 + k], [82, 88]]), [[[50 + j, 13]], [[50, 78]]]),
    fork: () => (line([[50, 90], [50, 52]], 1), line([[20, 22 + k], [50, 54], [80, 22 - k]]), [[[50, 20]], [[24, 74], [76, 74]]]),
    house: () => (line([[20, 88], [26, 44], [50, 26 + k], [74, 44], [80, 88]]), [[[50, 58]], [[50, 84]]]),
    cup: () => (line([[16, 34 + k], [32, 84], [68, 84], [84, 34 - k]]), [[[50, 56]], [[50, 26]]]),
    gate: () => (line([[28 + j, 12], [30, 88]]), line([[72 - j, 12], [70, 88]]), line([[30, 50 + k], [70, 50 + l]], 0), [[[50, 24]], [[50, 78]]]),
    gem: () => (line([[50, 12], [84, 50 + k], [50, 88], [16, 50 + l]], 0, true), [[[50, 50]]]),
    bolt: () => (line([[22, 20], [62 + j, 32], [38 + j, 64], [80, 84]]), [[[82, 46]], [[18, 62]]]),
    branch: () => (line([[26, 14], [26, 86], [82, 86]]), line([[26, 50 + k], [58, 38 + l]], 2), [[[64, 64]], [[76, 18]]]),
    wings: () => (line([[14, 30 + k], [50, 52], [86, 30 - k]]), line([[26, 74], [50, 90], [74, 74]]), [[[50, 22]]]),
    ladder: () => (line([[34, 12], [34 + j, 88]]), line([[34, 34 + k], [78, 26]], 2), line([[34 + j / 2, 62 + l], [78, 70]], 2), [[[66, 48]], [[14, 50]]]),
    trident: () => (line([[50, 90], [50, 14]]), line([[18, 24 + k], [24, 58], [76, 58], [82, 24 - k]]), [[[24, 82], [76, 82]]]),
    hook: () => (line([[24, 88], [24, 30 + k], [56, 16], [80, 42 + l], [60, 62]]), [[[52, 42]], [[66, 84]]]),
    anvil: () => (line([[16, 20], [84, 20]]), line([[50, 20], [50, 62]], 0), line([[26, 88], [50, 60 + k], [74, 88]]), [[[24, 46], [76, 46]]]),
    sickle: () => (line(arc(50, 50 + k / 2, 33, 130, 400, 14)), [[[50, 50 + k / 2]], [[56, 90]]]),
    bow: () => (line(arc(50, 22, 42, 160, 20, 10)), line([[50, 64], [50, 92]], 2), [[[50, 34]], [[22, 82], [78, 82]]]),
    tower: () => (line([[30, 88], [38, 14]]), line([[70, 88], [62, 14]]), line([[26, 14], [74, 14]]), [[[50, 42]], [[50, 76]]]),
    cross: () => (line([[20, 18 + k], [80, 84]]), line([[80, 18 + l], [20, 84]]), [[[50, 18]], [[18, 50], [82, 50]], [[50, 86]]]),
    steps: () => (line([[12, 84], [34, 84], [34, 58 + k / 2], [58, 58 + k / 2], [58, 32], [86, 32]]), [[[26, 32]], [[76, 70]]]),
    kite: () => (line([[50, 12], [78, 42 + k], [50, 62], [22, 42 + k]], 0, true), line([[50, 62], [50 + j, 92]], 2), [[[50, 40 + k / 2]], [[24, 78], [76, 78]]]),
    flag: () => (line([[28, 12], [28, 90]]), line([[28, 18], [80, 36 + k], [28, 56]], 0), [[[48, 37]], [[62, 76]]]),
    river: () => (line([[12, 38 + k], [34, 22], [62, 42], [88, 24 + l]]), line([[12, 68 + k], [34, 52], [62, 72], [88, 54 + l]]), [[[50, 92]], [[50, 10]]]),
    jaw: () => (line([[78, 14], [30, 26 + k], [22, 50], [30, 74 + l], [78, 86]]), [[[52, 50]], [[80, 50]]]),
    heron: () => (line([[18, 30 + k], [44, 14], [56, 46], [42, 88]]), line([[56, 46], [86, 60 + l]], 2), [[[24, 60]], [[78, 26]]]),
    pillars: () => (line([[22, 88], [22, 30 + k]]), line([[50, 88], [50, 14]]), line([[78, 88], [78, 30 + k]]), [([[36, 12], [64, 12]] as P[]).slice(0, r() < 0.5 ? 2 : 0)].filter((p) => p.length)),
  };
  // The rarer: no strokes of the common kind, one symbol in eight, none quite the same twice.
  const some = (from: number, to: number) => from + Math.floor(r() * (to - from + 1));
  const rare: Record<string, () => void> = {
    stripes: () => { const n = some(4, 7), wide = near(29, 5); for (let i = 0; i < n; i++) { const [t, b] = [i / n, (i + 0.6) / n]; const x = (v: number) => wide * (1 - v); parts.push({ area: [[50 - x(t), 12 + 78 * t + 3], [50 + x(t), 12 + 78 * t - 3], [50 + x(b), 12 + 78 * b - 3], [50 - x(b), 12 + 78 * b + 3]] }); } },
    dawn: () => { const n = some(3, 6), R = some(12, 18); parts.push(r() < 0.6 ? { disc: [50, 56, R] } : { ring: [50, 56, R - 3, 7] }); for (let i = 0; i < n; i++) { const a = Math.PI * (1.1 + (0.8 * i) / (n - 1)); line([[50 + 42 * Math.cos(a), 56 + 42 * Math.sin(a)], [50 + 25 * Math.cos(a), 56 + 25 * Math.sin(a)]], r() < 0.5 ? 1 : 0, false, 7); } if (r() < 0.8) line([[14, 88], [86, 88]]); },
    orbits: () => { parts.push({ ring: [50, 50, 35, 7] }); marks[pick(['sun', 'gem', 'wedge', 'block', 'ring'])]!(50, 50); const n = some(1, 4); let a = r() * 6.283; for (let i = 0; i < n; i++, a += 0.9 + r() * 1.4) parts.push({ disc: [50 + 35 * Math.cos(a), 50 + 35 * Math.sin(a), near(9, 2.5)] }); },
    moons: () => { const n = some(2, 6), from = r() * 6.283, full = r() < 0.5; marks[pick(['sun', 'gem', 'block', 'ring', 'peak'])]!(50, 50); for (let i = 0; i < n; i++) { const a = from + (i * 6.283) / n, [x, y] = [50 + 33 * Math.cos(a), 50 + 33 * Math.sin(a)]; parts.push(full || (i === 0 && n > 2) ? { disc: [x, y, n > 4 ? 8 : 10] } : { ring: [x, y, n > 4 ? 6.5 : 8.5, 5] }); } },
    pyramid: () => { const n = some(3, 5), wide = near(38, 7), top = some(5, 14), high = 72 / n; for (let i = 0; i < n; i++) { const h = top + ((wide - top) * i) / (n - 1), y = 24 + high * i; parts.push({ area: [[50 - h, y], [50 + h, y], [50 + h + 4, y + high * 0.68], [50 - h - 4, y + high * 0.68]] }); } if (r() < 0.7) marks[pick(['sun', 'ring', 'moon', 'gem'])]!(50, 8); },
    eye: () => { line([[10, 50 + l], [50, 24 + k], [90, 50 - l], [50, 76 - k]], 0, true); marks[pick(['sun', 'ring', 'gem', 'block'])]!(50, 50); const n = some(0, 3); for (let i = 0; i < n; i++) line([[50 + (i - (n - 1) / 2) * 22, 96], [50 + (i - (n - 1) / 2) * 18, 82]], 1, false, 7); },
    star: () => { const n = some(3, 5), from = r(); const [A, B] = [near(40, 4), near(30, 7)]; for (let i = 0; i < n; i++) { const a = from + (i * Math.PI) / n, R = i % 2 ? B : A; line([[50 - R * Math.cos(a), 50 - R * Math.sin(a)], [50 + R * Math.cos(a), 50 + R * Math.sin(a)]], 3, false, 7); } },
    comet: () => { parts.push({ disc: [70, 28, 14] }); for (const [d, long] of [[-14, near(52, 8)], [0, near(66, 6)], [14, near(52, 8)]] as const) line([[62 + d * 0.7, 40 + d * 0.7], [62 + d * 0.7 - long * 0.72, 40 + d * 0.7 + long * 0.72]], 2, false, 7); },
  };
  let kind: string;
  if (r() < 1 / 8) rare[(kind = pick(Object.keys(rare)))]!();
  else {
    const free = shapes[(kind = pick(Object.keys(shapes)))]!();
    const many = [1, 1, 2, 2, 3][Math.floor(r() * 5)]!;
    for (let i = 0; i < many && free.length; i++) {
      const mark = pick(Object.keys(marks));
      for (const [x, y] of free.splice(Math.floor(r() * free.length), 1)[0]!) marks[mark]!(x, y);
    }
  }
  // Turned over or leant, as a whole (never leant, those of crossing strokes: small, they read as another shape).
  const UPRIGHT = ['trident', 'ladder', 'cross', 'steps', 'anvil', 'pyramid'];
  const [flip, over] = [r() < 0.5, kind !== 'dawn' && r() < 0.3], lean = pick([0, 0, 0, -14, 12, 24, -24]) * (r() < 0.7 && !UPRIGHT.includes(kind) ? 1 : 0) * (Math.PI / 180);
  const at = ([x, y]: P): P => { const [u, v] = [(x - 50) * (flip ? -1 : 1), (y - 50) * (over ? -1 : 1)]; return [50 + u * Math.cos(lean) - v * Math.sin(lean), 50 + u * Math.sin(lean) + v * Math.cos(lean)]; };
  return { kind, shapes: parts.flatMap((p) => shapesOf(p, at)) };
}
/**
 * The common kind: strokes as of stars joined up. Its lines first, then set in its square, then as thick as each star has it (so many corners a piece, `area`).
 */
function starsOf(r: Random): { kind: string; shapes: OriginShape[] } | null {
  const between = (a: number, b: number) => a + r() * (b - a), one = () => (r() < 0.5 ? -1 : 1);
  // (So many of each in a hundred, as the ring has them, more or less.)
  const MANY: Record<string, number> = { path: 20, branch: 15, loop: 10, arc: 8, wedge: 8, broken: 11, ring: 7, twin: 7, bone: 14, body: 5, wedges: 3, glass: 3 };
  let u = r() * Object.values(MANY).reduce((a, b) => a + b, 0);
  const kind = Object.keys(MANY).find((k) => (u -= MANY[k]!) < 0) ?? 'path';
  /** How near two of its pieces may come, and how short one may be. */
  const [NEAR, SHORT] = ({ twin: [13, 12], bone: [11, 8], ring: [13, 7], broken: [8, 9] } as Record<string, [number, number]>)[kind] ?? [17, 16];
  for (let go = 0; go < 60; go++) {
    let way = between(0, 6.283);
    /** Its lines: each a path, closed or not, its ends flared (1 the first, 2 the last). */
    const lines: Stroke[] = [];
    const path = (from: P, n: number, turns: (i: number) => number): P[] => { const out = [from]; for (let i = 0; i < n; i++) { out.push(on(out.at(-1)!, way, between(24, 52))); way += turns(i); } return out; };
    if (kind === 'arc') {
      const bend = one() * between(0.5, 1.5), n = 8, curve: P[] = [[0, 0]];
      for (let i = 0; i < n; i++) curve.push(on(curve.at(-1)!, (way += bend / n), 11));
      // (Half of them with a straight piece on, as a ladle's.)
      if (r() < 0.6) curve.push(on(curve.at(-1)!, way - one() * between(0.6, 1.5), between(22, 38)));
      lines.push({ path: curve, ends: 3 });
    } else if (kind === 'path') {
      // (From one side to the other, or curling round: a hook, an open shape.)
      const curls = r() < 0.5, side = one();
      lines.push({ path: path([0, 0], 2 + Math.floor(r() * 3), (i) => (curls ? side : side * (i % 2 ? -1 : 1)) * between(0.55, 1.75)), ends: 3 });
    } else if (kind === 'branch') {
      const side = one(), main = path([0, 0], 2 + Math.floor(r() * 2), (i) => side * (i % 2 ? -1 : 1) * between(0.4, 1.3));
      lines.push({ path: main, ends: 3 });
      const at = 1 + Math.floor(r() * (main.length - 2)), [a, p, b]: [P, P, P] = [main[at - 1]!, main[at]!, main[at + 1]!];
      // (Out on the side its bend leaves open.)
      const out = wayOf([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], p) + between(-0.5, 0.5), first = on(p, out, between(22, 38));
      lines.push({ path: r() < 0.3 ? [p, first, on(first, out + one() * between(0.7, 1.4), between(18, 28))] : [p, first], ends: 2 });
    } else if (kind === 'loop') {
      const n = r() < 0.55 ? 3 : 4, from = way, loop = Array.from({ length: n }, (_, i) => on([0, 0], from + ((i + between(-0.2, 0.2)) * 6.283) / n, between(22, 44)));
      lines.push({ path: loop, closed: true, ends: 0 });
      // (A bare triangle is one of the glyphs': always a tail.)
      if (n === 3 || r() < 0.75) { const c = loop[Math.floor(r() * n)]!, tail = wayOf([0, 0], c) + between(-0.7, 0.7), first = on(c, tail, between(20, 36)); lines.push({ path: r() < 0.4 ? [c, first, on(first, tail + one() * between(0.7, 1.5), between(18, 28))] : [c, first], ends: 2 }); }
    } else if (kind === 'broken') {
      // (A long bent line, broken at one or two of its bends.)
      const n = 3 + Math.floor(r() * 3), side = one(), whole = path([0, 0], n, (i) => side * (i % 2 ? -1 : 1) * between(0.5, 1.5)), breaks = new Set([1 + Math.floor(r() * (n - 1)), r() < 0.55 ? 1 + Math.floor(r() * (n - 1)) : -1]);
      let from: P[] = [whole[0]!], first = 1;
      for (let i = 1; i <= n; i++) {
        const here = whole[i]!;
        if (!breaks.has(i)) { from.push(here); continue; }
        lines.push({ path: [...from, on(here, wayOf(here, whole[i - 1]!), 7)], ends: first });
        [from, first] = [[on(here, wayOf(here, whole[i + 1]!), 7)], 0];
      }
      lines.push({ path: from, ends: first + 2 });
    } else if (kind === 'ring') {
      // (A long loop, rounded off by its many corners.)
      const n = 6 + Math.floor(r() * 3), [A, B] = [40, between(13, 21)];
      const round = Array.from({ length: n }, (_, i) => { const t = ((i + between(-0.16, 0.16)) * 6.283) / n, k = between(0.86, 1.1); return on(on([0, 0], way, A * k * Math.cos(t)), way + 1.571, B * k * Math.sin(t)); });
      lines.push({ path: round, closed: true, ends: 0 });
      if (r() < 0.3) lines.push({ path: [round[0]!, on(round[0]!, way + between(-0.5, 0.5), between(18, 28))], ends: 2 });
    } else if (kind === 'twin') {
      // (Two side by side, joined at an end or not.)
      const long = between(60, 78), off = between(20, 28) * one(), bend = between(-0.5, 0.5), a: P[] = [[0, 0], on([0, 0], way, long * between(0.4, 0.6))];
      a.push(on(a[1]!, way + bend, long * 0.5));
      const b = a.slice(r() < 0.5 ? 0 : 1).map((p) => on(on(p, way + 1.571, off * between(0.85, 1.15)), way, between(-5, 5)));
      const joined = r() < 0.5;
      if (joined) lines.push({ path: [...a, ...[...b].reverse()], ends: 3 });
      else lines.push({ path: a, ends: 3 }, { path: b, ends: 3 });
    } else if (kind === 'bone') {
      // (Two bowed at one another, held by bars or by what lies between.)
      const t = (x: number, y: number) => on(on([0, 0], way, x), way + 1.571, y), [w, mid] = [between(17, 24), between(7, 10)], bow = (k: number): [P, P, P, P] => [t(-40, k * w * between(0.85, 1.1)), t(-13, k * mid), t(13, k * mid), t(40, k * w * between(0.85, 1.1))];
      const [a, b] = [bow(1), bow(-1)], held = r();
      if (held < 0.45) lines.push({ path: [...a, ...[...b].reverse()], closed: true, ends: 0 });
      else if (held < 0.75) lines.push({ path: [...a.slice(0, 2), b[1], b[0]], ends: 3 }, { path: [a[3], a[2], b[2], b[3]], ends: 3 });
      else lines.push({ path: a, ends: 3 }, { path: b, ends: 3 });
    } else if (kind === 'body') {
      // (A solid body on two legs, or with two arms.)
      const t = (x: number, y: number) => on(on([0, 0], way, x), way + 1.571, y), [a, b] = [between(13, 20), between(20, 28)], flat = [t(-a, between(-5, 5)), t(a, between(-5, 5)), t(b, -between(24, 32)), t(-b, -between(20, 30))];
      lines.push({ full: flat });
      for (const k of [-1, 1]) { const c = flat[k < 0 ? 0 : 1]!, knee = on(c, way + 1.571 - k * between(0.1, 0.6), between(17, 24)); lines.push({ path: r() < 0.6 ? [c, knee, on(knee, way + 1.571 + k * between(-0.3, 0.8), between(17, 24))] : [c, knee], ends: 2 }); }
    } else if (kind === 'wedges') {
      const n = 2 + Math.floor(r() * 2), turn = between(0, 6.283);
      for (let i = 0; i < n; i++) { const c = on(on([0, 0], way, i * 34), way + 1.571, between(-9, 9)), big = between(11, 16); lines.push({ full: [0, 1, 2].map((k) => on(c, turn + k * 2.094 + between(-0.25, 0.25), big)) }); }
    } else if (kind === 'glass') {
      // (Two wedges point to point.)
      const t = (x: number, y: number) => on(on([0, 0], way, x), way + 1.571, y), lean = between(-10, 10);
      // (One piece, narrow at its waist.)
      const end = (k: number): [P, P] => [t(k * between(26, 40), between(13, 24) + lean * k), t(k * between(26, 40), -between(13, 24) + lean * k)], [l, m] = [end(-1), end(1)];
      lines.push({ full: [l[0], t(0, 3.5), m[0], m[1], t(0, -3.5), l[1]] });
      if (r() < 0.4) lines.push({ path: [l[0], on(l[0], way + between(2.2, 3), between(22, 32))], ends: 2 });
    } else {
      const base = between(26, 40), tip = on([0, 0], way, between(26, 40));
      lines.push({ full: [on([0, 0], way + 1.57, base / 2), on([0, 0], way - 1.57, base / 2), tip] });
      const out = r() < 0.5 ? way + 3.14 + between(-0.5, 0.5) : way + one() * between(1.1, 1.9), start: P = r() < 0.5 ? [0, 0] : tip;
      const first = on(start, start === tip ? way + between(-0.6, 0.6) : out, between(26, 46));
      lines.push({ path: r() < 0.6 ? [start, first, on(first, wayOf(start, first) + one() * between(0.6, 1.5), between(20, 36))] : [start, first], ends: 2 });
    }
    // (A stroke out of a solid piece starts well inside it, or it would touch it by a corner alone.)
    for (const l of lines) {
      const q = l.path?.[0];
      const body = q && lines.find(({ full }) => full && (full.some((p) => far(p, q) < 1e-6) || (kind === 'wedge' && q[0] === 0 && q[1] === 0)))?.full;
      if (!q || !body) continue;
      const [cx, cy] = [body.reduce((t, p) => t + p[0], 0) / body.length, body.reduce((t, p) => t + p[1], 0) / body.length];
      l.path = [[q[0] + (cx - q[0]) * 0.45, q[1] + (cy - q[1]) * 0.45], ...l.path!.slice(1)];
    }
    // Set in its square, as large as it goes.
    const [x0, y0, x1, y1] = boxOf(lines.map((l) => l.path ?? l.full!));
    if (!['arc', 'twin', 'wedges'].includes(kind) && Math.min(x1 - x0, y1 - y0) < 0.3 * Math.max(x1 - x0, y1 - y0)) continue;
    const k = Math.min(kind === 'wedges' ? 1.1 : 9, 80 / Math.max(x1 - x0, y1 - y0)), set = (p: P): P => [50 + (p[0] - (x0 + x1) / 2) * k, 50 + (p[1] - (y0 + y1) / 2) * k];
    for (const l of lines) { if (l.path) l.path = l.path.map(set); if (l.full) l.full = l.full.map(set); }
    // (No piece too near another it does not touch, nor too short, nor too sharp a bend: blots.)
    const bits = lines.flatMap((l) => (l.path && kind !== 'arc' ? pieces(l.path, l.closed) : []));
    /** Whether two pieces meet, and how sharply: the angle between them, radians; null, they do not. */
    const meet = (a: Piece, b: Piece): number | null => {
      for (const [p, c] of [a, [a[1], a[0]]] as Piece[]) for (const [q, d] of [b, [b[1], b[0]]] as Piece[]) if (far(p, q) < 1e-6) { const w = Math.abs(wayOf(p, c) - wayOf(p, d)) % 6.283; return Math.min(w, 6.283 - w); }
      return null;
    };
    if (bits.some((a, i) => far(...a) < SHORT || bits.slice(0, i).some((b) => { const w = meet(a, b); return w === null ? gap(a, b) < NEAR : w < 0.78; }))) continue;
    // As thick as it is at each star, uneven; its ends flared, some cut aslant.
    const shapes: OriginShape[] = [], thick = between(9, 12) * (({ twin: 0.85, bone: 0.75, ring: 0.9, broken: 0.9 } as Record<string, number>)[kind] ?? 1);
    for (const l of lines) {
      if (!l.path) { shapes.push({ at: l.full! }); continue; }
      const n = l.path.length, [first, last] = [thick * between(0.75, 1.3), thick * between(0.75, 1.3)];
      // (A curve from one thickness to another, smoothly; else each star its own.)
      const wide = l.path.map((_, i) => (kind === 'arc' ? first + ((last - first) * i) / (n - 1) : thick * between(0.78, 1.3)));
      const end = (w: number): Flare => ({ back: 9, out: 3, big: r() < 0.8 ? Math.max(w / 2, between(8, 10.5)) : w / 2, lean: between(-3.5, 3.5) });
      shapes.push(strokeOf(l.path, wide, l.closed === true, (l.ends ?? 0) & 1 ? end(wide[0]!) : null, (l.ends ?? 0) & 2 ? end(wide.at(-1)!) : null));
    }
    // One in six: a small wedge apart, where there is room.
    if (r() < 1 / 6 && !['wedges', 'broken', 'bone'].includes(kind)) {
      const sides = shapes.flatMap((s) => [...pieces(s.at, true), ...(s.hole ? pieces(s.hole, true) : [])]);
      for (let t = 0; t < 30; t++) {
        const p: P = [between(12, 88), between(12, 88)], d = Math.min(...sides.map((b) => gap([p, p], b)));
        if (d < 15 || d > 24 || within(shapes, p[0], p[1])) continue;
        const w = between(0, 6.283);
        shapes.push({ at: [0, 1, 2].map((i) => on(p, w + i * 2.094 + between(-0.25, 0.25), between(8, 11))) });
        break;
      }
    }
    return { kind, shapes };
  }
  return null;
}
/** How it looks at `SIDE` by `SIDE`, fitted to its square, 0 to 1 a cell, softened: what two symbols are compared by. */
const SIDE = 20;
function holds(area: readonly P[], x: number, y: number): boolean {
  let inside = false;
  for (let i = 0, j = area.length - 1; i < area.length; j = i++) { const [a, b] = [area[i]!, area[j]!]; if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) inside = !inside; }
  return inside;
}
const within = (shapes: readonly OriginShape[], x: number, y: number) => shapes.some((s) => holds(s.at, x, y) && !(s.hole && holds(s.hole, x, y)));
/** Samples across a picture, two a cell. */
const FINE = 2 * SIDE;
const [across, down, turns] = [new Float64Array(FINE), new Float64Array(FINE), new Uint8Array(FINE * (FINE + 1))];
const [cover, hidden] = [new Uint8Array(FINE * FINE), new Uint8Array(FINE * FINE)];
/** Which samples a line goes round (`into`, 1 there): edge by edge, only the rows each crosses, rather than sample by sample. */
function fill(line: readonly P[], into: Uint8Array): void {
  turns.fill(0);
  const [x0, y0, step] = [across[0]!, down[0]!, across[1]! - across[0]!];
  for (let i = 0, j = line.length - 1; i < line.length; j = i++) {
    const [a, b] = [line[i]!, line[j]!], [top, foot] = a[1] < b[1] ? [a[1], b[1]] : [b[1], a[1]];
    let row = Math.max(0, Math.floor((top - y0) / step));
    while (row < FINE && down[row]! < top) row++;
    for (; row < FINE && down[row]! < foot; row++) {
      const x = ((b[0] - a[0]) * (down[row]! - a[1])) / (b[1] - a[1]) + a[0];
      // (So many samples of the row are left of it.)
      let n = Math.min(FINE, Math.max(0, Math.floor((x - x0) / step)));
      while (n < FINE && across[n]! < x) n++;
      while (n > 0 && across[n - 1]! >= x) n--;
      turns[row * (FINE + 1) + n]! ^= 1;
    }
  }
  for (let row = 0; row < FINE; row++) for (let k = FINE - 1, inside = 0; k >= 0; k--) { inside ^= turns[row * (FINE + 1) + k + 1]!; into[row * FINE + k] = inside; }
}
/** A picture softened one way, each cell with its two neighbours: along its rows (`step` 1) or its columns. */
function soften(from: Float32Array, to: Float32Array, step: number): void {
  const next = SIDE + 1 - step;
  for (let l = 0; l < SIDE; l++) for (let k = 0, i = l * next; k < SIDE; k++, i += step) to[i] = 0.5 * from[i]! + 0.25 * (k > 0 ? from[i - step]! : 0) + 0.25 * (k < SIDE - 1 ? from[i + step]! : 0);
}
/** A picture about its mean, its size 1: how alike two are, 1 the same, is then the sum of their products (their correlation). */
function evened(look: ArrayLike<number>): Float64Array {
  let [sum, size] = [0, 0];
  for (let i = 0; i < look.length; i++) sum += look[i]!;
  const out = new Float64Array(look.length), mean = sum / look.length;
  for (let i = 0; i < out.length; i++) { const v = (out[i] = look[i]! - mean); size += v * v; }
  const by = 1 / Math.sqrt(size || 1);
  for (let i = 0; i < out.length; i++) out[i]! *= by;
  return out;
}
const [one, two] = [new Float32Array(SIDE * SIDE), new Float32Array(SIDE * SIDE)];
function seen(shapes: readonly OriginShape[]): Float64Array {
  const [x0, y0, x1, y1] = boxOf(shapes.map((p) => p.at)), s = Math.max(x1 - x0, y1 - y0) / (SIDE - 4), [cx, cy] = [(x0 + x1) / 2, (y0 + y1) / 2];
  for (let i = 0; i < FINE; i++) { const at = (i / 2 + 0.25 - SIDE / 2) * s; across[i] = cx + at; down[i] = cy + at; }
  cover.fill(0);
  for (const { at, hole } of shapes) {
    fill(at, hidden);
    if (hole) { const whole = hidden.slice(); fill(hole, hidden); for (let i = 0; i < cover.length; i++) cover[i]! |= whole[i]! & (hidden[i]! ^ 1); } else for (let i = 0; i < cover.length; i++) cover[i]! |= hidden[i]!;
  }
  for (let j = 0; j < SIDE; j++) for (let i = 0; i < SIDE; i++) { const k = 2 * j * FINE + 2 * i; one[j * SIDE + i] = (cover[k]! + cover[k + 1]! + cover[k + FINE]! + cover[k + FINE + 1]!) / 4; }
  soften(one, two, 1); soften(two, one, SIDE); soften(one, two, 1); soften(two, one, SIDE);
  return evened(one);
}
/** How alike two pictures are, 1 the same. */
function alike(a: Float64Array, b: Float64Array): number {
  // (Four sums side by side: the processor does them at once.)
  let [p, q, r, s] = [0, 0, 0, 0];
  for (let i = 0; i < SIDE * SIDE; i += 4) { p += a[i]! * b[i]!; q += a[i + 1]! * b[i + 1]!; r += a[i + 2]! * b[i + 2]!; s += a[i + 3]! * b[i + 3]!; }
  return p + q + r + s;
}
/** Too like one of the glyphs past this, as it stands (the 40 are as like one another, up to 0.83) and turned any way round, as on the ring. */
export const TOO_LIKE = { upright: 0.7, any: 0.85 };
/** A cross with its arms bent, either way round, at every lean: no gate's symbol may look like one, however it comes about. Told by its picture, and stricter than the glyphs. */
const never = () =>
  [1, -1].map((way) =>
    Array.from({ length: 9 }, (_, i) =>
      seen([0, 1, 2, 3].map((q) => {
        const a = ((i / 18 + q / 2) * Math.PI), elbow = on([50, 50], a, 34);
        return strokeOf([[50, 50], elbow, on(elbow, a + (way * Math.PI) / 2, 34)], [10, 10, 10], false, null, null);
      })),
    ),
  );
/** Like one way round of it past this, and more so than the other by that: a star or a lattice is as like both, and is none. */
const NEVER_LIKE = { one: 0.56, more: 0.1 };
/** A picture a quarter turn round. */
const quarter = (look: Float64Array) => look.map((_, i) => look[(SIDE - 1 - (i % SIDE)) * SIDE + Math.floor(i / SIDE)]!);
let kept: { glyphs: Float64Array[]; quarters: Float64Array[]; never: Float64Array[][] } | null = null;
/** The glyphs' pictures, those turned by one, two and three quarters, and the crosses': made once. */
function known() {
  if (kept) return kept;
  const glyphs = ORIGIN_GLYPHS.map((g) => evened(Array.from(g, (c) => Math.fround(parseInt(c, 16) / 15))));
  const [a, b] = [glyphs.map(quarter), glyphs.map((g) => quarter(quarter(g)))];
  return (kept = { glyphs, quarters: [...a, ...b, ...b.map(quarter)], never: never() });
}

/** Its draw so many tries on, whatever it looks like. */
function draw(seed: number, tries: number): { kind: string; shapes: OriginShape[] } {
  let a = Math.imul(seed ^ 0x5bd1e995 ^ Math.imul(tries, 0x27d4eb2f), 0x9e3779b1) >>> 0;
  const r = () => { a = (a + 0x6d2b79f5) >>> 0; let t = Math.imul(a ^ (a >>> 15), a | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  return (r() < 1 / 25 ? null : starsOf(r)) ?? partsOf(r);
}
/** Its shapes turned so far, radians, about its middle. */
export function turnedOrigin(shapes: readonly OriginShape[], by: number): OriginShape[] {
  const [c, s] = [Math.cos(by), Math.sin(by)], at = (p: P): P => [50 + (p[0] - 50) * c - (p[1] - 50) * s, 50 + (p[0] - 50) * s + (p[1] - 50) * c];
  return shapes.map((p) => (p.hole ? { at: p.at.map(at), hole: p.hole.map(at) } : { at: p.at.map(at) }));
}
/**
 * The ways round it is compared with the glyphs, as on the ring it is seen at any: 24, but it is drawn at six alone, radians, the glyphs turned by quarters for the others.
 * (The furthest apart first: one that is too like a glyph is found sooner.)
 */
const LEANS = [0, 3, 1, 5, 2, 4].map((i) => (i * Math.PI) / 12);
const most = (look: Float64Array, others: readonly Float64Array[], enough: number) => {
  let like = -1;
  for (const o of others) { like = Math.max(like, alike(look, o)); if (like > enough) break; }
  return like;
};
/** How like one of the 40 glyphs it is, as it stands and whichever way round; no further than `enough`, if it is past it. */
export function likeGlyphs(shapes: readonly OriginShape[], enough = Infinity, look = seen(shapes)): { upright: number; any: number } {
  const { glyphs, quarters } = known(), upright = most(look, glyphs, Infinity);
  let any = upright;
  for (const lean of LEANS) {
    if (any > enough) break;
    const turned = lean ? seen(turnedOrigin(shapes, lean)) : look;
    any = Math.max(any, lean ? most(turned, glyphs, enough) : any);
    if (any <= enough) any = Math.max(any, most(turned, quarters, enough));
  }
  return { upright, any };
}
/** Whether it looks like a cross with bent arms. */
export function isBentCross(shapes: readonly OriginShape[], look = seen(shapes)): boolean {
  const [left, right] = known().never.map((way) => most(look, way, Infinity)) as [number, number];
  return Math.max(left, right) > NEVER_LIKE.one && Math.abs(left - right) > NEVER_LIKE.more;
}

/** A line round with so much more all along it (less: below 0). */
function wider(at: readonly P[], by: number): P[] {
  const n = at.length, way = Math.sign(turnOf(at)) * by;
  const out = (a: P, b: P): P => { const d = far(a, b) || 1; return [((b[1] - a[1]) / d) * way, (-(b[0] - a[0]) / d) * way]; };
  return at.map((q, i): P => {
    const [u, v] = [out(at[(i + n - 1) % n]!, q), out(q, at[(i + 1) % n]!)], k = (2 * by * by) / Math.max(0.7 * by * by, (u[0] + v[0]) ** 2 + (u[1] + v[1]) ** 2);
    return [q[0] + (u[0] + v[0]) * k, q[1] + (u[1] + v[1]) * k];
  });
}
/** Twice the area a line goes round, its sign by which way. */
const turnOf = (l: readonly P[]) => l.reduce((s, p, i) => { const q = l[(i + 1) % l.length]!; return s + p[0] * q[1] - q[0] * p[1]; }, 0);
const side = (a: P, b: P, c: P) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
/** Whether a line round crosses itself. */
const crossed = (l: readonly P[]) =>
  l.some((a, i) => {
    const b = l[(i + 1) % l.length]!;
    return l.some((c, j) => {
      if (j < i + 2 || (i === 0 && j === l.length - 1)) return false;
      const d = l[(j + 1) % l.length]!;
      return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
    });
  });
/** Whether it can be cut in stone (the ring's signs: web gate3d/signs.ts): no outline of it folds over itself, nor once its strokes are thinned or given a bevel. */
const CUT = [-3.4, -1.7, 0, 1.7];
const isClean = (shapes: readonly OriginShape[]) =>
  shapes.every((s) => [s.at, ...(s.hole ? [s.hole] : [])].every((l) => CUT.every((by) => { const cut = by ? wider(l, by) : l; return turnOf(cut) * turnOf(l) > 0 && !crossed(cut); })));

const drawn = new Map<string, readonly OriginShape[]>();
/** The point of origin of the gate at this address, none but its own: its shapes, worked out once (some thousandths of a second). */
export function originOf(address: string): readonly OriginShape[] {
  const had = drawn.get(address);
  if (had) return had;
  const seed = addressSeed(address);
  for (let tries = 0; tries < 1000; tries++) {
    const { shapes } = draw(seed, tries);
    // (The cheapest to tell first.)
    const look = seen(shapes);
    if (most(look, known().glyphs, TOO_LIKE.upright) > TOO_LIKE.upright || isBentCross(shapes, look) || !isClean(shapes) || likeGlyphs(shapes, TOO_LIKE.any, look).any > TOO_LIKE.any) continue;
    drawn.set(address, shapes);
    return shapes;
  }
  throw new Error(`no point of origin for ${address}`);
}
/** A number of an address's own (FNV-1a). */
export function addressSeed(address: string): number {
  let h = 0x811c9dc5;
  for (let i = 0; i < address.length; i++) h = Math.imul(h ^ address.charCodeAt(i), 0x01000193);
  return h >>> 0;
}
/** It as an SVG path, in a square 100 wide (its overlapping pieces all the same way round, its holes the other: filled by the rule "nonzero"). */
export function originPath(address: string): string {
  const way = (l: readonly P[], sign: number) => (turnOf(l) * sign > 0 ? l : [...l].reverse());
  const line = (l: readonly P[]) => `M${l.map((p) => p.map((v) => v.toFixed(1)).join(' ')).join('L')}Z`;
  return originOf(address).map((s) => line(way(s.at, 1)) + (s.hole ? line(way(s.hole, -1)) : '')).join('');
}
