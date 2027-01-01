import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, beforeAll, expect, test, vi } from 'vitest';
import { LONG, QUICK, again, asked, cratesOf, goesOn, inputs, keep, keepRun, lastRun, passed, print, results, shelf, spelled, treeOf } from './rustTests.mjs';

vi.setConfig({ testTimeout: 60_000, hookTimeout: 60_000 });

let root;
const write = (f, text) => { mkdirSync(path.dirname(path.join(root, f)), { recursive: true }); writeFileSync(path.join(root, f), text); };
const target = (name, kind) => ({ name, kind: [kind], test: true });
const dep = (name, kind = null) => ({ name, kind, path: '/x' });
const meta = () => ({
  packages: [
    { name: 'base', manifest_path: path.join(root, 'rust/base/Cargo.toml'), dependencies: [], targets: [target('base', 'lib')] },
    { name: 'land', manifest_path: path.join(root, 'rust/land/Cargo.toml'), dependencies: [dep('base'), { name: 'serde', kind: null }], targets: [target('land', 'lib'), target('hills', 'test'), target('seas', 'test'), target('all', 'test')] },
    { name: 'game', manifest_path: path.join(root, 'rust/game/Cargo.toml'), dependencies: [dep('land')], targets: [target('game', 'bin'), target('whole', 'test')] },
  ],
});

beforeAll(() => {
  root = mkdtempSync(path.join(os.tmpdir(), 'rust-tests-test-'));
  execFileSync('git', ['init', '-q'], { cwd: root });
  write('.gitignore', 'out/\n');
  write('rust/Cargo.lock', 'lock');
  write('rust/base/src/lib.rs', '// base');
  write('rust/land/src/lib.rs', 'const A: &str = include_str!("../rules/a.wgsl");');
  write('rust/land/rules/a.wgsl', 'a');
  write('rust/land/README.md', 'words');
  write('rust/land/examples/show.rs', '// shown');
  write('rust/land/tests/hills.rs', 'mod common; // "../draw/shaders" is read here, "../out/none" is not there');
  write('rust/land/tests/seas.rs', 'mod common;');
  write('rust/land/tests/all.rs', 'let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); for c in std::fs::read_dir(&root) {}');
  write('rust/land/tests/common/mod.rs', '// shared');
  write('rust/draw/shaders/b.wgsl', 'b');
  write('rust/game/src/main.rs', '// the game');
  write('rust/game/tests/whole.rs', '// whole');
  execFileSync('git', ['add', '-A'], { cwd: root });
});
afterAll(() => rmSync(root, { recursive: true, force: true }));

const marks = () => {
  const s = shelf(cratesOf(meta(), root), treeOf(root), (f) => readFileSync(path.join(root, f), 'utf8'));
  return Object.fromEntries([['base', 'lib'], ['land', 'lib'], ['land', 'hills'], ['land', 'seas'], ['land', 'all'], ['game', 'whole']].map(([n, u]) => [`${n}:${u}`, print(inputs(s, n, u), s.tree, 'rustc 1')]));
};
/** Which programs a change of one file calls for. */
const moved = (f, text) => {
  const was = marks();
  write(f, text);
  const now = marks();
  return Object.keys(was).filter((k) => was[k] !== now[k]);
};

test('a change calls for the tests that rest on it, and for no other', () => {
  expect(moved('rust/game/src/main.rs', '// another')).toEqual(['land:all', 'game:whole']);
  expect(moved('rust/land/tests/seas.rs', 'mod common; // more')).toEqual(['land:seas']);
  expect(moved('rust/land/tests/common/mod.rs', '// shared by all')).toEqual(['land:lib', 'land:hills', 'land:seas', 'land:all']);
  expect(moved('rust/land/rules/a.wgsl', 'a2')).toEqual(['land:lib', 'land:hills', 'land:seas', 'land:all', 'game:whole']);
  expect(moved('rust/base/src/lib.rs', '// base 2')).toEqual(['base:lib', 'land:lib', 'land:hills', 'land:seas', 'land:all', 'game:whole']);
});

test('a folder of another crate named in quotes is read, a new file in it too; the lock is everybody s', () => {
  expect(moved('rust/draw/shaders/b.wgsl', 'b2')).toEqual(['land:hills', 'land:all']);
  expect(moved('rust/draw/shaders/new.wgsl', 'c')).toEqual(['land:hills', 'land:all']);
  expect(moved('rust/Cargo.lock', 'lock 2')).toHaveLength(6);
});

test('words, examples and what git leaves out call for nothing; the folder s own index is not touched', () => {
  const staged = execFileSync('git', ['ls-files', '-s'], { cwd: root, encoding: 'utf8' });
  expect(moved('rust/land/README.md', 'other words')).toEqual([]);
  expect(moved('rust/land/examples/show.rs', '// shown again')).toEqual([]);
  expect(moved('out/none/x.rs', 'x')).toEqual([]);
  expect(execFileSync('git', ['ls-files', '-s'], { cwd: root, encoding: 'utf8' })).toBe(staged);
});

test('what is asked for: a crate whole, or its programs; one that is not there is said', () => {
  const crates = cratesOf(meta(), root);
  expect(asked(['land:seas,lib', 'game', 'land:seas'], crates)).toEqual([['land', 'seas'], ['land', 'lib'], ['game', 'bin-game'], ['game', 'whole']]);
  expect(() => asked(['land:sees'], crates)).toThrow('no test program sees');
  expect(() => asked(['sea'], crates)).toThrow('no crate sea');
});

test('the quick ones and the night s round are spelled out; the night leaves no program of its crates to a hand-over', () => {
  expect(spelled(['quick', 'desk:sea'])).toEqual([...QUICK, 'desk:sea']);
  expect(spelled(['long', '--all'])).toEqual([...LONG, '--all']);
  // Whole crates: a program added later is in the night's round by itself, and so is all the quick ones hold.
  expect(LONG.filter((w) => w.includes(':'))).toEqual([]);
  expect(QUICK.filter((w) => !LONG.includes(w.split(':')[0]))).toEqual([]);
});

test('cargo s words: each result under its own program, one that fell over before its end not passed', () => {
  const got = results([
    '     Running unittests src\\lib.rs (target\\live\\deps\\land-0123456789abcdef.exe)',
    'test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.50s',
    '     Running unittests src\\main.rs (target\\live\\deps\\game-0123456789abcdef.exe)',
    'test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s',
    '     Running tests\\the_hills.rs (target\\live\\deps\\the_hills-0123456789abcdef.exe)',
    'test high --- FAILED',
    "thread 'high' panicked at land\\tests\\the_hills.rs:3:5:",
    'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.25s',
    '     Running tests/seas.rs (target/live/deps/seas-0123456789abcdef)',
    'memory allocation failed',
  ].join('\r\n'));
  expect(Object.entries(got).map(([k, r]) => [k, r.done, r.ok, r.passed, r.seconds])).toEqual([['lib', true, true, 7, 0.5], ['bin-game', true, true, 0, 0], ['the_hills', true, false, 1, 12.25], ['seas', false, false, 0, 0]]);
});

test('a pass is found by its print alone, and is not trusted for ever', () => {
  const dir = path.join(root, 'out', 'passed');
  const at = Date.now();
  keep(dir, 'land', 'seas', 'aa', { at, who: 'merging', seconds: 40, tests: 8 });
  expect(passed(dir, 'land', 'seas', 'aa')).toMatchObject({ who: 'merging', seconds: 40 });
  expect(passed(dir, 'land', 'seas', 'bb')).toBeUndefined();
  expect(passed(dir, 'land', 'hills', 'aa')).toBeUndefined();
  expect(passed(dir, 'land', 'seas', 'aa', at + 8 * 86_400_000)).toBeUndefined();
});

test('after a mend, what failed or had not run is run again, and what passed before it is told apart', () => {
  const dir = path.join(root, 'out', 'passed');
  expect(lastRun(dir, root)).toBeUndefined();
  keepRun(dir, root, { 'land:hills': 'passed', 'land:seas': 'failed', 'game:whole': 'asked' }, 1000);
  const last = lastRun(dir, root, 2000);
  expect(again(last, ['land:lib', 'land:seas'])).toEqual({ runs: ['land:seas', 'game:whole', 'land:lib'], before: ['land:hills'] });
  expect(lastRun(dir, path.join(root, 'rust'), 2000), 'each folder has its own').toBeUndefined();
  expect(lastRun(dir, root, 1000 + 8 * 86_400_000), 'too old').toBeUndefined();
  // One program tried alone goes on with the run it is of; another list, or one after all had passed, is a new one.
  expect(goesOn(last, ['land:seas'])).toEqual({ 'land:hills': 'passed', 'land:seas': 'asked', 'game:whole': 'asked' });
  expect(goesOn(last, ['land:lib'])).toEqual({ 'land:lib': 'asked' });
  expect(goesOn({ all: { 'land:hills': 'passed' } }, ['land:hills'])).toEqual({ 'land:hills': 'asked' });
  expect(goesOn(undefined, ['land:lib'])).toEqual({ 'land:lib': 'asked' });
});
