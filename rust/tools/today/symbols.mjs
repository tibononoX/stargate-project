// The picture today's game makes of a DHD's key symbols (web/src/lib/dhd/symbols.ts `symbolPicture`: a 2D canvas, the glyph font), for the Rust's to be
// held to (forms/tests/dhd_picture.rs): a byte a pixel, its rows from the top, as the card is given it, in rust/answers/dhdSymbols/<name>.bin, with
// <name>.json: its size, whose gate, and for each letter what the page measured (its box as the font tells it, where its ink is, how much it is
// scaled). Node has no canvas: a headless browser of its own is opened on a dev server of today's game, and the modules loaded in a bare page of it.
// From the root, the dev server running (cd web; npx vite --port 5193 --strictPort):
//   node rust/tools/today/symbols.mjs [http://localhost:5193] [edge|chrome] [folder: rust/answers/dhdSymbols]
import { mkdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { launchBrowser } from '../../../scripts/bench/browser.mjs';

const [at = 'http://localhost:5193', exe = 'edge', folder = 'rust/answers/dhdSymbols'] = process.argv.slice(2);
const top = resolve(import.meta.dirname, '../../..');
const PORT = 9379;
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
/** The gates whose DHDs are drawn: Earth's, and that of the world of seed 3000 (its own point of origin). */
const GATES = [
  ['earth', `({ address: 'bZEjKc', poo: 1 })`],
  ['seed3000', `gates.gateOfSeed(3000)`],
];

/** What is run in the page: the picture of a gate's keys, and what the page measures of each letter on the way (as symbolAtlas does). */
const inPage = (gate) => `(async () => {
  const shared = await import(${JSON.stringify(`/@fs/${top.replaceAll('\\', '/')}/packages/shared/src/index.ts`)});
  const [symbols, layout, state, gates] = await Promise.all(['lib/dhd/symbols.ts', 'lib/dhd/layout.ts', 'lib/state.ts', 'tuner/camera/gates.ts'].map((m) => import('/src/' + m)));
  if (![...document.fonts].some((f) => f.family === 'sg1Glyph')) {
    const font = new FontFace('sg1Glyph', 'url(/src/assets/fonts/sg1-glyphs.ttf)');
    document.fonts.add(font);
    await font.load();
  }
  const gate = ${gate};
  const keys = layout.dhdKeys(state.dhdGlyphs(shared.GLYPHS, gate));
  const all = keys.map(symbols.symbolOf);
  const canvas = await symbols.symbolPicture(all);
  const data = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
  const red = new Uint8Array(canvas.width * canvas.height).map((_, p) => data[4 * p]);
  // (The card reads its red alone, and symbols.ts solid fills a letter in its red alone: how far its green and blue are from it, for who would know.)
  let grey = 0;
  for (let p = 0; p < red.length; p++) grey = Math.max(grey, Math.abs(data[4 * p + 1] - red[p]), Math.abs(data[4 * p + 2] - red[p]), 255 - data[4 * p + 3]);
  const cell = symbols.ATLAS.cell;
  const trial = document.createElement('canvas');
  trial.width = trial.height = 2 * cell;
  const t = trial.getContext('2d', { willReadFrequently: true });
  t.font = cell + 'px sg1Glyph';
  const seen = all.map((s) => {
    if (!('letter' in s)) return s;
    const m = t.measureText(s.letter);
    t.clearRect(0, 0, 2 * cell, 2 * cell);
    t.save();
    t.translate(cell, cell);
    t.rotate((s.turn * Math.PI) / 180);
    t.fillText(s.letter, (m.actualBoundingBoxLeft - m.actualBoundingBoxRight) / 2, (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2);
    t.restore();
    const box = symbols.inkBox(t.getImageData(0, 0, 2 * cell, 2 * cell).data, 2 * cell);
    return { ...s, told: [m.actualBoundingBoxLeft, m.actualBoundingBoxRight, m.actualBoundingBoxAscent, m.actualBoundingBoxDescent], box: [box.x, box.y, box.w, box.h], by: Math.min(1.5, (0.94 * cell) / Math.max(box.w, box.h, 1)) };
  });
  let text = '';
  for (let i = 0; i < red.length; i += 0x8000) text += String.fromCharCode(...red.subarray(i, i + 0x8000));
  return JSON.stringify({ gate, wide: canvas.width, high: canvas.height, atlas: symbols.ATLAS, grey, agent: navigator.userAgent, seen, bytes: btoa(text) });
})()`;

const { close } = launchBrowser({ name: 'stargate-symbols', exe, args: ['--headless=new', `--remote-debugging-port=${PORT}`, '--force-device-scale-factor=1', 'about:blank'] });
try {
  let target;
  for (let i = 0; i < 100 && !target; i++) {
    await wait(200);
    try {
      target = (await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()).find((p) => p.type === 'page');
    } catch {}
  }
  if (!target) throw new Error('no page: the browser did not answer');
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r, no) => ((ws.onopen = r), (ws.onerror = no)));
  let id = 0;
  const waiting = new Map();
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id && waiting.has(m.id)) {
      waiting.get(m.id)(m);
      waiting.delete(m.id);
    }
  };
  const send = (method, params = {}) => new Promise((r) => (waiting.set(++id, r), ws.send(JSON.stringify({ id, method, params }))));
  await send('Page.enable');
  // (A bare page of the dev server's own: none of the game is started, its modules are only read from there.)
  await send('Page.navigate', { url: `${at}/src/assets/fonts/FONTS.txt` });
  await wait(1500);
  mkdirSync(resolve(top, folder), { recursive: true });
  for (const [name, gate] of GATES) {
    const { result } = await send('Runtime.evaluate', { expression: inPage(gate), returnByValue: true, awaitPromise: true });
    if (result?.exceptionDetails) throw new Error(`${name}: ${result.exceptionDetails.exception?.description ?? result.exceptionDetails.text}`);
    const { bytes, ...told } = JSON.parse(result.result.value);
    const raw = Buffer.from(bytes, 'base64');
    if (raw.length !== told.wide * told.high) throw new Error(`${name}: ${raw.length} bytes for ${told.wide} by ${told.high}`);
    writeFileSync(resolve(top, folder, `${name}.bin`), raw);
    writeFileSync(resolve(top, folder, `${name}.json`), JSON.stringify({ name, ...told }));
    console.log(`${name}: ${told.wide} by ${told.high}, ${told.seen.length} keys, gate ${JSON.stringify(told.gate)}, its green and blue up to ${told.grey} from its red, written to ${join(folder, name)}.bin`);
  }
  ws.close();
} finally {
  close();
}
