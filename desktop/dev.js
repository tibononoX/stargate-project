// "Stargate 3D Dev" (main.js picks it; the owner's request, 2026-12-11): the sessions' dev servers, side by side. It finds
// every Stargate page served on this machine (a node process listening on a local port whose page is titled Stargate),
// says whose it is (the repository's main folder or one of its .claude/worktrees, and the branch there), and switches the
// window between them, keeping the page you are on (/tools/camera at first), so one feature is tried on two servers.
//
// Whose a server is: Vite serves files by their path (/@fs/...) only inside its own workspace, so the folder whose
// web/package.json it gives is its own; the main folder's gives them all, so it is asked first.
//
// Each server has its own profile (persist:dev-<port>): cookies on localhost don't tell ports apart, and two sessions'
// servers are two databases. The site (the test site, STARGATE_SITE) is in the list too, with its own.
//
// Its pages know they are in it: `StargateDev` at the end of their user agent; Play in 3D's pause menu then has "Server list", which goes to
// SERVER_LIST, caught here: this list (web/src/tuner/camera/pause.ts, DEV_APP and SERVER_LIST: a change there is a change here).
//
// Keys: F2 the list of servers, Ctrl+1 to Ctrl+9 a server, Ctrl+0 the site, F5 reload, Ctrl+H the 3D page, F11 full
// screen, F12 the developer tools.
//
// The Graphics menu (the owner's requests, 2026-12-11), each choice kept in the profile's options.json and taking effect
// at a restart: drawing WebGL through Vulkan instead of Direct3D 11 (ANGLE; its programs ready in some 50 ms where
// Direct3D's Windows compiler takes seconds; but full screen at 2560 by 1440 its pictures reach Chromium's compositor, which is
// Direct3D's, at some 43 a second where Direct3D's hold 60: docs/FRAME_RATE_PLAN.md, 2026-12-11. A trial, not for playing), and
// wiping the compiled programs main.js keeps (64 MB), to see a first start again: the folders go before Chromium opens them.
//
// `--drive` (for a Claude session to try things in it, with Chromium's --remote-debugging-port): a copy of its own beside the
// owner's, on a throwaway profile as a probe's, Vulkan with --vulkan, staying open on a server's 3D page (--at=<origin>,
// else the first found). It names the session that drives it, --who="<its title>", at the start of its window's title, so the
// owner knows whose copy is whose (the owner's rule, 2026-12-11, CLAUDE.md): none is opened without it.

import { app, BaseWindow, Menu, WebContentsView, shell } from 'electron';
import { execFile } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { promisify } from 'node:util';
import { devicesFor } from './hid.js';

const run = promisify(execFile);
const SITE = new URL(process.env.STARGATE_SITE ?? 'https://stargate-app-rebuild.dev.tibuntu.fr').origin;
const HOME = '/tools/camera';
const SCAN_MS = 4000;
const ASK_MS = 1500;
const TITLE = 'Stargate 3D Dev';
/** The word its pages see in their user agent, and the address they go to for the list of servers (web/src/tuner/camera/pause.ts). */
const DEV_APP = 'StargateDev';
const SERVER_LIST = '/__stargate-dev/servers';

const PROBE = process.argv.includes('--probe');
const DRIVE = process.argv.includes('--drive');
const AT = process.argv.find((a) => a.startsWith('--at='))?.slice(5);
/** A driven copy's: the device picked when its page asks for one, by its numbers (--hid=3344:8196; hid.js). */
const HID = DRIVE ? process.argv.find((a) => a.startsWith('--hid='))?.slice(6) : undefined;
const WHO = process.argv.find((a) => a.startsWith('--who='))?.slice(6).trim() || '';
if (DRIVE && !WHO) {
  console.error('--drive needs the driving session\'s name: --who="<its title>" (CLAUDE.md, the owner\'s rule).');
  app.exit(1);
}
let alone = true; // no other copy open on this profile

app.setName(TITLE);
if (PROBE || DRIVE) {
  // `--probe`: a throwaway profile, the servers found and the first one's 3D page printed, then quit (`--drive`: kept open).
  const throwaway = mkdtempSync(path.join(tmpdir(), 'stargate-desktop-'));
  app.setPath('userData', throwaway);
  app.on('quit', () => {
    try {
      rmSync(throwaway, { recursive: true, force: true });
    } catch {
      // Still held: site.js's probe takes it.
    }
  });
} else {
  app.setPath('userData', path.join(app.getPath('appData'), TITLE)); // apart from "Stargate 3D"'s sign-in
  if (!app.requestSingleInstanceLock()) {
    alone = false; // the one already open is shown instead (second-instance)
    app.quit();
  }
}

// The Graphics menu's choices (a probe or a driven copy takes --vulkan instead).
const OPTIONS = path.join(app.getPath('userData'), 'options.json');
function readOptions() {
  try {
    return JSON.parse(readFileSync(OPTIONS, 'utf8'));
  } catch {
    return {};
  }
}
const options = PROBE || DRIVE ? {} : readOptions();
const VULKAN = PROBE || DRIVE ? process.argv.includes('--vulkan') : options.vulkan === true;
if (VULKAN) app.commandLine.appendSwitch('use-angle', 'vulkan');
// A driven copy draws on behind the owner's window: Chromium would slow a hidden one to a frame a second.
if (DRIVE) for (const s of ['disable-renderer-backgrounding', 'disable-backgrounding-occluded-windows', 'disable-background-timer-throttling']) app.commandLine.appendSwitch(s);

/** The folders where Chromium keeps compiled programs and shaders (Dawn's for WebGPU among them). */
const GPU_CACHES = ['GPUCache', 'GrShaderCache', 'ShaderCache', 'DawnGraphiteCache', 'DawnWebGPUCache', 'GPUPersistentCache'];
if (options.wipe && alone) {
  for (const dir of GPU_CACHES) {
    try {
      rmSync(path.join(app.getPath('userData'), dir), { recursive: true, force: true });
    } catch (error) {
      console.error(`${dir} could not be cleared:`, error.message);
    }
  }
  writeFileSync(OPTIONS, JSON.stringify({ ...options, wipe: false }, null, 2));
}

/** Their size now, in MB. */
function cacheSize() {
  let bytes = 0;
  const add = (dir) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const file = path.join(dir, entry.name);
      if (entry.isDirectory()) add(file);
      else bytes += statSync(file).size;
    }
  };
  for (const dir of GPU_CACHES) {
    try {
      add(path.join(app.getPath('userData'), dir));
    } catch {
      // not made yet
    }
  }
  return (bytes / 1048576).toFixed(1);
}

/** A choice kept, then the app started again (app.relaunch starts it once this one has exited). */
function restart(change) {
  writeFileSync(OPTIONS, JSON.stringify({ ...readOptions(), ...change }, null, 2));
  app.relaunch();
  app.exit(0);
}

/**
 * The repository: STARGATE_REPO, or the folder above this app that holds packages/shared. The portable .exe (npm run
 * pack:dev) unpacks itself into a temporary folder at each start: above that is nothing of ours, so the search starts from
 * where the .exe itself is (electron-builder's PORTABLE_EXECUTABLE_DIR).
 */
function repository() {
  if (process.env.STARGATE_REPO) return path.resolve(process.env.STARGATE_REPO);
  for (let dir = process.env.PORTABLE_EXECUTABLE_DIR || app.getAppPath(); ; ) {
    if (existsSync(path.join(dir, 'packages', 'shared'))) return dir;
    const up = path.dirname(dir);
    if (up === dir) return null;
    dir = up;
  }
}
const REPO = repository();

/** The folders a server may be run from: the main one first (it answers for the others too), then the worktrees. */
function folders() {
  if (!REPO) return [];
  const trees = path.join(REPO, '.claude', 'worktrees');
  const more = existsSync(trees)
    ? readdirSync(trees, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => path.join(trees, d.name))
    : [];
  return [REPO, ...more];
}

async function ask(url) {
  try {
    const res = await fetch(url, { signal: AbortSignal.timeout(ASK_MS), redirect: 'manual' });
    return { status: res.status, text: res.status === 200 ? await res.text() : '' };
  } catch {
    return { status: 0, text: '' };
  }
}

/** The local ports node processes listen on (netstat and tasklist: no PowerShell, they answer at once). */
async function nodePorts() {
  const [net, tasks] = await Promise.all([
    run('netstat', ['-ano'], { windowsHide: true }),
    run('tasklist', ['/fo', 'csv', '/nh', '/fi', 'imagename eq node.exe'], { windowsHide: true }),
  ]);
  const node = new Set([...tasks.stdout.matchAll(/^"node\.exe","(\d+)"/gim)].map((m) => m[1]));
  const ports = new Map();
  for (const line of net.stdout.split(/\r?\n/)) {
    const m = line.match(/^\s*TCP\s+(\S+):(\d+)\s+\S+\s+LISTENING\s+(\d+)/);
    if (!m || !node.has(m[3])) continue;
    const [, host, port, pid] = m;
    if (!/^(127\.0\.0\.1|0\.0\.0\.0|\[::1?\])$/.test(host)) continue;
    if (Number(port) >= 1024) ports.set(Number(port), pid);
  }
  return ports;
}

const known = new Map(); // `${port}:${pid}` -> what it is (a server keeps its folder while its process lives)

/** What a port serves: null if not a Stargate page; else its folder and whether it is Vite's dev server. */
async function identify(port, pid) {
  const key = `${port}:${pid}`;
  if (known.has(key)) return known.get(key);
  const origin = `http://localhost:${port}`;
  const page = await ask(`${origin}/`);
  let found = null;
  if (/<title>Stargate<\/title>/i.test(page.text)) {
    const vite = page.text.includes('/@vite/client');
    let folder = null;
    if (vite) {
      // A file that exists (a missing one gets the page instead, 200), checked to be itself (JSON, not the page).
      for (const dir of folders().filter((d) => existsSync(path.join(d, 'web', 'package.json')))) {
        const file = path.join(dir, 'web', 'package.json').replaceAll('\\', '/');
        const got = await ask(`${origin}/@fs/${file}`);
        if (got.status === 200 && got.text.trimStart().startsWith('{')) {
          folder = dir;
          break;
        }
      }
    }
    found = { port, origin, vite, folder };
  }
  known.set(key, found);
  return found;
}

async function branchOf(folder) {
  if (!folder) return '';
  try {
    return (await run('git', ['-C', folder, 'branch', '--show-current'], { windowsHide: true })).stdout.trim() || 'detached';
  } catch {
    return '';
  }
}

let servers = [];
let scanning = false;

async function scan() {
  if (scanning) return;
  scanning = true;
  try {
    const ports = await nodePorts();
    for (const key of known.keys()) {
      const [port, pid] = key.split(':');
      if (ports.get(Number(port)) !== pid) known.delete(key);
    }
    const found = (await Promise.all([...ports].map(([port, pid]) => identify(port, pid)))).filter(Boolean);
    const next = await Promise.all(
      found
        .sort((a, b) => a.port - b.port)
        .map(async (s) => ({ ...s, name: nameOf(s.folder, s.vite), branch: await branchOf(s.folder) })),
    );
    if (JSON.stringify(next) !== JSON.stringify(servers)) {
      servers = next;
      menu();
      if (onList) list();
    }
  } catch (error) {
    console.error('scan:', error);
  } finally {
    scanning = false;
  }
}

function nameOf(folder, vite) {
  if (!folder) return vite ? 'another folder' : 'a built server';
  return folder === REPO ? 'main folder' : path.basename(folder);
}

function labelOf(s) {
  return `:${s.port}  ${s.name}${s.branch ? `  (${s.branch})` : ''}`;
}

// The window: one view at a time, made again for each server (its profile is chosen when it is made).

let win = null;
let view = null;
let shown = null; // the origin in the view, or 'list'
let onList = false;
let note = '';

function profileOf(origin) {
  const url = new URL(origin);
  return url.hostname === 'localhost' ? `persist:dev-${url.port}` : 'persist:site';
}

function fit() {
  if (!win || !view) return;
  const { width, height } = win.getContentBounds();
  view.setBounds({ x: 0, y: 0, width, height });
}

function place(origin) {
  if (view && shown === origin) return;
  if (view) {
    win.contentView.removeChildView(view);
    view.webContents.close();
  }
  view = new WebContentsView({
    webPreferences: { partition: origin === 'list' ? 'list' : profileOf(origin), contextIsolation: true, sandbox: true },
  });
  view.setBackgroundColor('#000000');
  win.contentView.addChildView(view);
  fit();
  shown = origin;
  wire(view.webContents);
  // (Its sticks and throttles read directly: hid.js.)
  if (origin !== 'list') devicesFor(view.webContents.session, { ours: (o) => originOf(o) !== null, window: () => win, auto: HID });
}

/** Opens an address: a server's or the site's in its own profile, anything else in the player's browser. */
function open(url) {
  const origin = originOf(url);
  if (!origin) return void shell.openExternal(url);
  onList = false;
  note = '';
  place(origin);
  view.webContents.loadURL(url);
  view.webContents.focus();
  title();
  menu();
}

/** The origin an address belongs to here: a local server, the site, or null (elsewhere). */
function originOf(url) {
  try {
    const u = new URL(url);
    if (u.origin === SITE) return SITE;
    if (u.protocol === 'http:' && ['localhost', '127.0.0.1', '[::1]'].includes(u.hostname)) return `http://localhost:${u.port || 80}`;
  } catch {
    // not an address
  }
  return null;
}

/** The same page on another server (the 3D page from the list). */
function switchTo(origin) {
  let where = HOME;
  if (!onList && view) {
    const u = new URL(view.webContents.getURL() || `${origin}${HOME}`);
    if (originOf(u.href)) where = u.pathname + u.search + u.hash;
  }
  open(origin + where);
}

function wire(wc) {
  wc.setUserAgent(`${wc.getUserAgent()} ${DEV_APP}`);
  // (A new view is made outside the old one's events: setImmediate.)
  wc.setWindowOpenHandler(({ url }) => {
    setImmediate(() => open(url));
    return { action: 'deny' };
  });
  wc.on('will-navigate', (event, url) => {
    // (The pause menu's "Server list": the list, the page left where it was, F2's.)
    if (originOf(url) && new URL(url).pathname === SERVER_LIST) {
      event.preventDefault();
      return void setImmediate(() => list(''));
    }
    if (!onList && originOf(url) === shown) return;
    event.preventDefault();
    setImmediate(() => open(url));
  });
  wc.on('page-title-updated', title);
  wc.on('did-fail-load', (_event, code, description, url, mainFrame) => {
    if (!mainFrame || code === -3 || onList) return; // -3: replaced by another load
    list(`${new URL(url).host} didn't answer (${description}): its session may have stopped its server.`);
  });
}

function title() {
  if (!win) return;
  const name = `${WHO ? `${WHO} - ` : ''}${VULKAN ? `${TITLE} (Vulkan)` : TITLE}`;
  if (onList) return win.setTitle(`${name} - servers`);
  const s = servers.find((x) => x.origin === shown);
  const where = shown === SITE ? 'the site' : s ? labelOf(s).trim() : shown;
  win.setTitle(`${name} - ${where} - ${view.webContents.getTitle()}`);
}

const escape = (text) => String(text).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

/** The list of servers, a page of its own (its links switch the window). */
function list(message = note) {
  note = message;
  onList = true;
  place('list');
  const rows = servers.map(
    (s, i) => `<a href="${s.origin}${HOME}"><b>:${s.port}</b><span>${escape(s.name)}</span><i>${escape(s.branch)}</i>
      <small>${s.vite ? 'dev server' : 'built'}${i < 9 ? ` &middot; Ctrl+${i + 1}` : ''}</small></a>`,
  );
  rows.push(`<a href="${SITE}${HOME}"><b>site</b><span>${escape(new URL(SITE).host)}</span><i></i><small>Ctrl+0</small></a>`);
  const html = `<!doctype html><meta charset="utf-8"><title>Servers</title><style>
    body{margin:0;padding:40px;background:#0b0f16;color:#cfd8e3;font:15px system-ui,sans-serif}
    h1{font-size:18px;font-weight:600;margin:0 0 6px}p{color:#8796a8;margin:0 0 24px}
    .note{color:#e8b06a}
    a{display:grid;grid-template-columns:90px 1fr 1fr 160px;gap:16px;align-items:center;padding:14px 18px;margin:0 0 8px;
      background:#141b26;border:1px solid #223047;border-radius:8px;color:inherit;text-decoration:none}
    a:hover{background:#1b2535;border-color:#3b5c8a}b{color:#7fb2ff}i{color:#9fd39f;font-style:normal}small{color:#6f7f93;text-align:right}
  </style><h1>Servers on this machine</h1>
  <p>${note ? `<span class="note">${escape(note)}</span> ` : ''}Found every ${SCAN_MS / 1000} s; F2 brings this list back.${REPO ? '' : ' (The repository was not found: set STARGATE_REPO to name the folders.)'}</p>
  ${servers.length ? '' : '<p>None running yet: a session\'s dev server shows here as soon as it starts.</p>'}${rows.join('\n')}`;
  view.webContents.loadURL(`data:text/html;charset=utf-8,${encodeURIComponent(html)}`);
  title();
  menu();
}

function menu() {
  const server = (s, i) => ({
    label: labelOf(s),
    type: 'radio',
    checked: !onList && shown === s.origin,
    accelerator: i < 9 ? `CmdOrCtrl+${i + 1}` : undefined,
    click: () => switchTo(s.origin),
  });
  const template = [
    {
      label: 'Servers',
      submenu: [
        ...(servers.length ? servers.map(server) : [{ label: 'No dev server running', enabled: false }]),
        { type: 'separator' },
        { label: `The site (${new URL(SITE).host})`, type: 'radio', checked: !onList && shown === SITE, accelerator: 'CmdOrCtrl+0', click: () => switchTo(SITE) },
        { type: 'separator' },
        { label: 'All servers', accelerator: 'F2', click: () => list('') },
        { label: 'Look again now', click: scan },
      ],
    },
    {
      label: 'View',
      submenu: [
        { label: 'Reload', accelerator: 'F5', click: () => view?.webContents.reload() },
        { label: 'Reload', accelerator: 'CmdOrCtrl+R', visible: false, click: () => view?.webContents.reload() },
        { label: 'The 3D page', accelerator: 'CmdOrCtrl+H', click: () => !onList && shown && open(shown + HOME) },
        { type: 'separator' },
        { label: 'Full screen', accelerator: 'F11', click: () => win.setFullScreen(!win.isFullScreen()) },
        { label: 'Developer tools', accelerator: 'F12', click: () => view?.webContents.toggleDevTools() },
      ],
    },
    {
      label: 'Graphics',
      submenu: [
        { label: 'Draw with Vulkan (restarts)', type: 'checkbox', checked: VULKAN, click: () => restart({ vulkan: !VULKAN }) },
        { type: 'separator' },
        { label: `Shader cache: ${cacheSize()} MB`, enabled: false },
        { label: 'Clear the shader cache (restarts)', click: () => restart({ wipe: true }) },
      ],
    },
  ];
  win?.setMenu(Menu.buildFromTemplate(template));
}

app.on('second-instance', () => {
  if (!win) return;
  if (win.isMinimized()) win.restore();
  win.focus();
});
app.on('window-all-closed', () => app.quit());

app.whenReady().then(async () => {
  win = new BaseWindow({ width: 1600, height: 900, title: WHO ? `${WHO} - ${TITLE}` : TITLE, backgroundColor: '#000000' });
  win.on('resize', fit);
  win.on('closed', () => {
    win = null;
    app.quit();
  });
  list();
  await scan();
  if (PROBE) return probe();
  if (DRIVE) {
    const at = AT ? new URL(AT).origin : servers[0]?.origin;
    if (at) switchTo(at);
    console.log(JSON.stringify({ servers: servers.map(labelOf), opened: at ?? null }));
  }
  setInterval(scan, SCAN_MS);
});

/** `--probe`: each server's 3D page in turn, the page kept from one to the next, as the menu switches. */
async function probe() {
  const seen = { repository: REPO, servers: servers.map(labelOf), opened: [] };
  for (const s of servers.slice(0, 3)) {
    switchTo(s.origin);
    await new Promise((done) => view.webContents.once('did-finish-load', done));
    const renderer = await view.webContents
      .executeJavaScript(`(() => { const gl = document.createElement('canvas').getContext('webgl2');
        const i = gl && gl.getExtension('WEBGL_debug_renderer_info'); return i ? gl.getParameter(i.UNMASKED_RENDERER_WEBGL) : 'none'; })()`)
      .catch(() => 'unknown');
    seen.opened.push({ url: view.webContents.getURL(), profile: profileOf(s.origin), title: win.getTitle(), renderer });
  }
  console.log(JSON.stringify(seen));
  app.quit();
}
