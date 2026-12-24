// Six mountain areas of the real Earth, 600 km across, measured as a window of a world's ground is (docs/terrain/2.16's second table): the yardstick at a
// range's own size, for steps A5 and A6 of rust-plan/18.
//   node scripts/mountains/ranges.mjs --to=<a folder of yours>                                    (under a minute; the Earth alone)
//   node scripts/mountains/ranges.mjs --to=<...> --program=<target>/live/examples/heights.exe     (and our worlds' windows, the same grid)
// ETOPO1 at one arc minute (NOAA NGDC, free to use and give on), by NOAA's ERDDAP: some 0.3 MB an area. One is fetched, measured and deleted before the
// next (the owner, 2026-12-23: "yes but one at a time and delete them when you don't need them"); only its figures and its picture stay.
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { netcdfVariable } from '../earth/read.mjs';
import { windowOf } from './grids.mjs';
import { lit } from './measure.mjs';
import { ground, median, oneWay } from './measures.mjs';

/** Of each kind of range one, where it is whole: its middle, latitude and longitude. */
export const AREAS = [
  ['the Alps, a collision', 46.3, 10],
  ['the Himalaya, a collision', 28.5, 85],
  ['the Zagros, folds', 30.5, 51.5],
  ['the Andes of Peru, a cordillera', -13, -72.5],
  ['the Basin and Range, stretched land', 39.5, -116.5],
  ['the Appalachians, old folds', 38, -80],
];
/** Our worlds' windows: 2.16's, then where the map of four more has most mountains. */
const OURS = [[3000, '22.9,40.9'], [114, 'most'], [1, 'most'], [7, 'most'], [10, 'most'], [12, 'most']];
/** Half a window, km; the step between its points, m; a degree of latitude, km. */
const HALF = 300;
const STEP = 2000;
const DEGREE = 111.195;
/** The threads the program may have (docs/WORKFLOW.md, 1). */
const THREADS = 4;

const wide = (lat) => HALF / (DEGREE * Math.cos((lat * Math.PI) / 180));
const address = (lat, lon) => {
  const [up, along] = [HALF / DEGREE + 0.1, wide(Math.abs(lat) + HALF / DEGREE) + 0.1];
  const from = (a, b) => `%5B(${a.toFixed(3)}):1:(${b.toFixed(3)})%5D`;
  return `https://coastwatch.pfeg.noaa.gov/erddap/griddap/etopo180.nc?altitude${from(lat - up, lat + up)}${from(lon - along, lon + along)}`;
};

/** A grid by latitude (from the south up) and longitude as a square of n by n points `step` m apart about its middle, its first row the northern one. */
export function squareOf({ lats, lons, h }, lat, lon, half, step) {
  const n = Math.round((2000 * half) / step);
  const [south, west] = [lats[0], lons[0]];
  const [up, along] = [(lats[lats.length - 1] - south) / (lats.length - 1), (lons[lons.length - 1] - west) / (lons.length - 1)];
  const out = new Float32Array(n * n);
  for (let y = 0; y < n; y++) {
    const la = lat + (half - ((y + 0.5) * step) / 1000) / DEGREE;
    for (let x = 0; x < n; x++) {
      const lo = lon + (((x + 0.5) * step) / 1000 - half) / (DEGREE * Math.cos((la * Math.PI) / 180));
      const [j, i] = [(la - south) / up, (lo - west) / along];
      const [j0, i0] = [Math.min(lats.length - 2, Math.max(0, Math.floor(j))), Math.min(lons.length - 2, Math.max(0, Math.floor(i)))];
      const at = (b, a) => h[(j0 + b) * lons.length + i0 + a];
      const [t, s] = [j - j0, i - i0];
      out[y * n + x] = (1 - t) * ((1 - s) * at(0, 0) + s * at(0, 1)) + t * ((1 - s) * at(1, 0) + s * at(1, 1));
    }
  }
  return out;
}

/** What is said of a window: 2.16's figures, then how much its slopes face along one line by windows of 100 km, and over the whole of it. */
export function figures(h, n, step) {
  const land = (c) => h[c] > 0;
  const over = (km) => median(oneWay(h, n, n, Math.min(n - 4, Math.round((km * 1000) / step)), land));
  return { ...ground(h, n, step), hundred: over(100), all: over(1e6) };
}

async function area(to, name, lat, lon) {
  const file = join(to, 'area.nc');
  try {
    const answer = await fetch(address(lat, lon), { signal: AbortSignal.timeout(60_000) });
    if (!answer.ok) throw new Error(`${name}: ${answer.status} ${answer.statusText}`);
    writeFileSync(file, Buffer.from(await answer.arrayBuffer()));
    const [lats, lons, h] = ['latitude', 'longitude', 'altitude'].map((v) => netcdfVariable(file, v).values);
    return squareOf({ lats, lons, h }, lat, lon, HALF, STEP);
  } finally {
    rmSync(file, { force: true });
  }
}

if (process.argv[1]?.endsWith('ranges.mjs')) {
  const given = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split(/=(.*)/s).slice(0, 2)));
  if (!given.to) throw new Error('--to=<a folder outside the repository>');
  mkdirSync(given.to, { recursive: true });
  const rows = [['', 'Mean, m', 'Highest, m', 'In hollows with no way out', 'so deep, m', 'One way, 25 km', '100 km', '600 km', 'Peaks 100 m over their saddle, a 1,000 km²'], Array(9).fill('---')];
  const say = (name, h) => {
    const n = Math.round(Math.sqrt(h.length));
    const f = figures(h, n, STEP);
    // (None of a window that holds no square so wide all of land.)
    const part = (v) => (Number.isFinite(v) ? v.toFixed(2) : 'none');
    rows.push([name, f.mean.toFixed(0), f.highest.toFixed(0), `${(100 * f.hollows).toFixed(1)} %`, f.deep.toFixed(0), part(f.oneWay), part(f.hundred), part(f.all), f.peaks.toFixed(1)]);
    writeFileSync(join(given.to, `${name.split(',')[0]}.png`), lit(h, n, n, STEP, 3));
  };
  for (const [name, lat, lon] of 'no-earth' in given ? [] : AREAS) say(name, await area(given.to, name, lat, lon));
  for (const [seed, at] of given.program ? OURS : []) {
    execFileSync(given.program, ['ground', given.to, THREADS, seed, at, HALF, STEP, 'ours'].map(String));
    say(`world ${seed}`, windowOf(given.to, 'ours').h);
  }
  const table = rows.map((r) => `| ${r.join(' | ')} |`).join('\n');
  writeFileSync(join(given.to, 'ranges.md'), `${table}\n`);
  console.log(table);
}
