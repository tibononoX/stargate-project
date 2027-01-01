import { execFileSync } from 'node:child_process';
import { appendFileSync, mkdtempSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { all, current, named, next, ours, planned, turnedTo, wentOut } from './version.mjs';

// (Git is a program started at each word: slow beside others' work.)
vi.setConfig({ testTimeout: 60_000 });

let at;
const git = (...a) => execFileSync('git', a, { cwd: at, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const commit = (what) => (git('commit', '--allow-empty', '-qm', what), git('rev-parse', 'HEAD'));
beforeEach(() => {
  at = mkdtempSync(path.join(os.tmpdir(), 'version-test-'));
  git('init', '-qb', 'rust-conversion');
  // (Said in its file at once: each word to git is a program started.)
  appendFileSync(path.join(at, '.git', 'config'), '[user]\n\tname = a test\n\temail = a@test\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n');
});
afterEach(() => rmSync(at, { recursive: true, force: true }));
const out = (o) => {
  const p = planned(o, at);
  wentOut(p, at);
  return p.version;
};

test('the number that comes: the first, new things, a fix, a fix after going back, the game finished', () => {
  expect(next([])).toBe('a0.1.0');
  expect(next(['a0.1.0', 'a0.10.0', 'a0.9.3'])).toBe('a0.11.0');
  expect(next(['a0.2.1', 'a0.2.0', 'a0.1.0'])).toBe('a0.3.0');
  expect(next(['a0.3.0', 'a0.2.0'], { fix: 'a0.3.0' })).toBe('a0.3.1');
  expect(next(['a0.3.0', 'a0.2.1', 'a0.2.0'], { fix: 'a0.2.0' })).toBe('a0.2.2');
  expect(next(['1.0.0', 'a0.9.0'])).toBe('1.1.0');
  expect(() => next(['1.1.0'], { finished: true })).toThrow('already');
});

test('before the game is finished the numbers go past 1, and the real 1.0.0 is above them all', () => {
  expect(next(['a0.3.0'], { big: true })).toBe('a1.0.0');
  expect(next(['a1.0.0', 'a0.9.0'])).toBe('a1.1.0');
  expect(next(['a1.2.6', 'a1.2.0'], { fix: 'a1.2.0' })).toBe('a1.2.7');
  expect(next(['a0.9.0'], { finished: true })).toBe('1.0.0');
  expect(next(['a2.5.0', 'a0.9.0'], { finished: true })).toBe('1.0.0');
  expect(next(['a2.5.0', '1.0.0'])).toBe('1.1.0');
  expect(next(['a1.0.4', '1.0.0'], { fix: '1.0.0' })).toBe('1.0.1');
  expect(() => planned({ big: true, finished: true }, at)).toThrow('one of them');
});

test('those that went out without their `a` are told with it, their tags left as they are', () => {
  const a = commit('a');
  git('tag', '-a', 'game-v0.2.1', a, '-m', 'x');
  turnedTo(a, at);
  expect(current(at)).toMatchObject({ version: 'a0.2.1', commit: a });
  wentOut({ version: 'a0.2.1', commit: a }, at);
  commit('b');
  expect(planned({ fix: true, of: 'rust-conversion' }, at).version).toBe('a0.2.2');
  expect(out()).toBe('a0.3.0');
  expect(git('tag').split('\n').sort()).toEqual(['game-v0.2.1', 'game-va0.3.0']);
  expect(['0.1.0', 'a0.1.0', '1.0.0', ''].map(named)).toEqual(['a0.1.0', 'a0.1.0', '1.0.0', '']);
});

test('a release from dev is tagged and is the live one; before the first, nothing is', () => {
  const a = commit('a');
  expect([all(at), current(at), ours('HEAD', at)]).toEqual([[], null, { name: 'a0.1.0-dev', commit: a }]);
  expect(() => planned({ fix: true }, at)).toThrow('nothing is live');
  expect(out()).toBe('a0.1.0');
  expect(current(at)).toMatchObject({ version: 'a0.1.0', commit: a });
  expect(Math.abs(current(at).at - Date.now())).toBeLessThan(60_000);
  expect(() => planned({}, at)).toThrow('out already: a0.1.0');
  const b = commit('b');
  expect(ours('HEAD', at)).toEqual({ name: 'a0.2.0-dev', commit: b });
  expect(git('tag')).toBe('game-va0.1.0');
  expect(out()).toBe('a0.2.0');
  expect(all(at).map((v) => v.version)).toEqual(['a0.2.0', 'a0.1.0']);
});

test('a sending that failed uses up no number', () => {
  commit('a');
  expect(planned({}, at).version).toBe('a0.1.0');
  const b = commit('b');
  expect(planned({}, at)).toEqual({ version: 'a0.1.0', commit: b });
  expect(planned({ dev: true }, at)).toEqual({ version: 'a0.1.0-dev', commit: b });
  expect(() => planned({ dev: true, fix: true }, at)).toThrow('neither');
  // (Said twice, the first cut before `live` moved: the same.)
  wentOut({ version: 'a0.1.0', commit: b }, at);
  wentOut({ version: 'a0.1.0', commit: b }, at);
  expect(() => wentOut({ version: 'a0.1.0', commit: git('rev-parse', 'HEAD~1') }, at)).toThrow("another build's");
});

test('a fix on live, not taken from the friends by the next of dev; and one after going back', () => {
  const a = commit('a');
  out();
  commit('new things');
  git('checkout', '-q', 'live');
  expect(() => planned({ fix: true }, at)).toThrow('has no fix');
  const fix = commit('mended');
  expect(current(at)).toMatchObject({ version: 'a0.1.0', commit: a });
  expect(() => planned({}, at)).toThrow('has a fix');
  expect(out({ fix: true })).toBe('a0.1.1');
  expect(current(at)).toMatchObject({ version: 'a0.1.1', commit: fix });
  expect(() => planned({}, at)).toThrow('merge live into');
  git('checkout', '-q', 'rust-conversion');
  git('merge', '-q', '--no-edit', 'live');
  expect(out()).toBe('a0.2.0');
  // Back to the one before, which keeps its number; mended there, then dev goes on above all there were.
  turnedTo(fix, at);
  expect(current(at).version).toBe('a0.1.1');
  git('checkout', '-q', 'live');
  commit('mended again');
  expect(out({ fix: true })).toBe('a0.1.2');
  git('checkout', '-q', 'rust-conversion');
  git('merge', '-q', '--no-edit', 'live');
  expect(out()).toBe('a0.3.0');
  expect(all(at).map((v) => v.version)).toEqual(['a0.3.0', 'a0.2.0', 'a0.1.2', 'a0.1.1', 'a0.1.0']);
});
