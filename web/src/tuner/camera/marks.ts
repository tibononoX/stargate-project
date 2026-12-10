// The marks of deep time (docs/TERRAIN_PLAN.md phase 8; TERRAIN_RULES 3.9; the owner's decision 11: "wherever a world's conditions make them"): what
// a world's past climates left on its land, each worked out once with its first level, where its conditions meet, from its history (shared history.ts),
// its water (water.ts), its climate (climate.ts) and its plates: terraces in its valleys, raised beaches where its ice lay, old shorelines round its
// dry closed basins, loess downwind of its old ice and its deserts, inselbergs on its old warm wet continents, canyons through its dry plateaus, a dried
// sea's gorges, megafloods' scablands. Kept in its plan for its finer levels, which draw them (globeMap.ts tileOf, tileGlsl.ts: `stepped`, `domesAt`,
// `gulliesAt`, `scabAt` here are theirs). Places by hash (salt 2051). Pure.
import type { History } from '@stargate/shared';
import type { Water } from './water.ts';

type V3 = readonly [number, number, number];

/** Its marks, by their number in `Marks.kind` (0: none). */
export const MARKS = ['', 'terraces', 'raised beaches', 'old shorelines', 'loess', 'inselbergs', 'a canyon', 'a dried sea’s gorge', 'a megaflood’s scabland'] as const;
/** Terraces: a step for so much of its sea's fall, between `least` and `most` m; so many steps up from its river; only by rivers of `flow` m³/s and more. */
export const TERRACES = { ofFall: 0.25, ofLongSea: 0.15, least: 10, most: 40, steps: 4, flow: 50 };
/** Raised beaches: up to so high over its sea (m) by its ice ages, a bench every `step` m; on its coasts, within `coast` cells of its sea. */
export const BEACHES = { mild: 100, strong: 300, step: { mild: 20, strong: 30 }, coast: 2 };
/** Old shorelines: its dry closed basins' lakes stood `least` to `least + more` m higher (never over their rim), `benches` levels on the way down. */
export const SHORES = { least: 30, more: 270, benches: 3 };
/**
 * Loess: `ice` m from each cell of its old ice's edge, `desert` m from each cell of a desert (its deserts `big` km² in all at least), laid downwind over
 * `reach` cells, `kept` of it left at each; `most` m at most, none under `least`; only where plants hold it (rain over `rain` m a year, a summer that
 * thaws) on land no more mountainous than `mountains`.
 */
export const LOESS = { ice: 90, desert: 25, big: 1_000_000, reach: 8, kept: 0.75, most: 300, least: 8, rain: 0.25, mountains: 0.45 };
/** Inselbergs: so far from its plates' edges (km), on its continents' crust, its land no more mountainous nor higher than these. */
export const INSELBERGS = { inside: 1500, mountains: 0.15, under: 1200 };
/**
 * Canyons: a river of `flow` m³/s and more (fed from wetter land: its own land's rain under `rain` m a year could not make it) across land over
 * `over` m high and no more mountainous than `mountains`, for `run` cells in a row at least, where its fall lets it cut `least` m and more under
 * its plateau (`deep` at most); its walls as steep as `side` (their slope), in beds `step` to `step + stepMore` m thick.
 */
export const CANYONS = { flow: 500, rain: 0.4, over: 1500, mountains: 0.25, run: 2, least: 250, deep: 1800, side: 1.2, step: 100, stepMore: 50 };
/** A dried sea: one cut off from its ocean, `least` to `most` of all its seas' cells, the land round it drier than `rain` m a year; its rivers cut `deep` to `deep + deepMore` m under it. */
export const DRIED = { least: 0.002, most: 0.15, rain: 0.5, deep: 600, deepMore: 1400 };
/** Megafloods: `rare` of the rivers of `flow` m³/s and more its old ice's edge crossed (either way: its ice dammed them), on a world with strong ice ages; scoured `reach` cells down it, `deep` m at most. */
export const FLOODS = { rare: 0.3, flow: 150, reach: 5, deep: 60 };

export type Marks = {
  /** Each cell's mark (`MARKS`' number: where two meet, the rarer). */
  kind: Uint8Array;
  /** Its valleys' sides' steps, m a step, each cell's river's (0: none; under 0: a canyon's walls, their beds so thick). */
  step: Float32Array;
  /** Whether a cell's river runs in a canyon; how far under its sea a river's mouth was cut when that sea dried, m (0: not). For its valleys (valleys.ts). */
  canyon: Uint8Array;
  dried: Float32Array;
  /** Its benches (raised beaches, old shorelines): how much (0 to 1), from which level up (m over the sea), to which, a bench every so many m. */
  bench: Float32Array;
  benchBase: Float32Array;
  benchTop: Float32Array;
  benchStep: Float32Array;
  /** Its loess, m thick; its inselbergs and its scablands, how much (0 to 1). */
  loess: Float32Array;
  domes: Float32Array;
  scab: Float32Array;
  /** How many cells of each (`MARKS`' order), and of what: its lakes with old shorelines, its canyons' rivers, its megafloods. */
  cells: number[];
  basins: number;
  canyons: number;
  floods: number;
};

/** What its marks are made from: its first level's cells (their ways, neighbours, ground, m over its sea, as its water settled it), its climate, its crust, its water, where its glaciers carved and its ice lay, its history, its wind. */
export type MarkFacts = {
  ways: readonly V3[];
  neighbours: Int32Array;
  areaKm2: (c: number) => number;
  ground: ArrayLike<number>;
  mountains: ArrayLike<number>;
  rain: ArrayLike<number>;
  summer: ArrayLike<number>;
  /** Köppen's class by cell (climate.ts KOPPEN's index), and which of them are deserts, dry at all, and warm and wet at least a season. */
  koppen: Uint8Array;
  desert: (k: number) => boolean;
  dry: (k: number) => boolean;
  rotting: (k: number) => boolean;
  /** Its continents' crust (0 to 1) and how far its plates' nearest edge is, km (Infinity: one crust). */
  crust: ArrayLike<number>;
  edge: ArrayLike<number>;
  water: Water;
  glacial: Uint8Array;
  iceLay: Uint8Array;
  history: History;
  /** Where its wind comes from at a latitude (degrees), as an east and a north share (climate.ts windFrom). */
  windFrom: (latitude: number) => readonly [number, number];
  cellAt: (x: number, y: number, z: number) => number;
  /** A first-level cell's side, radians. */
  cellRad: number;
  /** How far under its land a cell's river could cut if it ran in a canyon, m (its valleys made once with every river that might: valleys.ts); none yet: every river that might. */
  canyonDeep?: (c: number) => number;
};

/** A cell's own number 0 to 1 (salt 2051). */
export const markHash = (c: number, n: number) => (Math.imul(Math.imul(c + 1, 0x9e3779b1) ^ Math.imul(2051 + n, 0x632be5ab), 0x85ebca6b) >>> 0) / 2 ** 32;
const unit = (v: V3): V3 => {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

export function marksOf(f: MarkFacts): Marks {
  const n = f.ways.length;
  const { water: w, history } = f;
  const each = f.neighbours.length / n;
  const around = (c: number, to: (b: number) => void) => {
    for (let e = 0; e < each; e++) {
      const b = f.neighbours[c * each + e]!;
      if (b >= 0) to(b);
    }
  };
  const land = (c: number) => !w.ocean[c] && f.ground[c]! > 0;
  const wet = (c: number) => w.lake[c]! >= 0 && w.channels[c * 4]! > 0;
  const iced = history.iceAges !== 'none';
  const m: Marks = {
    kind: new Uint8Array(n),
    step: new Float32Array(n),
    canyon: new Uint8Array(n),
    dried: new Float32Array(n),
    bench: new Float32Array(n),
    benchBase: new Float32Array(n),
    benchTop: new Float32Array(n),
    benchStep: new Float32Array(n),
    loess: new Float32Array(n),
    domes: new Float32Array(n),
    scab: new Float32Array(n),
    cells: [],
    basins: 0,
    canyons: 0,
    floods: 0,
  };

  // Canyons: a river fed from wetter land across a dry raised plateau.
  for (let c = 0; c < n; c++) {
    if (!land(c) || wet(c) || f.glacial[c] || w.down[c]! < 0) continue;
    if (w.flow[c]! < CANYONS.flow || f.rain[c]! >= CANYONS.rain || f.ground[c]! < CANYONS.over || f.mountains[c]! > CANYONS.mountains) continue;
    // (A canyon is as deep as its river's fall lets it be: none where it has none.)
    if (f.canyonDeep && f.canyonDeep(c) < CANYONS.least) continue;
    m.canyon[c] = 1;
    m.step[c] = -(CANYONS.step + CANYONS.stepMore * markHash(c, 6));
  }
  // (A canyon runs on: a lone cell of one is none. One river's counted once: where it begins.)
  const above = (c: number) => {
    let from = false;
    around(c, (b) => (from ||= w.down[b] === c && m.canyon[b] === 1));
    return from;
  };
  const lone: number[] = [];
  for (let c = 0; c < n; c++) {
    if (!m.canyon[c] || above(c)) continue;
    let run = 1;
    for (let at = w.down[c]!; at >= 0 && m.canyon[at]; at = w.down[at]!) run++;
    if (run < CANYONS.run) lone.push(c);
    else m.canyons++;
  }
  for (const c of lone) [m.canyon[c], m.step[c]] = [0, 0];

  // Terraces: every fall of its sea left a step on its valleys' sides; none in a glacier's U nor in a canyon.
  const fall = iced ? TERRACES.ofFall * history.seaFall : TERRACES.ofLongSea * Math.abs(history.longSea);
  if (fall > 0) {
    const step = Math.min(TERRACES.most, Math.max(TERRACES.least, fall));
    for (let c = 0; c < n; c++) if (land(c) && !wet(c) && !f.glacial[c] && !m.canyon[c] && w.flow[c]! >= TERRACES.flow && (w.down[c]! >= 0 || w.into[c]! >= 0)) m.step[c] = step;
  }

  // Raised beaches: the coasts its last ice sheets pressed down, risen since.
  if (iced) {
    const top = history.iceAges === 'strong' ? BEACHES.strong : BEACHES.mild;
    const step = history.iceAges === 'strong' ? BEACHES.step.strong : BEACHES.step.mild;
    let ring = new Set<number>();
    for (let c = 0; c < n; c++) if (w.ocean[c]) ring.add(c);
    const near = new Uint8Array(n);
    for (let k = 0; k < BEACHES.coast; k++) {
      const next = new Set<number>();
      for (const c of ring) around(c, (b) => !w.ocean[b] && !near[b] && ((near[b] = 1), next.add(b)));
      ring = next;
    }
    for (let c = 0; c < n; c++) if (near[c] && f.iceLay[c] && land(c)) [m.bench[c], m.benchBase[c], m.benchTop[c], m.benchStep[c]] = [1, 0, top, step];
  }

  // Old shorelines: its dry closed basins' lakes stood higher in its cold wet phases, never over their rim.
  if (iced)
    w.lakes.forEach((l) => {
      if (!l.closed || l.frozen || !l.cells.some((c) => f.dry(f.koppen[c]!))) return;
      const top = Math.min(l.rim, l.level + SHORES.least + SHORES.more * markHash(l.cells[0]!, 3));
      if (top - l.level < 2 * TERRACES.least) return;
      // (All its basin's land its old lake covered: from its cells out, under its old level.)
      const seen = new Set(l.cells);
      let edge = l.cells;
      while (edge.length) {
        const next: number[] = [];
        for (const c of edge) around(c, (b) => !seen.has(b) && !w.ocean[b] && w.lake[b]! < 0 && f.ground[b]! < top && (seen.add(b), next.push(b)));
        edge = next;
      }
      for (const c of seen) [m.bench[c], m.benchBase[c], m.benchTop[c], m.benchStep[c]] = [1, l.level, top, (top - l.level) / SHORES.benches];
      m.basins++;
    });

  // Loess: dust off its old ice's outwash and its deserts, laid downwind where plants hold it.
  let deserts = 0;
  for (let c = 0; c < n; c++) if (land(c) && f.desert(f.koppen[c]!)) deserts += f.areaKm2(c);
  const dust = new Float32Array(n);
  /** Whether a cell's land keeps the dust that falls on it: plants on it, out of its lakes, beyond its old ice, not too steep. */
  const holds = (c: number) => land(c) && !wet(c) && !f.iceLay[c] && !f.desert(f.koppen[c]!) && f.rain[c]! >= LOESS.rain && f.summer[c]! > 0 && f.mountains[c]! <= LOESS.mountains;
  for (let c = 0; c < n; c++) {
    if (!land(c)) continue;
    let edge = false;
    if (iced && f.iceLay[c]) around(c, (b) => (edge ||= !f.iceLay[b] && land(b)));
    const from = edge ? LOESS.ice : deserts >= LOESS.big && f.desert(f.koppen[c]!) ? LOESS.desert : 0;
    if (!from) continue;
    let d = f.ways[c]!;
    for (let k = 1; k <= LOESS.reach; k++) {
      const [e, nn] = f.windFrom((Math.asin(Math.max(-1, Math.min(1, d[1]))) * 180) / Math.PI);
      const east = unit(cross([0, 1, 0], d));
      const north = cross(d, east);
      // (Downwind: away from where it comes.)
      d = unit([d[0] - (east[0] * e + north[0] * nn) * f.cellRad, d[1] - (east[1] * e + north[1] * nn) * f.cellRad, d[2] - (east[2] * e + north[2] * nn) * f.cellRad]);
      const to = f.cellAt(d[0], d[1], d[2]);
      if (!holds(to)) continue;
      dust[to] = dust[to]! + from * LOESS.kept ** k;
    }
  }
  for (let c = 0; c < n; c++) {
    // (Evened over the cells round each: its wind is not one line.)
    let [sum, all] = [2 * dust[c]!, 2];
    around(c, (b) => ((sum += land(b) ? dust[b]! : 0), all++));
    const thick = holds(c) ? Math.min(LOESS.most, sum / all) : 0;
    m.loess[c] = thick >= LOESS.least ? Math.round(thick) : 0;
  }

  // Inselbergs: an old quiet continent's inside, warm and wet or wet for a season: its rock rotted deep, stripped to a plain with domes of sound rock.
  for (let c = 0; c < n; c++)
    if (land(c) && !wet(c) && !f.iceLay[c] && f.crust[c]! > 0.5 && f.edge[c]! >= INSELBERGS.inside && f.rotting(f.koppen[c]!) && f.mountains[c]! <= INSELBERGS.mountains && f.ground[c]! <= INSELBERGS.under)
      m.domes[c] = 1;

  // A dried sea's gorges: a sea cut off from its ocean in a dry land once dried; the rivers falling into it cut far under its level, drowned since.
  if (history.mayHaveDried) {
    const sea = new Int32Array(n).fill(-1);
    const seas: number[][] = [];
    for (let c = 0; c < n; c++) {
      if (!w.ocean[c] || sea[c]! >= 0) continue;
      const cells = [c];
      sea[c] = seas.length;
      for (let i = 0; i < cells.length; i++) around(cells[i]!, (b) => w.ocean[b] && sea[b]! < 0 && ((sea[b] = seas.length), cells.push(b)));
      seas.push(cells);
    }
    const all = seas.reduce((s, cells) => s + cells.length, 0);
    seas.forEach((cells, k) => {
      if (cells.length < DRIED.least * all || cells.length > DRIED.most * all || cells.length === Math.max(...seas.map((s) => s.length))) return;
      let [rain, shore] = [0, 0];
      for (const c of cells) around(c, (b) => !w.ocean[b] && ((rain += f.rain[b]!), shore++));
      if (!shore || rain / shore >= DRIED.rain) return;
      const deep = DRIED.deep + DRIED.deepMore * markHash(cells[0]!, 7);
      for (let c = 0; c < n; c++) if (w.into[c]! >= 0 && sea[w.into[c]!] === k) m.dried[c] = deep;
    });
  }

  // Megafloods: a lake dammed by its ice broke out down a river its edge crossed: its land scoured to bare rock, cut in dry channels.
  if (history.iceAges === 'strong')
    for (let c = 0; c < n; c++) {
      const d = w.down[c]!;
      if (d < 0 || f.iceLay[c] === f.iceLay[d] || !land(c) || !land(d) || w.flow[c]! < FLOODS.flow || markHash(c, 8) >= FLOODS.rare) continue;
      m.floods++;
      for (let k = 0, at = d; k < FLOODS.reach && at >= 0 && land(at) && !wet(at); k++, at = w.down[at]!) {
        m.scab[at] = Math.max(m.scab[at]!, 1 - 0.12 * k);
        around(at, (b) => land(b) && !wet(b) && (m.scab[b] = Math.max(m.scab[b]!, 0.35 * (1 - 0.12 * k))));
      }
    }

  // Each cell's mark, the rarer over the commoner.
  for (let c = 0; c < n; c++) m.kind[c] = m.scab[c]! >= 0.5 ? 8 : m.dried[c]! > 0 ? 7 : m.canyon[c] ? 6 : m.domes[c]! > 0 ? 5 : m.bench[c]! > 0 ? (m.benchBase[c] === 0 && f.iceLay[c] ? 2 : 3) : m.loess[c]! > 0 ? 4 : m.step[c]! > 0 ? 1 : 0;
  m.cells = MARKS.map((_, k) => m.kind.reduce((s, v) => s + (v === k ? 1 : 0), 0));
  return m;
}

// ------------------------------------------------------------------------------------------ as the finer levels draw them (tileGlsl.ts: the same)

/** A slope cut in level steps `step` m high: so high over its foot (m), its treads flat, its risers the last quarter of each. */
export const stepped = (over: number, step: number) => {
  const x = over / step;
  return step * (Math.floor(x) + smooth(0.75, 1, x - Math.floor(x)));
};
/** Inselbergs' lattice: a dome in `share` of its cells some `spacing` m apart, `least` to `least + more` m across (its radius), `low` to `low + high` m high; shown by cells under `shown` m. */
export const DOMES = { spacing: 12_000, share: 0.35, least: 600, more: 1400, low: 50, high: 350, shown: 1500 };
/**
 * How high its inselbergs stand at a place of a face (s, t, 0 to 1), m, as a cell `box` m wide sees them: `G` the lattice's cells a face's side,
 * (js, jt) the metres a step of the face's ways is there, each way. A dome narrower than its cells spread over them, its volume kept.
 */
export function domesAt(face: number, s: number, t: number, G: number, js: number, jt: number, box: number): number {
  if (box >= DOMES.shown) return 0;
  const [ci, cj] = [Math.floor(s * G), Math.floor(t * G)];
  let rise = 0;
  for (let dj = -1; dj <= 1; dj++)
    for (let di = -1; di <= 1; di++) {
      const [i, j] = [ci + di, cj + dj];
      if (i < 0 || j < 0 || i >= G || j >= G) continue;
      const id = (face * G + j) * G + i;
      if (markHash(id, 20) > DOMES.share) continue;
      const r = DOMES.least + DOMES.more * markHash(id, 23);
      const wide = Math.max(r, 1.2 * box);
      const off = Math.hypot(((i + markHash(id, 21)) / G - s) * js, ((j + markHash(id, 22)) / G - t) * jt);
      if (off >= wide) continue;
      const q = off / wide;
      rise += (DOMES.low + DOMES.high * markHash(id, 24)) * Math.sqrt(1 - q * q) * (r / wide) ** 2;
    }
  return rise;
}
/** Loess's gullies: steep narrow cuts some `size` m apart, shown by cells under `shown` m; so much of its thickness gone in them. */
export const GULLIES = { size: 4000, shown: 1600, cut: 0.5, salt: 2081 };
/** A megaflood's dry channels: some `size` m apart, shown by cells under `shown` m. */
export const SCABS = { size: 6000, shown: 2400, salt: 2083 };
/** How much of a line of a net some way across a place is, from a noise there (0 to 1): narrow where `from` is near `to`. */
export const netAt = (noise: number, from: number, to: number) => smooth(from, to, 1 - Math.abs(2 * noise - 1));
