// Every program today's game has made at a view, its texts written out (rust/worlds/programs/every-<n>.vert, .frag): to find those that are not the
// land's, the sky's, the forest's or the things' (the gate's, the DHD's, the event horizon's), for modules.mjs. From the root, a dev server running:
//   $env:STARGATE_DEV_APP = '<the Dev app>'; node rust/tools/today/programs.mjs http://localhost:5191 [ground]
import { createServer } from 'node:http';
import { createWriteStream, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { openGame, wait } from './game.mjs';

const [at = 'http://localhost:5191', view = 'ground', out = 'rust/worlds/programs'] = process.argv.slice(2);
const dir = resolve(out);
mkdirSync(dir, { recursive: true });
const server = createServer((q, r) => {
  const name = decodeURIComponent(q.url.slice(1));
  if (q.method !== 'POST' || !/^[\w.-]+$/.test(name)) return void r.writeHead(400).end();
  q.pipe(createWriteStream(join(dir, name))).on('finish', () => r.writeHead(204).end());
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const to = `http://127.0.0.1:${server.address().port}`;
const game = await openGame({ at, who: 'Rust trial, programs', size: [1280, 720] });
try {
  await game.go(view);
  await wait(12000);
  console.log(`${await game.evaluate(`writeOut.every(${JSON.stringify(to)})`)} programs written to ${dir}`);
} finally {
  if (game.errors.length) console.log('the page said:', [...new Set(game.errors)].slice(0, 8).join('\n'));
  await game.close();
  server.close();
}
