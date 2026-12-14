// What the soundscape costs (web/src/tuner/soundBench.ts), in a browser of its own: headless, a throwaway profile.
// The web's dev server must be running. Prints each scene's share of one core, the page's work, the memory.
//   node scripts/bench/sound.mjs firefox http://localhost:5180 "parts&scenes=jungle storm,lava rain"
//   node scripts/bench/sound.mjs edge
import { createServer } from 'node:http';
import { BROWSERS, launchBrowser } from './browser.mjs';

const [name = 'firefox', site = 'http://localhost:5180', query = ''] = process.argv.slice(2);
const exe = BROWSERS[name] ?? name;
const gecko = /firefox|floorp/.test(exe);
const url = `${site}/soundbench.html?run&${query.replaceAll(' ', '%20')}`;
// (Its throwaway profile made, and taken away with it however this ends, by browser.mjs: the old ones swept first.)
const args = gecko ? ['-headless', '-wait-for-browser', url] : ['--headless=new', url];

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
  const { close } = launchBrowser({ name: 'stargate-sound', exe, args });
  const late = setTimeout(() => finish(() => reject(new Error('no result in 8 minutes'))), 480_000);
  // Only the browser started here, and its own children.
  function finish(then) {
    clearTimeout(late);
    server.close();
    close();
    then();
  }
});
const result = JSON.parse(body);
console.log(result.browser, 'a thunder from the worker:', result.worker);
if (result.error) console.log(result.error);
console.table(result.costs);
if (result.parts) console.table(result.parts);
process.exit(0);
