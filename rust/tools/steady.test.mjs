// The steady names of the tests (tools/steady.cjs). From rust/: node --test tools/steady.test.mjs
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, linkSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';

const { steady, threads } = createRequire(import.meta.url)('./steady.cjs');
const HASH = '3f9c0a1b2c3d4e5f';
const windows = { skip: process.platform !== 'win32' && "the driver it is for is Windows'" };

/** A build's deps folder, with a file of cargo's name for a test. */
function deps(t, name = `rings-${HASH}.exe`) {
  const top = mkdtempSync(path.join(tmpdir(), 'steady-'));
  t.after(() => rmSync(top, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 }));
  const folder = path.join(top, 'live', 'deps');
  mkdirSync(folder, { recursive: true });
  const program = path.join(folder, name);
  writeFileSync(program, 'one build');
  return { folder, program };
}
/** What cargo does with a program: the runner of .cargo/config.toml, as it is written there. */
function runner() {
  return JSON.parse(/^runner = (\[.*\])\r?$/m.exec(readFileSync(path.join(import.meta.dirname, '../.cargo/config.toml'), 'utf8'))?.[1]);
}
const env = { ...process.env, CARGO_MANIFEST_DIR: path.join(import.meta.dirname, '../desk'), CARGO_PKG_NAME: 'desk' };
const run = (...args) => spawnSync(runner()[0], [...runner().slice(1), ...args], { env, encoding: 'utf8' });

test('a test loses its hash, and says its crate; the same from any build', (t) => {
  const [a, b] = [deps(t), deps(t, 'rings-0123456789abcdef.exe')].map((d) => steady(d.program, 'desk'));
  assert.equal(path.basename(a), 'test-desk-rings.exe');
  assert.equal(path.basename(b), path.basename(a));
  assert.equal(path.basename(steady(deps(t, `desk-${HASH}.exe`).program, 'desk')), 'test-desk.exe');
});
test('it is the same file, no copy', (t) => {
  const { program } = deps(t);
  assert.equal(statSync(steady(program, 'desk')).ino, statSync(program).ino);
  assert.equal(statSync(program).nlink, 2);
});
test("what tells its functions' names goes with it, under its own name, and is the new build's once built again", (t) => {
  const { program } = deps(t);
  const names = program.replace('.exe', '.pdb');
  writeFileSync(names, 'its names');
  const beside = path.join(path.dirname(steady(program, 'desk')), path.basename(names));
  assert.equal(readFileSync(beside, 'utf8'), 'its names');
  rmSync(names);
  writeFileSync(names, 'the next names');
  steady(program, 'desk');
  assert.equal(readFileSync(beside, 'utf8'), 'the next names');
});
test('any other program keeps its name', (t) => {
  const { folder } = deps(t);
  const others = ['desk.exe', '../desk.exe', `../rings-${HASH}.exe`, `rings-${HASH}.wasm`].map((p) => path.join(folder, p));
  for (const p of others) assert.equal(steady(p, 'desk'), p);
});
test('built again, it leads to the new build', (t) => {
  const { program } = deps(t);
  const link = steady(program, 'desk');
  rmSync(program);
  writeFileSync(program, 'the next build');
  assert.equal(steady(program, 'desk'), link);
  assert.equal(readFileSync(link, 'utf8'), 'the next build');
});
test('built again while the last build still runs: the same name, beside it, and tidied after', windows, async (t) => {
  const { program, folder } = deps(t);
  copyFileSync(path.join(process.env.SystemRoot, 'System32', 'PING.EXE'), program);
  const link = steady(program, 'desk');
  const running = spawn(link, ['-n', '30', '127.0.0.1'], { stdio: 'ignore' });
  t.after(() => running.kill());
  await new Promise((r) => running.once('spawn', r));
  // (As a linker leaves it: another file of the same name, where Windows lets the first name go.)
  try {
    rmSync(program, { force: true });
  } catch { /* Held. */ }
  if (existsSync(program)) return t.skip('Windows keeps the first name too while it runs');
  writeFileSync(program, 'the next build');
  const other = steady(program, 'desk');
  assert.notEqual(other, link);
  assert.equal(path.basename(other), 'test-desk-rings.exe');
  assert.equal(readFileSync(other, 'utf8'), 'the next build');
  running.kill();
  await new Promise((r) => running.once('exit', r));
  assert.equal(steady(program, 'desk'), link);
  assert.deepEqual(readdirSync(path.join(folder, 'steady')), [`rings-${HASH}`]);
});
test('its arguments, its words and its exit code are its own', windows, (t) => {
  const { folder } = deps(t);
  const program = path.join(folder, `node-${HASH}.exe`);
  copyFileSync(process.execPath, program);
  const says = 'console.log(JSON.stringify([process.execPath, process.argv.slice(1)])); console.error("beside"); process.exitCode = Number(process.argv[1])';
  const all = ['7', 'a b', 'say "it"', '--test-threads=1', '--nocapture'];
  const out = run(program, '-e', says, '--', ...all);
  const [exe, args] = JSON.parse(out.stdout);
  assert.equal(path.basename(exe), 'test-desk-node.exe');
  assert.deepEqual(args, all);
  assert.match(out.stderr, /beside/);
  assert.equal(out.status, 7);
  const crash = 0xc0000005;
  assert.equal(run(program, '-e', `process.reallyExit(${crash} | 0)`).status >>> 0, crash, 'a crash is told as it is');
});
test('runs begun at once all run', windows, async (t) => {
  const { folder } = deps(t);
  const program = path.join(folder, `where-${HASH}.exe`);
  copyFileSync(path.join(process.env.SystemRoot, 'System32', 'where.exe'), program);
  const one = () => new Promise((r) => spawn(runner()[0], [...runner().slice(1), program, 'cmd'], { env, stdio: 'ignore' }).once('exit', r));
  assert.deepEqual(await Promise.all(Array.from({ length: 4 }, one)), [0, 0, 0, 0]);
});
test('one that is not there says so', () => {
  const out = run(path.join(tmpdir(), 'no such.exe'));
  assert.equal(out.status, 101);
  assert.match(out.stderr, /did not start/);
});

test('a program of tests takes the threads its turn may have as it starts, but one that draws', (t) => {
  const top = mkdtempSync(path.join(tmpdir(), 'share-'));
  t.after(() => rmSync(top, { recursive: true, force: true }));
  const file = path.join(top, 'a.share');
  const of = (more, crate = 'world') => threads({ STARGATE_SHARE: file, RUST_TEST_THREADS: '4', ...more }, crate).RUST_TEST_THREADS;
  assert.equal(of({}), '4');
  writeFileSync(file, '14');
  assert.deepEqual([of({}), of({}, 'desk'), of({ RUST_TEST_THREADS: '1' }), of({ STARGATE_SHARE: undefined })], ['8', '4', '1', '4']);
  writeFileSync(file, '7');
  assert.equal(of({}), '7');
});
