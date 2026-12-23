// The shaders laid out in several versions, for one start of the game to go through (`desk --tries=<folder>`, desk/src/tries.rs): what a change costs, or a part
// taken out, by its time and its picture.
//   node tools/today/tries.mjs <folder> <versions.mjs>
// versions.mjs: `export default { 'no-waves': [['world/rules/sea.wgsl', 'what is there', 'what is to be'], ...], 'as-it-was': 'HEAD~1' }`: each its changes over
// the shaders as they are here, every text there once and once only; or a commit, the shaders as they were then; or both, `{ at: 'HEAD~1', changes: [...] }`.
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const RUST = join(dirname(fileURLToPath(import.meta.url)), '../..');
const FOLDERS = ['draw/shaders', 'world/rules'];

/** `text` with each of `changes` made in it: [what is there, what is to be]. */
export function changed(text, changes, where = '') {
  const crlf = text.includes('\r\n');
  let t = text.replaceAll('\r\n', '\n');
  for (const [from, to] of changes) {
    const times = t.split(from).length - 1;
    if (times !== 1) throw new Error(`${where}: there ${times} times: ${from.slice(0, 100)}`);
    t = t.replace(from, () => to);
  }
  return crlf ? t.replaceAll('\n', '\r\n') : t;
}

function laid(to, version) {
  const { at, changes = [] } = typeof version === 'string' ? { at: version } : Array.isArray(version) ? { changes: version } : version;
  if (at) {
    const git = (...a) => execFileSync('git', a, { cwd: RUST, encoding: 'utf8', maxBuffer: 1 << 26 });
    for (const f of git('ls-tree', '-r', '--name-only', at, ...FOLDERS).split('\n').filter(Boolean)) {
      mkdirSync(dirname(join(to, f)), { recursive: true });
      writeFileSync(join(to, f), git('show', `${at}:./${f}`));
    }
  } else for (const f of FOLDERS) cpSync(join(RUST, f), join(to, f), { recursive: true });
  const by = Map.groupBy(changes, ([f]) => f);
  for (const [f, all] of by) writeFileSync(join(to, f), changed(readFileSync(join(to, f), 'utf8'), all.map(([, a, b]) => [a, b]), f));
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const [folder, versions] = process.argv.slice(2);
  if (!versions) throw new Error('node tools/today/tries.mjs <folder> <versions.mjs>');
  const all = (await import(pathToFileURL(resolve(versions)).href)).default;
  for (const [name, version] of Object.entries(all)) {
    const to = join(folder, name);
    rmSync(to, { recursive: true, force: true });
    laid(to, version);
    console.log(`${name}: laid out`);
  }
}
