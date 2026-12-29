// cargo in the place of cargo, for a turn whose work is done on the laptop (the owner, 2026-12-29: "Can more jobs be able to run on the laptop? Even if it means taking both slots like a timing would?";
// docs/workflow/16-the-laptop.md). A session's script is as it was: run here, it finds this one first (`before` of scripts/laptop.mjs), and each `cargo test` or `cargo run` in it goes there with the checkout as it is
// at that moment; what it says comes back as it says it, and what it wrote in the checkout once it is over. All else that cargo is asked is done here.
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { DOUBT, SHUT, begin, cargo, cut, doubtful, isLost, laptop, loses, may, wrote } from './laptop.mjs';
import { tells } from './laptopThere.mjs';
import { treeOf } from './rustTests.mjs';
import { folder } from './turn.mjs';

/** Puts in the checkout `root` what a run there wrote in it, `[path, contents]`; not over a file changed here since it was sent, by `was` and `now`, its files' marks then and now: those, by name. */
export function putBack(root, files, was, now) {
  const kept = [];
  for (const [p, contents] of files) {
    const to = path.resolve(root, p);
    if (!to.startsWith(path.resolve(root) + path.sep) || /(^|[\\/])\.git([\\/]|$)/.test(p)) throw new Error(`outside the checkout: ${p}`);
    if (was.get(p) !== now.get(p)) { kept.push(p); continue; }
    mkdirSync(path.dirname(to), { recursive: true });
    writeFileSync(to, contents);
  }
  return kept;
}

/** Of what a run there wrote, what comes back: not what git leaves out, the game's own settings and places among it, but for the pictures of `out/`. */
export function ours(root, files) {
  if (!files.length) return files;
  let left = '';
  try {
    left = execFileSync('git', ['check-ignore', '--stdin', '-z'], { cwd: root, encoding: 'utf8', input: files.map(([p]) => p).join('\0'), stdio: ['pipe', 'pipe', 'ignore'] });
  } catch { /* none of them: its word for that is 1 */ }
  const out = new Set(left.split('\0'));
  return files.filter(([p]) => !out.has(p) || /(^|\/)out\//.test(p));
}

async function main(words) {
  const [dir, id] = [folder(), process.env.STARGATE_TICKET];
  const here = () => new Promise((done) => spawn('cargo', words, { stdio: 'inherit' }).on('error', () => done(127)).on('exit', (c) => done(c ?? 1)));
  if (!process.env.STARGATE_AWAY || !id || !['test', 'run'].includes(words[0])) return here();
  // (Lost, all of the turn is done again here: nothing more of it is begun.)
  if (isLost(dir, id)) return 1;
  const gone = (why) => { loses(dir, id, why); console.error(`[laptop] ${why}: all of it is done here`); return 1; };
  const no = may(words);
  if (no) return gone(no);
  const far = laptop(dir);
  if (!far) return gone('it was switched off');
  const root = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  if (words[0] === 'run' && path.resolve(process.cwd()) !== path.resolve(root, 'rust')) return gone('it is not run from rust/');
  const crate = words[words.findIndex((w) => w === '-p' || w === '--package') + 1];
  const tree = treeOf(root);
  try {
    await begin(far, dir, root, id, tree, execFileSync('rustc', ['-V'], { cwd: path.join(root, 'rust'), encoding: 'utf8' }).trim());
  } catch (e) {
    return gone(e.message);
  }
  const hears = tells(dir, id);
  let said = '';
  const code = await new Promise((done) => {
    const run = cargo(far, root, id, words);
    const late = setTimeout(() => run.kill(), Number(process.env.STARGATE_AWAY)); // Not an animation: a script's own wait.
    for (const [from, to] of [[run.stdout, process.stdout], [run.stderr, process.stderr]]) from.on('data', (d) => { to.write(d); said = (said + d.toString('latin1')).slice(-200_000); hears(d.toString('latin1'), crate); });
    // (What it is piped to may be over, `| head`: it goes on to its end, as cargo does.)
    process.stdout.on('error', () => {});
    run.on('error', () => done(-1));
    run.on('close', (c) => { clearTimeout(late); done(c ?? -1); });
  });
  if (code && cut(code, said, words[0] === 'run')) return gone(code === SHUT ? 'its own overview was closed' : 'it was cut off');
  if (code && (words[0] === 'test' || crate === 'desk') && doubtful(said)) return gone(DOUBT);
  try {
    const files = ours(root, await wrote(far, root));
    const kept = putBack(root, files, tree, files.length ? treeOf(root) : tree);
    if (files.length) console.error(`[laptop] ${files.length - kept.length} files it wrote there are here${kept.length ? `; changed here meanwhile, left as they are: ${kept.join(', ')}` : ''}`);
  } catch (e) {
    return gone(`what it wrote did not come back: ${e.message}`);
  }
  return code;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv.slice(2)).then((c) => process.exit(c), (e) => { console.error(e.message); process.exit(1); });
}
