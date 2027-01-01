// Real ranges up close beside ours: how steep, how deep their valleys, how strong their light and shade, on 84 km of ground at 200 m a point
// (docs/terrain/2.16, "Up close"): the target for raising the game's mountains.
//   node scripts/mountains/near.mjs --to=<a folder of yours>                                     (the Earth alone, under a minute)
//   node scripts/mountains/near.mjs --to=<...> --program=<target>/live/examples/heights.exe      (and our worlds' highest ranges; in a turn)
//   --no-earth: ours alone.
// The Copernicus DEM at 90 m (GLO-90, © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018, provided under COPERNICUS by the European Union and
// ESA; free to use, named so), from its public store: some 5 MB a square degree, eleven of them. One is fetched, read and deleted before the next (the owner,
// 2027-01-01: "Yes, download them"); only figures and pictures stay. It tells the tops of trees, not the ground under them: a few metres, on any slope.
import { execFileSync } from 'node:child_process';
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

import { geotiff } from '../earth/read.mjs';
import { windowOf } from './grids.mjs';
import { lit } from './measure.mjs';
import { ground, median, quantile, RAD } from './measures.mjs';

/** Each where it is high, so placed that its window lies in one or two square degrees: its middle, latitude and longitude. */
export const RANGES = [
  ['The Alps (Bernese)', 46.45, 7.9],
  ['The Himalaya (Annapurna, Manaslu)', 28.5, 84.5],
  ['The Andes (Cordillera Blanca)', -9.5, -77.5],
  ['The Caucasus (Elbrus and east)', 43.4, 42.9],
  ['The Rockies (Colorado)', 39.5, -106.5],
  ['The Zagros', 32.5, 50.5],
  ["New Zealand's Alps", -43.5, 170.6],
  ['The Appalachians (old, worn)', 35.5, -83.5],
];
/** Our worlds' windows: 2.16's own on world 3000, and where the maps have most mountains. */
const OURS = [[3000, '22.9,40.9'], [3000, 'most'], [10, 'most'], [2, 'most'], [12, 'most'], [114, 'most'], [1, 'most'], [7, 'most']];
/** Half a window, km; the step between its points, m; a degree of latitude, km; the threads the program may have. */
const [HALF, STEP, DEGREE, THREADS] = [42, 200, 111.195, 4];

const two = (v, n) => String(Math.abs(v)).padStart(n, '0');
const nameOf = (la, lo) => `Copernicus_DSM_COG_30_${la < 0 ? 'S' : 'N'}${two(la, 2)}_00_${lo < 0 ? 'W' : 'E'}${two(lo, 3)}_00_DEM`;
/** The square degrees a window lies in, by their south-west corners. */
export function squaresOf(lat, lon) {
  const up = HALF / DEGREE;
  const along = HALF / (DEGREE * Math.cos((Math.abs(lat) + up) * RAD));
  const all = [];
  for (let la = Math.floor(lat - up); la <= Math.floor(lat + up); la++) for (let lo = Math.floor(lon - along); lo <= Math.floor(lon + along); lo++) all.push([la, lo]);
  return all;
}

async function squareDegree(to, la, lo) {
  const [name, file] = [nameOf(la, lo), join(to, 'degree.tif')];
  try {
    const answer = await fetch(`https://copernicus-dem-90m.s3.amazonaws.com/${name}/${name}.tif`, { signal: AbortSignal.timeout(60_000) });
    if (!answer.ok) throw new Error(`${name}: ${answer.status} ${answer.statusText}`);
    writeFileSync(file, Buffer.from(await answer.arrayBuffer()));
    return geotiff(file);
  } finally {
    rmSync(file, { force: true });
  }
}

/** A window of the Earth, each point the mean of nine places in its 200 m, as ours are seen by a pixel so wide. */
async function area(to, lat, lon) {
  const held = new Map();
  for (const [la, lo] of squaresOf(lat, lon)) held.set(`${la},${lo}`, await squareDegree(to, la, lo));
  const at = (la, lo) => {
    const t = held.get(`${Math.floor(la)},${Math.floor(lo)}`);
    const [x, y] = [Math.max(0, (lo - t.west) / t.step - 0.5), Math.max(0, (t.north - la) / t.stepDown - 0.5)];
    const [i, j] = [Math.min(t.wide - 2, Math.floor(x)), Math.min(t.high - 2, Math.floor(y))];
    const [s, r] = [Math.min(1, x - i), Math.min(1, y - j)];
    const v = (b, a) => t.values[(j + b) * t.wide + i + a];
    return (1 - r) * ((1 - s) * v(0, 0) + s * v(0, 1)) + r * ((1 - s) * v(1, 0) + s * v(1, 1));
  };
  const n = (2000 * HALF) / STEP;
  const h = new Float32Array(n * n);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    let sum = 0;
    for (let b = 0; b < 3; b++) for (let a = 0; a < 3; a++) {
      const la = lat + (HALF - ((y + (b + 0.5) / 3) * STEP) / 1000) / DEGREE;
      sum += at(la, lon + (((x + (a + 0.5) / 3) * STEP) / 1000 - HALF) / (DEGREE * Math.cos(la * RAD)));
    }
    h[y * n + x] = sum / 9;
  }
  return h;
}

/** The sun the light is told by: so high, from the north-west; the squares it and the relief are told by, km. */
const [SUN, WITHIN, SHADE] = [30 * RAD, 10, 5];
/** What is said of a window n by n: how steep its land is, degrees; the relief in squares of 10 km, and where their mean height lies between their lowest and
 *  their highest; how much the light on the slopes varies in squares of 5 km (shade thrown by one on another left out). */
export function near(h, n, step) {
  const [slopes, light] = [[], new Float32Array(n * n).fill(NaN)];
  for (let j = 1; j < n - 1; j++) for (let i = 1; i < n - 1; i++) {
    const c = j * n + i;
    if (!(h[c] > 0)) continue;
    const [gx, gy] = [(h[c + 1] - h[c - 1]) / (2 * step), (h[c + n] - h[c - n]) / (2 * step)];
    slopes.push(Math.atan(Math.hypot(gx, gy)) / RAD);
    light[c] = Math.max(0, (Math.sin(SUN) + Math.cos(SUN) * Math.SQRT1_2 * (gx + gy)) / Math.hypot(gx, gy, 1));
  }
  slopes.sort((a, b) => a - b);
  const squares = (of, km, tell) => {
    const wide = Math.round((km * 1000) / step);
    const all = [];
    for (let y = 1; y + wide < n; y += wide) for (let x = 1; x + wide < n; x += wide) {
      const mine = [];
      for (let j = y; j < y + wide; j++) for (let i = x; i < x + wide; i++) if (h[j * n + i] > 0) mine.push(of[j * n + i]);
      if (mine.length > 0.9 * wide * wide) all.push(tell(mine, mine.reduce((t, v) => t + v, 0) / mine.length));
    }
    return all;
  };
  const ends = (v) => v.reduce(([lo, hi], x) => [Math.min(lo, x), Math.max(hi, x)], [Infinity, -Infinity]);
  const relief = squares(h, WITHIN, (v) => { const [lo, hi] = ends(v); return hi - lo; }).sort((a, b) => a - b);
  return {
    mean: slopes.reduce((t, v) => t + v, 0) / slopes.length,
    steepest: quantile(slopes, 0.9),
    over30: slopes.filter((v) => v > 30).length / slopes.length,
    relief: median(relief), most: relief.at(-1),
    between: median(squares(h, WITHIN, (v, mean) => { const [lo, hi] = ends(v); return (mean - lo) / (hi - lo); })),
    light: median(squares(light, SHADE, (v, mean) => Math.sqrt(v.reduce((t, x) => t + (x - mean) ** 2, 0) / v.length) / mean)),
  };
}

if (process.argv[1]?.endsWith('near.mjs')) {
  const given = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split(/=(.*)/s).slice(0, 2)));
  if (!given.to) throw new Error('--to=<a folder outside the repository>');
  mkdirSync(given.to, { recursive: true });
  const rows = [['', 'Mean slope', 'One tenth is over', 'Over 30°', 'Relief in 10 km, m: the middle', 'the most', 'Mean height between lowest and highest', 'Light varies by', 'Highest, m', 'In hollows', 'Peaks a 1,000 km²'], Array(11).fill('---')];
  const say = (name, h) => {
    const n = Math.round(Math.sqrt(h.length));
    const [f, g] = [near(h, n, STEP), ground(h, n, STEP)];
    const share = (v) => `${(100 * v).toFixed(0)} %`;
    rows.push([name, `${f.mean.toFixed(1)}°`, `${f.steepest.toFixed(0)}°`, share(f.over30), f.relief.toFixed(0), f.most.toFixed(0), f.between.toFixed(2), share(f.light), g.highest.toFixed(0), `${(100 * g.hollows).toFixed(1)} %`, g.peaks.toFixed(0)]);
    writeFileSync(join(given.to, `${name.replace(/[^\w]+/g, '-')}.png`), lit(h, n, n, STEP, 1));
    console.log(`| ${rows.at(-1).join(' | ')} |`);
  };
  for (const [name, lat, lon] of 'no-earth' in given ? [] : RANGES) say(name, await area(given.to, lat, lon));
  for (const [seed, at] of given.program ? OURS : []) {
    execFileSync(given.program, ['ground', given.to, THREADS, seed, at, HALF, STEP, 'near'].map(String));
    say(`World ${seed}${at === 'most' ? '' : `, ${at}`}`, windowOf(given.to, 'near').h);
  }
  writeFileSync(join(given.to, `near${'no-earth' in given ? '-ours' : ''}.md`), `${rows.map((r) => `| ${r.join(' | ')} |`).join('\n')}\n`);
}
