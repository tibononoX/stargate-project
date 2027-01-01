// The game in a page, opened once in a browser of its own and given orders, then closed (rust/docs/systems/the-page.md): what `drive.mjs` is to desk.
//   node tools/page.mjs <built page> <out> [--address="world=3000&hour=10"] [--size=1600x900] [--port=8099] [--exe=edge] [--seen] [--driven] [--pads] [--lock] orders...
//   <built page>: its folder, served by itself; or the address of a site that gives it (http://localhost:8000/galaxy/play)
//   node tools/page.mjs --to=<out> orders...   more of them to one that is at its order 'more', answered here
// In a turn: node F:/devWeb/stargate-react/scripts/turn.mjs --who=<you> --kind=pictures --for="..." -- node tools/page.mjs ...
// Orders, each in quotes, done in turn:
//   'wait playing 300'  till it draws its first frames, so many s at most; 'wait ready 600' till its loading screen is over; 'wait 5' seconds
//   'reload'            the page opened again in the same browser: a second visit; 'away 10' left for so many s first, all it held let go of
//   'until <js>'        waited for, five minutes at most
//   'beside'            another window of the same browser, drawing; asked again: its longest wait between two frames since
//   'left'              the page left for an empty one: how long till the browser has let go of it, how much of that its card's process worked; 'back' to it
//   'trace on', 'trace off a'  what the browser's own processes do between the two (its compiling of shaders): in <out>/a.txt, by name
//   'trace on page'     the page's own threads with them (its Workers' start, its scripts, what it lets go of), each long one told by its time too
//   'key KeyW 3'        a key held so many s (a KeyboardEvent's code); 'tap Escape'; 'click 800 450'; 'move 200 0' the mouse, by so many pixels
//   'shot a.png'        the page's picture, in <out>
//   'frames <s>'        so many s counted, in a timing alone: frames a second, the longest, those over 25 and 50 ms, the page's own title
//   'told'              its title, what it holds in memory, what was downloaded, when it began to play
//   'profile 10 a'      so many s through the browser's profiler: where the page's thread went, by function, in <out>/a.txt
//   'hands 10 b'        the same of the threads that do its work, all of them together, in <out>/b.txt
//   'shaders a.json'    all the shaders and pipelines it asked the browser for, as asked, in <out> (opened with --keep-shaders)
//   'eval <js>'         asked of the page
//   'do sit "the pilot's seat"'   an order as a driven copy of desk takes them (docs/recipes/driving-an-open-copy.md): --driven, and a page built with
//                       it (tools/web.mjs --driven). It then hears neither key nor mouse but by them, and is silent
//   'more 300'          left open for others, sent by --to, till 'close' or so many s without any
//   'busy'              how busy the computer's threads were since the last time it was asked, whoever kept them so
// It holds itself, its browser with it, after all else on the computer, one thread in twenty left free, one at least (the owner, 2026-12-23: "don't take ALL
// the power, like leave 5% or something"). --threads=8: to so many, the page told that the computer has no more.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { launchBrowser } from '../../scripts/bench/browser.mjs';

const args = process.argv.slice(2);
const option = (name, or) => (args.find((a) => a.startsWith(`--${name}=`)) ?? `--${name}=${or}`).slice(name.length + 3);
const to = option('to', '');
if (to) {
  // (Written whole under another name first, as `drive.mjs` does.)
  const name = join(resolve(to), `${Date.now()}-${process.pid}`);
  writeFileSync(`${name}.new`, JSON.stringify(args.filter((a) => !a.startsWith('--to='))));
  renameSync(`${name}.new`, `${name}.orders`);
  const until = Date.now() + 110_000;
  while (!existsSync(`${name}.answer`)) {
    if (Date.now() > until) { console.log(`no answer yet: it will be ${name}.answer`); process.exit(3); }
    await new Promise((r) => setTimeout(r, 50));
  }
  const answer = readFileSync(`${name}.answer`, 'utf8');
  console.log(answer);
  process.exit(/^ *[\d.]+ s  stopped/m.test(answer) ? 1 : 0);
}
const [built, out, ...orders] = args.filter((a) => !a.startsWith('--'));
const [wide, tall] = option('size', '1600x900').split('x').map(Number);
const port = Number(option('port', '8099'));
const seen = args.includes('--seen');
mkdirSync(out, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const began = Date.now();
let answer = null;
const say = (text) => {
  const line = `${((Date.now() - began) / 1000).toFixed(1).padStart(7)} s  ${text}`;
  console.log(line);
  answer?.push(line);
};

const threads = Number(option('threads', cpus().length - Math.ceil(cpus().length / 20)));
const holds = `$p = Get-Process -Id ${process.pid}; $p.ProcessorAffinity = [int64]$p.ProcessorAffinity -band ${2 ** threads - 1}; $p.PriorityClass = 'BelowNormal'`;
if (process.platform === 'win32' && spawnSync('powershell.exe', ['-NoProfile', '-Command', holds], { windowsHide: true }).status !== 0) throw new Error('it could not be held to its threads');

/** How busy the computer's threads are, a second at a time, in hundredths. */
const spent = () => cpus().reduce(([idle, all], c) => [idle + c.times.idle, all + Object.values(c.times).reduce((a, b) => a + b, 0)], [0, 0]);
let [was, seconds] = [spent(), []];
setInterval(() => {
  const now = spent();
  seconds.push(100 * (1 - (now[0] - was[0]) / Math.max(now[1] - was[1], 1)));
  was = now;
}, 1000).unref();

const given = /^https?:/.test(built);
const server = given ? null : spawn(process.execPath, [fileURLToPath(new URL('../site/page/serve.mjs', import.meta.url)), resolve(built), String(port)], { stdio: 'ignore' });
process.on('exit', () => server?.kill());
const address = `${given ? built : `http://localhost:${port}/`}?play&${option('address', 'world=3000&hour=10&quiet')}${args.includes('--driven') ? '&drive=page' : ''}`;
const debug = port + 1;
const flags = [`--remote-debugging-port=${debug}`, `--window-size=${wide},${tall}`, '--mute-audio', '--force-device-scale-factor=1', '--disable-background-timer-throttling', '--disable-renderer-backgrounding', '--disable-backgrounding-occluded-windows'];
const { browser, close } = launchBrowser({ name: 'stargate-page', exe: option('exe', 'edge'), args: [...(seen ? [] : ['--headless=new']), ...flags, 'about:blank'] });

/** The browser's page, by its debugging protocol. */
async function opened() {
  for (let k = 0; k < 100; k++) {
    const list = await fetch(`http://127.0.0.1:${debug}/json/list`).then((r) => r.json()).catch(() => []);
    const page = list.find((t) => t.type === 'page');
    if (page) return new WebSocket(page.webSocketDebuggerUrl);
    await sleep(200);
  }
  throw new Error('the browser did not open');
}
const socket = await opened();
await new Promise((r) => { socket.onopen = r; });
let last = 0;
let [ready, navigated] = [0, Date.now()];
const traced = [];
const hands = [];
let tracing = () => {};
const waits = new Map();
socket.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id) {
    waits.get(d.id)?.(d);
    waits.delete(d.id);
  } else if (d.method === 'Runtime.consoleAPICalled') {
    const text = d.params.args.map((a) => a.value ?? a.description ?? '').join(' ');
    if (d.params.type === 'error' || d.params.type === 'warning') say(`console ${d.params.type}: ${text.slice(0, 900)}`);
    if (/^all of it in round the eye/.test(text)) { ready = Date.now(); say(text.slice(0, 4000)); }
    // (LOOK: what a build made to look for a fault tells.)
    if (/^(waits, |LOOK )/.test(text)) say(text);
  } else if (d.method === 'Tracing.dataCollected') {
    for (const e of d.params.value) if (e.ph === 'X' || e.ph === 'M') traced.push(e);
  } else if (d.method === 'Tracing.tracingComplete') {
    tracing();
  } else if (d.method === 'Runtime.exceptionThrown') {
    say(`thrown: ${(d.params.exceptionDetails.exception?.description ?? d.params.exceptionDetails.text).slice(0, 1800)}`);
  } else if (d.method === 'Target.attachedToTarget') {
    if (/hand\.js/.test(d.params.targetInfo.url)) hands.push(d.params.sessionId);
  } else if (d.method === 'Inspector.targetCrashed') {
    say('the page crashed');
  }
};
const ask = (method, params = {}, sessionId) => new Promise((r, no) => {
  const id = ++last;
  waits.set(id, (d) => (d.error ? no(new Error(`${method}: ${d.error.message}`)) : r(d.result)));
  socket.send(JSON.stringify({ id, method, params, sessionId }));
});
const evaluated = async (js) => (await ask('Runtime.evaluate', { expression: js, awaitPromise: true, returnByValue: true })).result.value;

// (Its frames as the page has them, and its titles, each with its time: kept from before the game's own code runs.)
const WATCH = `window.watched = { frames: [], titles: [] };
(() => { let was = performance.now(); const on = (t) => { window.watched.frames.push([t, t - was]); if (window.watched.frames.length > 40000) window.watched.frames.shift(); was = t; requestAnimationFrame(on); }; requestAnimationFrame(on);
addEventListener('DOMContentLoaded', () => new MutationObserver(() => window.watched.titles.push([performance.now(), document.title])).observe(document.querySelector('title'), { childList: true }));
// (Why the browser refuses a shader, and the line: its own error says neither.)
const was_ = GPUDevice.prototype.createShaderModule; GPUDevice.prototype.createShaderModule = function (d) { const made = was_.call(this, d);
  made.getCompilationInfo().then((i) => i.messages.filter((m) => m.type === 'error').forEach((m) => console.error(d.label + ', line ' + m.lineNum + ': ' + m.message + ': ' + d.code.split('\\n')[m.lineNum - 1]?.trim().slice(0, 300)))); return made; }; })();`;

// (The computer's own controllers reach a page with no window too, and turned its view: left out, unless --pads. And such a page is never given the mouse:
// --lock has it answered as a browser does, held once asked for and let go of by 'eval document.exitPointerLock()', as Esc does in a window.)
const APART = `${args.includes('--pads') ? '' : 'navigator.getGamepads = () => [];'}${args.includes('--lock') ? `(() => { let held = null;
const told = () => setTimeout(() => document.dispatchEvent(new Event('pointerlockchange')));
Object.defineProperty(Document.prototype, 'pointerLockElement', { get: () => held });
Element.prototype.requestPointerLock = function () { held = this; told(); return Promise.resolve(); };
Document.prototype.exitPointerLock = function () { held = null; told(); }; })();` : ''}`;

// (What it asks the browser to compile, kept as asked: --keep-shaders. Each thing by its place in its list; a text once.)
const KEEP = `window.asked = { layouts: [], sets: [], texts: [], modules: [], render: [], compute: [] };
(() => { const [at, texts, p] = [new WeakMap(), new Map(), GPUDevice.prototype];
const plain = (d) => JSON.parse(JSON.stringify(d));
const keep = (name, list, of) => { const was = p[name]; p[name] = function (d) { const made = was.call(this, d); at.set(made, window.asked[list].push(of(d)) - 1); return made; }; };
const text = (code) => { if (!texts.has(code)) texts.set(code, window.asked.texts.push(code) - 1); return texts.get(code); };
const stage = (s) => s && { ...plain({ ...s, module: undefined }), module: at.get(s.module) };
const layout = (l) => (typeof l === 'string' ? l : at.get(l));
keep('createBindGroupLayout', 'layouts', plain);
keep('createPipelineLayout', 'sets', (d) => Array.from(d.bindGroupLayouts, (l) => (l ? at.get(l) : null)));
keep('createShaderModule', 'modules', (d) => text(d.code));
for (const how of ['', 'Async']) { keep('createRenderPipeline' + how, 'render', (d) => ({ ...plain({ ...d, layout: undefined, vertex: undefined, fragment: undefined }), layout: layout(d.layout), vertex: stage(d.vertex), fragment: stage(d.fragment) }));
keep('createComputePipeline' + how, 'compute', (d) => ({ label: d.label, layout: layout(d.layout), compute: stage(d.compute) })); } })();`;

// (What it has the card make, by kind: how many made, let go of by the browser since, destroyed by the game: --counted, in window.counted.
// Its shaders in window.compiled: the name, asked for and there at, ms. Those made at once, all else of the card's waiting: in window.atOnce, the same.)
const COUNT = `window.counted = {}; window.compiled = []; window.atOnce = []; (() => { const gone = new FinalizationRegistry((k) => { window.counted[k][1]++; });
const kinds = ['Buffer', 'Texture', 'BindGroup', 'BindGroupLayout', 'PipelineLayout', 'ShaderModule', 'RenderPipelineAsync', 'ComputePipelineAsync', 'RenderPipeline', 'ComputePipeline', 'CommandEncoder', 'QuerySet', 'Sampler'];
for (const [of, names] of [[GPUDevice.prototype, kinds.map((k) => 'create' + k)], [GPUTexture.prototype, ['createView']]]) for (const n of names) {
  const [was, c] = [of[n], window.counted[n.slice(6)] = [0, 0, 0]];
  of[n] = function (...a) { const made = was.apply(this, a); c[0]++; const see = (m) => gone.register(m, n.slice(6));
    if (made instanceof Promise) { const one = [a[0].label, Math.round(performance.now()), 0]; window.compiled.push(one); made.then((m) => { one[2] = Math.round(performance.now()); see(m); }, () => {}); } else { see(made); if (/Pipeline$/.test(n)) { const one = [a[0].label, Math.round(performance.now()), 0]; window.atOnce.push(one); this.queue.onSubmittedWorkDone().then(() => { one[2] = Math.round(performance.now()); }, () => {}); } } return made; };
}
for (const [of, k] of [[GPUBuffer.prototype, 'Buffer'], [GPUTexture.prototype, 'Texture']]) { const was = of.destroy; of.destroy = function () { window.counted[k][2]++; return was.call(this); }; } })();`;

/** How long the card's own process of the browser has worked since it began, s. */
function worked() {
  const script = `$all = Get-CimInstance Win32_Process; $mine = @(${browser.pid}); do { $n = $mine.Count; $mine = @($all | Where-Object { $mine -contains $_.ProcessId -or $mine -contains $_.ParentProcessId } | ForEach-Object { $_.ProcessId }) } while ($mine.Count -gt $n)
$all | Where-Object { $mine -contains $_.ProcessId -and $_.CommandLine -match '--type=gpu-process' } | ForEach-Object { [int](1000 * (Get-Process -Id $_.ProcessId).CPU) }`;
  return Number(spawnSync('powershell.exe', ['-NoProfile', '-Command', script], { encoding: 'utf8', windowsHide: true }).stdout.trim()) / 1000;
}

/** The memory of each of the browser's processes, and the graphics card's each has, MB (Windows' own counters). */
function memory() {
  const script = `$all = Get-CimInstance Win32_Process; $mine = @(${browser.pid}); do { $n = $mine.Count; $mine = @($all | Where-Object { $mine -contains $_.ProcessId -or $mine -contains $_.ParentProcessId } | ForEach-Object { $_.ProcessId }) } while ($mine.Count -gt $n);
$card = @{}; try { (Get-Counter '\\GPU Process Memory(*)\\Dedicated Usage' -ErrorAction Stop).CounterSamples | ForEach-Object { if ($_.InstanceName -match 'pid_(\\d+)_') { $card[[int]$Matches[1]] += $_.CookedValue } } } catch {}
$all | Where-Object { $mine -contains $_.ProcessId } | ForEach-Object { $kind = if ($_.CommandLine -match '--type=([a-z-]+)') { $Matches[1] } else { 'browser' }; $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue; if ($p) { '{0} {1:N0} MB private, {2:N0} MB of the card' -f $kind, ($p.PrivateMemorySize64 / 1MB), ($card[[int]$_.ProcessId] / 1MB) } }`;
  const told = spawnSync('powershell.exe', ['-NoProfile', '-Command', script], { encoding: 'utf8', windowsHide: true });
  return told.stdout.split(/\r?\n/).filter((l) => /^(gpu-process|renderer)/.test(l)).join('; ');
}
/** How a list of frames went, ms each. */
function frames(all) {
  // (scripts/turn.mjs says which turn it is: beside other jobs they are wrong.)
  if (process.env.STARGATE_TIMING === '0') return 'not a timing, so no frame figures: ask for the turn with --timing';
  const ms = all.map((f) => f[1]).sort((a, b) => a - b);
  const sum = ms.reduce((a, b) => a + b, 0);
  const at = (q) => ms[Math.min(ms.length - 1, Math.floor(ms.length * q))] ?? 0;
  return `${((1000 * ms.length) / sum).toFixed(1)} frames a second; half under ${at(0.5).toFixed(1)} ms, 99 in a hundred under ${at(0.99).toFixed(0)}, the longest ${at(1).toFixed(0)}; over 25 ms: ${ms.filter((m) => m > 25).length} of ${ms.length}, over 50: ${ms.filter((m) => m > 50).length}`;
}
/** The profiler's samples, one thread's or several's, summed by function, its own time, those above 0.3 %. */
function summed(...profiles) {
  const [own, whole] = [new Map(), new Map()];
  const name = (n) => (n.callFrame.functionName || '(no name)').replace(/::h[0-9a-f]{16}$/, '');
  let all = 0;
  for (const { profile } of profiles) {
    const [of, up] = [new Map(profile.nodes.map((n) => [n.id, n])), new Map()];
    for (const n of profile.nodes) for (const c of n.children ?? []) up.set(c, n.id);
    profile.samples.forEach((id, k) => {
      const took = profile.timeDeltas[k] / 1000;
      all += took;
      own.set(name(of.get(id)), (own.get(name(of.get(id))) ?? 0) + took);
      const met = new Set();
      for (let at = id; at; at = up.get(at)) met.add(name(of.get(at)));
      for (const n of met) whole.set(n, (whole.get(n) ?? 0) + took);
    });
  }
  const list = (m, most) => [...m].sort((a, b) => b[1] - a[1]).slice(0, most).map(([n, ms]) => `${ms.toFixed(0).padStart(8)} ms ${((100 * ms) / all).toFixed(1).padStart(5)} %  ${n}`).join('\n');
  return `${all.toFixed(0)} ms\n\nIts own time:\n${list(own, 70)}\n\nWith all it calls:\n${list(whole, 160)}\n`;
}

/** The trace's events, summed by process, thread and name: how many, how long in all, the longest, when the first began and the last ended (s). */
// What a page's own threads are told by, for 'trace on page'.
const PAGE = ['toplevel', 'v8', 'v8.wasm', 'disabled-by-default-v8.gc', 'blink', 'loading', 'navigation', 'worker', 'devtools.timeline', 'base'];
function ofTrace() {
  const [processes, threads, by] = [new Map(), new Map(), new Map()];
  for (const e of traced.filter((e) => e.ph === 'M')) {
    if (e.name === 'process_name') processes.set(e.pid, e.args.name);
    if (e.name === 'thread_name') threads.set(`${e.pid} ${e.tid}`, e.args.name);
  }
  const events = traced.filter((e) => e.ph === 'X');
  const from = events.reduce((m, e) => Math.min(m, e.ts), Infinity);
  for (const e of events) {
    const k = `${processes.get(e.pid) ?? e.pid} / ${(threads.get(`${e.pid} ${e.tid}`) ?? String(e.tid)).replace(/\d+$/, '')} / ${e.name}`;
    const s = by.get(k) ?? { n: 0, all: 0, most: 0, from: Infinity, to: 0, threads: new Set() };
    s.threads.add(e.tid);
    by.set(k, { ...s, n: s.n + 1, all: s.all + (e.dur ?? 0), most: Math.max(s.most, e.dur ?? 0), from: Math.min(s.from, e.ts - from), to: Math.max(s.to, e.ts + (e.dur ?? 0) - from) });
  }
  const s = (us) => (us / 1e6).toFixed(2).padStart(8);
  const who = (e) => `${processes.get(e.pid) ?? e.pid} ${e.pid} / ${threads.get(`${e.pid} ${e.tid}`) ?? e.tid} / ${e.name}`;
  const long = events.filter((e) => e.dur > 3e5).sort((a, b) => a.ts - b.ts).slice(0, 250);
  return `events ${events.length}\n   all s, longest s,  from s,    to s,  how many, threads, name\n${[...by].sort((a, b) => b[1].all - a[1].all).slice(0, 90).map(([k, v]) => `${s(v.all)} ${s(v.most)} ${s(v.from)} ${s(v.to)} ${String(v.n).padStart(8)} ${String(v.threads.size).padStart(4)}  ${k}`).join('\n')}\n\n\nover 0.3 s, as they began: from s, lasts s\n${long.map((e) => `${s(e.ts - from)} ${s(e.dur)}  ${who(e)}`).join('\n')}`;
}

const KEYS = { Escape: 27, Space: 32, Tab: 9, Enter: 13, ShiftLeft: 16 };
const key = (type, code) => ask('Input.dispatchKeyEvent', { type, code, key: code.startsWith('Key') ? code.slice(3).toLowerCase() : code === 'Space' ? ' ' : code, windowsVirtualKeyCode: KEYS[code] ?? code.charCodeAt(code.length - 1) });
const mouse = (type, more = {}) => ask('Input.dispatchMouseEvent', { type, x: pointer[0], y: pointer[1], ...more });
let pointer = [wide / 2, tall / 2];
// (The window beside: 'beside'.)
let other = null;
const PLAYING = '(() => { const t = window.watched.titles.filter((t) => /frames a second/.test(t[1])); return t.length ? t[0][0] : 0; })()';

const does = {
  async wait(what, most = 300) {
    if (!['playing', 'ready'].includes(what)) return sleep(Number(what) * 1000);
    const until = Date.now() + Number(most) * 1000;
    if (what === 'ready') {
      while (Date.now() < until && !ready) await sleep(200);
      if (!ready) return 'its loading screen is not over';
      return `ready, ${((ready - navigated) / 1000).toFixed(1)} s after the page was opened`;
    }
    while (Date.now() < until) {
      const [at, said] = await evaluated(`[${PLAYING}, document.getElementById('said').textContent || document.getElementById('state')?.textContent]`);
      if (at) return `playing, ${(at / 1000).toFixed(1)} s after the page was opened`;
      if (/stopped|could not|no WebGPU/.test(said ?? '')) throw new Error(said);
      await sleep(500);
    }
    throw new Error('it does not play yet');
  },
  async key(code, s) { await key('keyDown', code); await sleep(Number(s) * 1000); await key('keyUp', code); },
  async tap(code) { await key('keyDown', code); await sleep(80); await key('keyUp', code); },
  async click(x, y) { pointer = [Number(x), Number(y)]; await mouse('mouseMoved'); for (const t of ['mousePressed', 'mouseReleased']) await mouse(t, { button: 'left', clickCount: 1 }); },
  async move(x, y) { for (let k = 0; k < 20; k++) { pointer = [pointer[0] + Number(x) / 20, pointer[1] + Number(y) / 20]; await mouse('mouseMoved'); await sleep(16); } },
  // (A picture of a world is over a megabyte: a black one was taken for one, its load told as done and timed so, 2026-12-23.)
  async shot(file) {
    const picture = Buffer.from((await ask('Page.captureScreenshot', { format: 'png' })).data, 'base64');
    writeFileSync(join(out, file), picture);
    return `${join(out, file)}${picture.length < 100_000 ? `: HARDLY ANYTHING IN IT, ${picture.length} bytes` : ''}`;
  },
  async frames(s) { const from = await evaluated('performance.now()'); await sleep(Number(s) * 1000); return `${frames(await evaluated(`window.watched.frames.filter((f) => f[0] > ${from})`))}\n             ${await evaluated('document.title')}`; },
  async told() {
    const page = await evaluated(`({ title: document.title, loaded: window.loaded, started: window.started, playing: ${PLAYING}, wasm: window.game?.memory.buffer.byteLength, said: document.getElementById('said').textContent, isolated: crossOriginIsolated })`);
    return `${JSON.stringify(page)}\n             ${memory()}`;
  },
  async profile(s, name) {
    await ask('Profiler.enable');
    await ask('Profiler.setSamplingInterval', { interval: 500 });
    await ask('Profiler.start');
    await sleep(Number(s) * 1000);
    writeFileSync(join(out, `${name}.txt`), summed(await ask('Profiler.stop')));
    return join(out, `${name}.txt`);
  },
  async hands(s, name) {
    hands.length = 0;
    const attach = (autoAttach) => ask('Target.setAutoAttach', { autoAttach, waitForDebuggerOnStart: false, flatten: true });
    await attach(true);
    await sleep(500);
    const all = (method, params) => Promise.all(hands.map((h) => ask(method, params, h)));
    await all('Profiler.enable');
    await all('Profiler.setSamplingInterval', { interval: 1000 });
    await all('Profiler.start');
    await sleep(Number(s) * 1000);
    const met = await all('Profiler.stop');
    await attach(false);
    writeFileSync(join(out, `${name}.txt`), `${met.length} threads\n${summed(...met)}`);
    return join(out, `${name}.txt`);
  },
  async shaders(file) { writeFileSync(join(out, file), await evaluated('JSON.stringify(window.asked)')); return evaluated('Object.entries(window.asked).map(([k, v]) => `${v.length} ${k}`).join(", ")'); },
  async busy() {
    const all = seconds;
    seconds = [];
    const over = all.filter((v) => v > 90).length;
    return `the computer's threads, whoever kept them so: ${(all.reduce((a, b) => a + b, 0) / Math.max(all.length, 1)).toFixed(0)} % busy over ${all.length} s, ${Math.max(0, ...all).toFixed(0)} at the most, over 90 for ${over} s; this holds itself to ${threads} of ${cpus().length}`;
  },
  async reload() { [ready, navigated] = [0, Date.now()]; await ask('Page.reload'); },
  async away(s) { await ask('Page.navigate', { url: 'about:blank' }); await sleep(Number(s) * 1000); [ready, navigated] = [0, Date.now()]; await ask('Page.navigate', { url: address }); },
  async until(...js) {
    for (const from = Date.now(); Date.now() - from < 300_000; await sleep(100)) if (await evaluated(js.join(' ')).catch(() => false)) return `after ${((Date.now() - from) / 1000).toFixed(1)} s`;
    throw new Error('it did not come');
  },
  async beside() {
    if (!other) {
      const all = new WebSocket((await (await fetch(`http://127.0.0.1:${debug}/json/version`)).json()).webSocketDebuggerUrl);
      await new Promise((r) => { all.onopen = r; });
      let [n, told] = [0, new Map()];
      all.onmessage = (m) => { const d = JSON.parse(m.data); told.get(d.id)?.(d.result); };
      const tell = (method, params, sessionId) => new Promise((r) => { told.set(++n, r); all.send(JSON.stringify({ id: n, method, params, sessionId })); });
      const { targetId } = await tell('Target.createTarget', { url: 'about:blank', newWindow: true });
      const { sessionId } = await tell('Target.attachToTarget', { targetId, flatten: true });
      other = async (expression) => (await tell('Runtime.evaluate', { expression, returnByValue: true }, sessionId)).result.value;
      await other(`document.body.innerHTML = '<canvas width=400 height=300>'; window.most = 0; { const c = document.querySelector('canvas').getContext('2d'); let was = performance.now();
        const on = (t) => { window.most = Math.max(window.most, performance.now() - was); was = performance.now(); c.fillStyle = 'hsl(' + (t / 10) % 360 + ' 80% 50%)'; c.fillRect(0, 0, 400, 300); requestAnimationFrame(on); }; requestAnimationFrame(on); } 0`);
      return 'open';
    }
    return `its longest wait between two frames: ${Math.round(await other('(() => { const m = window.most; window.most = 0; return m; })()'))} ms`;
  },
  async left() {
    const [was, from] = [worked(), Date.now()];
    await ask('Page.navigate', { url: 'about:blank' });
    while ((await evaluated('location.href').catch(() => '')) !== 'about:blank') await sleep(50);
    const s = (Date.now() - from) / 1000;
    return `the browser has let go of it after ${s.toFixed(1)} s, its card's process having worked ${(worked() - was).toFixed(1)} s`;
  },
  async back() { [ready, navigated] = [0, Date.now()]; await ask('Page.navigate', { url: address }); },
  async trace(what, name) {
    if (what === 'on') {
      traced.length = 0;
      return ask('Tracing.start', { transferMode: 'ReportEvents', traceConfig: { recordMode: 'recordAsMuchAsPossible', includedCategories: ['gpu', 'gpu.dawn', 'disabled-by-default-gpu.dawn', '__metadata', ...(name === 'page' ? PAGE : [])] } }).then(() => 'on');
    }
    const whole = new Promise((r) => { tracing = r; });
    await ask('Tracing.end');
    await whole;
    writeFileSync(join(out, `${name}.txt`), ofTrace());
    return join(out, `${name}.txt`);
  },
  async do(...words) {
    const [ORDERS, ANSWER] = ['stargate-galaxy/driven.orders', 'stargate-galaxy/driven.answer'];
    await evaluated(`localStorage.removeItem('${ANSWER}'); localStorage.setItem('${ORDERS}', ${JSON.stringify(words.join(' '))})`);
    for (let k = 0; k < 6000; k++) {
      const said = await evaluated(`localStorage.getItem('${ANSWER}')`);
      if (said) {
        if (!said.startsWith('done')) throw new Error(said);
        return said.split('\n').slice(1).join('\n             ').trim();
      }
      await sleep(100);
    }
    throw new Error('no answer in ten minutes');
  },
  async more(most = 300) {
    let until = Date.now() + Number(most) * 1000;
    while (Date.now() < until) {
      const file = readdirSync(out).filter((f) => f.endsWith('.orders')).sort()[0];
      if (!file) { await sleep(50); continue; }
      const name = join(out, file.slice(0, -'.orders'.length));
      const lot = JSON.parse(readFileSync(`${name}.orders`, 'utf8'));
      rmSync(`${name}.orders`);
      answer = [];
      try {
        for (const o of lot) if (o !== 'close') await done(o);
      } catch (e) {
        say(`stopped: ${e.message}`);
        await does.shot('wrong.png').then(say, () => {});
      }
      writeFileSync(`${name}.answer.new`, answer.join('\n'));
      renameSync(`${name}.answer.new`, `${name}.answer`);
      answer = null;
      if (lot.includes('close')) return 'closed';
      until = Date.now() + Number(most) * 1000;
    }
    return `none for ${most} s`;
  },
  async eval(...js) { return JSON.stringify(await evaluated(js.join(' '))); },
};

/** One order. */
async function done(order) {
  const [what, ...more] = order.split(' ');
  if (!does[what]) throw new Error(`no such order: ${what}`);
  say(`${order}: ${(await does[what](...more)) ?? 'done'}`);
}

let wrong = 0;
try {
  for (const d of ['Page', 'Runtime', 'Inspector']) await ask(`${d}.enable`);
  // (As a window in front has: a page without the focus may not hold the mouse.)
  await ask('Emulation.setFocusEmulationEnabled', { enabled: true });
  await ask('Emulation.setDeviceMetricsOverride', { width: wide, height: tall, deviceScaleFactor: 1, mobile: false });
  await ask('Page.addScriptToEvaluateOnNewDocument', { source: WATCH + APART + (args.includes('--counted') ? COUNT : '') + (args.includes('--keep-shaders') ? KEEP : '') });
  if (args.some((a) => a.startsWith('--threads='))) await ask('Emulation.setHardwareConcurrencyOverride', { hardwareConcurrency: threads });
  await ask('Page.navigate', { url: address });
  say(address);
  for (const order of orders) await done(order);
} catch (e) {
  say(`stopped: ${e.message}`);
  await does.shot('wrong.png').then(say, () => {});
  wrong = 1;
}
close();
process.exit(wrong);
