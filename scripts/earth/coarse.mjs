// The coarse copies the climate map's Earth check reads (rust/world/tests/given/earth), made from what scripts/earth/fetch.mjs brought:
//   node scripts/earth/coarse.mjs --to=F:\devWeb\stargate-earth-data
// Each a grid by latitude and longitude, its first row the northmost, its first column at 180° west, little-endian:
//   heights.i16  720 x 360: each half degree's mean height over the sea, m, of its land where it has any, else of its sea (ETOPO1, ice surface);
//   land.u8      720 x 360: how much of it is land, 0 to 200;
//   koppen.u8    720 x 360: its Köppen-Geiger class, 1991-2020, Beck's numbers (0 water, 1 Af ... 30 EF): the class of most of its finer pixels;
//   seasons.i16  360 x 180, ten a pixel: the warmth of December to February, March to May, June to August, September to November and of its warmest
//                and coldest months (tenths of °C), the rain of the same four seasons (mm a month); -32768 where there is none.
// And Mars's (rust/world/tests/given/mars), the same way:
//   heights.i16  360 x 180: each degree's mean height over its areoid, m (MOLA MEGDR, 4 pixels a degree).
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

import { folderOf } from './fetch.mjs';
import { geotiff, hdf5, netcdfVariable, unzip, zipNames } from './read.mjs';

const OUT = resolve(import.meta.dirname, '../../rust/world/tests/given/earth');
const MARS = resolve(import.meta.dirname, '../../rust/world/tests/given/mars');
const [WIDE, HIGH] = [720, 360];

/** Mars's heights every degree, from MOLA's quarter degree: its rows from the north, its columns east from 0°, big-endian; ours from 180° west. */
function marsHeights(folder) {
  const bytes = readFileSync(join(folder, 'mola_megt90n000cb.img'));
  const [cols, by] = [1440, 4];
  if (bytes.length !== cols * 720 * 2) throw new Error(`mola_megt90n000cb.img: ${bytes.length} bytes, not 1440 x 720 of two`);
  const out = new Int16Array(360 * 180);
  for (let j = 0; j < 180; j++) {
    for (let i = 0; i < 360; i++) {
      const from = ((i + 180) % 360) * by;
      let sum = 0;
      for (let y = 0; y < by; y++) for (let x = 0; x < by; x++) sum += bytes.readInt16BE(((j * by + y) * cols + from + x) * 2);
      out[j * 360 + i] = Math.round(sum / (by * by));
    }
  }
  return out;
}

/** Heights and land, every half degree, from the quarter degree's nodes: each node in the pixel it falls in. */
function heights(folder) {
  const { shape, values } = netcdfVariable(join(folder, 'etopo1_quarter.nc'), 'altitude');
  const [rows, cols] = shape;
  const [land, landSum, seaSum, all] = [new Float64Array(WIDE * HIGH), new Float64Array(WIDE * HIGH), new Float64Array(WIDE * HIGH), new Float64Array(WIDE * HIGH)];
  for (let r = 0; r < rows; r++) {
    // (Its rows from the south pole up, its columns from 180° west, a quarter degree apart, the last on the first's meridian.)
    const lat = -90 + (180 * r) / (rows - 1);
    const j = Math.min(HIGH - 1, Math.floor((90 - lat) * 2));
    for (let k = 0; k < cols - 1; k++) {
      const i = Math.min(WIDE - 1, Math.floor(((360 * k) / (cols - 1)) * 2));
      const h = values[r * cols + k];
      const p = j * WIDE + i;
      all[p]++;
      if (h > 0) {
        land[p]++;
        landSum[p] += h;
      } else seaSum[p] += h;
    }
  }
  const height = new Int16Array(WIDE * HIGH);
  const share = new Uint8Array(WIDE * HIGH);
  for (let p = 0; p < WIDE * HIGH; p++) {
    height[p] = Math.round(land[p] > 0 ? landSum[p] / land[p] : seaSum[p] / Math.max(1, all[p] - land[p]));
    share[p] = Math.round((200 * land[p]) / Math.max(1, all[p]));
  }
  return { height, share };
}

/** The classes of 1991-2020, every half degree: the most common of the finer map's pixels in each. */
function koppen(folder, scratch) {
  const zip = join(folder, 'koppen_geiger_tif.zip');
  const names = zipNames(zip).filter((n) => /1991_2020[\\/]koppen_geiger_0p1\.tif$/.test(n));
  if (names.length !== 1) throw new Error(`koppen_geiger_tif.zip: no single 1991-2020 0.1° map (${names.join(', ')})`);
  unzip(zip, names[0], scratch);
  const map = geotiff(join(scratch, names[0]));
  const out = new Uint8Array(WIDE * HIGH);
  const by = map.wide / WIDE;
  for (let j = 0; j < HIGH; j++) {
    for (let i = 0; i < WIDE; i++) {
      const votes = new Float64Array(31);
      for (let y = 0; y < by; y++) for (let x = 0; x < by; x++) votes[Math.min(30, map.values[(j * by + y) * map.wide + i * by + x])]++;
      let most = 1;
      for (let k = 1; k < 31; k++) if (votes[k] > votes[most]) most = k;
      const landVotes = votes.reduce((a, v, k) => a + (k > 0 ? v : 0), 0);
      out[j * WIDE + i] = landVotes >= votes[0] ? most : 0;
    }
  }
  return out;
}

/** Each degree's seasons, 1991-2020 (the maps' own climate: their ensemble's mean): ten numbers a pixel, as the head says. */
function seasons(folder, scratch) {
  const name = '1991_2020/ensemble_mean_1p0.nc';
  unzip(join(folder, 'climate_data_1p0.zip'), name, scratch);
  const file = hdf5(join(scratch, name));
  const [t, p, lat] = [file.read('air_temperature'), file.read('precipitation'), file.read('lat').values];
  const [, rows, cols] = t.shape;
  if (rows !== 180 || cols !== 360 || lat[0] < 0) throw new Error(`${name}: not 180 rows from the north (${t.shape}, ${lat[0]})`);
  const out = new Int16Array(rows * cols * 10).fill(-32768);
  const of = (v, m, k) => v.values[m * rows * cols + k];
  const seasonMonths = [[11, 0, 1], [2, 3, 4], [5, 6, 7], [8, 9, 10]];
  for (let k = 0; k < rows * cols; k++) {
    const months = Array.from({ length: 12 }, (_, m) => [of(t, m, k), of(p, m, k)]);
    if (months.some(([a, b]) => !Number.isFinite(a) || !Number.isFinite(b) || Math.abs(a) > 1e3 || b < 0 || b > 1e4)) continue;
    const mean = (ms, i) => ms.reduce((a, m) => a + months[m][i], 0) / ms.length;
    const temps = months.map((m) => m[0]);
    const row = [...seasonMonths.map((ms) => 10 * mean(ms, 0)), 10 * Math.max(...temps), 10 * Math.min(...temps), ...seasonMonths.map((ms) => mean(ms, 1))];
    row.forEach((v, i) => (out[k * 10 + i] = Math.max(-32767, Math.min(32767, Math.round(v)))));
  }
  return out;
}

const folder = folderOf(process.argv.slice(2));
const scratch = mkdtempSync(join(tmpdir(), 'earth-'));
try {
  mkdirSync(OUT, { recursive: true });
  const h = heights(folder);
  writeFileSync(join(OUT, 'heights.i16'), Buffer.from(h.height.buffer));
  writeFileSync(join(OUT, 'land.u8'), h.share);
  writeFileSync(join(OUT, 'koppen.u8'), koppen(folder, scratch));
  writeFileSync(join(OUT, 'seasons.i16'), Buffer.from(seasons(folder, scratch).buffer));
  mkdirSync(MARS, { recursive: true });
  writeFileSync(join(MARS, 'heights.i16'), Buffer.from(marsHeights(folder).buffer));
  console.log(`written to ${OUT} and ${MARS}`);
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
