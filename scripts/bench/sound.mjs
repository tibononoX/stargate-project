// What the soundscape costs (web/src/tuner/soundBench.ts), in a browser of its own: headless, a throwaway profile.
// The web's dev server must be running. Prints each scene's share of one core, the page's work, the memory.
//   node scripts/bench/sound.mjs firefox http://localhost:5180 "parts&scenes=jungle storm,lava rain"
//   node scripts/bench/sound.mjs edge
import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const BROWSERS = {
  firefox: 'C:/Program Files/Mozilla Firefox/firefox.exe',
  floorp: 'C:/Program Files/Ablaze Floorp/floorp.exe',
  edge: 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
};
const [name = 'firefox', site = 'http://localhost:5180', query = ''] = process.argv.slice(2);
const exe = BROWSERS[name] ?? name;
const gecko = /firefox|floorp/.test(exe);
const profile = mkdtempSync(join(tmpdir(), 'stargate-sound-'));
if (gecko) {
  writeFileSync(join(profile, 'user.js'), ['user_pref("browser.shell.checkDefaultBrowser", false);', 'user_pref("browser.aboutwelcome.enabled", false);', 'user_pref("datareporting.policy.dataSubmissionEnabled", false);', 'user_pref("app.update.enabled", false);', 'user_pref("browser.startup.page", 0);'].join('\n'));
}
const url = `${site}/soundbench.html?run&${query.replaceAll(' ', '%20')}`;
const args = gecko ? ['-headless', '-no-remote', '-wait-for-browser', '-profile', profile, url] : ['--headless=new', `--user-data-dir=${profile}`, '--no-first-run', '--no-default-browser-check', url];

const body = await new Promise((resolve, reject) => {
  const server = createServer((req, res) => {
    let text = '';
    req.on('data', (c) => (text += c));
    req.on('end', () => {
      res.writeHead(204, { 'access-control-allow-origin': '*' });
      res.end();
      if (text) finish(() => resolve(text));
    });
  }).listen(8765, '127.0.0.1');
  const browser = spawn(exe, args, { stdio: 'ignore' });
  const late = setTimeout(() => finish(() => reject(new Error('no result in 8 minutes'))), 480_000);
  // Only the browser started here, and its own children.
  function finish(then) {
    clearTimeout(late);
    server.close();
    spawnSync('taskkill', ['/PID', String(browser.pid), '/T', '/F'], { stdio: 'ignore' });
    then();
  }
});
const result = JSON.parse(body);
console.log(result.browser, 'a thunder from the worker:', result.worker);
if (result.error) console.log(result.error);
console.table(result.costs);
if (result.parts) console.table(result.parts);
// (The browser's last processes let go of its profile a moment after they are ended.)
await new Promise((done) => setTimeout(done, 1500));
try {
  rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
} catch {
  console.log(`(its profile left in ${profile})`);
}
process.exit(0);
