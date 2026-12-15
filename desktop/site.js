// "Stargate 3D" (main.js picks it): Play in 3D in a window of its own (the owner's request, 2026-12-11), Electron
// showing the site's 3D game as mobile/'s Trusted Web Activity shows the site on Android. Nothing of the game is in
// here: the window loads the live page, so a push that reaches the site (GitHub builds the image, the test app
// downloads it) is in the window at its next start or F5, as in a browser (the server checks the page each time:
// app.ts serveWeb). Only this shell, and the Chromium it carries, is updated by building it again (npm run pack).
//
// The 3D is an admin tool for now (shared tools.ts, server guardTools): signed out, the site sends the window to the game,
// /play, where the owner signs in; the session's cookie appearing brings the window back to the 3D.
//
// Keys: F11 full screen, F5 or Ctrl+R reload, F12 or Ctrl+Shift+I the developer tools.
// `--probe` (npm run probe): a throwaway profile, the 3D page loaded, what the window got printed (address, WebGL2's
// renderer, WebGPU's adapter), then quit.

import { app, BrowserWindow, session, shell } from 'electron';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { devicesFor } from './hid.js';

const SITE = process.env.STARGATE_SITE ?? 'https://stargate-app-rebuild.dev.tibuntu.fr';
const ORIGIN = new URL(SITE).origin;
const GAME = new URL('/tools/camera', SITE).href;
const SESSION_COOKIE = 'sg_session'; // server/src/auth/sessions.ts
const PROBE = process.argv.includes('--probe');

// A probe never touches the real profile (where the owner's sign-in is kept): its own, taken away on quit. Chromium
// still holds some of its files then, so each probe also takes away the ones earlier probes left (named stargate-*,
// scripts/bench/browser.mjs's sweep takes them too).
let throwaway = null;
if (PROBE) {
  for (const old of readdirSync(tmpdir()).filter((name) => name.startsWith('stargate-desktop-'))) {
    try {
      rmSync(path.join(tmpdir(), old), { recursive: true, force: true });
    } catch {
      // Still held by a probe that hasn't finished closing: a later one takes it.
    }
  }
  throwaway = mkdtempSync(path.join(tmpdir(), 'stargate-desktop-'));
  app.setPath('userData', throwaway);
  app.on('quit', () => {
    try {
      rmSync(throwaway, { recursive: true, force: true });
    } catch {
      // Still held: the next probe takes it.
    }
  });
}

if (!PROBE && !app.requestSingleInstanceLock()) app.quit();

/** Whether an address is the site's own: anything else opens in the player's browser. */
function ours(url) {
  try {
    return new URL(url).origin === ORIGIN;
  } catch {
    return false;
  }
}

async function open() {
  const win = new BrowserWindow({
    width: 1600,
    height: 900,
    title: 'Stargate 3D',
    backgroundColor: '#000000',
    show: !PROBE,
    webPreferences: { contextIsolation: true, sandbox: true, nodeIntegration: false },
  });
  win.removeMenu();
  devicesFor(win.webContents.session, { ours, window: () => win });

  win.webContents.on('before-input-event', (event, input) => {
    if (input.type !== 'keyDown') return;
    const ctrl = input.control || input.meta;
    if (input.key === 'F11') win.setFullScreen(!win.isFullScreen());
    else if (input.key === 'F5' || (ctrl && input.key.toLowerCase() === 'r')) win.webContents.reload();
    else if (input.key === 'F12' || (ctrl && input.shift && input.key.toLowerCase() === 'i')) win.webContents.toggleDevTools();
    else return;
    event.preventDefault();
  });

  win.webContents.setWindowOpenHandler(({ url }) => {
    if (ours(url)) win.loadURL(url);
    else shell.openExternal(url);
    return { action: 'deny' };
  });
  win.webContents.on('will-navigate', (event, url) => {
    if (ours(url)) return;
    event.preventDefault();
    shell.openExternal(url);
  });

  // Signed in on /play: back to the 3D. Only when the session begins, so that a page of the site the owner went to on
  // purpose is left alone when the cookie is merely renewed.
  const cookies = session.defaultSession.cookies;
  let signedIn = (await cookies.get({ url: SITE, name: SESSION_COOKIE })).length > 0;
  cookies.on('changed', (_event, cookie, _cause, removed) => {
    if (cookie.name !== SESSION_COOKIE) return;
    const was = signedIn;
    signedIn = !removed;
    if (!was && signedIn && !new URL(win.webContents.getURL() || SITE).pathname.startsWith('/tools/camera')) win.loadURL(GAME);
  });

  if (PROBE) win.webContents.once('did-finish-load', () => setTimeout(() => probe(win), 3000));
  await win.loadURL(GAME);
}

/** What the window got, printed as one JSON line. */
async function probe(win) {
  const seen = await win.webContents
    .executeJavaScript(
      `(async () => {
        const gl = document.createElement('canvas').getContext('webgl2');
        const info = gl && gl.getExtension('WEBGL_debug_renderer_info');
        let gpu = 'none';
        if (navigator.gpu) {
          const a = await navigator.gpu.requestAdapter();
          gpu = a ? { vendor: a.info.vendor, architecture: a.info.architecture, description: a.info.description, features: a.features.size } : 'no adapter';
        }
        return { address: location.href, title: document.title, webgl2: gl ? (info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : 'yes') : 'none', webgpu: gpu };
      })()`,
    )
    .catch((error) => ({ error: String(error) }));
  console.log(JSON.stringify({ electron: process.versions.electron, chromium: process.versions.chrome, ...seen }));
  app.quit();
}

app.on('second-instance', () => {
  const [win] = BrowserWindow.getAllWindows();
  if (!win) return;
  if (win.isMinimized()) win.restore();
  win.focus();
});
app.on('window-all-closed', () => app.quit());
app.whenReady().then(open);
