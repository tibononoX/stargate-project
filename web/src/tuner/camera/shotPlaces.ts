// The kinds of place the land up close is judged on (docs/LAND_UP_CLOSE_PLAN.md part 01, "The shots"; phase 0), found on a world's map: a glaciated
// range, a dry one, a wet one, a wet tropical one, a cold dry one, a volcanic one; a tree line, a forest-tundra, a forest-steppe, a savanna and forest,
// a dry land going drier, a hollow among hills; a coast, a salt marsh's flat coast, an inland water's edge, a river through dry land. Each the map's
// cell that fits it best, its latitude and longitude as Play in 3D's `?at=` takes them (globe.ts mapWayOf); none where the world has no such place. Pure.
import { KOPPEN, type Climate } from './climate.ts';
import { aside, CHANNELS, faceWay, neighboursOf, type GlobeMap, type V3 } from './globeMap.ts';
import type { Volcano } from './volcanoes.ts';
import type { Water } from './water.ts';

export const KINDS = [
  'glaciated range',
  'dry range',
  'wet range',
  'wet tropical range',
  'cold dry range',
  'volcanic range',
  'tree line',
  'forest-tundra',
  'forest-steppe',
  'savanna and forest',
  'dry land going drier',
  'hollow among hills',
  'coast',
  'flat coast',
  'inland water',
  'river through dry land',
] as const;
export type Kind = (typeof KINDS)[number];
export type ShotPlace = { kind: Kind; latitude: number; longitude: number; cell: number };
/** What it reads of the map's making (globeMap.ts `globeSteps`). */
export type MapFacts = { map: GlobeMap; climate: Climate; cut: Float32Array; volcanoes: Volcano[]; water: Water };

const DEG = 180 / Math.PI;
const unit = (v: V3): V3 => {
  const n = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / n, v[1] / n, v[2] / n];
};
/** The map's way whose reading (read aside: globeMap.ts `aside`) is the way w: found by a few steps. */
export function unwarped(w: V3, radiusKm: number): V3 {
  let q = w;
  for (let k = 0; k < 6; k++) {
    const a = aside(q, radiusKm);
    q = unit([q[0] + w[0] - a[0], q[1] + w[1] - a[1], q[2] + w[2] - a[2]]);
  }
  return q;
}
const latLonOf = (q: V3) => ({ latitude: Math.asin(Math.max(-1, Math.min(1, q[1]))) * DEG, longitude: Math.atan2(q[2], q[0]) * DEG });

/** Every kind found on the map, each at its best cell. */
export function shotPlaces({ map, climate, cut, volcanoes, water }: MapFacts): ShotPlace[] {
  const { size, cells } = map;
  const n = 6 * size * size;
  const near = neighboursOf(size);
  const k = (c: number) => KOPPEN[climate.koppen[c]!] ?? '';
  const land = (c: number) => water.ocean[c] === 0 && climate.koppen[c]! < KOPPEN.length;
  const height = (c: number) => cells[c * CHANNELS]!;
  const mountains = (c: number) => cells[c * CHANNELS + 3]!;
  const rain = (c: number) => cells[c * CHANNELS + 2]!;
  const summer = (c: number) => cells[c * CHANNELS + 1]! + climate.swing[c]!;
  const around = (c: number) => [...near.subarray(c * 8, c * 8 + 8)].filter((d) => d >= 0);
  const by = (c: number, test: (d: number) => boolean) => around(c).some(test);
  const seaNear = (c: number) => by(c, (d) => water.ocean[d] === 1);
  const ways = (c: number): V3 => {
    const face = Math.floor(c / (size * size));
    const r = c % (size * size);
    return faceWay(face, ((r % size) + 0.5) / size, (Math.floor(r / size) + 0.5) / size);
  };
  const near_ = (c: number, v: Volcano) => {
    const w = ways(c);
    return Math.acos(Math.min(1, w[0] * v.at[0] + w[1] * v.at[1] + w[2] * v.at[2]));
  };
  const is = (c: number, ...names: string[]) => names.includes(k(c));
  /** Each kind: whether a cell is one, and how well (the most wins). */
  const tests: Record<Kind, (c: number) => number> = {
    'glaciated range': (c) => (mountains(c) > 0.4 && cut[c]! > 0 ? cut[c]! * mountains(c) : -1),
    'dry range': (c) => (mountains(c) > 0.4 && is(c, 'BWh', 'BWk', 'BSh', 'BSk') ? mountains(c) : -1),
    'wet range': (c) => (mountains(c) > 0.4 && is(c, 'Cfb', 'Cfa', 'Db', 'Dc') && rain(c) > 1 ? mountains(c) * rain(c) : -1),
    'wet tropical range': (c) => (mountains(c) > 0.3 && is(c, 'Af', 'Am') ? mountains(c) * rain(c) : -1),
    'cold dry range': (c) => (mountains(c) > 0.4 && (is(c, 'BWk', 'BSk') || (is(c, 'ET') && rain(c) < 0.4)) && summer(c) < 16 ? mountains(c) : -1),
    'volcanic range': (c) => {
      const v = volcanoes.length ? Math.min(...volcanoes.map((v) => near_(c, v) / Math.max(0.003, v.wide))) : Infinity;
      return land(c) && v < 1.5 ? 2 - v : -1;
    },
    // (Its summer at its own height so warm that its higher ground, some of it, is over the tree line: summer 7 to 10 °C some 0.5 to 1.5 km up.)
    'tree line': (c) => (mountains(c) > 0.35 && summer(c) > 11 && summer(c) < 16 && !is(c, 'BWh', 'BWk', 'BSh', 'BSk') ? mountains(c) - Math.abs(summer(c) - 13.5) / 5 : -1),
    'forest-tundra': (c) => (is(c, 'Dc', 'Db') && by(c, (d) => is(d, 'ET')) && mountains(c) < 0.3 ? 1 - mountains(c) : -1),
    'forest-steppe': (c) => (is(c, 'BSk') && by(c, (d) => is(d, 'Db', 'Dc', 'Cfb')) && mountains(c) < 0.3 ? 1 - mountains(c) : -1),
    'savanna and forest': (c) => (is(c, 'Aw') && by(c, (d) => is(d, 'Am', 'Af')) && mountains(c) < 0.3 ? 1 - mountains(c) : -1),
    'dry land going drier': (c) => (is(c, 'BSh') && by(c, (d) => is(d, 'BWh')) && mountains(c) < 0.3 ? 1 - mountains(c) : -1),
    'hollow among hills': (c) => {
      if (!land(c) || mountains(c) < 0.15 || mountains(c) > 0.5 || water.lake[c]! >= 0) return -1;
      const lowest = Math.min(...around(c).map((d) => height(d)));
      return lowest - height(c) > 100 ? (lowest - height(c)) / 1000 : -1;
    },
    coast: (c) => (land(c) && seaNear(c) && is(c, 'Cfb', 'Cfa', 'Cs', 'Db') && mountains(c) < 0.3 ? 1 - mountains(c) : -1),
    'flat coast': (c) => (land(c) && seaNear(c) && mountains(c) < 0.08 && height(c) < 80 && summer(c) > 12 ? 1 - height(c) / 80 : -1),
    'inland water': (c) => (water.lake[c]! >= 0 && water.ocean[c] === 0 && by(c, (d) => land(d) && water.lake[d]! < 0) ? 1 : -1),
    'river through dry land': (c) => (is(c, 'BWh', 'BWk', 'BSh') && water.flow[c]! > 300 ? Math.log10(water.flow[c]!) : -1),
  };
  const out: ShotPlace[] = [];
  for (const kind of KINDS) {
    let [best, most] = [-1, 0];
    for (let c = 0; c < n; c++) {
      const v = tests[kind](c);
      if (v > most || (best < 0 && v >= 0)) [best, most] = [c, v];
    }
    if (best >= 0) out.push({ kind, cell: best, ...latLonOf(unwarped(ways(best), map.radiusKm)) });
  }
  return out;
}
