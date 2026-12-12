// How a gate address names a place (docs/GATE_SYSTEM.md, a draft to think over with the owner): the galaxy explorer's,
// /galaxyexplorer, and what puts the systems on the game's galaxy map (features/GalaxyMap.tsx). Pure.
// A glyph is a direction: a quasar far behind its constellation, the same from every planet. Two glyphs are a sheet: where
// the two signals arrive with a given delay between them. Three sheets meet at one point, in subspace, which measures mass:
// equal steps hold equal shares of the galaxy's stars. Places are in light years from the galactic centre: the Sun on the
// x axis's negative side, y the way the galaxy turns under it (seen from its north), z up.
import { GLYPHS, glyphByLetter, seededRandom } from '@stargate/shared';

export type Vec3 = readonly [number, number, number];

/** Where each constellation is in our sky: right ascension (hours), declination (degrees); its middle, roughly. */
const SKY: readonly (readonly [number, number])[] = [
  [11.4, -16], [13.4, -4], [14.7, 31], [13.1, -47], [15.2, -15], [15.8, 11], [16, -52], [16.9, -31], [18.6, -41], [18.7, -10],
  [18.4, -29], [19.7, 3], [20.9, -36], [21, -18], [22.3, -31], [21.2, 8], [22.3, -11], [22.7, 20], [0.4, -32], [0.5, 14],
  [0.8, 37], [2.2, 31], [2.6, 21], [3.2, 45], [1.7, -7], [4.7, 15], [6.1, 42], [3.3, -29], [5.6, 6], [7.7, 6],
  [7.1, 1], [7.1, 23], [9.5, -9], [8, 47], [8.6, 20], [10.3, -3], [10.2, 32], [10.7, 13],
];
/** The glyphs addresses are made of, in the order of `SKY`: an address here is six places in it. */
export const DIAL = GLYPHS.filter((g) => !g.exclusive);
const N = DIAL.length;
export const indexOf = (letter: string) => DIAL.indexOf(glyphByLetter(letter)!);
export const fromLetters = (letters: string): number[] => [...letters].map(indexOf);
export const toLetters = (address: readonly number[]) => address.map((g) => DIAL[g]!.letter).join('');

/** The galaxy's axes in the sky's (J2000): to its centre, the way it turns, its north. */
const GALACTIC = [
  [-0.0548756, -0.8734371, -0.483835],
  [0.4941094, -0.4448296, 0.7469822],
  [-0.8676661, -0.1980764, 0.4559838],
] as const;
const DEG = Math.PI / 180;
/** Each glyph's direction, in the galaxy's axes. */
export const DIRECTIONS: readonly Vec3[] = SKY.map(([ra, dec]) => {
  const e = [Math.cos(dec * DEG) * Math.cos(ra * 15 * DEG), Math.cos(dec * DEG) * Math.sin(ra * 15 * DEG), Math.sin(dec * DEG)] as const;
  return GALACTIC.map((g) => g[0] * e[0] + g[1] * e[1] + g[2] * e[2]) as unknown as Vec3;
});

const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
export const apart = (a: Vec3, b: Vec3) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

// ------------------------------------------------------------------------------------------ the galaxy's mass

export const GALAXY_RADIUS = 52_000;
export const SUN: Vec3 = [-26_700, 0, 60];
/** Its stars: astronomers say 100 to 400 billion. */
export const STARS = 2e11;
/** Every address there is: six of 38 glyphs, in order. */
export const ADDRESSES = 38 * 37 * 36 * 35 * 34 * 33;
/**
 * The stars over and under the galaxy's plane: its thin disc, the older and thicker one round it, its halo: their share of the
 * stars and how high they go. So some worlds stand far off the plane, as many as there are stars up there (the owner's question,
 * 2026-12-07), and an address up there covers a wider area: the same hundred stars.
 */
const LAYERS = [
  { share: 0.86, height: 980 },
  { share: 0.125, height: 2900 },
  { share: 0.015, height: 7500 },
] as const;
/** How many of the stars are lower than that. */
const below = (z: number) => LAYERS.reduce((sum, l) => sum + (l.share * (1 + Math.tanh(z / 2 / l.height))) / 2, 0);
/** The height that share of them is lower than. */
export function heightAt(share: number): number {
  let [lo, hi] = [-30_000, 30_000];
  for (let i = 0; i < 40; i++) {
    const m = (lo + hi) / 2;
    if (below(m) < share) lo = m;
    else hi = m;
  }
  return lo;
}
const disc = (r: number) => Math.exp(-r / 11_000);
const bulge = (r: number) => 2.2 * Math.exp(-((r / 3600) ** 2));
/** Where the spiral arms are, as an angle, at that distance from the centre (four arms, wound at 12.5 degrees). */
export const armAngle = (r: number) => Math.log(Math.max(r, 4000) / 4000) / Math.tan(12.5 * DEG);
const armShare = (r: number) => (0.85 * Math.min(1, r / 12_000) * disc(r)) / (disc(r) + bulge(r));
const STEPS = 2000;
/** The mass within each distance from the centre. */
const WITHIN = [0];
for (let i = 0; i < STEPS; i++) {
  const r = ((i + 0.5) / STEPS) * GALAXY_RADIUS;
  WITHIN.push(WITHIN[i]! + (disc(r) + bulge(r)) * r);
}
const ALL = WITHIN[STEPS]!;

/** Stars in a cubic light year there. */
export function starsAt([x, y, z]: Vec3): number {
  const r = Math.hypot(x, y);
  const surface = (STARS / (2 * Math.PI * ALL * (GALAXY_RADIUS / STEPS))) * (disc(r) + bulge(r)) * (1 + armShare(r) * Math.cos(4 * (Math.atan2(y, x) - armAngle(r))));
  return surface * LAYERS.reduce((sum, l) => sum + l.share / (4 * l.height * Math.cosh(z / 2 / l.height) ** 2), 0);
}
/** How wide the area of one address is there, light years. */
export const areaWidth = (place: Vec3) => Math.cbrt(STARS / ADDRESSES / starsAt(place));

// ------------------------------------------------------------------------------------------ subspace

/** The system's calibration: the delays (each pair of chevrons its own for each two glyphs, in order: 4,332, of which 4,218 are dialled), and how subspace spreads over the galaxy. */
export type System = { delays: number[]; far: number[]; round: number[]; high: number[] };

/** Where a value stands in a rising table, 0 to 1, and back. */
function shareOf(table: readonly number[], v: number): number {
  let lo = 0;
  let hi = table.length - 1;
  while (hi - lo > 1) {
    const m = (lo + hi) >> 1;
    if (table[m]! <= v) lo = m;
    else hi = m;
  }
  return (lo + Math.min(1, Math.max(0, (v - table[lo]!) / (table[hi]! - table[lo]! || 1)))) / (table.length - 1);
}
function valueAt(table: readonly number[], share: number): number {
  const x = Math.min(1, Math.max(0, share)) * (table.length - 1);
  const i = Math.min(table.length - 2, Math.floor(x));
  return table[i]! + (table[i + 1]! - table[i]!) * (x - i);
}

/** A place in the galaxy, from subspace: `far` and `angle` round the centre, `rise` its height over its distance there. */
function spread(system: System, far: number, angle: number, rise: number): Vec3 {
  const r = shareOf(WITHIN, shareOf(system.far, Math.log(far)) * ALL) * GALAXY_RADIUS;
  // The arms draw the places in: the angle where as much of the mass is behind.
  const even = -Math.PI + 2 * Math.PI * shareOf(system.round, angle);
  const [share, arm] = [armShare(r), armAngle(r)];
  let lo = even - 0.3;
  let hi = even + 0.3;
  for (let i = 0; i < 36; i++) {
    const m = (lo + hi) / 2;
    if (m + (share / 4) * Math.sin(4 * (m - arm)) < even) lo = m;
    else hi = m;
  }
  return [r * Math.cos(lo), r * Math.sin(lo), heightAt(shareOf(system.high, Math.asinh(rise)))];
}
const riseOf = (system: System, z: number) => Math.sinh(valueAt(system.high, below(z)));

/** A place in subspace. */
export function subspaceOf(system: System, [x, y, z]: Vec3): Vec3 {
  const r = Math.min(GALAXY_RADIUS * 0.9999, Math.hypot(x, y));
  const far = Math.exp(valueAt(system.far, valueAt(WITHIN, r / GALAXY_RADIUS) / ALL));
  const angle = Math.atan2(y, x);
  const even = angle + (armShare(r) / 4) * Math.sin(4 * (angle - armAngle(r)));
  const turned = even - 2 * Math.PI * Math.floor((even + Math.PI) / (2 * Math.PI));
  const a = valueAt(system.round, (turned + Math.PI) / (2 * Math.PI));
  return [far * Math.cos(a), far * Math.sin(a), far * riseOf(system, z)];
}

// ------------------------------------------------------------------------------------------ the sheets

/** Where two signals arrive `delay` apart: `normal . s = delay`. */
export type Sheet = { normal: Vec3; delay: number };

/** The sheet of a pair of chevrons (0: the first two, 1, 2) with these glyphs. */
export function sheetOf(system: Pick<System, 'delays'>, pair: number, a: number, b: number): Sheet {
  const [u, v] = [DIRECTIONS[a]!, DIRECTIONS[b]!];
  return { normal: [u[0] - v[0], u[1] - v[1], u[2] - v[2]], delay: system.delays[delayOf(pair, a, b)]! };
}
/** The sheets of what is dialled so far, one for each whole pair. */
export const sheetsOf = (system: System, address: readonly number[]): Sheet[] =>
  Array.from({ length: Math.min(3, address.length >> 1) }, (_, k) => sheetOf(system, k, address[2 * k]!, address[2 * k + 1]!));

/** What each sheet's delay weighs in the point where three meet. */
function weights(normals: readonly Vec3[]): Vec3[] {
  const [p, q, r] = normals as [Vec3, Vec3, Vec3];
  const c = [cross(q, r), cross(r, p), cross(p, q)];
  const d = dot(p, c[0]!);
  return c.map((v) => [v[0] / d, v[1] / d, v[2] / d]);
}
function meet(sheets: readonly Sheet[]): Vec3 {
  const w = weights(sheets.map((s) => s.normal));
  return [0, 1, 2].map((i) => sheets.reduce((sum, s, k) => sum + s.delay * w[k]![i]!, 0)) as unknown as Vec3;
}

/** Where a place of subspace is in the galaxy (`subspaceOf`, back). */
function outOfSubspace(system: System, s: Vec3): Vec3 {
  const far = Math.hypot(s[0], s[1]) || 1e-9;
  return spread(system, far, Math.atan2(s[1], s[0]), s[2] / far);
}
/** The place an address names. */
export const placeOf = (system: System, address: readonly number[]): Vec3 => outOfSubspace(system, meet(sheetsOf(system, address)));

/** How far a place is from a sheet, light years (as the sheet runs there). */
export function offSheet(system: System, sheet: Sheet, place: Vec3): number {
  const at = (p: Vec3) => dot(sheet.normal, subspaceOf(system, p)) - sheet.delay;
  const here = at(place);
  const d = 20;
  const slope = Math.hypot(at([place[0] + d, place[1], place[2]]) - here, at([place[0], place[1] + d, place[2]]) - here, at([place[0], place[1], place[2] + d]) - here) / d;
  return Math.abs(here) / (slope || 1e-9);
}

/** A line drawn from one value to another, as close to it as it takes; in pieces, where it leaves the galaxy (null). */
function traced(at: (v: number) => Vec3 | null, from: number, to: number, turns: number): Vec3[][] {
  const lines: Vec3[][] = [];
  let line: Vec3[] = [];
  const end = () => {
    if (line.length > 1) lines.push(line);
    line = [];
  };
  // On from one point to the next, through the ones between while they are far apart (a line running straight out hardly turns).
  const go = (a: number, p: Vec3 | null, b: number, q: Vec3 | null, deeper: number) => {
    if (!p && !q) return;
    if (p && q && apart(p, q) < 250) line.push(q);
    else if (deeper === 0) {
      end();
      if (q) line.push(q);
    } else {
      const m = (a + b) / 2;
      const r = at(m);
      go(a, p, m, r, deeper - 1);
      go(m, r, b, q, deeper - 1);
    }
  };
  let [a, p] = [from, at(from)];
  if (p) line.push(p);
  for (let j = 1; j <= turns; j++) {
    const b = from + (j / turns) * (to - from);
    const q = at(b);
    go(a, p, b, q, 18);
    [a, p] = [b, q];
  }
  end();
  return lines;
}
const inGalaxy = (p: Vec3) => (Math.hypot(p[0], p[1]) > GALAXY_RADIUS * 0.998 ? null : p);
/** Where a sheet passes at that angle round the centre and that rise. */
const onSheet = (system: System, { normal, delay }: Sheet, angle: number, rise: number): Vec3 | null => {
  const far = delay / (normal[0] * Math.cos(angle) + normal[1] * Math.sin(angle) + normal[2] * rise);
  return far > 0 ? inGalaxy(spread(system, far, angle, rise)) : null;
};

/** A sheet cut flat at that height over the disc: its lines, in pieces. */
export function sheetLines(system: System, sheet: Sheet, height: number): Vec3[][] {
  const rise = riseOf(system, height);
  return traced((a) => onSheet(system, sheet, a, rise), -Math.PI, Math.PI, 1440);
}
/** A sheet cut upright, up to that height over the disc and under it, `many` times round the centre: with the flat cuts, its surface. */
export function sheetRibs(system: System, sheet: Sheet, height: number, many: number): Vec3[][] {
  return Array.from({ length: many }, (_, i) => -Math.PI + ((i + 0.5) / many) * 2 * Math.PI).flatMap((a) => traced((z) => onSheet(system, sheet, a, riseOf(system, z)), -height, height, 16));
}

/**
 * The line where two sheets meet, through the galaxy's thickness as through its width, up to that height over the disc and under
 * it. Three sheets make three such lines, and they cross at the place dialled (the owner's request, 2026-12-07).
 */
export function meetingLine(system: System, a: Sheet, b: Sheet, height: number): Vec3[][] {
  const way = cross(a.normal, b.normal);
  const long = Math.hypot(...way);
  // (Through the point of it nearest to the middle of subspace, the two sheets and one through there.)
  const middle = meet([a, b, { normal: way, delay: 0 }]);
  const scale = (Math.hypot(...middle) + 1) / long;
  const end = Math.PI / 2 - 1e-5;
  return traced(
    (turn) => {
      const t = Math.tan(turn) * scale;
      const p = inGalaxy(outOfSubspace(system, [middle[0] + way[0] * t, middle[1] + way[1] * t, middle[2] + way[2] * t]));
      return p && Math.abs(p[2]) <= height ? p : null;
    },
    -end,
    end,
    1440,
  );
}

/** The pairs of sheets that make an address's three lines (`meetingLine`). */
export const LINES = [[0, 1], [1, 2], [0, 2]] as const;
/** How much of a wormhole's way goes by before it is wholly on its line: the gate left is nowhere near one, mostly. */
export const JOINS = 0.55;
/**
 * The way a wormhole goes through the galaxy, from the gate one leaves to the place dialled (the owner's request, 2026-12-12: it follows the lines the
 * address draws). Its three lines cross at the destination, and none of them starts at that gate: the one that runs the closest to the way there is
 * taken, joined, then followed to the end. All of it is worked out in subspace, where the lines are straight: in the galaxy they wind with the arms.
 * `line`: which of `LINES`. The points are closer than 250 light years to one another, or a two-hundredth of a short way.
 */
export function wormholeWay(system: System, from: Vec3, address: readonly number[]): { line: number; way: Vec3[] } {
  const sheets = sheetsOf(system, address);
  const [start, end] = [subspaceOf(system, from), meet(sheets)];
  const there: Vec3 = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
  let [line, along, best]: [number, Vec3, number] = [0, there, -1];
  LINES.forEach(([a, b], i) => {
    const w = cross(sheets[a]!.normal, sheets[b]!.normal);
    const long = Math.hypot(...w);
    const far = dot(w, there) / long;
    if (Math.abs(far) > best) [line, along, best] = [i, [(w[0] / long) * far, (w[1] / long) * far, (w[2] / long) * far], Math.abs(far)];
  });
  // (From the line's nearest place to the gate left, `foot`, to its end: at first aside of it by as much as that gate is, then less and less.)
  const foot = [end[0] - along[0], end[1] - along[1], end[2] - along[2]] as const;
  const aside = [start[0] - foot[0], start[1] - foot[1], start[2] - foot[2]] as const;
  const at = (t: number) => {
    const off = Math.max(0, 1 - t / JOINS) ** 3;
    return outOfSubspace(system, [0, 1, 2].map((i) => foot[i]! + along[i]! * t + aside[i]! * off) as unknown as Vec3);
  };
  const way: Vec3[] = [at(0)];
  const go = (a: number, p: Vec3, b: number, q: Vec3, deeper: number) => {
    if (deeper === 0 || apart(p, q) < 250) return void way.push(q);
    const m = (a + b) / 2;
    const r = at(m);
    go(a, p, m, r, deeper - 1);
    go(m, r, b, q, deeper - 1);
  };
  for (let i = 1, p = way[0]!; i <= 200; i++) {
    const q = at(i / 200);
    go((i - 1) / 200, p, i / 200, q, 10);
    p = q;
  }
  return { line, way };
}

// ------------------------------------------------------------------------------------------ its calibration

/** Earth's and Abydos's addresses. */
export const EARTH = fromLetters('bZEjKc');
export const ABYDOS = fromLetters('aGOfLd');
/** Where Abydos is: 300 light years away, Earth's closest gate (our choice). */
export const ABYDOS_PLACE: Vec3 = [SUN[0] + 190, SUN[1] + 220, SUN[2] - 80];

/** A world whose place we know; `within`: anywhere that near would do, light years, at any usual height. */
export type Known = { address: readonly number[]; at: Vec3; within?: number };

export function randomAddress(random: () => number): number[] {
  const pool = DIAL.map((_, i) => i);
  return Array.from({ length: 6 }, () => pool.splice(Math.floor(random() * pool.length), 1)[0]!);
}

const quantiles = (values: number[], n: number) => {
  values.sort((a, b) => a - b);
  return Array.from({ length: n + 1 }, (_, i) => values[Math.round((i / n) * (values.length - 1))]!);
};

/** Which delay is that pair of chevrons' for these two glyphs, in this order. */
const delayOf = (pair: number, a: number, b: number) => (pair * N + a) * N + b;

/**
 * The Ancients' calibration. The delays are drawn from a seed, and subspace spread so that the addresses, all together, follow
 * the galaxy's mass. Then the worlds we know set theirs: each has three pairs of glyphs, so three delays of its own, which put its
 * sheets through its place. Two worlds with a pair in common share a sheet: the later one goes as near as that sheet lets it.
 */
export const calibrate = (...how: Parameters<typeof calibrating>): System => finish(calibrating(...how));

/** Work cut in steps (`yield`), done at once. */
export function finish<T>(steps: Generator<undefined, T>): T {
  for (;;) {
    const step = steps.next();
    if (step.done) return step.value;
  }
}

/** `calibrate` in steps of a few milliseconds, for a page that must not wait for it (lib/galaxy/places.ts). */
export function* calibrating(known: readonly Known[] = [{ address: EARTH, at: SUN }, { address: ABYDOS, at: ABYDOS_PLACE }], seed = 42, addresses = 40_000): Generator<undefined, System> {
  const random = seededRandom(seed);
  const delays = Array.from({ length: 3 * N * N }, () => (random() < 0.5 ? -1 : 1) * (0.5 + random()));
  const system: System = { delays, far: [], round: [], high: [] };
  const [far, round, high]: [number[], number[], number[]] = [[], [], []];
  for (let i = 0; i < addresses; i++) {
    if (i % 2000 === 1999) yield;
    const s = meet(sheetsOf(system, randomAddress(random)));
    const f = Math.hypot(s[0], s[1]);
    far.push(Math.log(f));
    round.push(Math.atan2(s[1], s[0]));
    high.push(Math.asinh(s[2] / f));
  }
  system.far = quantiles(far, 200);
  yield;
  system.round = quantiles(round, 48);
  yield;
  system.round[0] = -Math.PI;
  system.round[48] = Math.PI;
  system.high = quantiles(high, 200);
  yield;
  const set = new Set<number>();
  for (const { address, at, within = 0 } of known) {
    const pairs = [0, 1, 2].map((k) => ({ key: delayOf(k, address[2 * k]!, address[2 * k + 1]!), ...sheetOf(system, k, address[2 * k]!, address[2 * k + 1]!) }));
    let s = subspaceOf(system, at);
    const shared = pairs.filter((q) => set.has(q.key));
    // On a sheet already set: the place round here that is nearest to it.
    const off = (p: Vec3) => shared.reduce((sum, { normal, delay }) => sum + Math.abs(dot(normal, p) - delay) / Math.hypot(...normal), 0) / Math.hypot(...p);
    for (let i = 0; i < 4000 && within > 0 && shared.length > 0; i++) {
      if (i % 1000 === 999) yield;
      const [far, way] = [within * Math.sqrt(random()), random() * 2 * Math.PI];
      const p = subspaceOf(system, [at[0] + far * Math.cos(way), at[1] + far * Math.sin(way), heightAt(0.04 + 0.92 * random())]);
      if (off(p) < off(s)) s = p;
    }
    for (let i = 0; i < 300 && shared.length > 0; i++)
      for (const { normal, delay } of shared) {
        const off = (dot(normal, s) - delay) / dot(normal, normal);
        s = [s[0] - normal[0] * off, s[1] - normal[1] * off, s[2] - normal[2] * off];
      }
    for (const { key, normal } of pairs) {
      if (!set.has(key)) delays[key] = dot(normal, s);
      set.add(key);
    }
  }
  return system;
}

// ------------------------------------------------------------------------------------------ the address of a place

/** Finds the address whose place is nearest: for each pair of chevrons the `keep` sheets passing closest, then the three that meet best. */
export function addressFinder(system: System, keep = 40): (place: Vec3) => number[] {
  const all = [0, 1, 2].map((pair) => DIAL.flatMap((_, a) => DIAL.flatMap((__, b) => (a === b ? [] : [{ a, b, ...sheetOf(system, pair, a, b) }]))));
  return (place) => {
    const s = subspaceOf(system, place);
    const near = all.map((sheets) =>
      sheets
        .map((p) => ({ p, off: Math.abs(dot(p.normal, s) - p.delay) / Math.hypot(...p.normal) }))
        .sort((x, y) => x.off - y.off)
        .slice(0, keep)
        .map((x) => x.p),
    );
    let best = Infinity;
    let found: number[] = [];
    for (const p of near[0]!)
      for (const q of near[1]!) {
        if (q.a === p.a || q.a === p.b || q.b === p.a || q.b === p.b) continue;
        for (const r of near[2]!) {
          if (r.a === p.a || r.a === p.b || r.a === q.a || r.a === q.b || r.b === p.a || r.b === p.b || r.b === q.a || r.b === q.b) continue;
          const off = apart(meet([p, q, r]), s);
          if (off < best) {
            best = off;
            found = [p.a, p.b, q.a, q.b, r.a, r.b];
          }
        }
      }
    return found;
  };
}

// ------------------------------------------------------------------------------------------ stellar drift

const LIGHT = 299_792;
/** How a world moves, km/s: round the centre at 230, and 20 each way of its own, more the higher it is (old stars, on steeper ways). */
function speedOf([x, y, z]: Vec3, random?: () => number): Vec3 {
  const r = Math.hypot(x, y) || 1;
  const v = 230 * Math.min(1, r / 3000);
  const own = () => (random ? Math.sqrt(-2 * Math.log(1 - random())) * Math.cos(2 * Math.PI * random()) * (20 + Math.min(80, Math.abs(z) / 80)) : 0);
  return [(v * y) / r + own(), (-v * x) / r + own(), own()];
}
/** How many years until a world, somewhere in its address's area today, has left it: the areas move along with the Sun. */
export function lastsFor(place: Vec3, random: () => number): number {
  const [v, sun, width] = [speedOf(place, random), speedOf(SUN), areaWidth(place)];
  return Math.min(...v.map((s, i) => (random() * width * LIGHT) / Math.max(1e-6, Math.abs(s - sun[i]!))));
}
