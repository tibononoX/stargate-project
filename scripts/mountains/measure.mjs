// Where the mountains of the game's worlds stand, beside the Earth's: docs/terrain/2.16's two tables, from today's code (rust-plan/18, step A1).
//   cargo build --profile live -p world --example heights          (in rust/, in a turn: docs/WORKFLOW.md)
//   node scripts/mountains/measure.mjs --program=<target>/live/examples/heights.exe --out=<a folder of yours>
// Every world with plates of 2.16's on its map's own grid (cells of 111 km), world 3000's finer (28 km), then windows of ground on two worlds: under
// five minutes in all. In the folder: `measured.md` (the tables), `measured.json` (the figures, to be set beside another run's), and each planet and
// window lit from the north-west. Less of it: --worlds=3000,114, --no-ground. The Earth's heights: --earth=<folder> (scripts/earth/fetch.mjs).
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { deflateSync, crc32 } from 'node:zlib';

import { earth, facts, mapOf, tilesOf, unrolled, windowOf } from './grids.mjs';
import { ground, median, planet } from './measures.mjs';

/** 2.16's worlds with plates; and where its windows of ground are: world 3000's by the owner's picture, 114's where its map has most mountains. */
export const WORLDS = [3000, 114, 66, 53, 1, 2, 3, 4, 7, 8, 9, 10, 11, 12, 14, 15, 16];
const SPOTS = [[3000, [22.9, 40.9]], [114, null]];
/** The windows: how far each side of the middle, km; the step between two points, m. */
const WINDOWS = [[42, 200], [300, 1500]];
/** The threads the program may have (docs/WORKFLOW.md, 1). */
const THREADS = 4;

const share = (v) => (Number.isFinite(v) ? `${(100 * v).toFixed(1)} %` : '-');
const whole = (v) => (Number.isFinite(v) ? Math.round(v).toLocaleString('en-US') : '-');
const part = (v) => (Number.isFinite(v) ? v.toFixed(2) : '-');
/** The first table's rows: what each is called, how it is told. */
export const ROWS = [
  ['Land, of the globe', (p) => p.land, share],
  ['Its mean height, m', (p) => p.mean, whole],
  ['Land over 500 m', (p) => p.over[0], share],
  ['Land over 1,500 m', (p) => p.high, share],
  ['Land over 3,000 m', (p) => p.over[3], share],
  ['Land under 300 m', (p) => p.low, share],
  ['Low plains', (p) => p.plain, share],
  ['Rugged land', (p) => p.rugged, share],
  ['Belts of it', (p) => p.belts.count, whole],
  ['Half of it is in belts so long, km', (p) => p.belts.length, whole],
  ['and so wide, km', (p) => p.belts.width, whole],
  ['Of it, in belts 3 times as long as wide', (p) => p.belts.long, share],
  ['Of it, over 1,000 km from the sea', (p) => p.inland, share],
  ['High land that is flat on top', (p) => p.plateau, share],
  ['Slopes one way, windows of 550 km', (p) => p.oneWay, part],
  ['Those windows', (p) => p.windows, whole],
  ['Peaks 500 m over their saddle, a million km²', (p) => p.peaks, part],
];
/** What the middle one of the worlds has, the least and the most. */
export function among(values, tell) {
  const all = values.filter(Number.isFinite).sort((a, b) => a - b);
  return all.length ? `${tell(median(all))} (${tell(all[0])} to ${tell(all.at(-1))})` : '-';
}
const table = (head, rows) => [head, head.map(() => '---'), ...rows].map((r) => `| ${r.join(' | ')} |`).join('\n');

const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data]);
  const [size, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
  size.writeUInt32BE(data.length);
  sum.writeUInt32BE(crc32(body));
  return Buffer.concat([size, body, sum]);
};
/** Heights lit from the north-west as a grey PNG, their relief `times` as steep; the sea one flat grey. */
export function lit(h, W, H, step, times) {
  const rows = Buffer.alloc((W + 1) * H);
  const light = [-0.6, -0.6, 0.53];
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const at = (a, b) => h[Math.min(H - 1, Math.max(0, b)) * W + Math.min(W - 1, Math.max(0, a))];
    const [gx, gy] = [((at(x + 1, y) - at(x - 1, y)) / (2 * step)) * times, ((at(x, y + 1) - at(x, y - 1)) / (2 * step)) * times];
    const shade = Math.max(0, (light[2] - gx * light[0] - gy * light[1]) / Math.hypot(gx, gy, 1));
    rows[y * (W + 1) + 1 + x] = at(x, y) > 0 ? Math.min(255, Math.round(255 * (0.15 + 0.94 * shade))) : 96;
  }
  const head = Buffer.alloc(13);
  head.writeUInt32BE(W, 0);
  head.writeUInt32BE(H, 4);
  head[8] = 8;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(rows)), chunk('IEND', Buffer.alloc(0))]);
}

function measured({ program, out, worlds, home, windows }) {
  const run = (...args) => execFileSync(program, args.map(String), { stdio: ['ignore', 'inherit', 'inherit'] });
  const told = { planets: {}, grounds: {} };
  const one = (name, g, R, times) => {
    told.planets[name] = planet(g, R);
    writeFileSync(join(out, `${name}.png`), lit(g.h, g.W, g.H, g.cellKm(R) * 1000, times));
  };
  if (existsSync(join(home, 'etopo1_quarter.nc'))) {
    one('the Earth, 111 km', earth(home, 4), 6371, 60);
    one('the Earth, 28 km', earth(home), 6371, 30);
  } else console.log(`(the Earth's heights are not in ${home}: node scripts/earth/fetch.mjs)`);
  run('maps', out, THREADS, ...worlds);
  const known = facts(out);
  for (const seed of worlds) one(`world ${seed}`, unrolled(mapOf(out, seed), Number(known.get(seed).radius_km), 111.2, 3), Number(known.get(seed).radius_km), 60);
  if (worlds.includes(3000)) {
    run('tiles', out, THREADS, 3000, 1);
    const R = Number(known.get(3000).radius_km);
    one('world 3000, 28 km', unrolled(tilesOf(out, 3000, 1), R, 27.8, 2), R, 30);
  }
  for (const [seed, spot] of SPOTS.filter(([s]) => windows && worlds.includes(s))) for (const [half, step] of WINDOWS) {
    const name = `${seed}_${2 * half}km`;
    run('ground', out, THREADS, seed, spot ? spot.join(',') : 'most', half, step, name);
    const w = windowOf(out, name);
    told.grounds[name] = { at: w.at, ...ground(w.h, Number(w.n), step) };
    writeFileSync(join(out, `${name}.png`), lit(w.h, Number(w.n), Number(w.n), step, 1));
  }
  return told;
}
/** The two tables, as docs/terrain/2.16 has them; then each world alone. */
export function tables({ planets, grounds }) {
  const ours = Object.keys(planets).filter((n) => /^world \d+$/.test(n));
  const fixed = Object.keys(planets).filter((n) => !ours.includes(n));
  const first = table(['', `ours, the middle one of ${ours.length} (least to most)`, ...fixed],
    ROWS.map(([name, of, tell]) => [name, among(ours.map((n) => of(planets[n])), tell), ...fixed.map((n) => tell(of(planets[n])))]));
  const each = table(['', ...ROWS.map((r) => r[0])], ours.map((n) => [n, ...ROWS.map(([, of, tell]) => tell(of(planets[n])))]));
  const second = table(['Window', 'Where', 'Mean, m', 'Highest, m', 'In hollows with no way out', 'so deep, m', 'Slopes one way, 25 km', 'Peaks 100 m over their saddle, a 1,000 km²'],
    Object.entries(grounds).map(([n, w]) => [n, w.at, whole(w.mean), whole(w.highest), share(w.hollows), whole(w.deep), part(w.oneWay), w.peaks.toFixed(0)]));
  return [first, second, each].join('\n\n');
}

if (import.meta.main) {
  const given = Object.fromEntries(process.argv.slice(2).map((a) => a.replace(/^--/, '').split(/=(.*)/s).slice(0, 2)));
  if (!given.program || !given.out) throw new Error('--program=<heights.exe> --out=<folder>');
  mkdirSync(given.out, { recursive: true });
  const began = Date.now();
  const home = given.earth ?? process.env.STARGATE_EARTH ?? 'F:/devWeb/stargate-earth-data';
  const told = measured({ program: given.program, out: given.out, home, worlds: given.worlds?.split(',').map(Number) ?? WORLDS, windows: !('no-ground' in given) });
  // (Each belt's own shape is for a closer look, not for the file.)
  writeFileSync(join(given.out, 'measured.json'), JSON.stringify(told, null, 1));
  writeFileSync(join(given.out, 'measured.md'), `${tables(told)}\n`);
  console.log(readFileSync(join(given.out, 'measured.md'), 'utf8'));
  console.log(`in ${((Date.now() - began) / 1000).toFixed(0)} s`);
}
