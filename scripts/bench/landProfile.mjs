// Where the land's time goes (the owner's aim, 60 frames a second steady: docs/LAND_UP_CLOSE_PLAN.md phase 3's "Measured side by side"): for some of
// the shots' views (scripts/bench/landShots.mjs, the same places, moment and hour), the card's time for the land as it is, then with one thing changed
// at a time on the same land: its pixels' work left out (Play in 3D's ?landtrials, glTrial.ts LAND_TRIALS 4: one plain colour), the covers' field
// left out (3), its relief pixel by pixel off, its own shadow off, its pieces coarser or finer far off (K), a quarter of the pixels (the window at half
// its width and height), and the plain colour at a quarter of the pixels; each with the pieces and quarters drawn (glTerrain.ts counts). Each change
// timed between two times as it is, against their mean, twice over, the median kept; and only while the card is free: its timer counts the
// time another program has it too (the plain colour then took 16 ms, not 0.3), so the plain colour is timed before and after each round, a round
// whose plain colour took over a millisecond thrown away and the card waited for.
// A built copy on 5184, as the shots; its browser by scripts/bench/browser.mjs. Written to bench-results/land/<run>/profile.json and profile.html.
// Some 25 s a change a view, and a minute a view to get there; more while the card is busy. From the root:
//   node scripts/bench/landProfile.mjs [seed: 3000] [site: http://localhost:5184] [kinds: a,b or all] [views: 10 km up,1 km up] [run's name] [changes: 0,6]
//     [more of the address: noaa (no smoothed edges)] [size: 1920x1080]
// (changes: which of CHANGES, by their place in it, all by default; a change of program is shot too, beside the land as it is, to set side by side.)
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { launchBrowser } from './browser.mjs';

const root = resolve(import.meta.dirname, '../..');
const [seed = '3000', site = 'http://localhost:5184', kinds = 'river through dry land,cold dry range,dry land going drier,tree line,savanna and forest', views = '10 km up', name = `profile-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-')}`, only = '', more = '', size = '1600x900'] = process.argv.slice(2);
if (!/^[\w.-]+$/.test(name) || name === '.' || name === '..') throw new Error(`a run's name of letters, digits, dots and dashes: ${name}`);
const out = join(root, 'bench-results', 'land', name);
mkdirSync(out, { recursive: true });
const [W, H] = size.split('x').map(Number);
if (!(W > 0 && H > 0)) throw new Error(`a size as 1600x900: ${size}`);
if (!/^[\w&=.-]*$/.test(more)) throw new Error(`more of the address, as noaa: ${more}`);
// (landShots.mjs's moment, hour and views.)
const FIXED = `bare&nodebug&shot&timing&landtrials&now=1797292800000&day=0&weather=clear&view=middle${more ? `&${more}` : ''}`;
const MORNING = 10;
const VIEWS = { '1 km up': { fly: 1000, tilt: 14 }, '10 km up': { fly: 10_000, tilt: 32 }, '50 km off': { back: 50_000, fly: 3000, tilt: 2 } };
/** What is changed, one at a time, and put back. */
const CHANGES = [
  { name: 'its pixels left out (one plain colour)', trial: 4 },
  { name: 'its relief pixel by pixel off', detail: { relief: 0 } },
  { name: 'its own shadow off', detail: { shadow: 0 } },
  { name: 'pieces coarser far off (K 2)', detail: { K: 2 } },
  { name: 'pieces finer far off (K 6)', detail: { K: 6 } },
  { name: 'a quarter of the pixels', size: [W / 2, H / 2] },
  { name: 'its relief pixel by pixel as it was', trial: 5 },
  { name: 'no clouds under the eye', trial: 6 },
  { name: 'no air along the way (nor clouds)', trial: 7 },
  { name: 'no planet\'s own colours far off', trial: 8 },
  { name: 'its own shadow never read', trial: 9 },
  { name: 'nothing changed (its times as it is)', trial: 0 },
  { name: 'at 1920 by 1080', size: [1920, 1080] },
];
const chosen = only ? only.split(',').map(Number).map((i) => CHANGES[i]).filter(Boolean) : CHANGES;
/** Each setting as the Graphics have it by default (detail.ts DETAIL_DEFAULTS), to put back. */
const BACK = { relief: 1, shadow: 40, K: 4 };

const listed = spawnSync('npx.cmd', ['tsx', 'scripts/landPlaces.ts', seed, 'json'], { cwd: join(root, 'web'), encoding: 'utf8', shell: true });
if (listed.status !== 0) throw new Error(listed.stderr);
const all = JSON.parse(listed.stdout.trim().split('\n').pop())[seed] ?? [];
const places = kinds === 'all' ? all : all.filter((p) => kinds.split(',').includes(p.kind));

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const port = 9600 + Math.floor(Math.random() * 100);
const { close: cleanUp } = launchBrowser({ name: 'stargate-land', args: ['--headless=new', `--remote-debugging-port=${port}`, `--window-size=${W},${H}`, '--use-angle=d3d11', '--ignore-gpu-blocklist', '--disable-gpu-vsync', '--disable-frame-rate-limit', 'about:blank'] });
process.on('uncaughtException', (e) => (console.error(e), cleanUp(), process.exit(1)));
process.on('unhandledRejection', (e) => (console.error(e), cleanUp(), process.exit(1)));
let target;
for (let i = 0; i < 100 && !target; i++) {
  await wait(200);
  try {
    target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page');
  } catch {}
}
if (!target) throw new Error('no page');
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let id = 0;
const waiting = new Map();
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && waiting.has(m.id)) {
    waiting.get(m.id)(m);
    waiting.delete(m.id);
  }
};
ws.onclose = () => {
  for (const [, done] of waiting) done({ error: { message: 'the browser closed' } });
  waiting.clear();
};
const send = (method, params = {}) =>
  new Promise((r, no) => {
    const i = ++id;
    const t = setTimeout(() => (waiting.delete(i), no(new Error(`${method}: no answer in 60 s`))), 60_000);
    waiting.set(i, (m) => (clearTimeout(t), r(m)));
    ws.send(JSON.stringify({ id: i, method, params }));
  });
const evaluate = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result?.result?.value;
const sized = (w, h) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
await send('Runtime.enable');
await send('Page.enable');
await sized(W, H);

/** Till the land round is all made, at most so long. */
async function settled(most = 120_000) {
  const t = Date.now();
  while (Date.now() - t < most) {
    if (await evaluate('globalThis.landShot?.ready === true')) return true;
    await wait(400);
  }
  return false;
}
/** The card's times from now on (its timer cleared by the trial asked again), over so many frames at least; the pieces drawn and the canvas's size. */
async function timed(trial, frames = 40) {
  await wait(600);
  await evaluate(`globalThis.landShot.trial(${trial})`);
  const t0 = Date.now();
  while (Date.now() - t0 < 20_000 && !((await evaluate('globalThis.landShot.timing?.frames ?? 0')) >= frames)) await wait(200);
  const t = JSON.parse((await evaluate('JSON.stringify(globalThis.landShot.timing)')) ?? 'null');
  const counts = JSON.parse((await evaluate('JSON.stringify(globalThis.terrainNow?.counts ?? null)')) ?? 'null');
  const canvas = await evaluate("(() => { const c = document.querySelector('canvas'); return c ? c.width + ' by ' + c.height : ''; })()");
  return { land: t?.land, all: t?.all, frames: t?.frames, nodes: counts?.nodes, quarters: counts?.quarters, canvas };
}
async function shoot(name) {
  const shot = await send('Page.captureScreenshot', { format: 'jpeg', quality: 90 });
  if (shot.result?.data) writeFileSync(join(out, name), Buffer.from(shot.result.data, 'base64'));
}
/** As it is, timed (and settled, after a change put back). */
const base = () => timed(0);
/** Whether the card is ours alone: the plain colour (LAND_TRIALS 4, some 0.3 ms alone) under a millisecond; waited for, a minute at most. */
async function free() {
  const t0 = Date.now();
  while (Date.now() - t0 < 60_000) {
    if ((await timed(4, 30)).land < 1) return true;
    await wait(3000);
  }
  return false;
}
const median = (v) => {
  const s = [...v].sort((a, b) => a - b);
  const i = Math.floor(s.length / 2);
  return !s.length ? NaN : s.length % 2 ? s[i] : (s[i - 1] + s[i]) / 2;
};
const ROUNDS = 2;

const rows = [];
await send('Page.navigate', { url: `${site}/camera.html?seed=${seed}&${FIXED}&hour=${MORNING}&fly=1000&tilt=14` });
await settled(180_000);
const gateLongitude = JSON.parse((await evaluate('JSON.stringify(globalThis.landShot ?? null)')) ?? 'null')?.at?.longitude ?? 0;
const hourFor = (longitude) => MORNING + ((((longitude - gateLongitude) % 360) + 540) % 360 - 180) / 15;
for (const p of places)
  for (const viewName of views.split(',')) {
    const view = VIEWS[viewName];
    if (!view) continue;
    await evaluate(`globalThis.landShot.go(${JSON.stringify({ latitude: p.latitude, longitude: p.longitude, back: view.back, fly: view.fly, tilt: view.tilt, hour: hourFor(p.longitude) })})`);
    let ready = await settled();
    // (Its pieces there drawn before any time is kept: the first after a jump is still settling.)
    for (let i = 0; i < 40 && !((await evaluate('globalThis.terrainNow?.counts?.quarters ?? 0')) > 0); i++) await wait(500);
    ready = (await settled()) && ready;
    await base();
    const row = { kind: p.kind, view: viewName, ready, changes: [] };
    const bases = [];
    const file = (what) => `${seed}-${p.kind.replace(/\W+/g, '-')}-${viewName.replace(/\W+/g, '-')}-${what}.jpg`;
    for (const c of chosen) {
      const kept = [];
      let thrown = 0;
      for (let round = 0; round < ROUNDS + 3 && kept.length < ROUNDS; round++) {
        if (!(await free())) {
          thrown++;
          continue;
        }
        const a = await base();
        if (c.size) await sized(...c.size);
        if (c.detail) {
          await evaluate(`globalThis.landShot.detail(${JSON.stringify(c.detail)})`);
          await wait(1500);
          await settled(60_000);
        }
        const t = await timed(c.trial ?? 0);
        if (c.trial && !kept.length) await shoot(file(`trial${c.trial}`));
        if (c.size) await sized(W, H);
        if (c.detail) {
          await evaluate(`globalThis.landShot.detail(${JSON.stringify(Object.fromEntries(Object.keys(c.detail).map((k) => [k, BACK[k]])))})`);
          await wait(1500);
          await settled(60_000);
        }
        const b = await base();
        if (c.trial && !kept.length) await shoot(file('as-it-is'));
        if (!(await free())) {
          thrown++;
          continue;
        }
        kept.push({ ...t, against: (a.land + b.land) / 2 });
        bases.push(a, b);
      }
      const m = (k) => median(kept.map((t) => t[k]));
      row.changes.push({ name: c.name, land: m('land'), all: m('all'), against: m('against'), change: median(kept.map((t) => t.land - t.against)), rounds: kept.length, thrown, nodes: kept[0]?.nodes, quarters: kept[0]?.quarters, canvas: kept[0]?.canvas });
    }
    await evaluate('globalThis.landShot.trial(0)');
    const lands = bases.map((b) => b.land);
    row.base = { land: median(lands), spread: lands.length ? Math.max(...lands) - Math.min(...lands) : NaN, all: median(bases.map((b) => b.all)), nodes: bases[0]?.nodes, quarters: bases[0]?.quarters, canvas: bases[0]?.canvas };
    rows.push(row);
    console.log(`${p.kind}, ${viewName}${ready ? '' : ' (not all made)'}: as it is ${row.base.land?.toFixed(2)} ms (its times as it is within ${row.base.spread?.toFixed(2)}), frame ${row.base.all?.toFixed(2)}, pieces ${row.base.nodes}, quarters ${row.base.quarters}, canvas ${row.base.canvas}`);
    for (const c of row.changes) console.log(`  ${c.name.padEnd(40)} land ${c.land?.toFixed(2).padStart(6)} ms (${(c.change >= 0 ? '+' : '') + c.change?.toFixed(2)} against ${c.against?.toFixed(2)}; ${c.rounds} rounds, ${c.thrown} thrown)  pieces ${c.nodes} quarters ${c.quarters}`);
  }
writeFileSync(join(out, 'profile.json'), JSON.stringify({ seed, site, size: [W, H], rows }, null, 1));
const ms = (v) => (Number.isFinite(v) ? v.toFixed(2) : '-');
writeFileSync(
  join(out, 'profile.html'),
  `<!doctype html><meta charset="utf-8"><title>Where the land's time goes: ${name}</title><style>body{background:#111;color:#ddd;font:13px system-ui;margin:1em}td,th{padding:2px 8px;text-align:right}td:first-child,th:first-child{text-align:left}h2{font-size:14px}</style><h1>Where the land's time goes, ${W} by ${H}, the card's times (ms)</h1>${rows
    .map((r) => `<h2>${r.kind}, ${r.view}${r.ready ? '' : ' (not all made)'}: as it is ${ms(r.base.land)} ms (within ${ms(r.base.spread)}), the whole frame ${ms(r.base.all)}, ${r.base.nodes} pieces, ${r.base.quarters} quarters</h2><table><tr><th>changed</th><th>land</th><th>its change</th><th>whole frame</th><th>rounds kept</th><th>thrown</th><th>pieces</th><th>quarters</th><th>canvas</th></tr>${r.changes.map((c) => `<tr><td>${c.name}</td><td>${ms(c.land)}</td><td>${ms(c.change)}</td><td>${ms(c.all)}</td><td>${c.rounds}</td><td>${c.thrown}</td><td>${c.nodes ?? ''}</td><td>${c.quarters ?? ''}</td><td>${c.canvas ?? ''}</td></tr>`).join('')}</table>`)
    .join('')}`,
);
console.log(join(out, 'profile.html'));
try {
  ws.close();
} catch {}
cleanUp();
process.exit(0);
