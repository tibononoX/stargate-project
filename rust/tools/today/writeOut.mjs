// What today's game gives the card for the land at a view, written out for the Rust program (docs/WEBGPU_PLAN.md, phase 0): the shaders' texts, the numbers,
// the textures, the pieces, and the picture it makes of them. Run from the root, a dev server of the same commit running:
//   $env:STARGATE_DEV_APP = '<the Dev app>'; node rust/tools/today/writeOut.mjs http://localhost:5191 [1km,37km: all] [size: 2560x1440] [out: rust/worlds]
// Some 100 to 400 MB a view, in folders git ignores.
import { createServer } from 'node:http';
import { createWriteStream, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { VIEWS, openGame, wait } from './game.mjs';

const [at = 'http://localhost:5191', which = 'all', size = '2560x1440', out = 'rust/worlds'] = process.argv.slice(2);
const views = which === 'all' ? Object.keys(VIEWS) : which.split(',');
let dir = '';
const server = createServer((q, r) => {
  const name = decodeURIComponent(q.url.slice(1));
  if (q.method !== 'POST' || !/^[\w.-]+$/.test(name)) return void r.writeHead(400).end();
  q.pipe(createWriteStream(join(dir, name))).on('finish', () => r.writeHead(204).end());
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const to = `http://127.0.0.1:${server.address().port}`;
const game = await openGame({ at, who: 'Rust trial', size: size.split('x').map(Number) });
try {
  for (const view of views) {
    const t = Date.now();
    console.log(view, JSON.stringify(await game.go(view)));
    await wait(1500);
    dir = resolve(out, size === '2560x1440' ? view : `${view}-${size}`);
    mkdirSync(dir, { recursive: true });
    await game.evaluate(`writeOut.take(${JSON.stringify(to)})`);
    for (let i = 0; i < 240 && !(await game.evaluate('writeOut.done')); i++) await wait(500);
    if (!(await game.evaluate('writeOut.done'))) throw new Error(`${view}: not written`);
    console.log(`${view}: written to ${dir}, ${((Date.now() - t) / 1000).toFixed(0)} s`);
  }
} finally {
  if (game.errors.length) console.log('the page said:', [...new Set(game.errors)].slice(0, 8).join('\n'));
  await game.close();
  server.close();
}
