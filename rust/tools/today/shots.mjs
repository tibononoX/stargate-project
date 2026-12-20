// Pictures of today's game at its views with more than the land drawn: its trees (`trees.rgba`), or all it draws (`all.rgba`), beside the bare one a view is
// written out with (writeOut.mjs). From the root, a dev server of today's game running:
//   $env:STARGATE_DEV_APP = '<the Dev app>'; node rust/tools/today/shots.mjs http://localhost:5191 [ground,1km: all that are written out] [trees,all]
import { createServer } from 'node:http';
import { createWriteStream, existsSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { VIEWS, openGame, wait } from './game.mjs';

const [at = 'http://localhost:5191', which = 'all', withs = 'trees,all', out = 'rust/worlds'] = process.argv.slice(2);
const views = which === 'all' ? readdirSync(out).filter((v) => v in VIEWS && existsSync(join(out, v, 'frame.json'))) : which.split(',');
let dir = '';
const server = createServer((q, r) => {
  const name = decodeURIComponent(q.url.slice(1));
  if (q.method !== 'POST' || !/^[\w.-]+$/.test(name)) return void r.writeHead(400).end();
  q.pipe(createWriteStream(join(dir, name))).on('finish', () => r.writeHead(204).end());
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const to = `http://127.0.0.1:${server.address().port}`;
const game = await openGame({ at, who: 'Rust trial, pictures', size: [2560, 1440] });
try {
  for (const view of views) {
    const t = Date.now();
    await game.go(view);
    // (Its trees' pictures are made one a beat as they come near: forest.ts NEAR_LAYERS.)
    await wait(8000);
    dir = resolve(out, view);
    for (const w of withs.split(',')) {
      await game.evaluate(`writeOut.shot(${JSON.stringify(to)}, ${JSON.stringify(`${w}.rgba`)}, ${JSON.stringify(w)})`);
      for (let i = 0; i < 120 && !(await game.evaluate('writeOut.done')); i++) await wait(250);
      if (!(await game.evaluate('writeOut.done'))) throw new Error(`${view}: ${w} not written`);
    }
    console.log(`${view}: ${withs} written to ${dir}, ${((Date.now() - t) / 1000).toFixed(0)} s`);
    // (The forest's programs' own texts, once: worlds/places/, for modules.mjs.)
    if (view === views[0]) {
      dir = resolve(out, 'places');
      console.log('the forest:', await game.evaluate(`writeOut.forest(${JSON.stringify(to)}).then((t) => t.join(' '))`));
      console.log('the things and the grass:', await game.evaluate(`writeOut.things(${JSON.stringify(to)}).then((t) => t.join(' '))`));
    }
  }
} finally {
  if (game.errors.length) console.log('the page said:', [...new Set(game.errors)].slice(0, 8).join('\n'));
  await game.close();
  server.close();
}
