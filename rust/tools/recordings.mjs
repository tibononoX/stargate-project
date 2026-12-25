// The free recordings (sound/recordings/README.md) cut into takes for the game: node tools/recordings.mjs <folder of what was fetched> [name…]
// Each file made holds one thing's takes one after another, a tenth of a second of nothing between two: the game tells them apart by it (sound/src/takes.rs).
import { execFileSync } from 'node:child_process';
import { mkdirSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const RATE = 44100;
const BETWEEN = 0.12;
const out = process.env.OUT ?? resolve(dirname(fileURLToPath(import.meta.url)), '..', 'sound', 'recordings', 'takes');
const [from, ...only] = process.argv.slice(2);
if (!from) throw new Error('node tools/recordings.mjs <folder of what was fetched> [name…]');

// ── What is cut from what. `part`: from which second to which. How: `gaps`, what silence tells apart; `strikes`, what runs together, from one blow to the next;
// `land`: the last blow of each, a jump's landing; `jump`: what comes before it; `middle`: so many s round its fullest;
// `given`: from when to when, said, s; `dips`: notes that run into one another too, at the quiet between them. `not`: those left out, by their number.
const grass = '556042', gravel = '556002', rock = '558812', sand = '564893', mud = '548384', snow = '613849';
const SPECS = {
  'steps/grass walk': { src: grass, part: [0, 20], how: 'gaps' },
  'steps/grass run': { src: grass, part: [20.7, 30.6], how: 'strikes' },
  'steps/grass land': { src: grass, part: [31, 47.5], how: 'land' },
  'steps/grass jump': { src: grass, part: [31, 47.5], how: 'jump' },
  'steps/grass scuff': { src: grass, part: [48.5, 58.8], how: 'gaps', drag: true },
  'steps/gravel walk': { src: gravel, part: [0, 12.6], how: 'gaps' },
  'steps/gravel run': { src: gravel, part: [13.5, 17.9], how: 'strikes' },
  'steps/gravel land': { src: gravel, part: [18.5, 27], how: 'land' },
  'steps/gravel jump': { src: gravel, part: [18.5, 27], how: 'jump', not: [3] },
  'steps/gravel scuff': { src: gravel, part: [27.7, 37.5], how: 'gaps', drag: true },
  'steps/rock walk': { src: rock, part: [0, 19], how: 'gaps' },
  'steps/rock run': { src: rock, part: [20, 27.4], how: 'strikes', min: 0.26 },
  'steps/rock land': { src: rock, part: [72, 81.1], how: 'land', not: [3, 5] },
  'steps/rock jump': { src: rock, part: [72, 81.1], how: 'jump' },
  'steps/rock scuff': { src: rock, part: [62.7, 71], how: 'gaps', drag: true },
  'steps/wet sand walk': { src: sand, part: [0, 17], how: 'gaps' },
  'steps/wet sand run': { src: sand, part: [27.1, 34.9], how: 'strikes' },
  'steps/wet sand land': { src: sand, part: [35.5, 48], how: 'gaps', odd: 1 },
  'steps/wet sand jump': { src: sand, part: [35.5, 48], how: 'gaps', odd: 0, long: 0.3, drag: true },
  'steps/wet sand scuff': { src: sand, part: [57, 63.3], how: 'gaps', drag: true },
  'steps/mud walk': { src: mud, part: [0, 5.2], how: 'gaps' },
  'steps/mud run': { src: mud, part: [5.5, 10.2], how: 'gaps' },
  'steps/mud land': { src: mud, part: [10.5, 14.6], how: 'gaps' },
  'steps/snow walk': { src: snow, part: [0, 11.2], how: 'gaps' },
  // (Another maker's, a city's rumble under it: what is low is a boot's on grass.)
  'steps/litter walk': { src: '274833', part: [0, 34], how: 'strikes', min: 0.4, under: 220, low: grass, long: 0.5, not: [3, 4, 8, 16, 18, 22, 23, 24, 28] },
  'steps/water walk': { src: '861369', part: [0, 7.6], how: 'strikes', min: 0.3, under: 90, long: 0.5 },
  'steps/tall grass': { src: '559082', part: [0, 14.3], how: 'middle', long: 0.62, under: 300, drag: true },
  // Birds' notes, one singer alone in each (the park service's by their names, Freesound's by their numbers): cut apart, put together anew by `sung.rs`.
  'songs/thrush': { src: 'nri-HermitThrush', part: [1, 7.1], how: 'gaps', least: 7, down: 28, gap: 0.03, under: 1500, cuts: [1.55, 5.42] },
  'songs/sparrow': { src: 'nri-Sparrow', part: [0, 14], how: 'gaps', least: 7, down: 17, gap: 0.015, under: 2000, over: 9000 },
  'songs/warbler': { src: 'nri-YellowRumped', part: [0, 1.88], how: 'gaps', least: 7, down: 18, gap: 0.01, under: 2200 },
  'songs/robin': { src: 'nri-AmericanRobin', part: [0, 3.5], how: 'gaps', least: 7, down: 14, gap: 0.015, under: 1900 },
  'songs/flycatcher': { src: 'nri-Olivesided', part: [2.2, 9.6], how: 'gaps', least: 7, down: 10, gap: 0.015, under: 2200, over: 5500 },
  'songs/killdeer': { src: 'nri-KILLDEER', part: [0, 3.54], how: 'gaps', least: 7, down: 26, gap: 0.02, under: 1500 },
  'songs/osprey': { src: 'nri-Osprey', part: [0, 3.5], how: 'gaps', least: 7, down: 20, gap: 0.02, under: 1500 },
  'songs/gull': { src: '588a7add', part: [0, 4.2], how: 'gaps', least: 7, down: 12, gap: 0.02, under: 700 },
  'songs/raven': { src: 'nri-CommonRaven', part: [0, 5.7], how: 'gaps', least: 7, down: 20, gap: 0.05, under: 700, over: 5000 },
  'songs/crow': { src: ['512781', '512780'], part: [0, 1.32], how: 'gaps', least: 7, down: 24, gap: 0.05, under: 400, long: 0.55 },
  'songs/blackbird': { src: '811988', part: [0, 58.8], how: 'dips', least: 7, down: 30, gap: 0.02, under: 1300 },
  'songs/nightingale': { src: ['365663', '365664', '365668'], part: [0, 5.1], how: 'dips', least: 7, down: 28, gap: 0.015, under: 1200 },
  'songs/tit': { src: '418102', part: [5.4, 37.5], how: 'dips', least: 9, down: 20, gap: 0.015, under: 2500 },
  'songs/tawny owl': { src: '735744', part: [0.3, 9], how: 'gaps', least: 14, down: 28, gap: 0.05, under: 400, over: 4000 },
  'songs/spotted owl': { src: 'nri-SpottedOwl', part: [0.3, 5], how: 'gaps', least: 30, down: 22, gap: 0.1, under: 350, over: 2500 },
  'songs/poorwill': { src: 'nri-CommonPoorwill', part: [0.9, 6.1], how: 'gaps', least: 30, down: 26, gap: 0.12, under: 900, over: 7000 },
  'songs/wolves': { src: 'nri-Wolf', part: [0, 8.2], how: 'given', at: [[0.24, 8.05], [0.24, 4.6], [3.4, 8.05]], under: 200, soft: 0.5 },
  'songs/elk': { src: 'nri-ElkBugling', part: [0, 19], how: 'given', at: [[1.5, 3.85], [7.45, 12.25], [12.4, 16.4]], under: 300, soft: 0.2 },
  'songs/bison': { src: 'nri-BisonYELL', part: [0, 6.3], how: 'given', at: [[0.94, 2.26], [2.65, 4.08], [5.35, 5.97]], under: 50, soft: 0.08 },
  // Frogs, one alone.
  'frogs/pig frog': { src: 'nri-PigFrog', part: [0.5, 1.4], how: 'gaps', least: 20, down: 30, gap: 0.05, under: 80 },
  'frogs/bullfrog': { src: '799266', part: [0, 13], how: 'given', at: [[3.14, 3.74], [4.14, 4.84], [10.4, 11.28], [12.28, 12.85]], under: 110, over: 2500, soft: 0.05 },
  'songs/pigeon': { src: '319512', part: [0.6, 11.9], how: 'gaps', least: 7, down: 26, gap: 0.03, under: 250, over: 2500 },
};

// ── Sound in, sound out.
const files = readdirSync(from, { recursive: true }).map(String);
const read = {};
function pcm(id) {
  const f = files.find((n) => n.replace(/.*[\\/]/, '').startsWith(id));
  if (!f) throw new Error(`${id}: not in ${from}`);
  read[id] ??= (() => {
    const b = execFileSync('ffmpeg', ['-v', 'error', '-i', join(from, f), '-ac', '1', '-ar', String(RATE), '-f', 'f32le', '-'], { maxBuffer: 1 << 30 });
    return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length));
  })();
  return read[id];
}
const db = (x) => 20 * Math.log10(Math.max(x, 1e-9));
/** Two poles, there and back: nothing moved in time. */
function pass(x, hz, high) {
  const w = (2 * Math.PI * hz) / RATE, a = Math.sin(w) / 1.414, c = Math.cos(w), n = 1 + a;
  const b = high ? [(1 + c) / 2, -(1 + c), (1 + c) / 2] : [(1 - c) / 2, 1 - c, (1 - c) / 2];
  const run = (y) => {
    let [x1, x2, y1, y2] = [0, 0, 0, 0];
    return y.map((v) => {
      const o = (b[0] * v + b[1] * x1 + b[2] * x2 + 2 * c * y1 - (1 - a) * y2) / n;
      [x2, x1, y2, y1] = [x1, v, y1, o];
      return o;
    });
  };
  return run(run(x).reverse()).reverse();
}
/** Its loudest twentieth of a second, about as the ear weighs it (sound/tests/made.rs `heard_as`), dB. */
function loud(x) {
  const k = 1 - Math.exp((-2 * Math.PI * 280) / RATE);
  let [a, b] = [0, 0];
  const y = x.map((v) => { a += k * (v - a); const o = v - a; b += k * (o - b); return (o - b) ** 2; });
  const n = Math.min(Math.round(0.05 * RATE), y.length);
  let sum = 0, most = 0;
  y.forEach((v, i) => { sum += v - (i >= n ? y[i - n] : 0); most = Math.max(most, sum); });
  return 10 * Math.log10(most / n + 1e-12);
}
/** Its level by 5 ms, dB. */
const HOP = Math.round(0.005 * RATE);
function levels(x) {
  const e = [];
  for (let i = 0; i + HOP <= x.length; i += HOP) e.push(10 * Math.log10(x.subarray(i, i + HOP).reduce((s, v) => s + v * v, 0) / HOP + 1e-12));
  return e;
}

// ── Where each take is, by 5 ms.
function gaps(e, down = 45, gap = 0.1, least = 13) {
  const top = [...e].sort((a, b) => b - a)[Math.floor(e.length * 0.002)], n = Math.round(gap / 0.005), all = [];
  let [first, last] = [-1, -1];
  e.forEach((v, i) => {
    if (v > top - down) { if (first < 0) first = i; last = i; } else if (first >= 0 && i - last > n) { all.push([first, last + 1]); first = -1; }
  });
  if (first >= 0) all.push([first, last + 1]);
  return all.filter(([a, z]) => z - a >= least);
}
function strikes(e, min = 0.3) {
  const mean = (a, z) => 10 * Math.log10(e.slice(a, z).reduce((s, v) => s + 10 ** (v / 10), 0) / (z - a));
  const rise = e.map((_, i) => (i < 8 || i + 4 > e.length ? 0 : mean(i, i + 4) - mean(i - 8, i - 1) + 0.25 * (mean(i, i + 4) + 30)));
  const g = Math.round(min / 0.005);
  const on = rise.flatMap((r, i) => (r > 5 && r === Math.max(...rise.slice(Math.max(0, i - g), i + g + 1)) ? [i] : []));
  return on.map((a, k) => [a, Math.min((on[k + 1] ?? e.length) - 4, e.length)]).filter(([a, z]) => z - a > 30);
}
/** Each cut again where it falls by 9 dB between two that are louder. */
function dips(e, all, least) {
  const soft = e.map((_, i) => { const p = e.slice(Math.max(0, i - 1), i + 2); return p.reduce((s, v) => s + v, 0) / p.length; });
  const cut = ([a, z]) => {
    let best = null;
    for (let i = a + least; i < z - least; i++) {
      const deep = Math.min(Math.max(...soft.slice(a, i)), Math.max(...soft.slice(i, z))) - soft[i];
      if (deep > 9 && (!best || deep > best[1])) best = [i, deep];
    }
    return best ? [...cut([a, best[0]]), ...cut([best[0], z])] : [[a, z]];
  };
  return all.flatMap(cut);
}
const highest = (e, a, z) => { let m = a; for (let i = a; i < z; i++) if (e[i] > e[m]) m = i; return m; };
/** The last blow of a jump: where its loudest comes from. */
function blow(e, [a, z]) {
  const m = highest(e, a, z);
  let i = m;
  while (i > a && Math.max(e[i - 1], e[i - 2] ?? -99) > e[m] - 14) i--;
  return i;
}
/** Where a step is first heard, by the thousandth of a second, a little before it: what brushes the ground ahead of the foot is left out, or the step would come late. */
function struck(x) {
  const n = Math.round(0.001 * RATE), part = [];
  for (let i = 0; i + n <= x.length; i += n) part.push(x.subarray(i, i + n).reduce((s, v) => s + v * v, 0));
  const most = Math.max(...part);
  return Math.max(0, part.findIndex((p) => p > 0.08 * most) - 5) * n;
}
function where(s, e) {
  if (s.how === 'strikes') return strikes(e, s.min);
  if (s.how === 'given') return s.at.map((t) => t.map((v) => Math.round((v - s.part[0]) / 0.005)));
  let all = gaps(e, s.down, s.gap, s.least).filter((_, k) => s.odd === undefined || k % 2 === s.odd);
  if (s.how === 'dips') all = dips(e, all, s.least);
  for (const c of (s.cuts ?? []).map((t) => Math.round((t - s.part[0]) / 0.005))) all = all.flatMap(([a, z]) => (c > a && c < z ? [[a, c], [c, z]] : [[a, z]]));
  if (s.how === 'land') return all.map((t) => [blow(e, t), t[1]]);
  if (s.how === 'jump') return all.map((t) => [t[0], blow(e, t) - 3]).filter(([a, z]) => z - a > 20);
  if (s.how === 'middle') return all.map((t) => { const m = highest(e, ...t), h = Math.round(s.long / 0.01); return [Math.max(t[0], m - h), Math.min(t[1], m + h)]; });
  return all;
}

// ── One file.
function made(name, s) {
  const parts = [s.src].flat().map((id) => pcm(id).slice(...s.part.map((t) => Math.round(t * RATE))));
  const all = new Float32Array(parts.reduce((n, p) => n + p.length, 0));
  parts.reduce((n, p) => (all.set(p, n), n + p.length), 0);
  let whole = pass(all, s.under ?? 35, true);
  if (s.over) whole = pass(whole, s.over, false);
  const e = levels(whole);
  const lows = s.low && where({ how: 'gaps' }, levels(pcm(s.low).slice(0, 20 * RATE)));
  const takes = where(s, e).map(([a, z], k) => {
    // (From where it is first heard: a boot told down is heard at once.)
    const most = Math.max(...e.slice(a, z));
    if (!s.drag && !s.soft) while (e[a] < most - 20) a++;
    let x = whole.slice(Math.max(0, a * HOP - Math.round(0.003 * RATE)), z * HOP);
    if (!s.drag && name.startsWith('steps/')) x = x.slice(struck(x));
    if (s.long) x = x.slice(0, Math.round(s.long * RATE));
    if (lows) {
      const [b] = lows[k % lows.length], under = pass(pcm(s.low).slice(b * HOP, b * HOP + x.length), 260, false);
      const g = 10 ** ((loud(x) - loud(pcm(s.low).slice(b * HOP, b * HOP + x.length))) / 20);
      x = x.map((v, i) => v + g * (under[i] ?? 0));
    }
    const [into, off] = [s.soft ?? (s.drag ? 0.03 : 0.002), Math.min(s.soft ?? (s.drag ? 0.08 : 0.05), (0.25 * x.length) / RATE)].map((t) => Math.round(t * RATE));
    x = x.map((v, i) => v * Math.min(1, i / into) * Math.min(1, (x.length - i) / off) ** 2);
    return { x, level: loud(x), from: s.part[0] + a * 0.005, soon: highest(levels(x), 0, levels(x).length) * 5 };
  }).filter((_, k) => !s.not?.includes(k));
  // (Each brought two thirds of the way to the middle one: a foot is never as heavy as the last, but none is lost or leaps out.)
  const middle = takes.map((t) => t.level).sort((a, b) => a - b)[takes.length >> 1];
  for (const t of takes) { const g = 10 ** ((0.67 * (middle - t.level)) / 20); t.x = t.x.map((v) => v * g); }
  const peak = Math.max(...takes.map((t) => t.x.reduce((m, v) => Math.max(m, Math.abs(v)), 0)));
  const none = new Float32Array(Math.round(BETWEEN * RATE)), file = join(out, `${name}.mp3`), laid = [none, ...takes.flatMap((t) => [t.x.map((v) => (v * 0.85) / peak), none])];
  mkdirSync(dirname(file), { recursive: true });
  execFileSync('ffmpeg', ['-v', 'error', '-y', '-f', 'f32le', '-ar', String(RATE), '-ac', '1', '-i', '-', '-b:a', '96k', '-map_metadata', '-1', '-fflags', '+bitexact', file],
    { input: Buffer.concat(laid.map((p) => Buffer.from(p.buffer, p.byteOffset, p.byteLength))) });
  console.log(`${name}: ${takes.length} takes, ${Math.round(statSync(file).size / 1000)} kB`);
  if (process.env.SAY) console.log(takes.map((t, k) => `  ${k}: at ${t.from.toFixed(2)} ${(t.x.length / RATE).toFixed(2)} s ${t.level.toFixed(0)} dB, fullest ${t.soon} ms`).join('\n'));
}
for (const [name, s] of Object.entries(SPECS)) if (!only.length || only.some((o) => name.startsWith(o))) made(name, s);
