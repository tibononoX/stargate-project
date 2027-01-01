// A finished piece that is docs alone, merged into rust-conversion by its own session, with no other session asked (docs/WORKFLOW.md, 3; the owner,
// 2026-12-24, of the ways to spend fewer tokens: 50 of a day's 135 merges were docs alone).
//   node scripts/mergeDocs.mjs --say="<what it changes>"                      this folder's branch
//   node scripts/mergeDocs.mjs --branch=<name> --say="<what it changes>"      another, told finished
// It merges only what nobody has to think about: a branch whose own changes are all under docs/, that merges by itself, and leaves the docs with
// nothing wrong that was not wrong before. Where it changes the lore, the game's own copy of it (docs/lore/in-the-game.json) is made again in the same merge, so nobody has to. Anything else it leaves as it was, says why, and ends with 1: then it goes to `merging` by a note, as code does.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { check } from './docsCheck.mjs';
import { unfinished } from './workflowHook.mjs';

const TRUNK = 'rust-conversion';
/** The docs; not CLAUDE.md nor any other page at the root, which are the owner's rules; nor rust/docs, which the Rust tools hold to the code by a check of
 * their own (`tools docs --check`), run by `merging`. */
const DOCS = /^docs\//;
/** What the encyclopedia is read from, and the game's copy, which is made from it. */
const LORE = /^docs\/(LORE|LORE_TIMELINE)\.md$|^docs\/(lore|lore-planets)\/[^/]+\.md$/;
const COPY = 'docs/lore/in-the-game.json';
// (By the trunk's own reader: this script may be run from a folder on another branch.)
const makes = (docs, trunk) => execFileSync(process.execPath, [fileURLToPath(import.meta.resolve('tsx/cli')), path.join(trunk, 'scripts', 'loreInGame.mjs'), `--docs=${docs}`], { stdio: 'pipe', windowsHide: true });

/** The same tree with the game's copy made again from its own lore. `git`: in the folder, with what more its surroundings need. */
function withCopy(git, tree, make, trunk) {
  const at = mkdtempSync(path.join(os.tmpdir(), 'lore-'));
  const own = { GIT_INDEX_FILE: path.join(at, 'index') };
  try {
    git(['read-tree', tree], own);
    const lore = git(['ls-files'], own).split('\n').filter((f) => LORE.test(f));
    git(['checkout-index', `--prefix=${at.replaceAll('\\', '/')}/`, '--', ...lore], own);
    make(path.join(at, 'docs'), trunk);
    const made = git(['hash-object', '-w', '--no-filters', path.join(at, COPY)], own);
    git(['update-index', '--add', '--cacheinfo', `100644,${made},${COPY}`], own);
    return git(['write-tree'], own);
  } finally {
    rmSync(at, { recursive: true, force: true, maxRetries: 5 });
  }
}

/** Merges it, or says why not: { done, says }. `held`: what is wrong in the docs at a commit, a line each. */
export function mergeDocs(cwd, { branch, say } = {}, held = (ref) => check(cwd, ref).faults, make = makes) {
  const started = (at, a, env = {}) => execFileSync('git', ['-C', at, '-c', 'core.quotepath=off', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true, env: { ...process.env, ...env } }).trim();
  const run = (at, ...a) => started(at, a);
  const git = (...a) => run(cwd, ...a);
  const no = (says) => ({ done: false, says });
  const from = branch ?? git('rev-parse', '--abbrev-ref', 'HEAD');
  if ([TRUNK, 'main', 'dev', 'rebuild', 'HEAD'].includes(from)) return no(`${from} is nobody's own branch`);
  if (!say?.trim()) return no('say what it changes: --say="<in plain words>"');
  if (!branch && git('status', '--porcelain', '--', 'docs')) return no('docs of this folder are not committed yet');
  const where = git('worktree', 'list', '--porcelain').split(/\r?\n\r?\n/).find((w) => w.includes(`branch refs/heads/${TRUNK}`))?.match(/^worktree (.+)$/m)?.[1];
  if (!where) return no(`no folder has ${TRUNK} open`);
  // (Another may merge at the same moment: begun again from where it left the trunk.)
  for (let time = 1; ; time++) {
    const [trunk, tip] = [git('rev-parse', TRUNK), git('rev-parse', `refs/heads/${from}`)];
    const own = git('log', '--no-merges', '--format=%s', `${trunk}..${tip}`).split('\n').filter(Boolean);
    if (!own.length) return no(`${from} has nothing that ${TRUNK} lacks`);
    if (unfinished(own[0])) return no(`its last commit says it is not finished: "${own[0]}"`);
    const files = git('diff', '--name-only', `${trunk}...${tip}`).split('\n').filter(Boolean);
    const others = files.filter((f) => !DOCS.test(f));
    if (others.length) return no(`not docs alone: ${others.slice(0, 5).join(', ')}${others.length > 5 ? ` and ${others.length - 5} more` : ''}`);
    let tree;
    try {
      tree = git('merge-tree', '--write-tree', '--no-messages', trunk, tip).split('\n')[0];
    } catch {
      return no(`it does not merge by itself: git merge ${TRUNK} into it first, and settle it there`);
    }
    if (files.some((f) => LORE.test(f)) && existsSync(path.join(where, COPY))) {
      try {
        tree = withCopy((a, env) => started(cwd, a, env), tree, make, where);
      } catch (e) {
        return no(`the game's copy of the lore could not be made from it (npx tsx scripts/loreInGame.mjs says more): ${String(e.stderr || e.message).trim().split('\n').slice(0, 6).join(' ')}`);
      }
    }
    const commit = git('commit-tree', tree, '-p', trunk, '-p', tip, '-m', `Merge ${from} (${tip.slice(0, 8)}) into ${TRUNK}: ${say.trim()}${/docs alone/.test(say) ? '' : '; the docs alone.'}`);
    const before = new Set(held(trunk));
    const wrong = held(commit).filter((w) => !before.has(w));
    if (wrong.length) return no(`the docs would have wrong what they have not now:\n${wrong.map((w) => `- ${w}`).join('\n')}`);
    try {
      // (Forward alone: git itself refuses if the trunk has moved, if a merge is in hand there, or if one of these files is being changed.)
      run(where, 'merge', '--ff-only', '--quiet', commit);
      return { done: true, says: `${from} (${tip.slice(0, 8)}) is in ${TRUNK} as ${commit.slice(0, 8)}: ${files.length} file${files.length > 1 ? 's' : ''}, docs alone. Nobody has to be told.` };
    } catch (e) {
      if (git('rev-parse', TRUNK) !== trunk && time < 4) continue;
      return no(`git would not move ${TRUNK} on: ${String(e.stderr ?? e.message).trim().split('\n').slice(0, 4).join(' ')}`);
    }
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  const said = (k) => process.argv.find((a) => a.startsWith(`--${k}=`))?.slice(k.length + 3);
  const { done, says } = mergeDocs(process.cwd(), { branch: said('branch'), say: said('say') });
  console.log(done ? says : `Not merged: ${says}`);
  process.exitCode = done ? 0 : 1;
}
