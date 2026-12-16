// Rivers' valleys (docs/TERRAIN_PLAN.md phase 4; TERRAIN_RULES 3.8, 3.9 and 3.10's pass 4): each river's bed from its mouth up by its steady state,
// the stream-power law's `S = k_s × A^(−θ)` (its steepness `k_s` by how fast its land rises: quiet land some 30, active ranges hundreds, Kirby and
// Whipple 2012), never over its land, nor so far under it that its land stands higher than its rock can hold it over its valleys; its valley's sides as steep as its rock holds (some 31° in a range rising fast, gentler on quiet land; a glacier's
// U, steep walls and a wide floor), its floor as wide as its floodplain where it is gentle (some ten times its own width, Leopold's width 7.2 Q^0.5);
// so its crests form between its valleys by themselves. On a world with ice ages its rivers cut down to its low sea of then (`seaFall`), glaciers deeper
// (fjords), and the sea came back up over them (rias), unless its river's rock has filled them since (a delta). One pass, from its first level's rivers
// (water.ts); its finer levels (globeMap.ts tileOf) cut each river's valley along a smooth curve through its cells, by the place's hash (salt 2052).
// Pure.
import type { V3 } from './globeMap.ts';
import { WATER, type Water } from './water.ts';

/** How its rivers' slope falls as what they drain grows (Hack, Flint: some 0.45). */
export const THETA = 0.45;
/** Its rivers' steepness, m^0.9 (A in m²): quiet land some 30, a range rising fast hundreds. */
export const ksOf = (mountains: number, young: boolean) => 30 + 450 * mountains * (young ? 1 : 0.3);
/** Its valleys' sides at most, their slope (tan): the angle its rock holds in a range rising fast (31°), gentler on quiet land; a glacier's walls
 * steeper. */
export const sideOf = (mountains: number, glacial: boolean) => (glacial ? 1 : 0.08 + 0.52 * Math.min(1, mountains));
/** A valley's sides: up to its ridges, halfway to the next valley as far off as its streams are spaced (`spacing`, m), never steeper than `sideOf`:
 * so its valleys fill its land, gentle where it is low, as steep as its rock holds where it is high. */
export const sidesFor = (most: number, ridge: number, bed: number, spacing: number) => Math.max(0.005, Math.min(most, (ridge - bed) / (spacing / 2)));
/** A river's width, m (Leopold: 7.2 Q^0.5, Q its flow in m³/s). */
export const widthOf = (flow: number) => 7.2 * Math.sqrt(Math.max(0, flow));
/** Half its valley's floor, m: its floodplain some ten times its width where its bed is gentle, itself alone where steep; a glacier's wide. */
export const floorOf = (flow: number, slope: number, glacial: boolean) =>
  Math.max(glacial ? GLACIAL_FLOOR : 0, 0.5 * widthOf(flow) * (1 + 9 * smooth(0.004, 0.0005, slope)));
/**
 * How far its ridges stand over its valleys' floors at most, m, half of it over its land's mean and half under (TERRAIN_RULES 3.8: more uplift makes
 * a range higher, not steeper; peaks rise between deepening valleys: some 3 km in the highest ranges, some 300 m on quiet land): where its land stands
 * higher, its river climbs as steeply as it must (gorges, as at a plateau's edge). Each finer level's streams cut half as deep as the one before.
 */
export const reliefOf = (mountains: number) => 300 + 2700 * Math.min(1, mountains);
/** How far its ridges stand over its land's mean there, m: that half; on low land hardly further than its mean is over its sea, under which no river
 * cuts (its plains low and gentle down to their shores, not a bank 150 m high all along them), over a shore's own low bank (`SHORE_BANK`: its dunes, its
 * beach ridges: without it a flat coast came apart in dots of islets), which rises with its land, `SHORE_RISE` times as fast (all at once at its shore, it cut its coasts along its
 * cells, in teeth: 2026-12-12). None where its mean is under its sea. */
export const SHORE_BANK = 12;
export const SHORE_RISE = 3;
export const ridgeOver = (mountains: number, mean: number) => (mean > 0 ? Math.min(reliefOf(mountains) / 2, Math.min(SHORE_BANK, SHORE_RISE * mean) + mean) : 0);
/** Half a glacier's floor, m. */
const GLACIAL_FLOOR = 700;
/** How much deeper than its low sea its glaciers cut where they met it, m (fjords: hundreds of m). */
export const FJORD = 300;
/** How long since its sea came back up, years (Earth's: some 7,000). */
export const SEA_ROSE = 7000;
const YEAR = 365.25 * 86_400;
/** How much of a cell `box` m wide a river `wide` m on each side of its middle covers, `off` m off it (0 to 1). */
export const riverIn = (off: number, wide: number, box: number) => Math.max(0, Math.min(1, (Math.min(off + box / 2, wide) - Math.max(off - box / 2, -wide)) / box));
/** How far its rivers wander from its cells' middles, of a cell. */
const WANDER = 0.3;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** Each cell's river: its bed (m over the sea; NaN where no river runs: its sea, its lakes' water), its valley's sides (tan) and half its floor (m),
 * whether glaciers carved it; which cells flow into each (`ups` from `upFrom[c]` to `upFrom[c + 1]`); and which river it is (`stem`: its `riverNumber`). */
export type Valleys = { stem: Uint16Array; bed: Float32Array; side: Float32Array; floor: Float32Array; glacial: Uint8Array; upFrom: Int32Array; ups: Int32Array; mouth: Float32Array; phase: Float64Array };
/** A meander's wavelength, in its river's widths (TERRAIN_RULES 3.10: its bends repeat every 7 to 12 widths). */
export const MEANDER = 10;
/** How far a river's meanders reach either side of its way, in its widths (its bends' radius 2 to 3). */
export const SWAY = 2.5;

/** What its valleys are made from, besides its water: each cell's ground (m), how mountainous (0 to 1), whether glaciers lay there; whether its
 * ranges are young; how far its sea fell at its last ice age (m, 0 without); how far two cells' middles are (m). */
export type ValleyFacts = {
  /** Its first level's cells' side, m: how far apart its rivers are. */
  spacing: number;
  ground: ArrayLike<number>;
  mountains: ArrayLike<number>;
  glacial: Uint8Array;
  young: boolean;
  seaFall: number;
  metres: (a: number, b: number) => number;
  /** Its marks of deep time (marks.ts): the cells whose river runs in a canyon (cut as deep as its fall lets it, its walls steep, no floodplain: so deep at most, so steep); how far under its sea a river's mouth was cut when that sea dried, m. */
  canyon?: { cells: Uint8Array; deep: number; side: number };
  dried?: Float32Array;
};

/** A river's number, 1 to 2,047, by a number of its own: what tells the rivers near a place apart (docs/DETAIL_PLAN.md phase 1). */
export const riverNumber = (n: number) => {
  const k = 1 + ((Math.imul(Math.imul((n % 0x7fffffff) + 1, 0x9e3779b1) ^ 0x5bd1e995, 0x85ebca6b) >>> 8) % 2046);
  // (Never 1,024, whose last ten bits are none's: riverPacked.)
  return k >= 1024 ? k + 1 : k;
};
/** The greatest of the rivers that meet in a cell (-1: none): the one that goes on, the others end there. */
const mainOf = ({ upFrom, ups }: Pick<Valleys, 'upFrom' | 'ups'>, flow: ArrayLike<number>) => (c: number) => {
  let best = -1;
  for (let k = upFrom[c]!; k < upFrom[c + 1]!; k++) if (best < 0 || flow[ups[k]!]! > flow[best]!) best = ups[k]!;
  return best;
};

export function valleysOf(w: Water, { spacing, ground, mountains, glacial, young, seaFall, metres, canyon, dried }: ValleyFacts): Valleys {
  const n = w.down.length;
  const [bed, side, floor, mouth] = [new Float32Array(n).fill(NaN), new Float32Array(n), new Float32Array(n), new Float32Array(n).fill(NaN)];
  const wet = (c: number) => w.channels[c * WATER]! > 0;
  for (const c of w.order) {
    if (w.ocean[c]) continue;
    const l = w.lake[c]! >= 0 ? w.lakes[w.lake[c]!]! : null;
    const ks = ksOf(mountains[c]!, young);
    const area = Math.max(1, w.drains[c]!) * 1e6;
    const slope = ks * area ** -THETA;
    side[c] = sideOf(mountains[c]!, glacial[c] === 1);
    floor[c] = floorOf(w.flow[c]!, slope, glacial[c] === 1);
    // In its lakes' water no river; across its plains and salt flats, level with them.
    if (wet(c)) continue;
    if (l && !l.frozen) {
      bed[c] = ground[c]!;
      continue;
    }
    const d = w.down[c]!;
    let [base, length] = [ground[c]!, 0];
    if (d >= 0) {
      const ld = w.lake[d]! >= 0 ? w.lakes[w.lake[d]!]! : null;
      base = wet(d) && ld ? ld.level : Number.isNaN(bed[d]!) ? ground[d]! : bed[d]!;
      length = metres(c, d);
    } else if (w.into[c]! >= 0) {
      // Its mouth: cut down to its low sea of its last ice age, glaciers deeper; drowned since, unless its rock has filled it (a delta).
      const deep = Math.max(dried?.[c] ?? 0, seaFall > 0 ? seaFall + (glacial[c] ? FJORD : 0) : 0);
      const drowned = deep > 0 ? (0.5 * deep * (deep / slope) * 2 * (floor[c]! + deep / (2 * side[c]!))) / 1e9 : 0;
      const filled = drowned > 0 ? Math.min(1, (w.silt[c]! * SEA_ROSE) / drowned) : 1;
      base = deep > 0 ? -deep * (1 - filled) : 0;
      mouth[c] = base;
      length = metres(c, w.into[c]!) / 2;
    }
    const relief = reliefOf(mountains[c]!);
    if (canyon?.cells[c]) {
      // A canyon: its river cut as far down as its fall to the next lets it, its plateau standing over it; its walls steep, its floor its river's own.
      bed[c] = Math.min(ground[c]!, Math.max(base + slope * length, ground[c]! - canyon.deep));
      side[c] = canyon.side;
      floor[c] = 0.5 * widthOf(w.flow[c]!);
      continue;
    }
    bed[c] = Math.min(ground[c]!, Math.max(base + slope * length, ground[c]! - relief / 2));
    side[c] = sidesFor(side[c]!, ground[c]! + ridgeOver(mountains[c]!, ground[c]!), bed[c]!, spacing);
  }
  // Which cells flow into each.
  const upFrom = new Int32Array(n + 1);
  for (let c = 0; c < n; c++) if (w.down[c]! >= 0 && !Number.isNaN(bed[c]!)) upFrom[w.down[c]! + 1]!++;
  for (let c = 0; c < n; c++) upFrom[c + 1] = upFrom[c + 1]! + upFrom[c]!;
  const ups = new Int32Array(upFrom[n]!);
  const fill = upFrom.slice(0, n);
  for (let c = 0; c < n; c++) if (w.down[c]! >= 0 && !Number.isNaN(bed[c]!)) ups[fill[w.down[c]!]!++] = c;
  // Each river's bends' phase, from its mouth up (radians): as many of its meanders' wavelengths as it has run, so they go on unbroken from cell
  // to cell however wide it grows.
  const phase = new Float64Array(n);
  for (const c of w.order) {
    if (w.ocean[c]) continue;
    const d = w.down[c]!;
    const to = d >= 0 ? d : w.into[c]!;
    if (to < 0) continue;
    // (A dry bed, a metre wide at least.)
    const width = Math.max(1, widthOf((w.flow[c]! + (d >= 0 ? w.flow[d]! : w.flow[c]!)) / 2));
    phase[c] = (d >= 0 ? phase[d]! : 0) + (2 * Math.PI * metres(c, to)) / (MEANDER * width);
  }
  // Which river each is: down from where it begins as long as it is the greatest of those that meet, its number its last cell's.
  const stem = new Uint16Array(n);
  const main = mainOf({ upFrom, ups }, w.flow);
  for (const c of w.order) {
    if (w.ocean[c] || Number.isNaN(bed[c]!)) continue;
    const d = w.down[c]!;
    stem[c] = d >= 0 && !Number.isNaN(bed[d]!) && main(d) === c ? stem[d]! : riverNumber(c);
  }
  return { bed, side, floor, glacial, upFrom, ups, mouth, phase, stem };
}

/** A piece of a river's curve: from `a` to `b`, its bed at each end, its valley's sides and half its floor, how far off it its valley reaches at most
 * (m: `REACH` of its level's cell, so that a sample needs look no further than its own cell's neighbours), half its own width (m), its river's pattern
 * (shapes.ts `PATTERNS`, its first level's cell's), its meanders' phase at its lower end and their wavelength (m; none: 0); which river it is of; in that
 * one's last stretch into another, which that is (`into`, 0: none) and by which side it comes (`joins`, 1: its left, looking downstream; -1); whether it ends there (`last`); whether it begins there (`head`), and then how much of
 * its width it has at once, from a stream that feeds it (`fed`, in 31 steps; none: 0). */
export type Chord = { fed?: number; stem: number; into: number; joins: 1 | -1; last?: boolean; a: V3; b: V3; bedA: number; bedB: number; side: number; floor: number; reach: number; wide: number; pattern: number; phase: number; wave: number; step: number; head?: boolean };
/** How far a valley reaches off its river at most, of its level's cell: its rivers wander some 0.3 of one, so one a cell further off is always
 * further than this. */
const REACH = 0.6;
/** A chord with what each sample asks of it worked out once: from a to b, its middle and half its length (on the unit sphere), its lower bed. */
export type Piece = Chord & { ab: V3; len2: number; m: V3; halfLen: number; bedMin: number; left: V3 };
const pieceOf = (k: Chord): Piece => {
  const ab: V3 = [k.b[0] - k.a[0], k.b[1] - k.a[1], k.b[2] - k.a[2]];
  const len2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
  return { ...k, ab, len2, m: [(k.a[0] + k.b[0]) / 2, (k.a[1] + k.b[1]) / 2, (k.a[2] + k.b[2]) / 2], halfLen: Math.sqrt(len2) / 2, bedMin: Math.min(k.bedA, k.bedB), left: cross(k.a, ab) };
};
/** The pieces of the rivers round a cell, its own and its neighbours': what a sample in it may be near. */
export function piecesNear(cut: Cutter, chords: (c: number) => Chord[], c0: number): Piece[] {
  const each = cut.neighbours.length / cut.water.down.length;
  const out: Piece[] = chords(c0).map(pieceOf);
  for (let e = 0; e < each; e++) {
    const c = cut.neighbours[c0 * each + e]!;
    if (c >= 0) for (const k of chords(c)) out.push(pieceOf(k));
  }
  return out;
}

/** What a tile needs to cut its valleys: its first level's cells' middles, their neighbours, its valleys, its water; how big a cell of it is (m). */
export type Cutter = {
  way: (c: number) => V3;
  cellAt: (d: V3) => number;
  neighbours: Int32Array;
  valleys: Valleys;
  water: Water;
  radiusM: number;
  cellRad: number;
  /** Its first level's cells a face's side; the cube's ways (globeMap.ts faceWay, wayFace); its first level's ground (m) and how mountainous (0
   * to 1) the way d, between its cells; whether its ranges are young; the way d a little aside, so that no river runs straight. */
  size: number;
  faceWay: (face: number, s: number, t: number) => V3;
  wayFace: (d: V3) => [face: number, s: number, t: number];
  coarse: (d: V3) => readonly [ground: number, mountains: number];
  young: boolean;
  warp: (d: V3) => V3;
  /** Each first level's cell's river's pattern (shapes.ts). */
  pattern: Uint8Array;
  /** Each first level's cell's valley's steps, m (marks.ts Marks.step: terraces; under 0, a canyon's walls). */
  steps: Float32Array;
};

/**
 * How many levels of tributaries under its first level's rivers (TERRAIN_RULES 3.10: a tree at every scale): each finer level's cells drain to their
 * parent's rivers, its streams some 30 km apart, then some 8.
 */
export const TRIBUTARIES = 2;
/** A level's cells to a side of its parent's. */
const SUB = 4;
/** How much a stream keeps to the steepest way (as water.ts's rivers: they gather). */
const ASIDE = 0.6;

/** Where a river wanders through a cell: off its middle by its hash (salt 2052), some of a cell. */
function wanderOf(cut: Cutter, c: number): V3 {
  const p = cut.way(c);
  const h = (k: number) => (Math.imul(Math.imul(c + 1, 0x9e3779b1) ^ (2052 + k * 0x632be5ab), 0x85ebca6b) >>> 0) / 2 ** 32 - 0.5;
  const up: V3 = Math.abs(p[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const e1 = unit(cross(up, p));
  const e2 = cross(p, e1);
  const [a, b] = [2 * WANDER * cut.cellRad * h(1), 2 * WANDER * cut.cellRad * h(2)];
  return unit([p[0] + a * e1[0] + b * e2[0], p[1] + a * e1[1] + b * e2[1], p[2] + a * e1[2] + b * e2[2]]);
}

/** The chords of the rivers that run through a cell: each from a river coming in (or its source) round its wandering middle to where it leaves. */
export function chordsOf(cut: Cutter, c: number): Chord[] {
  const { valleys: v, water: w } = cut;
  const bed = v.bed[c]!;
  if (Number.isNaN(bed)) return [];
  const out: Chord[] = [];
  const here = wanderOf(cut, c);
  const d = w.down[c]!;
  const sea = d < 0 ? w.into[c]! : -1;
  const next = d >= 0 ? d : sea;
  if (next < 0) return [];
  const there = wanderOf(cut, next);
  const end = mid(here, there);
  const endBed = d >= 0 ? (Number.isNaN(v.bed[d]!) ? bedInto(cut, c, d) : (bed + v.bed[d]!) / 2) : v.mouth[c]!;
  const [side, floor] = [v.side[c]!, v.floor[c]!];
  const wide = widthOf(w.flow[c]!) / 2;
  const pattern = cut.pattern[c] ?? 0;
  const step = cut.steps[c] ?? 0;
  const reach = REACH * cut.cellRad * cut.radiusM;
  // (Its meanders' phase where it leaves the cell, halfway to the next's; each piece's at its lower end, back up from there.)
  const wave = MEANDER * 2 * wide;
  const phaseEnd = (v.phase[c]! + (d >= 0 ? v.phase[d]! : 0)) / 2;
  const arc = (x: V3, y: V3) => Math.acos(Math.max(-1, Math.min(1, x[0] * y[0] + x[1] * y[1] + x[2] * y[2]))) * cut.radiusM;
  // (Where it runs into a lake, it ends; into its sea, past its mouth, below.)
  const ends = d >= 0 && Number.isNaN(v.bed[d]!);
  // (Which side of the one that goes on another comes in by: by where each comes from.)
  const main = mainOf(v, w.flow)(c);
  const from = main >= 0 ? mid(wanderOf(cut, main), here) : here;
  const joinsBy = (start: V3): 1 | -1 => (dot(cross(end, sub(end, here)), sub(start, from)) < 0 ? -1 : 1);
  const curve = (start: V3, startBed: number, u: number) => {
    // A quadratic curve round its middle, cut in four.
    let [p, pb] = [start, startBed];
    const joins = joinsBy(start);
    const pieces: Chord[] = [];
    for (let k = 1; k <= 4; k++) {
      const t = k / 4;
      const [a, b, e] = [(1 - t) * (1 - t), 2 * t * (1 - t), t * t];
      const q = unit([a * start[0] + b * here[0] + e * end[0], a * start[1] + b * here[1] + e * end[1], a * start[2] + b * here[2] + e * end[2]]);
      const qb = a * startBed + b * bed + e * endBed;
      pieces.push({ a: p, b: q, bedA: pb, bedB: qb, side, floor, reach, wide, pattern, phase: 0, wave, step, stem: v.stem[u]!, into: v.stem[u] === v.stem[c] ? 0 : v.stem[c]!, joins, last: k === 4 && (v.stem[u] !== v.stem[c] || ends), head: k === 1 && widthOf(w.flow[u]!) / 2 < NARROWEST });
      [p, pb] = [q, qb];
    }
    let at = phaseEnd;
    for (let k = pieces.length - 1; k >= 0; k--) {
      pieces[k]!.phase = at;
      at += (2 * Math.PI * arc(pieces[k]!.a, pieces[k]!.b)) / wave;
    }
    out.push(...pieces);
  };
  let any = false;
  for (let k = v.upFrom[c]!; k < v.upFrom[c + 1]!; k++) {
    const u = v.ups[k]!;
    curve(mid(wanderOf(cut, u), here), (v.bed[u]! + bed) / 2, u);
    any = true;
  }
  if (!any) out.push({ a: here, b: end, bedA: bed, bedB: endBed, side, floor, reach, wide, pattern, phase: phaseEnd, wave, step, head: true, stem: v.stem[c]!, into: 0, joins: 1, last: ends });
  // Its mouth: on under its sea, cut to its low sea of then.
  if (sea >= 0) out.push({ a: end, b: there, bedA: endBed, bedB: v.mouth[c]!, side, floor, reach, wide, pattern, phase: 0, wave, step, stem: v.stem[c]!, into: 0, joins: 1, last: true });
  return out;
}
/** Where a river meets a lake's water: its level. */
function bedInto(cut: Cutter, c: number, d: number): number {
  const w = cut.water;
  const l = w.lake[d]! >= 0 ? w.lakes[w.lake[d]!]! : null;
  return l ? l.level : cut.valleys.bed[c]!;
}

/** What a sample has of its valleys (`valleyAt`): the lowest they let it be, the nearest river's bed, how far off it (m), its floor, half its width
 * (m), its pattern, which side of it the sample is (1: its left, looking downstream), and its meanders' phase beside it (radians). */
export type Valley = { low: number; bed: number; off: number; floor: number; wide: number; pattern: number; side: number; phase: number; step: number; slope: number };
/** Where a cell's river leaves it: its middle, the way out (between its middle and the next's, where its chords end), the next cell's middle, its bed
 * where it leaves. */
export function leaving(cut: Cutter, c: number): { from: V3; at: V3; next: V3; bed: number } | null {
  const { valleys: v, water: w } = cut;
  const bed = v.bed[c]!;
  const d = w.down[c]!;
  const next = d >= 0 ? d : w.into[c]!;
  if (Number.isNaN(bed) || next < 0) return null;
  const [here, there] = [wanderOf(cut, c), wanderOf(cut, next)];
  return { from: here, at: mid(here, there), next: there, bed: d >= 0 ? (Number.isNaN(v.bed[d]!) ? bedInto(cut, c, d) : (bed + v.bed[d]!) / 2) : v.mouth[c]! };
}

/**
 * The lowest its valleys let the ground the way d be (m over the sea; Infinity where none reaches), as seen by a cell `box` m wide (its valley's shape
 * averaged over it, so a valley narrower than a cell only lowers it a little); and the nearest river's bed, how far it is (m) and its floor. `h`: the
 * ground there before (its valleys cut into it, averaged as cut), so that rivers too far off to cut it are passed over at once. `d` already wandered
 * aside (`Cutter.warp`).
 */
export function valleyAt(cut: Cutter, lists: readonly Piece[][], d: V3, box: number, h: number, out: Valley) {
  out.low = Infinity;
  out.off = Infinity;
  const half = box / 2;
  const R = cut.radiusM;
  for (const near of lists)
    for (const k of near) {
      // (Too far to cut it, or to be the river whose floodplain it is: passed over.)
      const reach = (Math.min(k.reach, Math.max((h - k.bedMin) / k.side + k.floor, k.floor + box)) + half) / R + k.halfLen;
      const [mx, my, mz] = [d[0] - k.m[0], d[1] - k.m[1], d[2] - k.m[2]];
      if (mx * mx + my * my + mz * mz > reach * reach) continue;
      // How far along the chord, how far off it (m).
      const [ax, ay, az] = [d[0] - k.a[0], d[1] - k.a[1], d[2] - k.a[2]];
      let t = k.len2 > 0 ? (ax * k.ab[0] + ay * k.ab[1] + az * k.ab[2]) / k.len2 : 0;
      t = t < 0 ? 0 : t > 1 ? 1 : t;
      const [ox, oy, oz] = [ax - t * k.ab[0], ay - t * k.ab[1], az - t * k.ab[2]];
      const off = Math.sqrt(ox * ox + oy * oy + oz * oz) * R;
      const bed = k.bedA + (k.bedB - k.bedA) * t;
      // Its valley up to the ground there, averaged over the cell (so that each level's mean is the same): the mean over x ± half of its rise off its
      // bed, `side × (|x| − floor)` between its floor and the ground, `up` over it.
      const up = h - bed;
      if (up <= 0) continue;
      // (Never further than its reach: steeper where its land stands high so far off.)
      const side = Math.max(k.side, up / Math.max(1, k.reach - k.floor));
      const low = bed + (rise(off + half, k.floor, side, up) - rise(off - half, k.floor, side, up)) / box;
      if (low < out.low) out.low = low;
      if (off < out.off) {
        [out.off, out.bed, out.floor, out.wide, out.pattern, out.step, out.slope] = [off, bed, k.floor, k.wide, k.pattern, k.step, side];
        out.phase = k.wave > 0 ? k.phase + (2 * Math.PI * (1 - t) * 2 * k.halfLen * R) / k.wave : 0;
        out.side = ox * k.left[0] + oy * k.left[1] + oz * k.left[2] < 0 ? -1 : 1;
      }
    }
  return out;
}

/**
 * The rivers beside the way d, for the land near one (nearWater.ts; docs/biomes-plan/12): each once, the nearest first (its banks'), `RIVERS_KEPT` at most: how far off its middle it is, signed (m:
 * over 0 on its left, looking downstream; as its meanders wander), half its width, its bed there (m), how much of a river it is yet (`full`, 0 at its source to 1 `HEAD` m down), its threads (1
 * braided, -1 several channels, 0 one), its number; by its mouth in another, that one's and by which side it comes in (`joins`). None further than `RIVERS_FELT` of the cells that read them (`box`, m) from its banks. Past its mouth it is told on straight
 * a little way (`PAST_MOUTH`, in `box`es: all of it, none), so that it comes to the other's water by its own line: there it ends (nearWater.ts `keepOf`).
 */
export type Beside = { off: number; wide: number; bed: number; full: number; threads: number; stem: number; into: number; joins: 1 | -1 };
/** How many rivers a cell keeps. */
export const RIVERS_KEPT = 3;
export const PAST_MOUTH = [1, 2.5] as const;
/** A stream comes to its full width, its valley to its full depth, so far from its source, m (no further than most of its first piece). */
export const HEAD = 3500;
export const RIVERS_FELT = 5;
/** The narrowest river near one, half its width, m: a brook of three paces. */
export const NARROWEST = 1.5;
/** How many of its cells a meander's wave takes to be drawn: none under the first, all of it from the second (a smaller one, between its cells' middles, would come out at random). */
export const WAVES_SEEN = [2.5, 5] as const;
/** Half a river's width from which it braids, and from which it parts into several channels, m: a brook runs in one whatever its country's great rivers do. */
export const THREADED = { braids: 12, branches: 60 } as const;
/** A meander's bend by its phase, -1 to 1 or so: some irregular, larger and smaller, closer and further apart. */
export const bendAt = (p: number) => Math.sin(p + 0.9 * Math.sin(p / 3.7)) * (0.75 + 0.25 * Math.sin(p / 5.3));
export function besideAt(cut: Pick<Cutter, 'radiusM'>, lists: readonly Piece[][], d: V3, box: number): Beside[] {
  const R = cut.radiusM;
  const felt = RIVERS_FELT * box;
  const found: { off: number; k: Piece; along: number; s: number }[] = [];
  for (const near of lists)
    for (const k of near) {
      if (k.wide < NARROWEST) continue;
      const reach = felt + k.wide * (1 + 2 * SWAY);
      const far = reach / R + k.halfLen;
      const [mx, my, mz] = [d[0] - k.m[0], d[1] - k.m[1], d[2] - k.m[2]];
      if (mx * mx + my * my + mz * mz > far * far) continue;
      const [ax, ay, az]: V3 = [d[0] - k.a[0], d[1] - k.a[1], d[2] - k.a[2]];
      const along: number = k.len2 > 0 ? (ax * k.ab[0] + ay * k.ab[1] + az * k.ab[2]) / k.len2 : 0;
      const t = along < 0 ? 0 : along > 1 ? 1 : along;
      const [ox, oy, oz]: V3 = [ax - t * k.ab[0], ay - t * k.ab[1], az - t * k.ab[2]];
      const o: number = Math.sqrt(ox * ox + oy * oy + oz * oz) * R;
      if (o > reach) continue;
      // (Its nearest piece of each river alone, the nearest rivers alone: in their order, as the card has them.)
      const off = o - k.wide;
      const was = found.findIndex((f) => f.k.stem === k.stem);
      if (was >= 0 ? off >= found[was]!.off : found.length >= RIVERS_KEPT && off >= found.at(-1)!.off) continue;
      if (was >= 0) found.splice(was, 1);
      else if (found.length >= RIVERS_KEPT) found.pop();
      const at = found.findIndex((f) => f.off > off);
      found.splice(at < 0 ? found.length : at, 0, { off, k, along, s: ox * k.left[0] + oy * k.left[1] + oz * k.left[2] < 0 ? -o : o });
    }
  return found.map(({ k, along, s: clamped }) => {
    const long = 2 * k.halfLen * R;
    const t = Math.min(1, Math.max(0, along));
    // (Before its source and past its mouth by its line gone on straight: by how far its end is, it would be on both its sides there.)
    const past = (along > 1 && !!k.last) || (along < 0 && !!k.head && !k.fed);
    const s = past ? (((d[0] - k.a[0]) * k.left[0] + (d[1] - k.a[1]) * k.left[1] + (d[2] - k.a[2]) * k.left[2]) / Math.hypot(...k.left)) * R : clamped;
    // (From its source as nothing; or, fed there, all of a river, as wide as the stream that feeds it brings.)
    const grown = k.head ? smooth(0, Math.min(HEAD, 0.8 * long), t * long) : 1;
    const full = k.fed ? 1 : grown;
    return {
      // (Wandered by its meanders, where its cells are small enough to show them.)
      off: k.pattern === MEANDERS && k.wave > 0 ? s - SWAY * 2 * k.wide * smooth(WAVES_SEEN[0], WAVES_SEEN[1], k.wave / box) * bendAt(k.phase + (2 * Math.PI * (1 - t) * long) / k.wave) : s,
      wide: k.fed ? k.wide * (k.fed + (1 - k.fed) * grown) : k.wide,
      bed: k.bedA + (k.bedB - k.bedA) * t,
      full: k.last && along > 1 ? full * (1 - smooth(PAST_MOUTH[0], PAST_MOUTH[1], ((along - 1) * long) / box)) : full,
      threads: threadsOf(k),
      stem: k.stem,
      into: k.into,
      joins: k.joins,
    };
  });
}
const threadsOf = (k: Piece) => (k.pattern === BRAIDS && k.wide >= THREADED.braids ? 1 : k.pattern === BRANCHES && k.wide >= THREADED.branches ? -1 : 0);
/** A river's half width (m, to a decimetre) and how much of a river it is yet (0 to 1), in one of a tile's numbers (globeMap.ts NEAR), and back. */
export const widePacked = (wide: number, full: number) => Math.round(wide * 10) * 128 + Math.round(full * 127);
export const wideFrom = (v: number): [wide: number, full: number] => [Math.floor(v / 128) / 10, (v % 128) / 127];
/** Its bed's height (m, to an eighth) and how far its land's relief is let be (`calm`, 0 to 1, in 63 steps: the first river's alone), in one; its number, the last ten bits of that of the river it runs into there (0: none), by which side, and its threads. */
export const BED_FROM = -12_000;
export const bedPacked = (bed: number, calm: number) => Math.floor((bed - BED_FROM) * 8 + 0.5) * 64 + Math.floor(calm * 63 + 0.5);
export const bedFrom = (v: number): [bed: number, calm: number] => [Math.floor(v / 64) / 8 + BED_FROM, (v % 64) / 63];
export const riverPacked = (stem: number, into: number, joins: 1 | -1, threads: number) => stem + 2048 * (into % 1024) + (joins > 0 ? 2_097_152 : 0) + 4_194_304 * (threads + 1);
export const riverFrom = (v: number): [stem: number, into: number, joins: 1 | -1, threads: number] => [v % 2048, Math.floor(v / 2048) % 1024, Math.floor(v / 2_097_152) % 2 ? 1 : -1, Math.floor(v / 4_194_304) - 1];
/** shapes.ts PATTERNS' indexes (it reads this file). */
const [MEANDERS, BRAIDS, BRANCHES] = [2, 3, 4];

/** How much a valley's side has risen in all from its river to x off it (m × m): flat over its floor, then `side` up to the ground, `up` over its bed;
 * odd in x. */
function rise(x: number, floor: number, side: number, up: number): number {
  const y = x < 0 ? -x : x;
  const top = floor + up / side;
  const g = y <= floor ? 0 : y <= top ? (side * (y - floor) * (y - floor)) / 2 : (up * up) / (2 * side) + up * (y - top);
  return x < 0 ? -g : g;
}

/** A cell of a finer level (1 to `TRIBUTARIES`): its face, its place, one number for it. */
export type Spot = { level: number; face: number; i: number; j: number };
export const sideAt = (cut: Cutter, level: number) => cut.size * SUB ** level;
const keyOf = (cut: Cutter, p: Spot) => ((p.face * sideAt(cut, p.level) + p.j) * sideAt(cut, p.level) + p.i) * 4 + p.level;
export const spotAt = (cut: Cutter, level: number, d: V3): Spot => {
  const G = sideAt(cut, level);
  const [face, s, t] = cut.wayFace(d);
  return { level, face, i: Math.min(G - 1, Math.floor(s * G)), j: Math.min(G - 1, Math.floor(t * G)) };
};
/** A finer level's cell's middle, wandered off it by its hash (salt 2052 and its level). */
function spotWay(cut: Cutter, p: Spot): V3 {
  const G = sideAt(cut, p.level);
  const w = cut.faceWay(p.face, (p.i + 0.5) / G, (p.j + 0.5) / G);
  const id = keyOf(cut, p);
  const h = (k: number) => (Math.imul(Math.imul((id % 0x7fffffff) + 1, 0x9e3779b1) ^ (2052 + k * 0x632be5ab), 0x85ebca6b) >>> 0) / 2 ** 32 - 0.5;
  const up: V3 = Math.abs(w[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const e1 = unit(cross(up, w));
  const e2 = cross(w, e1);
  const r = (2 * WANDER * Math.PI) / 2 / G;
  return unit([w[0] + r * (h(1) * e1[0] + h(2) * e2[0]), w[1] + r * (h(1) * e1[1] + h(2) * e2[1]), w[2] + r * (h(1) * e1[2] + h(2) * e2[2])]);
}

/** Each finer cell's streams: the one leaving it, and those of its neighbours in its parent coming into it. */
type Twig = { own: Chord | null; into: Chord[] };
/** Where a river that begins in a cell really does, once its finer streams are known: where the first of them runs into it, with how much of its width they bring. */
type Fed = { from: V3; a: V3; bedA: number; fed: number };
/** A tile's finer streams, each cell's children's made once; where the rivers they feed begin (`from`: where they would alone); the finest level of them it shows (`most`). */
export type Twigs = { of: Map<number, Map<number, Twig>>; fed: Map<number, Fed[]>; most: number };
export const noTwigs = (most: number): Twigs => ({ of: new Map(), fed: new Map(), most });

/**
 * The streams of a cell's children, a level finer: each child's water goes to the one round it nearer its parent's rivers (by its hash now and then a
 * little aside, so that they gather), or straight to them; what each drains added down; each one's bed from where it joins, up, by the stream-power
 * law as the rivers' (`ksOf`), never over its land nor more than its level's share of `reliefOf` under its ridges (half at each level).
 */
function twigsOf(cut: Cutter, level: number, parent: Spot, cache: Twigs): Map<number, Twig> {
  const key = keyOf(cut, parent);
  const kept = cache.of.get(key);
  if (kept) return kept;
  const out = new Map<number, Twig>();
  cache.of.set(key, out);
  // (Its parent's rivers only now: asked for with every sample, they were made again each time, though its streams were kept.)
  const rivers = riversOf(cut, parent, cache);
  if (!rivers.length) return out;
  const G = sideAt(cut, level);
  const cellM = ((Math.PI / 2) * cut.radiusM) / G;
  const n = SUB * SUB;
  const spots: Spot[] = [];
  const ways: V3[] = [];
  // Which river each would join, where it comes nearest to one of its parent's.
  const joined = new Array<Chord>(n);
  const [pot, join, joinBed, ground, mount] = [new Float64Array(n), new Array<V3>(n), new Float64Array(n), new Float64Array(n), new Float64Array(n)];
  for (let k = 0; k < n; k++) {
    const p: Spot = { level, face: parent.face, i: parent.i * SUB + (k % SUB), j: parent.j * SUB + Math.floor(k / SUB) };
    spots.push(p);
    const w = spotWay(cut, p);
    ways.push(w);
    let [best, at, bed] = [Infinity, w, 0];
    for (const r of rivers) {
      const ab: V3 = [r.b[0] - r.a[0], r.b[1] - r.a[1], r.b[2] - r.a[2]];
      const len2 = ab[0] * ab[0] + ab[1] * ab[1] + ab[2] * ab[2];
      const t = len2 > 0 ? Math.min(1, Math.max(0, ((w[0] - r.a[0]) * ab[0] + (w[1] - r.a[1]) * ab[1] + (w[2] - r.a[2]) * ab[2]) / len2)) : 0;
      const q: V3 = [r.a[0] + t * ab[0], r.a[1] + t * ab[1], r.a[2] + t * ab[2]];
      const off = Math.hypot(w[0] - q[0], w[1] - q[1], w[2] - q[2]);
      if (off < best) [best, at, bed, joined[k]] = [off, unit(q), r.bedA + (r.bedB - r.bedA) * t, r];
    }
    const jitter = (Math.imul(keyOf(cut, p) % 0x7fffffff, 0x27d4eb2f) >>> 0) / 2 ** 32 - 0.5;
    pot[k] = best * cut.radiusM + 0.6 * cellM * jitter;
    [join[k], joinBed[k]] = [at, bed];
    [ground[k], mount[k]] = cut.coarse(w);
  }
  // Where each child's water goes: to the neighbour that pulls it most nearer its parent's rivers, or straight to them.
  const down = new Int32Array(n).fill(-1);
  for (let k = 0; k < n; k++) {
    const [a, b] = [k % SUB, Math.floor(k / SUB)];
    let most = 0;
    for (const [da, db] of [[-1, -1], [0, -1], [1, -1], [-1, 0], [1, 0], [-1, 1], [0, 1], [1, 1]] as const) {
      const [x, y] = [a + da, b + db];
      if (x < 0 || y < 0 || x >= SUB || y >= SUB) continue;
      const m = y * SUB + x;
      if (pot[m]! >= pot[k]!) continue;
      const pull = ((pot[k]! - pot[m]!) / Math.hypot(da, db)) * (ASIDE + (Math.imul(Math.imul(k + 1, 0x85ebca6b) ^ Math.imul(m + 1, 0xc2b2ae35) ^ keyOf(cut, parent), 0x27d4eb2f) >>> 0) / 2 ** 32);
      if (pull > most) [most, down[k]] = [pull, m];
    }
    // (Its parent's river is nearer than any of them: it joins it.)
    if (down[k]! >= 0 && pot[k]! - 0.6 * cellM < 0) down[k] = -1;
  }
  const order = Array.from({ length: n }, (_, k) => k).sort((x, y) => pot[x]! - pot[y]! || x - y);
  // None over another river (the owner, 2026-12-16: "Natural rivers don't actually cross over": one in twenty did): the first it meets on its way, a greater one or one of these already laid, it joins there
  // (`met`: which of these). Its last stretch's way, and where it meets, along it.
  const met = new Int32Array(n).fill(-1);
  const along = new Float64Array(n);
  const greater = roundOf(cut, parent, cache);
  const end = (k: number) => (down[k]! >= 0 ? ways[down[k]!]! : join[k]!);
  order.forEach((k, o) => {
    const [a, b] = [ways[k]!, end(k)];
    let [first, by, at]: [number, Chord | number | null, number] = [1 - 1e-6, null, 0];
    for (const r of greater) {
      const x = crossing(a, b, r.a, r.b);
      if (x && x[0] < first) [first, by, at] = [x[0], r, x[1]];
    }
    for (let e = 0; e < o; e++) {
      const m = order[e]!;
      if (m === down[k]) continue;
      const x = crossing(a, b, ways[m]!, end(m));
      if (x && x[0] < first) [first, by, at] = [x[0], m, x[1]];
    }
    if (by === null) return;
    down[k] = -1;
    join[k] = unit([a[0] + first * (b[0] - a[0]), a[1] + first * (b[1] - a[1]), a[2] + first * (b[2] - a[2])]);
    if (typeof by === 'number') [met[k], along[k]] = [by, at];
    else [joined[k], joinBed[k]] = [by, by.bedA + (by.bedB - by.bedA) * at];
  });
  // What each drains; each one's bed, from where it joins up.
  const area = new Float64Array(n).fill(cellM * cellM);
  // (Their water: their first level's cell's runoff over what each drains.)
  const up = SUB ** (level - 1);
  const first = (parent.face * cut.size + Math.floor(parent.j / up)) * cut.size + Math.floor(parent.i / up);
  const runoff = cut.water.runoff[first] ?? 0;
  for (let o = n - 1; o >= 0; o--) {
    const k = order[o]!;
    const to = down[k]! >= 0 ? down[k]! : met[k]!;
    if (to >= 0) area[to] = area[to]! + area[k]!;
  }
  const bed = new Float64Array(n);
  // (Which river each is: the greatest of those that meet goes on.)
  const main = new Int32Array(n).fill(-1);
  for (let k = 0; k < n; k++) if (down[k]! >= 0 && (main[down[k]!]! < 0 || area[k]! > area[main[down[k]!]!]!)) main[down[k]!] = k;
  const owns = new Array<Chord>(n);
  for (const k of order) {
    const [d, m] = [down[k]!, met[k]!];
    const to = end(k);
    const base = d >= 0 ? bed[d]! : m >= 0 ? owns[m]!.bedA + (owns[m]!.bedB - owns[m]!.bedA) * along[k]! : joinBed[k]!;
    const length = Math.hypot(to[0] - ways[k]![0], to[1] - ways[k]![1], to[2] - ways[k]![2]) * cut.radiusM;
    const rise = ksOf(mount[k]!, cut.young) * area[k]! ** -THETA * length;
    const relief = reliefOf(mount[k]!);
    const ridge = ground[k]! + ridgeOver(mount[k]!, ground[k]!);
    bed[k] = Math.max(base, Math.min(ridge, Math.max(base + rise, ridge - relief / 2 ** level)));
    const goesOn = d >= 0 && main[d] === k;
    // (What it runs into: the one that goes on where two meet, the one it met on its way, its parent's.)
    const other = d >= 0 ? owns[d]! : m >= 0 ? owns[m]! : joined[k]!;
    const joins = goesOn ? 1 : sideOfBend(d >= 0 ? ways[main[d]!]! : other.a, to, d >= 0 ? owns[d]!.b : other.b, ways[k]!);
    // (Its streams too small to show a meander: a meandering river's run straight, shapes.ts MEANDERING being 2.)
    owns[k] = { a: ways[k]!, b: to, bedA: bed[k]!, bedB: base, side: sidesFor(sideOf(mount[k]!, false), ridge, Math.min(bed[k]!, base), cellM), floor: 0, reach: REACH * cellM, wide: widthOf((runoff * area[k]!) / YEAR) / 2, pattern: cut.pattern[first] === 2 ? 1 : (cut.pattern[first] ?? 0), phase: 0, wave: 0, step: Math.max(0, cut.steps[first] ?? 0), stem: goesOn ? owns[d]!.stem : riverNumber(keyOf(cut, spots[k]!)), into: goesOn ? 0 : other.stem, joins, last: !goesOn };
    out.set(keyOf(cut, spots[k]!), { own: owns[k]!, into: [] });
  }
  // A river of its parent's that begins here, fed at its source by one of these, is that one going on: the first that runs into it, the greatest where several do. From there it has at least as much
  // of its width as any of them brings before it is whole. (Each began as nothing over HEAD m, whatever ran into it: its bed lay dry under a full stream; the owner's picture, 2026-12-16.)
  const begun: Fed[] = [];
  for (const source of rivers) {
    // (Of a finer cell its own stream alone: those coming into it begin in theirs.)
    if (!source.head || source.wide < NARROWEST || (parent.level > 0 && source !== rivers[0])) continue;
    const long = Math.hypot(...sub(source.b, source.a)) * cut.radiusM;
    const at = (k: number) => Math.hypot(...sub(owns[k]!.b, source.a)) * cut.radiusM;
    const feeds = order.filter((k) => owns[k]!.last && joined[k] === source && down[k]! < 0 && met[k]! < 0 && owns[k]!.wide >= NARROWEST && at(k) < Math.min(HEAD, 0.8 * long));
    if (!feeds.length) continue;
    const from = Math.min(...feeds.map(at));
    const heads = feeds.filter((k) => at(k) < from + 1);
    const upper = owns[heads.reduce((a, b) => (owns[b]!.wide > owns[a]!.wide ? b : a))]!;
    const was = upper.stem;
    for (const k of order) {
      if (owns[k]!.stem === was) owns[k]!.stem = source.stem;
      if (owns[k]!.into === was) owns[k]!.into = source.stem;
    }
    for (const k of heads) if (owns[k] !== upper) owns[k]!.joins = sideOfBend(upper.a, upper.b, source.b, owns[k]!.a);
    [upper.into, upper.joins, upper.last] = [0, 1, false];
    begun.push({ from: source.a, a: upper.b, bedA: upper.bedB, fed: Math.min(31, Math.max(1, Math.round((31 * Math.max(...feeds.map((k) => owns[k]!.wide))) / source.wide))) / 31 });
  }
  if (begun.length) cache.fed.set(key, begun);
  for (let k = 0; k < n; k++) if (down[k]! >= 0) out.get(keyOf(cut, spots[down[k]!]!))!.into.push(owns[k]!);
  // (Those nothing runs into, or nothing as wide as a river is told from: where they begin, `besideAt`.)
  for (const twig of out.values()) twig.own!.head = !twig.into.some((t) => t.wide >= NARROWEST);
  return out;
}

/** Where the way from a to b crosses that from p to q, on the ground: how far along each (0 to 1); none: null. */
export function crossing(a: V3, b: V3, p: V3, q: V3): [number, number] | null {
  const [r, w, s]: [V3, V3, V3] = [sub(b, a), sub(q, p), sub(p, a)];
  const over = dot(a, cross(r, w));
  if (Math.abs(over) < 1e-24) return null;
  const [t, u] = [dot(a, cross(s, w)) / over, dot(a, cross(s, r)) / over];
  return t > 0 && t < 1 && u >= 0 && u <= 1 ? [t, u] : null;
}
/** Which side of a river a place is, by where it bends: from `from` to `at`, on to `to` (1: its left, looking downstream). */
function sideOfBend(from: V3, at: V3, to: V3, place: V3): 1 | -1 {
  const [u, v, q]: [V3, V3, V3] = [sub(at, from), sub(to, at), sub(place, at)];
  const [byU, byV] = [dot(at, cross(u, q)) > 0, dot(at, cross(v, q)) > 0];
  // (One part alone: by that. Bending left, left of both; else left of either.)
  if (dot(v, v) < 1e-18 || dot(u, u) < 1e-18) return (dot(v, v) < 1e-18 ? byU : byV) ? 1 : -1;
  return (dot(at, cross(u, v)) > 0 ? byU && byV : byU || byV) ? 1 : -1;
}
/** The greater rivers round a finer cell, what its children may meet on their way: its first level's, then each level's own streams, down to its own level's, its neighbours' too. */
function roundOf(cut: Cutter, p: Spot, cache: Twigs): Chord[] {
  const out: Chord[] = [];
  const seen = new Set<number>();
  for (let level = 0; level <= p.level; level++) {
    const by = SUB ** (p.level - level);
    const here: Spot = { level, face: p.face, i: Math.floor(p.i / by), j: Math.floor(p.j / by) };
    const G = sideAt(cut, level);
    for (const dj of [-1, 0, 1])
      for (const di of [-1, 0, 1]) {
        const at = di || dj ? spotAt(cut, level, cut.faceWay(here.face, (here.i + 0.5 + di) / G, (here.j + 0.5 + dj) / G)) : here;
        const key = keyOf(cut, at);
        if (seen.has(key)) continue;
        seen.add(key);
        // (Its own level's as they would be alone: where they are fed hangs on these very streams.)
        if (level < p.level) out.push(...chordsFed(cut, at, cache));
        else if (level === 0) out.push(...chordsOf(cut, (at.face * cut.size + at.j) * cut.size + at.i));
        else {
          const own = twigOf(cut, at, cache)?.own;
          if (own) out.push(own);
        }
      }
  }
  // (As wide as a river is told from, or nothing is seen to cross.)
  return out.filter((k) => k.wide >= NARROWEST);
}

/** A cell's rivers as they are once its finer streams are known: one that begins there, from where it is fed (`Fed`). */
export function chordsFed(cut: Cutter, p: Spot, cache: Twigs): Chord[] {
  const own = p.level === 0 ? chordsOf(cut, (p.face * cut.size + p.j) * cut.size + p.i) : [twigOf(cut, p, cache)?.own].filter((k) => !!k);
  if (p.level >= cache.most || !own.some((k) => k.head && k.wide >= NARROWEST)) return own;
  twigsOf(cut, p.level + 1, p, cache);
  const begun = cache.fed.get(keyOf(cut, p));
  if (!begun) return own;
  return own.map((k) => {
    const it = k.head ? begun.find((b) => b.from.every((v, e) => v === k.a[e])) : undefined;
    return it ? { ...k, a: it.a, bedA: it.bedA, fed: it.fed } : k;
  });
}
/** The rivers a finer cell's children drain to: its first level's cell's, or its own stream and those coming into it. */
function riversOf(cut: Cutter, p: Spot, cache: Twigs): Chord[] {
  if (p.level === 0) return chordsOf(cut, (p.face * cut.size + p.j) * cut.size + p.i);
  const twig = twigOf(cut, p, cache);
  return twig ? [...(twig.own ? [twig.own] : []), ...twig.into] : [];
}
/** A finer cell's streams. */
function twigOf(cut: Cutter, p: Spot, cache: Twigs): Twig | undefined {
  const parent: Spot = { level: p.level - 1, face: p.face, i: Math.floor(p.i / SUB), j: Math.floor(p.j / SUB) };
  return twigsOf(cut, p.level, parent, cache).get(keyOf(cut, p));
}

/** The streams round a finer cell, its own and its neighbours' (across its face's edge too): what a sample in it may be near. */
export function streamsNear(cut: Cutter, level: number, d: V3, cache: Twigs, near: Map<number, Piece[]>): Piece[] {
  const here = spotAt(cut, level, d);
  const key = keyOf(cut, here);
  const kept = near.get(key);
  if (kept) return kept;
  const G = sideAt(cut, level);
  const out: Piece[] = [];
  const seen = new Set<number>();
  for (const dj of [-1, 0, 1])
    for (const di of [-1, 0, 1]) {
      const p = di || dj ? spotAt(cut, level, cut.faceWay(here.face, (here.i + 0.5 + di) / G, (here.j + 0.5 + dj) / G)) : here;
      const k = keyOf(cut, p);
      if (seen.has(k)) continue;
      seen.add(k);
      for (const own of chordsFed(cut, p, cache)) out.push(pieceOf(own));
    }
  near.set(key, out);
  return out;
}

const mid = (a: V3, b: V3): V3 => unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
