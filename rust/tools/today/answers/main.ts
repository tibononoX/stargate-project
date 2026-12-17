// Today's answers, written from the TypeScript at one commit, for the Rust to be held to (docs/rust-plan/05): rust/answers/, kept out of the repository (it is
// large), made again by this:
//   npx tsx --conditions=development rust/tools/today/answers/main.ts [seeds: 1000] [folder: rust/answers] [--no-places]
import { execFileSync, spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { dialled } from './dial.ts';
import { facts, STORED, sums } from './facts.ts';
import { map, WHOLE } from './maps.ts';
import { more } from './more.ts';
import { Out } from './out.ts';
import { trees } from './trees.ts';

/** Today's game as the Rust is held to it. Its rules changed since: nothing is written. */
export const COMMIT = '0f9e809b76d2ca0af1520a8f846ebdb219740b72';
/** A world with air, one with craters. */
const KEPT = [3000, 107];
const RULES = ['packages/shared/src', 'web/src'];

const top = resolve(import.meta.dirname, '../../../..');
const [first = '1000', folder = 'rust/answers', seed] = process.argv.slice(2);

if (first === 'world') {
  // (A process a world: the page's world is read from its address as the modules load.)
  (globalThis as { location?: unknown }).location = { search: `?seed=${seed}`, href: `http://localhost/?seed=${seed}` };
  const { samples } = await import('./samples.ts');
  const { rules } = await import('./rules.ts');
  samples(new Out(folder));
  rules(new Out(folder), 4000);
  // (A few kept in the repository, for the tests where the rest is not: GitHub's.)
  if (KEPT.includes(Number(seed))) rules(new Out(join(top, 'rust/world/tests/given/today')), 300);
} else {
  const changed = spawnSync('git', ['diff', '--stat', COMMIT, '--', ...RULES], { cwd: top, encoding: 'utf8' }).stdout.trim();
  if (changed) throw new Error(`the rules are not those of ${COMMIT}:\n${changed}`);
  const out = new Out(resolve(top, folder));
  const from = performance.now();
  const done = (what: string) => console.log(`${((performance.now() - from) / 1000).toFixed(0)} s: ${what}`);
  sums(out);
  sums(new Out(join(top, 'rust/base/tests/given')));
  dialled(out);
  facts(out, Number(first));
  more(out, Math.min(300, Number(first)));
  done(`the facts of ${first} seeds`);
  trees(out, 60);
  done('the plants of 60 worlds and more');
  for (const s of STORED) map(out, s);
  map(out, STORED[0]!, WHOLE);
  done(`the maps of ${STORED.length} worlds`);
  if (process.argv.includes('--no-places')) process.exit();
  for (const s of STORED) execFileSync(process.execPath, [...process.execArgv, import.meta.filename, 'world', out.folder, String(s)], { cwd: top, stdio: 'inherit' });
  done('their places');
  writeFileSync(join(out.folder, 'from.txt'), `${COMMIT}\n${process.version} ${process.arch}\n`);
}
