// The land up close's shots (docs/LAND_UP_CLOSE_PLAN.md phase 0): each kind of place a world has (web/scripts/landPlaces.ts) shot in Play in 3D,
// on the ground, 1 km up, 10 km up and from 50 km off, at a fixed moment (`now`), each place at its own morning, in clear weather, in a headless Edge on
// this computer's graphics card (its own
// throwaway profile); with the card's time a frame there (`?timing`), and the card's land against the processor's (`?check`: compareTerrain, and
// compareTiles for the world). Written to bench-results/land/<run>/ with index.html, a contact sheet: each place's views in a row, the run named
// after it beside them if one is given. It shoots a built copy, which no edit reloads: web/vite.land.config.ts, served on 5184 (the launch
// configuration "stargate-land" builds and serves it); `check` needs the dev server instead (5183: it imports the card's source). From the root:
//   node scripts/bench/landShots.mjs [seeds: 3000,7] [site: http://localhost:5184] [run's name] [an earlier run's name, to set beside] [check | covers]
// `covers`: the covers' cost cut tried (Play in 3D's ?landtrials, glTrial.ts LAND_TRIALS 0 to 3, docs/LAND_UP_CLOSE_PLAN.md phase 3): each view timed in
// each of its four programs in turn, twice, on the same land and frames (the card's timer cleared at each), shot as it is, with the field at the
// vertices, and with that and two covers a border; its sheet the land as it is beside the cut, their difference made four times brighter, the
// cut in its place under the mouse, and the times against a frame of 60 a second.
// Its contact sheet again, from a run's index.json (an earlier run set beside it, if named):
//   node scripts/bench/landShots.mjs sheet <run's name> [an earlier run's name]
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const VIEW_NAMES = ['ground', '1 km up', '10 km up', '50 km off'];
/** The contact sheet: each place's views in a row, the earlier run's under each. */
function sheet(out, name, shots, before) {
  const rows = [...new Map(shots.map((s) => [`${s.seed} ${s.kind}`, s])).values()].map((s) => {
    const cells = VIEW_NAMES.map((v) => shots.find((t) => t.seed === s.seed && t.kind === s.kind && t.view === v)).map((t) => (t ? `<figure><img src="${t.file}" loading="lazy">${before && existsSync(join(root, 'bench-results', 'land', before, t.file)) ? `<img src="../${before}/${t.file}" loading="lazy" class="before">` : ''}<figcaption>${t.view}${t.ready ? '' : ' (not all made)'}${Number.isFinite(t.shot?.timing?.all) ? `, ${t.shot.timing.all.toFixed(2)} ms` : ''}</figcaption></figure>` : '<figure></figure>'));
    return `<h2>World ${s.seed}: ${s.kind}${s.latitude !== undefined ? ` (${s.latitude.toFixed(2)}°, ${s.longitude.toFixed(2)}°)` : ''}</h2><div class="row">${cells.join('')}</div>`;
  });
  writeFileSync(join(out, 'index.html'), `<!doctype html><meta charset="utf-8"><title>The land's shots: ${name}</title><style>body{background:#111;color:#ddd;font:13px system-ui;margin:1em}h2{font-size:14px;margin:1.2em 0 .3em}.row{display:grid;grid-template-columns:repeat(${VIEW_NAMES.length},1fr);gap:6px}figure{margin:0}img{width:100%;display:block}img.before{opacity:.95;border-top:2px solid #444}figcaption{color:#999}</style><h1>The land's shots: ${name}${before ? `, under each the run ${before}` : ''}</h1>${rows.join('')}`);
}
/** The cost cut's sheet: each view as it is beside the cut, their difference, the times of each program. */
const MODES = ['as it is', 'the field at the vertices', 'and two covers a border', 'no field (the most saved)'];
const FRAME = 1000 / 60;
function coverSheet(out, name, shots) {
  const ms = (v) => (Number.isFinite(v) ? v.toFixed(2) : '-');
  const timed = shots.filter((t) => t.covers);
  const mean = (m, k) => timed.reduce((a, t) => a + (t.covers[m]?.[k] ?? 0), 0) / Math.max(1, timed.length);
  const head = `<table><tr><th></th>${MODES.map((m) => `<th>${m}</th>`).join('')}</tr><tr><td>the land, mean ms</td>${MODES.map((_, m) => `<td>${ms(mean(m, 'land'))}${m ? ` (${ms(mean(m, 'land') - mean(0, 'land'))})` : ''}</td>`).join('')}</tr><tr><td>the whole frame, mean ms</td>${MODES.map((_, m) => `<td>${ms(mean(m, 'all'))}</td>`).join('')}</tr><tr><td>views over ${ms(FRAME)} ms</td>${MODES.map((_, m) => `<td>${timed.filter((t) => t.covers[m]?.all > FRAME).length} of ${timed.length}</td>`).join('')}</tr></table>`;
  const rows = timed.map((t) => {
    const cut = t.file.replace(/\.jpg$/, '-cover2.jpg');
    const times = `<table>${MODES.map((m, i) => `<tr><td>${m}</td><td>${ms(t.covers[i]?.land)}</td><td>${ms(t.covers[i]?.all)}${t.covers[i]?.all > FRAME ? ' <b>over</b>' : ''}</td></tr>`).join('')}</table>`;
    return `<h2>World ${t.seed}: ${t.kind}, ${t.view}${t.ready ? '' : ' (not all made)'}</h2><div class="row"><figure class="flip"><img src="${t.file}" loading="lazy"><img src="${cut}" loading="lazy" class="b"><figcaption>as it is (the cut under the mouse)</figcaption></figure><figure><img src="${cut}" loading="lazy"><figcaption>the cut: the field at the vertices, two covers a border</figcaption></figure><figure class="diff"><div><img src="${t.file}" loading="lazy"><img src="${cut}" loading="lazy" class="b"></div><figcaption>their difference, four times brighter</figcaption></figure><div class="times">land ms, frame ms${times}</div></div>`;
  });
  writeFileSync(join(out, 'index.html'), `<!doctype html><meta charset="utf-8"><title>The covers' cost cut: ${name}</title><style>body{background:#111;color:#ddd;font:13px system-ui;margin:1em}h2{font-size:14px;margin:1.2em 0 .3em}.row{display:grid;grid-template-columns:1fr 1fr 1fr 15em;gap:6px}figure{margin:0}img{width:100%;display:block}figcaption{color:#999}.flip{position:relative}.flip img.b{position:absolute;top:0;left:0;opacity:0}.flip:hover img.b{opacity:1}.diff div{position:relative;isolation:isolate;filter:brightness(4)}.diff img.b{position:absolute;top:0;left:0;mix-blend-mode:difference}td,th{padding:1px 6px;text-align:right}td:first-child{text-align:left}b{color:#f86}</style><h1>The covers' cost cut, ${name}: 1600 by 900, the card's times on the same land and frames, each program twice in turn</h1>${head}${rows.join('')}`);
}
if (process.argv[2] === 'sheet') {
  const [, , , name, before = ''] = process.argv;
  const out = join(root, 'bench-results', 'land', name);
  const run = JSON.parse(readFileSync(join(out, 'index.json'), 'utf8'));
  if (run.covers) coverSheet(out, name, run.shots);
  else sheet(out, name, run.shots, before);
  console.log(join(out, 'index.html'));
  process.exit(0);
}
const [seeds = '3000', site = 'http://localhost:5184', name = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-'), before = '', check = ''] = process.argv.slice(2);
// (A run's name is a folder of bench-results/land: nothing else.)
for (const n of [name, before]) if (!/^[\w.-]*$/.test(n) || n === '.' || n === '..') throw new Error(`a run's name of letters, digits, dots and dashes: ${n}`);
const out = join(root, 'bench-results', 'land', name);
mkdirSync(out, { recursive: true });
const EDGE = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const [W, H] = [1600, 900];
// (The moment fixed, 2026-12-15 00:00 UTC: the same day and season in every run. The places' own hour: MORNING.)
const FIXED = `bare&nodebug&shot&timing&now=1797292800000&day=0&weather=clear${check === 'covers' ? '&landtrials' : ''}`;
const MORNING = 10;
/** Its views: walking on the ground, then flying. */
const GROUND = { name: 'ground', query: 'view=eyes' };
const AIR = [
  { name: '1 km up', fly: 1000, tilt: 14 },
  { name: '10 km up', fly: 10_000, tilt: 32 },
  { name: '50 km off', back: 50_000, fly: 3000, tilt: 2 },
];

const listed = spawnSync('npx.cmd', ['tsx', 'scripts/landPlaces.ts', seeds, 'json'], { cwd: join(root, 'web'), encoding: 'utf8', shell: true });
if (listed.status !== 0) throw new Error(listed.stderr);
const places = JSON.parse(listed.stdout.trim().split('\n').pop());

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const profile = mkdtempSync(join(tmpdir(), 'stargate-land-'));
const port = 9500 + Math.floor(Math.random() * 100);
const browser = spawn(EDGE, ['--headless=new', `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', `--remote-debugging-port=${port}`, `--window-size=${W},${H}`, '--use-angle=d3d11', '--ignore-gpu-blocklist', '--disable-gpu-vsync', '--disable-frame-rate-limit', 'about:blank'], { stdio: 'ignore' });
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
const errors = [];
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && waiting.has(m.id)) {
    waiting.get(m.id)(m);
    waiting.delete(m.id);
  } else if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
};
// (Each command answered within a minute, or given up: a page that hangs or a browser that closes ends the run, not freezes it.)
const send = (method, params = {}) =>
  new Promise((r, no) => {
    const i = ++id;
    const t = setTimeout(() => (waiting.delete(i), no(new Error(`${method}: no answer in 60 s`))), 60_000);
    waiting.set(i, (m) => (clearTimeout(t), r(m)));
    ws.send(JSON.stringify({ id: i, method, params }));
  });
ws.onclose = () => {
  for (const [, done] of waiting) done({ error: { message: 'the browser closed' } });
  waiting.clear();
};
const evaluate = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result?.result?.value;
await send('Runtime.enable');
await send('Page.enable');
await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });

/** Till the land round is all made (`landShot.ready`), at most so long; then a few seconds for the card's timer. */
async function settled(most = 120_000) {
  const t = Date.now();
  while (Date.now() - t < most) {
    if (await evaluate('globalThis.landShot?.ready === true')) {
      await wait(4500);
      return true;
    }
    await wait(500);
  }
  return false;
}
/** The view in each of the covers' programs (`covers`): its times, twice each in turn, and its shots in the cut's two. */
async function covered(file) {
  const kept = MODES.map(() => []);
  for (let round = 0; round < 2; round++)
    for (let m = 0; m < MODES.length; m++) {
      await evaluate(`globalThis.landShot.trial(${m})`);
      // (A few frames in the new program, its times then forgotten again: none of the last one's kept.)
      await wait(700);
      await evaluate(`globalThis.landShot.trial(${m})`);
      const t0 = Date.now();
      while (Date.now() - t0 < 15_000 && !((await evaluate('globalThis.landShot.timing?.frames ?? 0')) >= 100)) await wait(250);
      kept[m].push(JSON.parse((await evaluate('JSON.stringify(globalThis.landShot.timing)')) ?? 'null'));
      if (round === 0 && (m === 1 || m === 2)) await shoot(file.replace(/\.jpg$/, `-cover${m}.jpg`));
    }
  await evaluate('globalThis.landShot.trial(0)');
  const avg = (v) => (v.length ? v.reduce((a, b) => a + b, 0) / v.length : NaN);
  return kept.map((ts) => ({ land: avg(ts.map((t) => t?.land).filter(Number.isFinite)), all: avg(ts.map((t) => t?.all).filter(Number.isFinite)) }));
}
async function shoot(file) {
  const shot = await send('Page.captureScreenshot', { format: 'jpeg', quality: 88 });
  if (shot.result?.data) writeFileSync(join(out, file), Buffer.from(shot.result.data, 'base64'));
}
const shots = [];
const checks = {};
function cleanUp() {
  try {
    ws.close();
  } catch {}
  spawnSync('taskkill', ['/PID', String(browser.pid), '/T', '/F'], { stdio: 'ignore' });
  try {
    rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
  } catch {}
}
process.on('uncaughtException', (e) => (console.error(e), cleanUp(), process.exit(1)));
process.on('unhandledRejection', (e) => (console.error(e), cleanUp(), process.exit(1)));
for (const [seed, list] of Object.entries(places)) {
  for (const mode of ['ground', 'air']) {
    await send('Page.navigate', { url: `${site}/camera.html?seed=${seed}&${FIXED}&hour=${MORNING}&${mode === 'ground' ? GROUND.query : `fly=${AIR[0].fly}&tilt=${AIR[0].tilt}`}` });
    const atGate = await settled(180_000);
    const gate = await evaluate('JSON.stringify(globalThis.landShot ?? null)');
    // (Each place at its own morning: its hour the gate's less its longitude east of the gate over 15°, CameraTrial.tsx ShotTo.)
    const gateLongitude = JSON.parse(gate ?? 'null')?.at?.longitude ?? 0;
    const hourFor = (longitude) => MORNING + ((((longitude - gateLongitude) % 360) + 540) % 360 - 180) / 15;
    shots.push({ seed: Number(seed), kind: 'the gate', view: mode === 'ground' ? GROUND.name : AIR[0].name, file: `${seed}-gate-${mode}.jpg`, ready: atGate, shot: JSON.parse(gate ?? 'null') });
    await shoot(`${seed}-gate-${mode}.jpg`);
    if (mode === 'ground' && check === 'check') checks[seed] = { terrain: await evaluate('JSON.stringify(globalThis.compareTerrain?.())'), tiles: await evaluate(`import('/src/tuner/camera/tileCompare.ts').then((m) => m.compareTiles(${seed})).then((r) => JSON.stringify(r))`) };
    for (const p of list) {
      for (const view of mode === 'ground' ? [GROUND] : AIR) {
        await evaluate(`globalThis.landShot.go(${JSON.stringify({ latitude: p.latitude, longitude: p.longitude, back: view.back, fly: view.fly, tilt: view.tilt, hour: hourFor(p.longitude) })})`);
        const ready = await settled();
        const file = `${seed}-${p.kind.replace(/\W+/g, '-')}-${view.name.replace(/\W+/g, '-')}.jpg`;
        await shoot(file);
        shots.push({ seed: Number(seed), kind: p.kind, view: view.name, file, ready, latitude: p.latitude, longitude: p.longitude, shot: JSON.parse((await evaluate('JSON.stringify(globalThis.landShot ?? null)')) ?? 'null') });
        if (check === 'covers' && ready) shots.at(-1).covers = await covered(file);
        console.log(seed, p.kind.padEnd(24), view.name.padEnd(10), ready ? '' : 'not all made', shots.at(-1).shot?.timing?.all?.toFixed?.(2) ?? '', 'ms', shots.at(-1).covers ? `land ${shots.at(-1).covers.map((c) => c.land.toFixed(2)).join(' / ')}` : '');
      }
    }
  }
}
writeFileSync(join(out, 'index.json'), JSON.stringify({ seeds, site, covers: check === 'covers', shots, checks, errors: [...new Set(errors)].slice(0, 30) }, null, 1));
if (check === 'covers') coverSheet(out, name, shots);
else sheet(out, name, shots, before);
console.log(`${shots.length} shots in ${out}`);
if (errors.length) console.log('page errors:', [...new Set(errors)].slice(0, 5));
cleanUp();
await wait(1500);
try {
  rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
} catch {}
process.exit(0);
