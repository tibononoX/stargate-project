// The real Earth and Mars for the climate map's check (docs/terrain/4.10-the-earth-check.md), fetched into a folder outside the repository:
//   node scripts/earth/fetch.mjs --to=F:\devWeb\stargate-earth-data
// then scripts/earth/coarse.mjs makes from it the coarse copies the check reads (rust/world/tests/given/earth). Nothing here goes into git.
//   - Köppen-Geiger maps, 1901-2099 (Beck et al. 2023, Scientific Data 10:724, CC BY 4.0), figshare 21789074: koppen_geiger_tif.zip, 131 MB;
//   - the monthly warmth and rain they were made from, the same record, at a degree: climate_data_1p0.zip, 29 MB;
//   - the Earth's heights and its sea's depths, ETOPO1 ice surface (NOAA NGDC, free to use and give on), every quarter degree from NOAA's ERDDAP: 2 MB;
//   - Mars's heights over its areoid, MOLA MEGDR at 4 pixels a degree (NASA PDS Geosciences Node, MGS-M-MOLA-5-MEGDR-L3-V1.0, public domain): 2 MB,
//     and its label.
// Each file is checked by its size and SHA-256, as fetched on 2026-12-22 (ERDDAP's answer by its size alone: the server makes it on asking).
import { createHash } from 'node:crypto';
import { createWriteStream, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync } from 'node:fs';
import { resolve } from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';

export const FILES = [
  {
    name: 'koppen_geiger_tif.zip',
    url: 'https://ndownloader.figshare.com/files/61012822',
    bytes: 130618411,
    sha256: 'bb84453d4541f1a0bc5a804ead83f483c19ce70f16a5197f6d3a7b6a63e65562',
  },
  {
    name: 'climate_data_1p0.zip',
    url: 'https://ndownloader.figshare.com/files/61012813',
    bytes: 28784828,
    sha256: '2de5e1abeb80610562c5a16bb0190e7c7133310d5e06a0b44bcd1c3061c897a8',
  },
  {
    name: 'etopo1_quarter.nc',
    url: 'https://coastwatch.pfeg.noaa.gov/erddap/griddap/etopo180.nc?altitude%5B(-90.0):15:(90.0)%5D%5B(-180.0):15:(180.0)%5D',
    bytes: null,
  },
  {
    name: 'mola_megt90n000cb.img',
    url: 'https://pds-geosciences.wustl.edu/mgs/mgs-m-mola-5-megdr-l3-v1/mgsl_300x/meg004/megt90n000cb.img',
    bytes: 2073600,
    sha256: '25f16fb7aaf857898dcf98bc4f841341a24f8b9f7e98453ca083bc45d897ca2c',
  },
  {
    name: 'mola_megt90n000cb.lbl',
    url: 'https://pds-geosciences.wustl.edu/mgs/mgs-m-mola-5-megdr-l3-v1/mgsl_300x/meg004/megt90n000cb.lbl',
    bytes: 4796,
    sha256: '5a3fe60256afa1c35fea5d551fe0ab0a9198fb2bcd2c2e161d078aa69627ebac',
  },
];

/** Whether a file is the one its list names: its size, and its SHA-256 where the list has one. */
function isIt(file, path) {
  if (file.bytes !== null && statSync(path).size !== file.bytes) return false;
  return !file.sha256 || createHash('sha256').update(readFileSync(path)).digest('hex') === file.sha256;
}

export function folderOf(argv) {
  const to = argv.find((a) => a.startsWith('--to='))?.slice(5);
  if (!to) throw new Error('say where: --to=<a folder outside the repository>');
  return resolve(to);
}

async function fetchOne(file, folder) {
  const path = resolve(folder, file.name);
  if (existsSync(path) && isIt(file, path)) {
    console.log(`${file.name}: already there`);
    return;
  }
  console.log(`${file.name}: fetching ${file.bytes ? `${(file.bytes / 1e6).toFixed(0)} MB` : ''}...`);
  const answer = await fetch(file.url, { redirect: 'follow' });
  if (!answer.ok || !answer.body) throw new Error(`${file.name}: ${answer.status} ${answer.statusText}`);
  const part = `${path}.part`;
  await pipeline(Readable.fromWeb(answer.body), createWriteStream(part));
  const size = statSync(part).size;
  if (!isIt(file, part)) {
    rmSync(part);
    throw new Error(`${file.name}: ${size} bytes, not the file of ${file.bytes ?? '?'} bytes and SHA-256 ${file.sha256 ?? '-'} it was`);
  }
  renameSync(part, path);
  console.log(`${file.name}: ${(size / 1e6).toFixed(1)} MB`);
}

if (process.argv[1]?.endsWith('fetch.mjs')) {
  const folder = folderOf(process.argv.slice(2));
  mkdirSync(folder, { recursive: true });
  for (const file of FILES) await fetchOne(file, folder);
}
