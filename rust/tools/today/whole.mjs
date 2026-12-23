// Today's views made wholly by the Rust program, from a world's seed, a place and an hour, and compared (compare.mjs). From rust/, desk built:
//   node tools/today/whole.mjs 1km,37km [--vulkan ...: told on to desk]
// With its trees, compared with today's taken with its trees where there is one (shots.mjs); `--bare`: its land alone, its woods' colours from afar a
// view's, compared with today's taken bare.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const [which = 'all', ...more] = process.argv.slice(2);
const views = which === 'all' ? readdirSync(join(root, 'worlds')).filter((v) => existsSync(join(root, 'worlds', v, 'card/view.txt'))) : which.split(',');
for (const view of views) {
  const frame = JSON.parse(readFileSync(join(root, 'worlds', view, 'frame.json'), 'utf8'));
  const of = (n) => frame.draws.map((d) => d.uniforms[n]).find((u) => u).v;
  const url = new URL(frame.url).searchParams;
  // (How it looks, by how its pieces were seen: packet::eye `of`.)
  const see = of('u_see');
  const back = [3, 7, 11].map((k) => -see[k]);
  const wide = 1 / Math.hypot(see[0], see[4], see[8]);
  const deg = (v) => (v * 180) / Math.PI;
  const [x, y, z] = of('u_eyeAt');
  const world = `${url.get('seed') ?? 3000}${url.has('body') ? `,${url.get('body')}` : ''}`;
  // (Its gate where today's stood, where today's answers say: ours may be drawn elsewhere, a cell on a hair of a limit judged otherwise.)
  const places = join(root, 'answers/places', `${url.get('seed') ?? 3000}.jsonl`);
  const stood = !url.has('body') && existsSync(places) ? JSON.parse(readFileSync(places, 'utf8').split('\n')[0]).place : null;
  const args = [`--world=${world}`, ...(stood ? [`--gate=${[...stood.up, stood.facing].join(',')}`] : []), `--from=${[x, z, y, deg(Math.atan2(back[0], back[2])), deg(Math.asin(Math.max(-1, Math.min(1, back[1]))))].join(',')}`, `--hour=${url.get('hour') ?? 10}`, `--now=${url.get('now')}`, `--wide=${wide}`, '--clear', ...(frame.aurora ? [`--lights=${frame.aurora.u_time.join(',')}`] : []), ...(frame.draws.some((d) => d.uniforms.u_sunsee) ? [`--sunmap=${(1 / Math.hypot(...[0, 4, 8].map((k) => of('u_sunsee')[k])) / 1.1).toFixed(3)}`] : []), ...(more.includes('--bare') ? [`--crowns=${existsSync(join(root, 'worlds', view, 'card/view.txt')) ? view : '1km'}`] : []), `--size=${frame.size.join('x')}`, `--shot=out/${view}-whole.rgba`, ...more];
  const done = spawnSync(join(root, 'target/release/desk.exe'), args, { cwd: root, encoding: 'utf8' });
  // (What the game itself said, the lines holding a word: `SAID=word node whole.mjs ...`; their first and their last three.)
  if (process.env.SAID) console.log(((l) => [...l.slice(0, 1), ...l.slice(-3)])(done.stderr.split('\n').filter((l) => l.includes(process.env.SAID))).join('\n'));
  if (done.status !== 0) console.log(`${view}: ${(done.stderr || done.stdout).slice(0, 600)}`);
  else {
    console.log(done.stdout.split('\n').filter((l) => /all of it|^land|^  [a-z]+ .* ms/.test(l)).join('; '));
    console.log(spawnSync(process.execPath, [join(import.meta.dirname, 'compare.mjs'), view, join(root, `out/${view}-whole.rgba`), ...(!more.includes('--bare') && existsSync(join(root, 'worlds', view, 'trees.rgba')) ? ['trees.rgba'] : [])], { encoding: 'utf8' }).stdout.trim());
  }
}
