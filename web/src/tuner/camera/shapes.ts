// Rivers' and lakes' shapes (docs/TERRAIN_RULES.md 3.10 and 3.11, docs/TERRAIN_PLAN.md phase 7): each river's pattern by its slope, its flow, its banks
// and what it carries; where it meets the sea, a delta shaped by what wins there (the river, the waves, the tides) or a drowned mouth; fans where a
// steep valley opens on a flat basin; the lake districts the last ice age left, and the frozen ground's thaw lakes. Worked out once per cell of the
// first level, drawn in the finer levels (globeMap.ts tileOf), never simulated. Pure.
import { widthOf, type Valleys } from './valleys.ts';
import type { Water } from './water.ts';

/** A river's pattern: none (no river there), straight, meandering, braided, anastomosing. */
export const PATTERNS = ['none', 'straight', 'meandering', 'braided', 'anastomosing'] as const;
export type Pattern = (typeof PATTERNS)[number];
export const STRAIGHT = 1;
export const MEANDERING = 2;
export const BRAIDED = 3;
export const ANASTOMOSING = 4;
/** A delta's kind, by what wins at its mouth [S41]: the river (long fingers), the waves (a smooth arc), the tides (a funnel with long islands). */
export const DELTAS = ['river', 'wave', 'tide'] as const;
export type DeltaKind = (typeof DELTAS)[number];
/** A lake district's kind: none, the ice's (ragged lakes with islands where its last ice age's ice sheets lay), the frozen ground's (round, shallow). */
export const DISTRICTS = ['none', 'glacial', 'thaw'] as const;

/** Where meanders give way to braids (Leopold and Wolman, 1957): the slope over which a river of so much flow braids, `BRAID × Q^−0.44`. */
export const BRAID = 0.012;
/** Its slope is its valley's; its channel's, which the threshold is for, as much less as it can wind (a meandering river's some 1.5 to 2.5 times as long). */
export const SINUOUS = 2;
/** Without land plants to hold its banks, a river braids at so much of that slope (TERRAIN_RULES 3.10: braided more, wider and shallower). */
export const BARE_BANKS = 0.3;
/** So flat, in so wet a lowland, rivers run in several stable channels round wooded islands (anastomosing); m a year, m. */
const ANASTOMOSED = { slope: 6e-5, rain: 1.2, under: 200 };
/** A river cut into its range's rock runs straight: so mountainous, its valley's floor no wider than so many of its widths. */
const BEDROCK = { mountains: 0.45, widths: 6 };
/** Rivers that make a delta or an estuary the map shows, m³/s. */
export const MOUTH_FLOW = 300;
/** A delta's reach out over its sea, m: some `DELTA_SIZE × √Q` km, as much more as its river carries from mountains (the Nile's some 150 km). */
const DELTA_SIZE = 1.1;
/** The biggest, m (the Ganges's some 350 km across). */
const DELTA_MOST = 200_000;
/** Tides that make a funnel of its mouth, against Earth's, where its coast raises them so much (a wide shelf, a gulf: `COAST_TIDES` its range, by
 * its hash): a world with a big close moon has them on most of its coasts. */
export const TIDAL = 1.2;
export const COAST_TIDES = [0.3, 1.7] as const;
/** Floods so big on so sheltered a sea that the river wins: m³/s. */
const RIVER_WINS = 8000;
/** A fan: where a valley this mountainous opens on land this flat; its area from its basin's, `FAN_AREA × A^0.9` (km²), held between these radii (m). */
const FAN = { from: 0.4, onto: 0.2, area: 0.5, least: 1000, most: 20_000 };
/** How thick a fan is at its apex at most, m. */
export const FAN_THICK = 150;
/** How much of a lake district is lake [S43]: glaciated shields, frozen ground. */
export const DISTRICT_SHARE = { glacial: 0.12, thaw: 0.07 };

export type Mouth = { cell: number; kind: DeltaKind | 'estuary'; flow: number; radius: number; fingers: number[] };
export type Fan = { cell: number; radius: number; slope: number; dry: boolean };
export type Shapes = {
  /** Each cell's river's pattern (`PATTERNS`, its index). */
  pattern: Uint8Array;
  /** Its rivers' mouths at the sea, each a delta or an estuary; its fans at range fronts. */
  mouths: Mouth[];
  fans: Fan[];
  /** Each cell's mouth or fan (its index in them; −1: none). */
  mouthOf: Int32Array;
  fanOf: Int32Array;
  /** Each cell's lake district: its kind (`DISTRICTS`, its index), how much of it is lake (0 to 1). */
  district: Uint8Array;
  lakeShare: Float32Array;
};

/** What its rivers' and lakes' shapes come from. */
export type ShapeFacts = {
  ground: ArrayLike<number>;
  mountains: ArrayLike<number>;
  rain: ArrayLike<number>;
  /** Each cell's yearly warmth, °C, and its summer's. */
  warmth: ArrayLike<number>;
  summer: ArrayLike<number>;
  /** Whether plants hold its land's banks (its life on land). */
  plants: boolean;
  /** Its tides against Earth's (history.ts tidesOf). */
  tides: number;
  /** Whether each cell lay under its last ice age's ice sheet, and is free of it now. */
  iceLay: Uint8Array;
  /** How far apart two cells' middles are, m. */
  metres: (a: number, b: number) => number;
  /** Each cell's share of the sphere's surface, m². */
  area: (c: number) => number;
};

/** A cell's hash, 0 to 1 (salt 2052, a number of its own). */
export const hashOf = (c: number, n: number) => (Math.imul(Math.imul(c + 1, 0x9e3779b1) ^ Math.imul(2052 + n, 0x632be5ab), 0x85ebca6b) >>> 0) / 2 ** 32;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** Its rivers' patterns, mouths and fans, its lake districts. */
export function shapesOf(water: Water, valleys: Valleys, f: ShapeFacts): Shapes {
  const n = water.down.length;
  const pattern = new Uint8Array(n);
  const mouthOf = new Int32Array(n).fill(-1);
  const fanOf = new Int32Array(n).fill(-1);
  const mouths: Mouth[] = [];
  const fans: Fan[] = [];
  const { bed, mouth: mouthBed, floor, glacial } = valleys;
  // (What each cell drains, m²: its own and all above it, in the flood's order from the sources down.)
  const drains = new Float64Array(n);
  for (let k = water.order.length - 1; k >= 0; k--) {
    const c = water.order[k]!;
    drains[c] = drains[c]! + f.area(c);
    if (water.down[c]! >= 0) drains[water.down[c]!] = drains[water.down[c]!]! + drains[c]!;
  }
  // (Whether a glacier lies just above it: its outwash plain braids, in front of the ice.)
  const iced = new Uint8Array(n);
  for (let c = 0; c < n; c++) if (glacial[c] && water.down[c]! >= 0 && !glacial[water.down[c]!]) iced[water.down[c]!] = 1;
  for (let c = 0; c < n; c++) {
    if (water.ocean[c] || water.lake[c]! >= 0 || Number.isNaN(bed[c]!)) continue;
    const Q = water.flow[c]!;
    if (Q <= 0) continue;
    const d = water.down[c]!;
    const to = d >= 0 ? d : water.into[c]!;
    if (to < 0) continue;
    const below = d >= 0 ? (Number.isNaN(bed[d]!) ? bed[c]! : bed[d]!) : mouthBed[c]!;
    const slope = Math.max(0, bed[c]! - below) / Math.max(1, f.metres(c, to));
    const W = widthOf(Q);
    const braids = BRAID * Q ** -0.44 * (f.plants ? 1 : BARE_BANKS);
    if (f.mountains[c]! > BEDROCK.mountains && floor[c]! * 2 < BEDROCK.widths * W) pattern[c] = STRAIGHT;
    else if (slope / SINUOUS > braids || (iced[c] && f.mountains[c]! < BEDROCK.mountains)) pattern[c] = BRAIDED;
    else if (!f.plants) pattern[c] = STRAIGHT;
    else if (slope < ANASTOMOSED.slope && f.rain[c]! > ANASTOMOSED.rain && f.ground[c]! < ANASTOMOSED.under) pattern[c] = ANASTOMOSING;
    else pattern[c] = MEANDERING;
    // Its mouth at the sea: a delta where its rock is laid faster than the sea takes it, else (drowned at its last ice age, not yet filled) an estuary.
    if (d < 0 && water.ocean[to] && Q >= MOUTH_FLOW) {
      const drowned = mouthBed[c]! < -5;
      // (What it carries: more from its mountains.)
      const carries = 0.35 + 0.65 * smooth(0, 0.5, f.mountains[c]! + 0.5 * smooth(0, 1, Math.log10(drains[c]! / 1e9 + 1)));
      const tides = f.tides * (COAST_TIDES[0] + (COAST_TIDES[1] - COAST_TIDES[0]) * hashOf(c, 0));
      const kind: Mouth['kind'] = drowned ? 'estuary' : tides >= TIDAL ? 'tide' : Q >= RIVER_WINS && tides < 1 ? 'river' : 'wave';
      const radius = Math.min(DELTA_MOST, DELTA_SIZE * 1000 * Math.sqrt(Q) * carries * (kind === 'estuary' ? 0.5 : 1));
      const count = 3 + Math.floor(hashOf(c, 1) * 3);
      const fingers = kind === 'river' ? Array.from({ length: count }, (_, k) => ((k + 0.5) / count - 0.5) * 1.7 + (hashOf(c, 2 + k) - 0.5) * 0.35) : [];
      mouthOf[c] = mouths.length;
      mouths.push({ cell: c, kind, flow: Q, radius, fingers });
    }
    // A fan where its valley opens from its range on a flat basin (in dry lands, joined along the front: bajadas).
    if (d >= 0 && f.mountains[c]! >= FAN.from && f.mountains[d]! <= FAN.onto && !water.ocean[d] && water.lake[d]! < 0 && f.ground[d]! > 0) {
      const km2 = drains[c]! / 1e6;
      const area = FAN.area * km2 ** 0.9;
      // (Each its own: its basin's rock and its storms make some smaller.)
      const radius = Math.max(FAN.least, Math.min(FAN.most, Math.sqrt((2 * area) / Math.PI) * 1000) * (0.45 + 0.55 * hashOf(c, 9)));
      // (The smaller, the steeper: some 10° at 1 km, 2° at 20.)
      const slope = Math.tan(((10 - 8 * smooth(FAN.least, FAN.most, radius)) * Math.PI) / 180);
      fanOf[c] = fans.length;
      fans.push({ cell: c, radius, slope, dry: f.rain[d]! < 0.4 });
    }
  }
  // Its lake districts: the ice's where its ice sheets lay and the land is low, the frozen ground's where it thaws each summer on flat land.
  const district = new Uint8Array(n);
  const lakeShare = new Float32Array(n);
  for (let c = 0; c < n; c++) {
    if (water.ocean[c] || f.ground[c]! <= 0 || water.lake[c]! >= 0) continue;
    const m = f.mountains[c]!;
    if (f.iceLay[c] && m < 0.35 && f.summer[c]! > -1) {
      district[c] = 1;
      lakeShare[c] = DISTRICT_SHARE.glacial * (1 - smooth(0.1, 0.35, m));
    } else if (f.warmth[c]! < -2 && f.summer[c]! > 0 && m < 0.2 && f.rain[c]! > 0.2) {
      district[c] = 2;
      lakeShare[c] = DISTRICT_SHARE.thaw * (1 - smooth(0.05, 0.2, m)) * smooth(0, 3, f.summer[c]!);
    }
  }
  return { pattern, mouths, fans, mouthOf, fanOf, district, lakeShare };
}

// ------------------------------------------------------------------------------------------ as the finer levels draw them

type V3 = readonly [number, number, number];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const hash3 = (x: number, y: number, z: number, n: number) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2246822519) ^ Math.imul(n, 1274126177);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Soft noise in space, 0 to 1. */
function noise(x: number, y: number, z: number, n: number): number {
  const [ix, iy, iz] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  let [u, v, w] = [x - ix, y - iy, z - iz];
  [u, v, w] = [u * u * (3 - 2 * u), v * v * (3 - 2 * v), w * w * (3 - 2 * w)];
  const a = hash3(ix, iy, iz, n) * (1 - u) + hash3(ix + 1, iy, iz, n) * u;
  const b = hash3(ix, iy + 1, iz, n) * (1 - u) + hash3(ix + 1, iy + 1, iz, n) * u;
  const c = hash3(ix, iy, iz + 1, n) * (1 - u) + hash3(ix + 1, iy, iz + 1, n) * u;
  const e = hash3(ix, iy + 1, iz + 1, n) * (1 - u) + hash3(ix + 1, iy + 1, iz + 1, n) * u;
  return (a * (1 - v) + b * v) * (1 - w) + (c * (1 - v) + e * v) * w;
}

/**
 * A mouth or a fan laid out on the sphere: where it begins (a delta's head where its river meets its sea, an estuary's, a fan's apex where its valley
 * opens), the way it goes (out to sea, down the fan) and across it, how far it reaches (m), its river's bed there (m), half its width (m).
 */
export type Laid = { kind: Mouth['kind'] | 'fan'; at: V3; way: V3; across: V3; radius: number; bed: number; slope: number; dry: boolean; fingers: number[]; wide: number; cell: number };

/** Where a river leaves its cell (valleys.ts leaving), and its first level's ground the way d (m). */
export type Leaves = { leaving: (c: number) => { from: V3; at: V3; next: V3; bed: number } | null; ground: (d: V3) => number; way: (c: number) => V3; cellRad: number };

/** Its mouths and fans that reach so far (radians) round the way \`middle\` (a tile's), laid out. */
export function laidOut(shapes: Shapes, water: Water, by: Leaves, middle: V3, reach: number, radiusM: number): Laid[] {
  const out: Laid[] = [];
  const along = (a: V3, b: V3, t: number) => unit([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]);
  const frame = (at: V3, to: V3) => {
    const way = unit([to[0] - at[0] * dot(at, to), to[1] - at[1] * dot(at, to), to[2] - at[2] * dot(at, to)]);
    return { way, across: cross(at, way) };
  };
  const near = (at: V3, radius: number) => Math.acos(Math.max(-1, Math.min(1, dot(at, middle)))) < reach + (1.2 * radius) / radiusM;
  // (Only those whose cell is near enough to reach it: a river leaves its cell within two of its cells' sides.)
  const maybe = (c: number, radius: number) => Math.acos(Math.max(-1, Math.min(1, dot(by.way(c), middle)))) < reach + (1.2 * radius) / radiusM + 2 * by.cellRad;
  for (const m of shapes.mouths) {
    if (!maybe(m.cell, m.radius)) continue;
    const l = by.leaving(m.cell);
    if (!l) continue;
    // Its head: where its river's way into the sea crosses the shore, as its first level has it (from its cell's middle, out to the sea's).
    const [a, b] = by.ground(l.at) > 0 ? [l.at, l.next] : [l.from, l.at];
    let [lo, hi] = [0, 1];
    if (by.ground(a) <= 0) hi = 0;
    else
      for (let k = 0; k < 12; k++) {
        const t = (lo + hi) / 2;
        if (by.ground(along(a, b, t)) > 0) lo = t;
        else hi = t;
      }
    const at = along(a, b, hi);
    if (!near(at, m.radius)) continue;
    // (Where its sea is so shallow there that its first level has no shore on the way, its head is that sea's middle itself: its way on past it. With none,
    // its frame was nothing, and its funnel drowned all the low land its tile holds, in squares.)
    const to = hi === 1 && b === l.next ? along(a, b, 2) : l.next;
    out.push({ kind: m.kind, at, ...frame(at, to), radius: m.radius, bed: 0, slope: 0, dry: false, fingers: m.fingers, wide: widthOf(m.flow) / 2, cell: m.cell });
  }
  for (const f of shapes.fans) {
    if (!maybe(f.cell, f.radius)) continue;
    const l = by.leaving(f.cell);
    if (!l || !near(l.at, f.radius)) continue;
    out.push({ kind: 'fan', at: l.at, ...frame(l.at, l.next), radius: f.radius, bed: l.bed, slope: f.slope, dry: f.dry, fingers: [], wide: widthOf(water.flow[f.cell]!) / 2, cell: f.cell });
  }
  return out;
}

/** What a mouth or a fan makes of a place: its ground (m over the sea), how much of it is its channels' water, how much bare gravel; the sea let in. */
export type Shaped = { h: number; river: number; gravel: number; sea: boolean };
/** A delta builds out over its shelf only, so deep at most, m (fully over half of it): deeper, its sea's floor as it is. */
export const SHELF = 200;
/** How much a delta may build at a sea floor so deep (m under the sea): all of it over its shelf, none past it. */
const built = (h: number) => 1 - smooth(SHELF / 2, SHELF, -h);
/** A delta is the plain its river built: it lays its channels and islands over land so low at most, m (fully under a quarter of it): higher
 * (hills, a range's foot), its land as it is. */
export const PLAIN = 300;
const plain = (h: number) => 1 - smooth(PLAIN / 4, PLAIN, h);

/** A mouth or a fan at the way d (over a cell `box` m wide), over its ground \`out.h\`, as its kind shapes it (TERRAIN_RULES 3.10). */
/** How soft a shape's edge is (m): its own, never sharper than one and a half of the cells that read it (`box` m). */
const soft = (own: number, box: number) => Math.max(own, 1.5 * box);
export function shapeAt(l: Laid, d: V3, radiusM: number, box: number, out: Shaped): void {
  const rel: V3 = [d[0] - l.at[0], d[1] - l.at[1], d[2] - l.at[2]];
  const [v, u] = [dot(rel, l.way) * radiusM, dot(rel, l.across) * radiusM];
  const R = l.radius;
  if (Math.hypot(u, v) > 1.2 * R) return;
  const ragged = (k: number, n: number) => noise(d[0] * (radiusM / k), d[1] * (radiusM / k), d[2] * (radiusM / k), 2052 + n) - 0.5;
  const channel = (off: number, wide: number) => Math.max(0, Math.min(1, (Math.min(off + box / 2, wide) - Math.max(off - box / 2, -wide)) / box));
  switch (l.kind) {
    case 'fan': {
      // A cone of what its river dropped, laid on the ground there: thickest at its apex, as thick as its slope over its reach makes it (some
      // hundred metres at most), nothing at its ragged edge; its channels shifting over it, bare gravel where it is dry.
      const r = Math.hypot(u, v);
      if (v <= 0) return;
      const angle = Math.atan2(Math.abs(u), v);
      const blend = (1 - smooth(0.75 * R, R, r * (1 + 0.3 * ragged(R / 3, 1)))) * (1 - smooth(1.05, 1.45, angle));
      if (blend <= 0) return;
      out.h += blend * Math.min(FAN_THICK, l.slope * R * 0.25) * Math.max(0, 1 - r / R) ** 1.5;
      out.gravel = Math.max(out.gravel, blend * (l.dry ? 0.6 : 0.15));
      return;
    }
    case 'wave': {
      // A smooth arc, its sides beaches, out over the sea; one channel through it (its river's own). (Its edge never sharper than the cells that
      // read it, `soft`: sharper, it came out in their steps.)
      if (v < -0.1 * R) return;
      const rho = Math.hypot(u / R, Math.max(0, v) / (0.55 * R)) * (1 + 0.12 * ragged(R / 4, 2));
      const land = 0.6 + 2.4 * (1 - Math.min(1, rho));
      const blend = (1 - smooth(1.02 - soft(0.1 * R, box) / R, 1.02, rho)) * built(out.h);
      if (blend > 0 && out.h < land) out.h += (land - out.h) * blend;
      return;
    }
    case 'river': {
      // Long fingers of land along its branches, out over the sea (the bird's foot), a channel down each.
      const k = l.fingers.length;
      let [land, weight] = [-Infinity, 0];
      for (let i = 0; i < k; i++) {
        const t = l.fingers[i]!;
        const [s, c] = [Math.sin(t), Math.cos(t)];
        const [a, perp] = [u * s + v * c, Math.abs(u * c - v * s)];
        const L = R * (0.7 + 0.3 * hashOf(l.cell, 20 + i));
        if (a < -0.05 * R || a > L) continue;
        const half = (R / 14) * (1 - 0.6 * (a / L)) * (1 + 0.4 * ragged(R / 10, 3)) + 2 * l.wide;
        // (Its sides as soft as the cells that read it: a finger narrower than them a low bank over them.)
        const b = soft(0.15 * half, box);
        const w = (1 - smooth(half - b, half + b, perp)) * (1 - smooth(L - b, L + b, a));
        if (w > 0) [land, weight] = [Math.max(land, 0.5 + 1.5 * (1 - a / L)), Math.max(weight, w)];
        out.river = Math.max(out.river, channel(perp, l.wide / Math.sqrt(k)) * (a > 0 ? 1 : 0));
      }
      if (Math.hypot(u, v) < 0.25 * R) [land, weight] = [Math.max(land, 2), Math.max(weight, 1 - smooth(0.25 * R - soft(0.02 * R, box), 0.25 * R, Math.hypot(u, v)))];
      if (land > out.h) out.h += (land - out.h) * built(out.h) * weight;
      return;
    }
    case 'tide':
    case 'estuary': {
      // A funnel opening to the sea: for the tides, long islands along the flow between its channels; a drowned valley, open water.
      const [from, to] = l.kind === 'tide' ? [-0.6 * R, 0.35 * R] : [-R, 0.1 * R];
      if (v < from || v > to) return;
      const half = R * (l.kind === 'tide' ? 0.06 + 0.34 * smooth(from, to, v) : 0.03 + 0.2 * smooth(from, to, v)) * (1 + 0.2 * ragged(R / 5, 4));
      if (Math.abs(u) > half) return;
      // (Its edge blended into the land round it.)
      const edge = 1 - smooth(0.75, 1, Math.abs(u) / half);
      // (Its islands long along the flow, each its own width, the channels between them too: never at even steps across it.)
      // (How much of an island it is there: its sides as soft as the cells that read it.)
      const e = l.kind === 'tide' ? Math.min(0.25, 0.03 + (0.25 * soft(0, box)) / (0.1 * R)) : 0;
      const island = l.kind === 'tide' ? smooth(0.45 - e, 0.45 + e, noise(u / (0.1 * R) + 0.8 * ragged(R / 3, 5), v / (0.45 * R), l.cell * 0.37, 2064)) : 0;
      const before = out.h;
      // Its channels between them, drowned.
      const k = plain(before) * edge * (1 - island);
      if (k > 0) out.h -= Math.max(0, out.h - (-2 - 8 * (1 - Math.abs(u) / half) * smooth(from, 0, v))) * k;
      // Its islands, low and flat.
      if (island > 0) {
        if (before < 1.2) out.h += (1.2 - out.h) * built(before) * island;
        else if (v < 0) out.h -= Math.max(0, out.h - (1.2 + 3 * (1 - Math.abs(u) / half))) * plain(before) * edge * island;
      }
      out.sea = out.h < 0;
      return;
    }
  }
}

/** A lake district's scales (m): its lakes some a fifth of so far across, as many of each size as the power law has them (N over A as 1 / A). */
export const DISTRICT_SCALES = [16_000, 4000, 1000] as const;
/** A district's lake has room in cells so wide, its half width at least so many of them: a smaller one fell between their middles. */
export const LAKE_CELLS = 0.8;
/** How far from its shore a district's lake holds its land round it down to it, of its half width and of the cells that read it. */
export const LAKE_HOLDS = [0.8, 1.5] as const;
/**
 * A lake district's lake by the way d: its middle (none: no lake so near), how far off its shore it is (m; under 0 in it), how deep it is there, how high its
 * islands' knobs of rock stand in it (m), and how far from its shore it holds its land (m). As a cell `box` m wide sees it: on each of its scales a lake in so
 * many cells of the face's grid (salt 2053), as big as its scale; ragged with islands where the ice scoured, round and shallow in frozen ground. The one whose
 * shore is the nearest, in its own size. Its level: its ground's at its middle (globeMap.ts tileOf), one for all of it.
 */
export type DistrictLake = { at: V3 | null; id: number; off: number; deep: number; knob: number; holds: number };
export function districtLake(d: V3, share: number, kind: number, box: number, faceSide: number, wayFace: (d: V3) => [number, number, number], faceWay: (f: number, s: number, t: number) => V3, radiusM: number, out: DistrictLake): void {
  out.at = null;
  let nearest = Infinity;
  if (share <= 0 || !kind) return;
  const [face, s, t] = wayFace(d);
  // (Metres a step of the face's ways is, here, each way: its lakes measured in them, not on the sphere.)
  const e = 1e-4;
  const [js, jt] = [Math.acos(Math.min(1, dot(faceWay(face, s + e, t), d))) * radiusM / e, Math.acos(Math.min(1, dot(faceWay(face, s, t + e), d))) * radiusM / e];
  for (let k = 0; k < DISTRICT_SCALES.length; k++) {
    const g = DISTRICT_SCALES[k]!;
    if (g < 2 * box) break;
    const G = Math.max(1, Math.round(faceSide / g));
    const [ci, cj] = [Math.floor(s * G), Math.floor(t * G)];
    for (let dj = -1; dj <= 1; dj++)
      for (let di = -1; di <= 1; di++) {
        const [i, j] = [ci + di, cj + dj];
        if (i < 0 || j < 0 || i >= G || j >= G) continue;
        const id = (face * G + j) * G + i;
        const h = (n: number) => (Math.imul(Math.imul(id + 1, 0x9e3779b1) ^ Math.imul(2053 + 31 * k + n, 0x632be5ab), 0x85ebca6b) >>> 0) / 2 ** 32;
        // (A scale's lakes cover some 0.165 of its cells where each has one: each so likely that all its scales together cover its share.)
        if (h(0) > 2 * share) continue;
        const r = g * (0.15 + 0.15 * h(3));
        if (r < LAKE_CELLS * box) continue;
        const off = Math.hypot(((i + h(1)) / G - s) * js, ((j + h(2)) / G - t) * jt);
        const holds = LAKE_HOLDS[0] * r + LAKE_HOLDS[1] * box;
        if (off > 1.3 * r + holds) continue;
        const k2 = radiusM / (0.6 * r);
        const edge = off / r + (kind === 1 ? 0.55 : 0.15) * (noise(d[0] * k2, d[1] * k2, d[2] * k2, 2055 + k) - 0.5);
        if (edge >= nearest || (edge - 1) * r >= holds) continue;
        nearest = edge;
        const deep = edge < 1 ? (kind === 1 ? 4 + 16 * h(4) : 1 + 2 * h(4)) * (1 - edge * edge) : 0;
        // (Islands where the ice left its knobs of rock.)
        const k3 = radiusM / (0.25 * r);
        const n = kind === 1 && edge < 1 ? noise(d[0] * k3, d[1] * k3, d[2] * k3, 2063 + k) : 0;
        [out.at, out.id, out.off, out.deep, out.knob, out.holds] = [faceWay(face, (i + h(1)) / G, (j + h(2)) / G), id * 4 + k, (edge - 1) * r, deep * (1 - smooth(0.7, 0.8, n)), 20 * Math.max(0, n - 0.8), holds];
      }
  }
}
/**
 * The ground by a district's lake at so high a level (m): its floor in it, its knobs of rock over it; round it, no lower than its shore and rising from it no
 * steeper than `LAKE_BANKS`, up or down to its land (`h`).
 */
export const LAKE_BANKS = 0.12;
export function lakeGround(l: DistrictLake, level: number, h: number): number {
  if (l.off < 0) return l.knob > 0 ? level + l.knob : level - Math.max(0.2, l.deep);
  const low = level + Math.min(0.6, 0.03 * l.off) - LAKE_BANKS * Math.max(0, l.off - 0.5 * l.holds);
  return Math.min(level + 0.6 + LAKE_BANKS * l.off, Math.max(low, h));
}
