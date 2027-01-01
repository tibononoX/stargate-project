import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeEach, expect, test, vi } from 'vitest';
import { mergeDocs } from './mergeDocs.mjs';

// (Every one of these starts git many times, which takes seconds beside builds.)
vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

let all;
let trunk;
let mine;
const git = (at, ...a) => execFileSync('git', ['-C', at, '-c', 'user.name=T', '-c', 'user.email=t@t', ...a], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const put = (at, file, text) => {
  mkdirSync(path.dirname(path.join(at, file)), { recursive: true });
  writeFileSync(path.join(at, file), text);
};
const commit = (at, title, files) => {
  for (const [f, t] of Object.entries(files)) put(at, f, t);
  git(at, 'add', '-A');
  git(at, 'commit', '-qm', title);
};
const tip = () => git(trunk, 'rev-parse', 'rust-conversion');

beforeEach(() => {
  all = mkdtempSync(path.join(os.tmpdir(), 'merge-docs-'));
  trunk = path.join(all, 'trunk');
  mine = path.join(all, 'mine');
  mkdirSync(trunk);
  git(trunk, 'init', '-q', '-b', 'rust-conversion');
  git(trunk, 'config', 'user.name', 'T');
  git(trunk, 'config', 'user.email', 't@t');
  commit(trunk, 'Begin', { 'CLAUDE.md': '[k](docs/KNOWLEDGE.md)\n', 'docs/KNOWLEDGE.md': '# Known\n', 'rust/a.rs': '//\n' });
  git(trunk, 'worktree', 'add', '-q', '-b', 'claude/mine', mine);
  return () => rmSync(all, { recursive: true, force: true, maxRetries: 5 });
});
afterAll(() => expect(existsSync(all)).toBe(false));

test('docs alone are merged, the trunk\'s folder with them, and the merge says whose and what', () => {
  commit(mine, 'A page', { 'docs/A.md': '# A\n', 'docs/KNOWLEDGE.md': '# Known\n[a](A.md)\n' });
  commit(trunk, 'Meanwhile', { 'rust/a.rs': '// more\n' });
  const r = mergeDocs(mine, { say: 'a page on A' });
  expect(r).toMatchObject({ done: true, says: expect.stringContaining('2 files') });
  expect(existsSync(path.join(trunk, 'docs/A.md'))).toBe(true);
  expect(git(trunk, 'status', '--porcelain')).toBe('');
  expect(git(trunk, 'log', '-1', '--format=%s')).toMatch(/^Merge claude\/mine \([0-9a-f]{8}\) into rust-conversion: a page on A; the docs alone\.$/);
  expect(git(trunk, 'log', '-1', '--format=%p').split(' ')).toHaveLength(2);
  expect(mergeDocs(mine, { say: 'again' })).toMatchObject({ done: false, says: expect.stringContaining('nothing') });
});

test('code, or the owner\'s rules, go to the merging session, and nothing moves', () => {
  const was = tip();
  commit(mine, 'A page and code', { 'docs/KNOWLEDGE.md': '# Known more\n', 'rust/a.rs': '// b\n' });
  expect(mergeDocs(mine, { say: 'x' }).says).toBe('not docs alone: rust/a.rs');
  commit(mine, 'The code back, the rules changed', { 'rust/a.rs': '//\n', 'CLAUDE.md': '[k](docs/KNOWLEDGE.md) x\n' });
  expect(mergeDocs(mine, { say: 'x' }).says).toBe('not docs alone: CLAUDE.md');
  commit(mine, 'The rules back, a page of the Rust game', { 'CLAUDE.md': '[k](docs/KNOWLEDGE.md)\n', 'rust/docs/MAP.md': '# Map\n' });
  expect(mergeDocs(mine, { say: 'x' }).says).toBe('not docs alone: rust/docs/MAP.md');
  expect(tip()).toBe(was);
});

test('a conflict, an unfinished piece, docs not committed and a merge without words are left', () => {
  commit(mine, 'Mine', { 'docs/KNOWLEDGE.md': '# Mine\n' });
  expect(mergeDocs(mine).says).toMatch(/say what it changes/);
  put(mine, 'docs/KNOWLEDGE.md', '# Mine, and more\n');
  expect(mergeDocs(mine, { say: 'x' }).says).toMatch(/not committed/);
  git(mine, 'commit', '-qam', 'Work in hand: more');
  expect(mergeDocs(mine, { say: 'x' }).says).toMatch(/not finished/);
  commit(mine, 'Done', { 'docs/KNOWLEDGE.md': '# Mine, done\n' });
  commit(trunk, 'Theirs', { 'docs/KNOWLEDGE.md': '# Theirs\n' });
  const was = tip();
  expect(mergeDocs(mine, { say: 'x' }).says).toMatch(/does not merge by itself/);
  expect(tip()).toBe(was);
});

test('what it would make wrong stops it; what was wrong already does not', () => {
  commit(trunk, 'A link to nothing', { 'docs/KNOWLEDGE.md': '# Known\n[old](gone.md)\n' });
  git(mine, 'merge', '-q', '--ff-only', 'rust-conversion');
  commit(mine, 'Another', { 'docs/KNOWLEDGE.md': '# Known\n[old](gone.md)\n[new](nowhere.md)\n' });
  expect(mergeDocs(mine, { say: 'x' }).says).toMatch(/nowhere\.md/);
  commit(mine, 'Put right', { 'docs/KNOWLEDGE.md': '# Known\n[old](gone.md)\nMore.\n' });
  expect(mergeDocs(mine, { say: 'x' }).done).toBe(true);
});

test('a file being changed in the trunk\'s folder is not written over', () => {
  commit(mine, 'Mine', { 'docs/KNOWLEDGE.md': '# Mine\n' });
  put(trunk, 'docs/KNOWLEDGE.md', '# In hand there\n');
  const was = tip();
  expect(mergeDocs(mine, { say: 'x' }).says).toMatch(/would not move/);
  expect(tip()).toBe(was);
});

test('another branch, told finished, is merged by its name', () => {
  commit(mine, 'Mine', { 'docs/KNOWLEDGE.md': '# Mine\n' });
  expect(mergeDocs(trunk, { branch: 'claude/mine', say: 'x' }).done).toBe(true);
});

test('the game\'s copy of the lore is made again with a merge that changes the lore, and with no other', () => {
  const file = 'docs/lore/in-the-game.json';
  commit(trunk, 'The lore', { 'docs/lore/01.md': 'one\n', 'docs/LORE.md': 'index\n', [file]: 'old' });
  git(mine, 'merge', '-q', 'rust-conversion');
  // (What it is made from: the two sides together, the lore's own pages alone.)
  const make = vi.fn((docs) => writeFileSync(path.join(docs, 'lore/in-the-game.json'), readFileSync(path.join(docs, 'lore/01.md'), 'utf8') + readFileSync(path.join(docs, 'LORE.md'), 'utf8') + existsSync(path.join(docs, 'A.md'))));
  commit(mine, 'A page', { 'docs/A.md': '# A\n' });
  expect(mergeDocs(mine, { say: 'a page' }, () => [], make).done).toBe(true);
  expect(make).not.toHaveBeenCalled();
  commit(trunk, 'Meanwhile', { 'docs/LORE.md': 'index more\n' });
  commit(mine, 'An entry', { 'docs/lore/01.md': 'one two\n' });
  expect(mergeDocs(mine, { say: 'an entry' }, () => [], make)).toMatchObject({ done: true });
  expect(readFileSync(path.join(trunk, file), 'utf8').replace(/\r/g, '')).toBe('one two\nindex more\nfalse');
  expect(git(trunk, 'status', '--porcelain')).toBe('');
  const was = tip();
  commit(mine, 'An entry ill written', { 'docs/lore/01.md': 'x\n' });
  expect(mergeDocs(mine, { say: 'x' }, () => [], () => { throw new Error('line 1'); }).says).toMatch(/could not be made.*line 1/);
  expect(tip()).toBe(was);
});
