// A browser of its own for a script (a bench, a screenshot): a throwaway profile in the system's temp folder, taken down with the browser when the
// script ends, however it ends (done, an error, Ctrl+C); and the sweep of those left behind by scripts that were killed, kept two days, then gone.
// Every script that starts a browser, the repo's or a one-off one, starts it here (the owner's request, 2026-12-11: they were filling the C drive,
// half a GB each):
//   import { launchBrowser } from 'file:///F:/devWeb/stargate-react/scripts/bench/browser.mjs';
//   const { browser, profile, close } = launchBrowser({ name: 'stargate-look', args: ['--headless=new', '--remote-debugging-port=9222', url] });
//   ... ; close();   // (or nothing: it is closed on exit)
// Or only a profile, for a browser started some other way: `throwawayProfile('stargate-shot')`.
// The sweep alone, or what it would do:
//   node scripts/bench/browser.mjs sweep [--dry]
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

export const BROWSERS = {
  edge: 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  chrome: 'C:/Program Files/Google/Chrome/Application/chrome.exe',
  firefox: 'C:/Program Files/Mozilla Firefox/firefox.exe',
  floorp: 'C:/Program Files/Ablaze Floorp/floorp.exe',
};
/** What a throwaway profile's folder is called: its name, a dash, then mkdtemp's six characters (or daynight.ps1's own). */
export const PREFIXES = ['stargate-', 'gateshot-'];
/** How long one left behind is kept (ms): two days, in case it is wanted (the owner's choice). */
export const KEEP_MS = 2 * 24 * 3_600_000;
/**
 * A throwaway profile under another name, made by a script before this one (`dhdshot-`, `character-edge-`...): a name as mkdtemp makes them, a word
 * or two and six characters, and in it what a browser's profile holds (Chromium's `Local State`, Firefox's `prefs.js` or `times.json`).
 */
const MADE_NAME = /^[a-z][a-z0-9]*(?:-[a-z0-9]+)*-[A-Za-z0-9]{6}$/;
const PROFILE_FILES = ['Local State', 'prefs.js', 'times.json'];
const isThrowaway = (temp, name) => PREFIXES.some((p) => name.startsWith(p)) || (MADE_NAME.test(name) && PROFILE_FILES.some((f) => existsSync(join(temp, name, f))));

/** The command lines of the browsers running now (Windows), to leave alone the profiles they have open. */
function runningBrowsers() {
  const out = spawnSync('powershell.exe', ['-NoProfile', '-Command', "Get-CimInstance Win32_Process -Filter \"Name='msedge.exe' OR Name='chrome.exe' OR Name='firefox.exe' OR Name='floorp.exe'\" | ForEach-Object { $_.CommandLine }"], { encoding: 'utf8', windowsHide: true });
  if (out.status !== 0) return null;
  return out.stdout.toLowerCase();
}

/** When a folder was last used: the latest of its own times and of what lies directly in it (a browser writes in its profile's folders). */
function lastUsed(dir) {
  const own = statSync(dir);
  let last = Math.max(own.mtimeMs, own.birthtimeMs);
  for (const name of readdirSync(dir)) {
    try {
      const s = statSync(join(dir, name));
      last = Math.max(last, s.mtimeMs, s.birthtimeMs);
    } catch {}
  }
  return last;
}

/**
 * Takes away the throwaway profiles (PREFIXES, or MADE_NAME holding a profile) left in the temp folder over `keepMs` ago, but for any a running browser has open. Nothing is taken if the
 * running browsers can't be listed. Returns what was taken, kept, and could not be taken (a file still held).
 */
export function sweepProfiles({ keepMs = KEEP_MS, dry = false, now = Date.now(), temp = tmpdir() } = {}) {
  const result = { removed: [], kept: [], failed: [], open: [] };
  const found = readdirSync(temp, { withFileTypes: true }).filter((e) => e.isDirectory() && isThrowaway(temp, e.name));
  if (!found.length) return result;
  const running = runningBrowsers();
  if (running === null) return { ...result, kept: found.map((e) => e.name) };
  for (const { name } of found) {
    const dir = join(temp, name);
    if (running.includes(name.toLowerCase())) {
      result.open.push(name);
      continue;
    }
    let last;
    try {
      last = lastUsed(dir);
    } catch {
      continue;
    }
    if (now - last < keepMs) {
      result.kept.push(name);
      continue;
    }
    if (dry) {
      result.removed.push(name);
      continue;
    }
    try {
      rmSync(dir, { recursive: true, force: true, maxRetries: 3, retryDelay: 200 });
      result.removed.push(name);
    } catch {
      result.failed.push(name);
    }
  }
  return result;
}

const taken = new Set();
let hooked = false;
/** Everything made here taken down when the script ends: its browsers ended (with their children), then their profiles. */
function takeDownAll() {
  for (const t of [...taken]) t();
}
function hook() {
  if (hooked) return;
  hooked = true;
  process.on('exit', takeDownAll);
  // (Ctrl+C, a closed console, an error nobody caught: the same, then out.)
  for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP', 'SIGBREAK']) process.on(signal, () => process.exit(130));
  process.on('uncaughtException', (e) => {
    console.error(e);
    process.exit(1);
  });
  process.on('unhandledRejection', (e) => {
    console.error(e);
    process.exit(1);
  });
}

/** Ends a browser and its children, without waiting for it. */
const endBrowser = (child) => child.pid && child.exitCode === null && spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore', windowsHide: true });

/** Takes a profile away, giving the browser's last processes a moment to let go of it. */
function removeProfile(dir) {
  // (The browser's processes let go of their files a third of a second or so after they are ended, Edge's measured: tried again every quarter of a
  // second, ten seconds at most; waited for here, as this may run on exit, where nothing asynchronous does. rmSync's own retries gave up at once.)
  const pause = new Int32Array(new SharedArrayBuffer(4));
  for (let tries = 0; tries < 40; tries++) {
    try {
      rmSync(dir, { recursive: true, force: true });
      return;
    } catch {
      Atomics.wait(pause, 0, 0, 250);
    }
  }
  console.error(`(the browser profile ${dir} could not be taken away: the next sweep will, in two days)`);
}

/**
 * A throwaway profile, `name-XXXXXX` in the temp folder, taken away when the script ends (or by `remove()`). The old ones swept first. For Firefox
 * (`gecko`), with what keeps it quiet.
 */
export function throwawayProfile(name = 'stargate-shot', { gecko = false, sweep = true } = {}) {
  if (!PREFIXES.some((p) => `${name}-`.startsWith(p))) throw new Error(`a throwaway profile's name starts with ${PREFIXES.join(' or ')}: ${name}`);
  if (sweep) sweepProfiles();
  const dir = mkdtempSync(join(tmpdir(), `${name}-`));
  if (gecko)
    writeFileSync(join(dir, 'user.js'), ['user_pref("browser.shell.checkDefaultBrowser", false);', 'user_pref("browser.aboutwelcome.enabled", false);', 'user_pref("datareporting.policy.dataSubmissionEnabled", false);', 'user_pref("app.update.enabled", false);', 'user_pref("browser.startup.page", 0);'].join('\n'));
  hook();
  let gone = false;
  const remove = () => {
    taken.delete(remove);
    if (gone) return;
    gone = true;
    removeProfile(dir);
  };
  taken.add(remove);
  return { dir, remove };
}

/**
 * A browser of its own on a throwaway profile: `exe` a path or a name of BROWSERS (Edge by default), `args` its own (the profile's are added).
 * `close()` ends it and takes its profile away; both are done on exit if not before.
 */
export function launchBrowser({ name = 'stargate-shot', exe = 'edge', args = [], stdio = 'ignore' } = {}) {
  const path = BROWSERS[exe] ?? exe;
  const gecko = /firefox|floorp/i.test(path);
  const profile = throwawayProfile(name, { gecko });
  const own = gecko ? ['-no-remote', '-profile', profile.dir] : [`--user-data-dir=${profile.dir}`, '--no-first-run', '--no-default-browser-check'];
  const browser = spawn(path, [...own, ...args], { stdio });
  // (The script's own work says when it is done, not the browser: a script that forgets `close()` still ends, and takes it down on its way out.)
  browser.unref();
  // (Its profile taken away by `close` alone, once the browser is ended: not before, on exit, while it still holds its files.)
  taken.delete(profile.remove);
  let closed = false;
  const close = () => {
    taken.delete(close);
    if (closed) return;
    closed = true;
    endBrowser(browser);
    profile.remove();
  };
  taken.add(close);
  return { browser, profile: profile.dir, close };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href && process.argv[2] === 'sweep') {
  const dry = process.argv.includes('--dry');
  const r = sweepProfiles({ dry });
  const line = (what, list) => list.length && console.log(`${what} (${list.length}): ${list.join(', ')}`);
  line(dry ? 'would take away' : 'taken away', r.removed);
  line('kept, used within two days', r.kept);
  line('open in a running browser', r.open);
  line('could not be taken away', r.failed);
  if (!r.removed.length && !r.kept.length && !r.open.length && !r.failed.length) console.log('no throwaway browser profiles');
}
