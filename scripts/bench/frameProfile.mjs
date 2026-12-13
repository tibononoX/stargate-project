// Where a frame of Play in 3D goes on the graphics card, program by program (docs/FRAME_RATE_PLAN.md phase 0). Nothing in the game is
// changed: a script laid into the page before its own (DevTools' Page.addScriptToEvaluateOnNewDocument) times every span between two
// useProgram with the card's timer (EXT_disjoint_timer_query_webgl2, one query at a time, one after another) and names each program by
// what its sources hold (glTrial.ts's kinds by `v_kind`, the rest by the first words of their fragment shader). The game's own timer
// (`timing`) is left off: the card has one timer at a time.
// A view at the gate and one 1 km up, each size and each drawing (ANGLE on Direct3D 11 and on Vulkan) in a fresh headless Edge, through
// scripts/bench/browser.mjs; some 40 s a run. Written to bench-results/frame/<run>/profile.json. From the root:
//   node scripts/bench/frameProfile.mjs [site: http://localhost:5183] [sizes: 2560x1440,1920x1080] [drawings: vulkan,d3d11] [views: gate,1 km up]
//     [frames: 120] [run's name] [Graphics, as JSON: {"scale":0.75}; with "trial": n, the land's trial n of glTrial.ts LAND_TRIALS; a list of
//     them, each set in turn at the same view and timed, as given (put back what one changed in the next: {"relief":1,"trial":0})]
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { launchBrowser } from './browser.mjs';

const root = resolve(import.meta.dirname, '../..');
const [site = 'http://localhost:5183', sizes = '2560x1440,1920x1080', drawings = 'vulkan,d3d11', views = 'gate,1 km up', framesAsked = '120', name = `frame-${new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-')}`, graphics = ''] =
  process.argv.slice(2);
/** Play in 3D's Graphics set before timing (detail.ts), e.g. {"scale":0.75}; `trial`: one of the land's trials (glTrial.ts LAND_TRIALS); a list: each in turn. */
const asked = graphics ? JSON.parse(graphics) : {};
const VARIANTS = (Array.isArray(asked) ? asked : [asked]).map(({ trial = null, ...rest }) => ({ trial, detail: Object.keys(rest).length ? rest : null, name: JSON.stringify({ trial, ...rest }) }));
const TRIALS = VARIANTS.some((v) => v.trial !== null);
if (!/^[\w.-]+$/.test(name) || name === '.' || name === '..') throw new Error(`a run's name of letters, digits, dots and dashes: ${name}`);
const FRAMES = Number(framesAsked);
const out = join(root, 'bench-results', 'frame', name);
mkdirSync(out, { recursive: true });
// (landShots.mjs's moment and hour; the gate as Play in 3D starts.)
const FIXED = 'seed=3000&bare&nodebug&shot&quiet&now=1797292800000&day=0&weather=clear&hour=10&view=middle';
const VIEWS = { gate: '', '1 km up': '&fly=1000&tilt=14', '10 km up': '&fly=10000&tilt=32' };

/** Laid into the page before its scripts. */
const HOOK = `(() => {
  const P = WebGL2RenderingContext.prototype;
  const KINDS = ['ground', 'thing', 'person', 'stone', 'far land', 'far tree', 'grass'];
  const names = new WeakMap();
  const state = new WeakMap(); // gl -> { ext, open: { q, name } | null }
  const p = (globalThis.__frameProfile = { on: false, frames: 0, ms: {}, draws: {}, waiting: [], disjoint: 0, missing: 0 });
  function nameOf(gl, program) {
    let n = names.get(program);
    if (n) return n;
    const shaders = gl.getAttachedShaders(program) || [];
    const fs = shaders.map((s) => gl.getShaderSource(s) || '').find((src) => /out\\s+(highp\\s+|mediump\\s+)?vec4/.test(src) && !/gl_Position/.test(src)) || '';
    const all = shaders.map((s) => gl.getShaderSource(s) || '').join('\\n');
    const kind = all.match(/const int v_kind = (\\d+);/);
    if (kind) n = KINDS[Number(kind[1])] ?? 'kind ' + kind[1];
    else {
      const words = [...fs.matchAll(/uniform\\s+\\w+\\s+(u_\\w+)/g)].map((m) => m[1]).slice(0, 3);
      const comment = (fs.match(/\\/\\/\\s*([^\\n]{4,50})/) || [])[1];
      n = (words.length ? words.join(' ') : '') + (comment ? ' // ' + comment : '') || 'program';
    }
    names.set(program, n);
    return n;
  }
  function close(gl) {
    const s = state.get(gl);
    if (!s || !s.open) return;
    gl.endQuery(s.ext.TIME_ELAPSED_EXT);
    p.waiting.push({ gl, q: s.open.q, name: s.open.name });
    s.open = null;
  }
  function open(gl, name) {
    let s = state.get(gl);
    if (!s) {
      s = { ext: gl.getExtension('EXT_disjoint_timer_query_webgl2'), open: null };
      state.set(gl, s);
    }
    if (!s.ext) return void p.missing++;
    close(gl);
    const q = gl.createQuery();
    gl.beginQuery(s.ext.TIME_ELAPSED_EXT, q);
    s.open = { q, name };
  }
  const use = P.useProgram;
  P.useProgram = function (program) {
    const r = use.call(this, program);
    if (p.on && program) open(this, nameOf(this, program));
    return r;
  };
  for (const draw of ['drawArrays', 'drawElements', 'drawArraysInstanced', 'drawElementsInstanced', 'drawRangeElements']) {
    const f = P[draw];
    P[draw] = function (...a) {
      const s = state.get(this);
      if (p.on && s && s.open) p.draws[s.open.name] = (p.draws[s.open.name] || 0) + 1;
      return f.apply(this, a);
    };
  }
  /** Each frame: the spans still open closed (a span never runs into the next frame), the answers come in read. */
  const contexts = new Set();
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...rest) {
    const gl = getContext.call(this, type, ...rest);
    if (gl && type === 'webgl2') contexts.add(gl);
    return gl;
  };
  // The page's frame callbacks: their spans closed right after them (else the card's idle time till the next frame is counted).
  const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (cb) =>
    raf((t) => {
      try {
        cb(t);
      } finally {
        if (p.on) for (const gl of contexts) close(gl);
      }
    });
  function tick() {
    raf(tick);
    if (!p.on) return;
    p.frames++;
    p.waiting = p.waiting.filter(({ gl, q, name }) => {
      if (!gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE)) return true;
      const s = state.get(gl);
      if (gl.getParameter(s.ext.GPU_DISJOINT_EXT)) p.disjoint++;
      else p.ms[name] = (p.ms[name] || 0) + gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6;
      gl.deleteQuery(q);
      return false;
    });
  }
  raf(tick);
})();`;

const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const results = [];

for (const drawing of drawings.split(','))
  for (const size of sizes.split(',')) {
    const [W, H] = size.split('x').map(Number);
    if (!(W > 0 && H > 0)) throw new Error(`a size as 2560x1440: ${size}`);
    const port = 9700 + Math.floor(Math.random() * 100);
    const { close } = launchBrowser({ name: 'stargate-frame', args: ['--headless=new', `--remote-debugging-port=${port}`, `--window-size=${W},${H}`, `--use-angle=${drawing}`, '--ignore-gpu-blocklist', 'about:blank'] });
    try {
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
        if (m.id && waiting.has(m.id)) (waiting.get(m.id)(m), waiting.delete(m.id));
      };
      const send = (method, params = {}) =>
        new Promise((r, no) => {
          const i = ++id;
          const t = setTimeout(() => (waiting.delete(i), no(new Error(`${method}: no answer in 60 s`))), 60_000);
          waiting.set(i, (m) => (clearTimeout(t), r(m)));
          ws.send(JSON.stringify({ id: i, method, params }));
        });
      const evaluate = async (expression) => (await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true })).result?.result?.value;
      await send('Runtime.enable');
      await send('Page.enable');
      await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });
      await send('Page.addScriptToEvaluateOnNewDocument', { source: HOOK });
      for (const view of views.split(',')) {
        if (!(view in VIEWS)) throw new Error(`a view among ${Object.keys(VIEWS).join(', ')}: ${view}`);
        await send('Page.navigate', { url: `${site}/camera.html?${FIXED}${VIEWS[view]}${TRIALS ? '&landtrials' : ''}` });
        const t0 = Date.now();
        while (Date.now() - t0 < 180_000 && !(await evaluate('globalThis.landShot?.ready === true'))) await wait(500);
        const ready = await evaluate('globalThis.landShot?.ready === true');
        for (const { trial: TRIAL, detail: DETAIL, name: variant } of VARIANTS) {
        if (DETAIL) await evaluate(`globalThis.landShot.detail(${JSON.stringify(DETAIL)})`);
        if (TRIAL !== null) await evaluate(`globalThis.landShot.trial(${TRIAL})`);
        await wait(3000);
        await evaluate('Object.assign(globalThis.__frameProfile, { on: true, frames: 0, ms: {}, draws: {}, waiting: [], disjoint: 0 })');
        const t1 = Date.now();
        while (Date.now() - t1 < 60_000 && (await evaluate('globalThis.__frameProfile.frames')) < FRAMES) await wait(300);
        await evaluate('globalThis.__frameProfile.on = false');
        await wait(500);
        const got = JSON.parse(await evaluate('JSON.stringify(globalThis.__frameProfile)'));
        const renderer = await evaluate("(() => { const gl = document.createElement('canvas').getContext('webgl2'); const i = gl.getExtension('WEBGL_debug_renderer_info'); return gl.getParameter(i.UNMASKED_RENDERER_WEBGL); })()");
        const per = Object.entries(got.ms)
          .map(([what, ms]) => ({ what, ms: ms / got.frames, draws: (got.draws[what] ?? 0) / got.frames }))
          .sort((a, b) => b.ms - a.ms);
        const total = per.reduce((a, b) => a + b.ms, 0);
        const canvas = await evaluate("(() => { const c = document.querySelector('canvas'); return c ? c.width + ' by ' + c.height : ''; })()");
        results.push({ drawing, size, view, graphics: DETAIL, trial: TRIAL, canvas, ready, frames: got.frames, disjoint: got.disjoint, missing: got.missing, renderer, total, per });
        console.log(`\n${drawing}, ${size}${graphics ? ` ${variant}` : ''}, ${view}${ready ? '' : ' (not settled)'}: ${total.toFixed(2)} ms of the card a frame over ${got.frames} frames, canvas ${canvas}${got.disjoint ? ` (${got.disjoint} timings lost)` : ''}`);
        for (const r of per.filter((r) => r.ms >= 0.05)) console.log(`  ${r.ms.toFixed(2).padStart(6)} ms  ${r.draws.toFixed(0).padStart(4)} draws  ${r.what}`);
        }
      }
      ws.close();
    } finally {
      close();
    }
  }
writeFileSync(join(out, 'profile.json'), JSON.stringify({ site, results }, null, 1));
console.log(`\n${join(out, 'profile.json')}`);
