// The ground at every distance (docs/land-up-close-plan/10-one-ground-at-every-distance.md, phase 1's gauge): a place neared step by step, from 8 km
// to 25 m, straight down over it, its colour read in the middle of each view as Play in 3D's ?show=albedo draws it (the land's own, unlit, without
// its air), so many metres of it whatever the distance: the same place should keep its colour as one nears it (R1). Each step shot lit too, for
// the eye, from aside, looking at it (landShot.go `aim`). Written to bench-results/land/approach-<run>/: index.json and index.html (each place's steps in a row, their colours'
// difference from the farthest, CIE76 ΔE). From the root, the dev server running (5183):
//   node scripts/bench/landApproach.mjs [run's name] [site: http://localhost:5183] [--vulkan] [--cdp=9334] [--places=snowy peak,meadow]
// --cdp: a browser already open with remote debugging there (desktop/: npm run drive, Play in 3D in its own window); else a headless Edge.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { inflateSync } from 'node:zlib';
import { launchBrowser } from './browser.mjs';

const root = resolve(import.meta.dirname, '../..');
const flags = process.argv.slice(2).filter((a) => a.startsWith('--'));
const [name = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-'), site = 'http://localhost:5183'] = process.argv.slice(2).filter((a) => !a.startsWith('--'));
if (!/^[\w.-]+$/.test(name) || name === '.' || name === '..') throw new Error(`a run's name of letters, digits, dots and dashes: ${name}`);
const flag = (k) => flags.find((f) => f.startsWith(`--${k}=`))?.slice(k.length + 3);
const out = join(root, 'bench-results', 'land', `approach-${name}`);
mkdirSync(out, { recursive: true });

/** World 3000's places (web/scripts/landPlaces.ts; the snowy peak the wet range's highest, 5,685 m; the meadow the gate's). */
const PLACES = [
  { name: 'snowy peak', latitude: -7.2701, longitude: -41.6432 },
  { name: 'tree line', latitude: -23.595, longitude: 166.63 },
  { name: 'meadow', latitude: -12.391, longitude: -96.36 },
  { name: 'dry range', latitude: -22.513, longitude: 166.938 },
];
const only = flag('places')?.split(',');
const places = only ? PLACES.filter((p) => only.includes(p.name)) : PLACES;
/** How far back, m, and so high over the land there. */
const STEPS = [8000, 3000, 1000, 400, 150, 60, 25].map((back) => ({ back, fly: Math.max(6, Math.round(back * 0.35)) }));
/** How much of the place is read, m across; and the view's width, degrees (Play in 3D's own). */
const READ = 30;
const FOV = 60;
const [W, H] = [1600, 900];
const HOUR = 11;

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
let port = Number(flag('cdp') ?? 0);
let cleanUp = () => {};
if (!port) {
  port = 9700 + Math.floor(Math.random() * 100);
  ({ close: cleanUp } = launchBrowser({ name: 'stargate-approach', args: ['--headless=new', `--remote-debugging-port=${port}`, `--window-size=${W},${H}`, `--use-angle=${flags.includes('--vulkan') ? 'vulkan' : 'd3d11'}`, '--ignore-gpu-blocklist', 'about:blank'] }));
}
process.on('uncaughtException', (e) => (console.error(e), cleanUp(), process.exit(1)));
process.on('unhandledRejection', (e) => (console.error(e), cleanUp(), process.exit(1)));
let target;
for (let i = 0; i < 100 && !target; i++) {
  await wait(200);
  try {
    target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page' && !t.url.startsWith('devtools'));
  } catch {}
}
if (!target) throw new Error('no page');
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const waiting = new Map();
let loaded = null;
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.method === 'Page.loadEventFired' && loaded) loaded();
  if (m.id && waiting.has(m.id)) {
    waiting.get(m.id)(m);
    waiting.delete(m.id);
  }
};
const send = (method, params = {}) =>
  new Promise((r, no) => {
    const i = ++id;
    const t = setTimeout(() => (waiting.delete(i), no(new Error(`${method}: no answer in 60 s`))), 60_000);
    waiting.set(i, (m) => (clearTimeout(t), r(m)));
    ws.send(JSON.stringify({ id: i, method, params }));
  });
const evaluate = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result?.result?.value;
await send('Page.enable');
if (!flag('cdp')) await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });
const size = await evaluate('[innerWidth, innerHeight]');

async function open(albedo) {
  const done = new Promise((r) => (loaded = r));
  await send('Page.navigate', { url: `${site}/tools/camera?bare&nodebug&shot&fly=3000&hour=${HOUR}${albedo ? '&show=albedo' : ''}` });
  await done;
  for (let t = 0; t < 180 && !(await evaluate('!!globalThis.landShot && !document.querySelector(".camera-trial-preparing")')); t++) await wait(1000);
}
async function go(place, step, over = false) {
  const to = over ? { back: 0, fly: step.back, tilt: 90 } : { back: step.back, fly: step.fly, aim: true };
  await evaluate(`landShot.go(${JSON.stringify({ latitude: place.latitude, longitude: place.longitude, ...to })})`);
  await wait(1500);
  for (let t = 0; t < 120 && !(await evaluate('landShot.ready')); t++) await wait(1000);
  await wait(800);
}

/** A PNG's pixels (8 bits, RGB or RGBA, not interlaced): what Page.captureScreenshot gives. */
function decodePng(buf) {
  let at = 8;
  let w = 0;
  let h = 0;
  let channels = 4;
  const data = [];
  while (at < buf.length) {
    const len = buf.readUInt32BE(at);
    const type = buf.toString('ascii', at + 4, at + 8);
    const body = buf.subarray(at + 8, at + 8 + len);
    if (type === 'IHDR') {
      [w, h] = [body.readUInt32BE(0), body.readUInt32BE(4)];
      channels = body[9] === 6 ? 4 : 3;
    } else if (type === 'IDAT') data.push(body);
    at += 12 + len;
  }
  const raw = inflateSync(Buffer.concat(data));
  const line = w * channels;
  const px = new Uint8Array(w * h * channels);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (line + 1)];
    for (let x = 0; x < line; x++) {
      const v = raw[y * (line + 1) + 1 + x];
      const a = x >= channels ? px[y * line + x - channels] : 0;
      const b = y > 0 ? px[(y - 1) * line + x] : 0;
      const c = x >= channels && y > 0 ? px[(y - 1) * line + x - channels] : 0;
      const p = a + b - c;
      const pred = f === 0 ? 0 : f === 1 ? a : f === 2 ? b : f === 3 ? (a + b) >> 1 : Math.abs(p - a) <= Math.abs(p - b) && Math.abs(p - a) <= Math.abs(p - c) ? a : Math.abs(p - b) <= Math.abs(p - c) ? b : c;
      px[y * line + x] = (v + pred) & 255;
    }
  }
  return { w, h, channels, px };
}
/** sRGB (0 to 255) to CIE Lab (D65). */
function lab([r, g, b]) {
  const lin = (v) => ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  const [R, G, B] = [lin(r), lin(g), lin(b)];
  const xyz = [(0.4124 * R + 0.3576 * G + 0.1805 * B) / 0.95047, 0.2126 * R + 0.7152 * G + 0.0722 * B, (0.0193 * R + 0.1192 * G + 0.9505 * B) / 1.08883];
  const f = (t) => (t > 216 / 24389 ? Math.cbrt(t) : (24389 / 27 * t + 16) / 116);
  const [x, y, z] = xyz.map(f);
  return [116 * y - 16, 500 * (x - y), 200 * (y - z)];
}
const dE = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
/** The mean colour of READ metres across in the view's middle, so far off. */
async function middle(back) {
  const focal = size[0] / 2 / Math.tan(((FOV / 2) * Math.PI) / 180);
  const side = Math.max(6, Math.min(Math.round((READ / back) * focal), Math.round(size[1] * 0.3)));
  const clip = { x: Math.round(size[0] / 2 - side / 2), y: Math.round(size[1] / 2 - side / 2), width: side, height: side, scale: 1 };
  const shot = await send('Page.captureScreenshot', { format: 'png', clip });
  const { w, h, channels, px } = decodePng(Buffer.from(shot.result.data, 'base64'));
  const sum = [0, 0, 0];
  for (let i = 0; i < w * h; i++) for (let k = 0; k < 3; k++) sum[k] += px[i * channels + k];
  return { rgb: sum.map((v) => v / (w * h)), side };
}

const rows = [];
await open(true);
for (const place of places) {
  const steps = [];
  for (const step of STEPS) {
    await go(place, step, true);
    const { rgb, side } = await middle(step.back);
    steps.push({ ...step, rgb, lab: lab(rgb), side });
    console.log(`${place.name.padEnd(12)} ${String(step.back).padStart(5)} m: rgb ${rgb.map((v) => v.toFixed(0)).join(', ')} (${side} px)`);
  }
  rows.push({ ...place, steps });
}
await open(false);
for (const row of rows)
  for (const [i, step] of row.steps.entries()) {
    await go(row, step);
    const shot = await send('Page.captureScreenshot', { format: 'jpeg', quality: 82 });
    step.file = `${row.name.replace(/\W+/g, '-')}-${i}.jpg`;
    writeFileSync(join(out, step.file), Buffer.from(shot.result.data, 'base64'));
  }
for (const row of rows) {
  const far = row.steps[0].lab;
  for (const step of row.steps) step.dE = dE(step.lab, far);
  row.worst = Math.max(...row.steps.map((s) => s.dE));
  console.log(`${row.name}: the most ΔE from 8 km, ${row.worst.toFixed(1)}`);
}
writeFileSync(join(out, 'index.json'), JSON.stringify({ name, site, read: READ, rows }, null, 1));
const swatch = (rgb) => `rgb(${rgb.map((v) => Math.round(v)).join(',')})`;
writeFileSync(
  join(out, 'index.html'),
  `<!doctype html><meta charset="utf-8"><title>The ground at every distance: ${name}</title><style>body{background:#111;color:#ddd;font:13px system-ui;margin:1em}
.row{display:flex;gap:6px}figure{margin:0;width:230px}img{width:230px}i{display:inline-block;width:40px;height:14px;vertical-align:middle}</style>
<h1>The ground at every distance: ${name}</h1><p>Its colour in the middle of each view (${READ} m of it, ?show=albedo), and ΔE from the farthest.</p>
${rows.map((r) => `<h2>${r.name} (${r.latitude}, ${r.longitude}): the most ΔE ${r.worst.toFixed(1)}</h2><div class="row">${r.steps.map((s) => `<figure><img src="${s.file}"><figcaption>${s.back} m <i style="background:${swatch(s.rgb)}"></i> ΔE ${s.dE.toFixed(1)}</figcaption></figure>`).join('')}</div>`).join('\n')}`,
);
console.log(join(out, 'index.html'));
ws.close();
cleanUp();
process.exit(0);
