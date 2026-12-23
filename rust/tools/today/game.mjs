// Today's game opened in the Dev app and driven over its debugging port, for writeOut.mjs and timeGame.mjs. Only the copy opened here is ever closed.
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

export const wait = (ms) => new Promise((r) => setTimeout(r, ms));
/** The views both games are compared at: world 3000 near its gate, and its Moon c, which has no air. */
export const VIEWS = {
  '1km': 'fly=1000&tilt=14&hour=10',
  '1500m': 'fly=1500&tilt=14&hour=10',
  '2500m': 'fly=2500&tilt=14&hour=10',
  '37km': 'fly=37000&tilt=35&hour=12',
  moon: 'body=planet-3000-3-moon-3&fly=12000&tilt=35',
  // (Where one stands, by night, as the sun goes down, from space; a world without water; a cold one, locked to its sun.)
  ground: 'fly=2&tilt=4&hour=10',
  night: 'fly=1000&tilt=14&hour=1',
  dusk: 'fly=300&tilt=4&hour=18.2',
  space: 'fly=3000000&tilt=70&hour=12',
  dry: 'seed=161&fly=4000&tilt=14&hour=10',
  cold: 'seed=66&fly=1000&tilt=14&hour=10',
  // (Its own shadows, the sun low; northern lights from the ground and from over them; a giant in its sky; two suns more.)
  late: 'fly=1500&tilt=8&hour=17.2',
  aurora: 'seed=128&fly=2&tilt=-25&hour=0',
  auroras: 'seed=83&fly=900000&tilt=40&hour=0',
  giant: 'seed=82&fly=2&tilt=-20&hour=15',
  suns: 'seed=69&fly=900&tilt=4&hour=9',
  // (To be flown in: the afternoon, seen wider than the game has it, so that there is land to turn to.)
  'fly-1km': 'fly=1000&tilt=14&hour=15&fov=150',
  'fly-5km': 'fly=5000&tilt=25&hour=15&fov=150',
  'fly-37km': 'fly=37000&tilt=35&hour=15&fov=150',
};
export const address = (at, view) => `${at}/camera.html?${/seed=/.test(VIEWS[view]) ? '' : 'seed=3000&'}bare&nodebug&shot&timing&now=1797292800000&day=0&weather=clear&view=middle&${VIEWS[view]}`;

/** `inject`: whether inPage.js is put in the page first (it is not, to time it). */
export async function openGame({ app = process.env.STARGATE_DEV_APP, at, who, port = 9377, size = [2560, 1440], inject = true, flags = [] }) {
  if (!app) throw new Error('STARGATE_DEV_APP: the path of "Stargate 3D Dev.exe" (npm run pack:dev in desktop/)');
  const child = spawn(app, ['--drive', `--who=${who}`, `--at=${at}`, `--remote-debugging-port=${port}`, ...flags], { stdio: 'ignore' });
  let target;
  for (let i = 0; i < 150 && !target; i++) {
    await wait(300);
    try {
      target = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).find((t) => t.type === 'page' && t.url.startsWith(at));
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
    if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    if (m.id && waiting.has(m.id)) {
      waiting.get(m.id)(m);
      waiting.delete(m.id);
    }
  };
  const send = (method, params = {}) => new Promise((r) => (waiting.set(++id, r), ws.send(JSON.stringify({ id, method, params }))));
  const evaluate = async (expression) => {
    const { result } = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (result?.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? 'the page threw');
    return result?.result?.value;
  };
  await send('Runtime.enable');
  await send('Page.enable');
  const sized = (w, h) => send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
  await sized(...size);
  await send('Page.addScriptToEvaluateOnNewDocument', { source: inject ? readFileSync(join(resolve(import.meta.dirname), 'inPage.js'), 'utf8') : 'navigator.getGamepads = () => [];' });
  /** To a view, waited for till its land is all made and its programs there. */
  const go = async (view, most = 240_000) => {
    await send('Page.navigate', { url: address(at, view) });
    const t = Date.now();
    while (Date.now() - t < most) {
      await wait(1000);
      const now = await evaluate('JSON.stringify({ ready: globalThis.landShot?.ready, once: globalThis.landShot?.once?.() })').catch(() => null);
      // (Low down its land is not drawn once a pixel: glTrial.ts ONCE_FROM.)
      const high = Number(/fly=(\d+)/.exec(VIEWS[view])[1]) > 700;
      if (now && JSON.parse(now).ready && (!high || JSON.parse(now).once?.now?.once === 2)) return JSON.parse(now);
    }
    throw new Error(`${view}: not ready in ${most / 1000} s: ${await evaluate('JSON.stringify(globalThis.landShot?.once?.())')}`);
  };
  const close = async () => {
    ws.close();
    child.kill();
    await wait(500);
  };
  return { send, evaluate, go, close, sized, errors, pid: child.pid };
}
