// The real Earth for the climate map's check (docs/terrain/4.10-the-earth-check.md), fetched into a folder outside the repository:
//   node scripts/earth/fetch.mjs --to=F:\devWeb\stargate-earth-data
// then scripts/earth/coarse.mjs makes from it the coarse copies the check reads (rust/world/tests/given/earth). Nothing here goes into git.
//   - Köppen-Geiger maps, 1901-2099 (Beck et al. 2023, Scientific Data 10:724, CC BY 4.0), figshare 21789074: koppen_geiger_tif.zip, 131 MB;
//   - the monthly warmth and rain they were made from, the same record, at a degree: climate_data_1p0.zip, 29 MB;
//   - the Earth's heights and its sea's depths, ETOPO1 ice surface (NOAA NGDC, free to use and give on), every quarter degree from NOAA's ERDDAP: 2 MB.
import { createWriteStream, existsSync, mkdirSync, renameSync, statSync } from 'node:fs';
import { resolve } from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';

export const FILES = [
  { name: 'koppen_geiger_tif.zip', url: 'https://ndownloader.figshare.com/files/61012822', bytes: 130618411 },
  { name: 'climate_data_1p0.zip', url: 'https://ndownloader.figshare.com/files/61012813', bytes: 28784828 },
  {
    name: 'etopo1_quarter.nc',
    url: 'https://coastwatch.pfeg.noaa.gov/erddap/griddap/etopo180.nc?altitude%5B(-90.0):15:(90.0)%5D%5B(-180.0):15:(180.0)%5D',
    bytes: null,
  },
];

export function folderOf(argv) {
  const to = argv.find((a) => a.startsWith('--to='))?.slice(5);
  if (!to) throw new Error('say where: --to=<a folder outside the repository>');
  return resolve(to);
}

async function fetchOne(file, folder) {
  const path = resolve(folder, file.name);
  if (existsSync(path) && (file.bytes === null || statSync(path).size === file.bytes)) {
    console.log(`${file.name}: already there`);
    return;
  }
  console.log(`${file.name}: fetching ${file.bytes ? `${(file.bytes / 1e6).toFixed(0)} MB` : ''}...`);
  const answer = await fetch(file.url, { redirect: 'follow' });
  if (!answer.ok || !answer.body) throw new Error(`${file.name}: ${answer.status} ${answer.statusText}`);
  const part = `${path}.part`;
  await pipeline(Readable.fromWeb(answer.body), createWriteStream(part));
  const size = statSync(part).size;
  if (file.bytes !== null && size !== file.bytes) throw new Error(`${file.name}: ${size} bytes, not ${file.bytes}`);
  renameSync(part, path);
  console.log(`${file.name}: ${(size / 1e6).toFixed(1)} MB`);
}

if (process.argv[1]?.endsWith('fetch.mjs')) {
  const folder = folderOf(process.argv.slice(2));
  mkdirSync(folder, { recursive: true });
  for (const file of FILES) await fetchOne(file, folder);
}
