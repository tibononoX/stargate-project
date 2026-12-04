// Reads a session log saved from the game (Settings > Display; web/src/lib/sessionLog.ts) and prints what it says:
// the browser, then the frames by sun and weather, minute by minute, the stalls and the events.
//   node scripts/bench/sessionlog.mjs <stargate-session-....json> [--minutes] [--snapshots]
import { readFileSync } from 'node:fs';

const [file, ...flags] = process.argv.slice(2);
if (!file) {
  console.error('usage: node scripts/bench/sessionlog.mjs <log.json> [--minutes] [--snapshots]');
  process.exit(1);
}
const log = JSON.parse(readFileSync(file, 'utf8'));
const samples = log.samples.filter((s) => s.visible);
const mean = (xs) => {
  const ok = xs.filter((x) => Number.isFinite(x));
  return ok.length ? ok.reduce((a, b) => a + b, 0) / ok.length : NaN;
};
const pct = (xs, p) => {
  const ok = xs.filter((x) => Number.isFinite(x)).sort((a, b) => a - b);
  return ok.length ? ok[Math.min(ok.length - 1, Math.floor(ok.length * p))] : NaN;
};
const f = (v, d = 1) => (Number.isFinite(v) ? v.toFixed(d) : '-');
const pad = (s, n) => String(s).padEnd(n);
const lpad = (s, n) => String(s).padStart(n);

console.log(`${log.format}  ${log.started} -> ${log.saved}  (${log.samples.length} samples, ${samples.length} visible; dropped ${JSON.stringify(log.dropped)})`);
const h = log.header;
console.log(`app: ${JSON.stringify(h.app)}`);
console.log(`browser: ${h.browser?.userAgent}  timer step ${h.browser?.timerStepMs} ms`);
console.log(`device: ${JSON.stringify(h.device)}  battery ${JSON.stringify(h.battery ?? null)}`);
console.log(`graphics: ${h.graphics ? `${h.graphics.vendor} / ${h.graphics.renderer} (hardware: ${h.graphics.hardware})` : '-'}  webgpu ${JSON.stringify(h.webgpu ?? null)}`);
console.log(`screen: ${JSON.stringify(h.screen)}`);
console.log(`media: ${JSON.stringify(h.media)}  load: ${JSON.stringify(h.load ?? null)}`);
if (h.page) console.log(`page: ${h.page.scripts} scripts, ${h.page.styleSheets} style sheets (foreign: ${h.page.foreignSheets?.join(' ') || 'none'}), React DevTools: ${JSON.stringify(h.page.reactDevTools)}, ${h.page.nodes} elements\n  html: ${h.page.html.join(' ')}\n  head: ${h.page.head.join(' ')}\n  body: ${h.page.body.join(' ')}`);

/** One line of figures for a group of samples. */
function row(label, group) {
  return [
    pad(label, 34),
    lpad(group.length, 6),
    lpad(f(mean(group.map((s) => s.fps))), 6),
    lpad(f(pct(group.map((s) => s.fps), 0.05)), 6),
    lpad(f(mean(group.map((s) => s.beats))), 6),
    lpad(f(mean(group.map((s) => s.main.mean))), 6),
    lpad(f(pct(group.map((s) => s.main.p95), 0.95)), 7),
    lpad(f(mean(group.map((s) => s.gap.max)), 0), 7),
    lpad(f(mean(group.map((s) => s.hold))), 6),
    lpad(f(mean(group.map((s) => s.beatWork))), 6),
    lpad(f(mean(group.map((s) => s.scene.ms))), 6),
    lpad(f(mean(group.map((s) => s.scene.renders))), 5),
    lpad(f(mean(group.map((s) => s.animations.held + s.animations.running)), 0), 5),
    lpad(f(mean(group.map((s) => s.nodes)), 0), 6),
  ].join(' ');
}
const HEAD = `${pad('', 34)} ${lpad('secs', 6)} ${lpad('fps', 6)} ${lpad('fps5%', 6)} ${lpad('beats', 6)} ${lpad('main', 6)} ${lpad('main95', 7)} ${lpad('gapMax', 7)} ${lpad('hold', 6)} ${lpad('beatW', 6)} ${lpad('scene', 6)} ${lpad('rend', 5)} ${lpad('anim', 5)} ${lpad('nodes', 6)}`;
console.log('\nfps: frames drawn a second; main: ms a frame on the page thread; hold/beatW/scene: ms a second (animations held to the clock, the beats\' own work, scene redraws)');

function groups(title, key) {
  const by = new Map();
  for (const s of samples) {
    const k = key(s);
    if (!by.has(k)) by.set(k, []);
    by.get(k).push(s);
  }
  console.log(`\n${title}\n${HEAD}`);
  for (const [k, g] of [...by.entries()].sort((a, b) => b[1].length - a[1].length)) console.log(row(k, g));
}
groups('By planet and sun', (s) => `#${s.planet ?? '-'} ${s.phase ?? '-'}`);
groups('By planet, sun and weather', (s) => `#${s.planet ?? '-'} ${s.phase ?? '-'} ${s.weather?.kind ?? '-'}`);
groups('By fps limit, window and focus', (s) => `${s.fpsLimit ?? 'none'} ${s.width}x${s.height}@${s.dpr} ${s.focused ? 'focus' : 'blur'}`);
groups('By open panels and gate', (s) => `${s.panels || '-'} | ${s.gate ?? '-'}`);

// What the game clock's beats cost, by name, ms a second.
const byName = new Map();
for (const s of samples) for (const [name, ms] of Object.entries(s.beatBy ?? {})) byName.set(name, [...(byName.get(name) ?? []), ms]);
console.log('\nBeat work by name (ms a second: mean, 95th percentile)');
for (const [name, list] of byName) console.log(`  ${pad(name, 20)} ${lpad(f(mean(list)), 6)} ${lpad(f(pct(list, 0.95)), 6)}`);

if (flags.includes('--minutes')) {
  console.log(`\nMinute by minute\n${HEAD.replace(pad('', 34), pad('minute  planet hour sun weather', 34))}`);
  const by = new Map();
  for (const s of samples) {
    const m = Math.floor(s.t / 60);
    if (!by.has(m)) by.set(m, []);
    by.get(m).push(s);
  }
  for (const [m, g] of by) {
    const s = g[Math.floor(g.length / 2)];
    console.log(row(`${lpad(m, 4)}  #${s.planet ?? '-'} ${f(s.hour, 1)}h ${f(s.sun, 0)}° ${s.weather?.kind ?? '-'}`, g));
  }
}

const stalls = log.events.filter((e) => e.kind === 'stall');
console.log(`\nStalls (frames ${'>'}= 150 ms): ${stalls.length}${stalls.length ? `, worst ${Math.max(...stalls.map((e) => e.ms))} ms; with a scene redraw under 100 ms before: ${stalls.filter((e) => e.sceneRenderAgo < 100).length}` : ''}`);
console.log('\nEvents');
for (const e of log.events.filter((e) => e.kind !== 'stall')) {
  const { t, kind, ...rest } = e;
  console.log(`${lpad(f(t, 0), 6)}s  ${pad(kind, 10)} ${JSON.stringify(rest)}`);
}

if (flags.includes('--snapshots')) {
  for (const snap of log.snapshots) {
    console.log(`\nSnapshot at ${f(snap.t, 0)}s (${snap.why})`);
    for (const l of snap.layers) {
      const fx = [l.filter && `filter ${l.filter}`, l.blend && `blend ${l.blend}`, l.mask && 'mask', l.animation && `anim ${l.animation}`, l.willChange && `will-change ${l.willChange}`, l.transform && 'transform'].filter(Boolean).join(', ');
      console.log(`  ${pad(l.layer || l.tag, 40)} ${lpad(`${l.width}x${l.height}`, 10)} ${lpad(l.nodes, 5)} nodes ${lpad(l.paths, 4)} paths ${lpad(l.pathChars, 7)} d  op ${l.opacity} ${fx}`);
    }
    console.log(`  animations: ${JSON.stringify(snap.animations)}`);
  }
}
