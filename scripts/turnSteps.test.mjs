import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { gone, plan, swept } from './turnSteps.mjs';

test('the steps a job is to go through are read from its scripts, in order', () => {
  expect(plan('cargo clippy --profile live -p sim\ncargo build --profile live -p desk\ncargo test --profile live -p sim\nnode rust/tools/drive.mjs --open x')).toEqual(['check', 'build', 'test', 'game']);
  // Tests are built first; two alike in a row are one; what a remark says is no step.
  expect(plan('# cargo clippy, one day\ncargo build -p a && cargo build -p b\ncargo t -p a')).toEqual(['build', 'test']);
  expect(plan('npx vitest run scripts/turn.test.mjs')).toEqual(['test']);
  expect([plan('echo hello'), plan('cargo build\ncargo test\nnpx vitest run\ncargo check\n'.repeat(5))]).toEqual([undefined, undefined]);
});

test('what a turn went through goes with it, and nothing is left lying', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'steps-'));
  try {
    const steps = [{ kind: 'build', from: 0, marks: [['sim', 900]] }];
    writeFileSync(path.join(at, 'a.steps'), JSON.stringify({ steps, now: 'desk' }));
    writeFileSync(path.join(at, 'b.steps'), 'half');
    expect([gone(at, 'a'), gone(at, 'b'), gone(at, 'c')]).toEqual([steps, undefined, undefined]);
    for (const f of ['old.steps', 'new.steps', 'kept.ticket']) writeFileSync(path.join(at, f), '{}');
    for (const f of ['old.steps', 'kept.ticket']) utimesSync(path.join(at, f), new Date(0), new Date(0));
    swept(at, Date.now());
    expect(readdirSync(at).sort()).toEqual(['kept.ticket', 'new.steps']);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('how long each start of the game loaded is kept in the step it was in', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'loads-'));
  try {
    const step = (kind, from) => ({ kind, from, marks: [] });
    writeFileSync(path.join(at, 'a.steps'), JSON.stringify({ steps: [step('build', 0), step('game', 60_000), step('build', 90_000), step('game', 120_000)] }));
    const lines = [{ at: 1_058_000, took: 5000, shaders: 900 }, { at: 1_080_000, took: 7000 }, { at: 1_125_000, took: 4000, shaders: 0 }];
    writeFileSync(path.join(at, 'a.loaded'), `${lines.map((l) => JSON.stringify(l)).join('\n')}\nhalf`);
    // (The first was over before the script had seen the game at all.)
    expect(gone(at, 'a', 1_000_000).map((s) => s.loads)).toEqual([undefined, [[58_000, 5000, 900], [80_000, 7000]], undefined, [[125_000, 4000, 0]]]);
    writeFileSync(path.join(at, 'b.loaded'), '{"at":3000,"took":2000}\n');
    expect(gone(at, 'b', 1000)).toEqual([{ kind: 'game', from: 0, marks: [], loads: [[2000, 2000]] }]);
    expect(readdirSync(at)).toEqual([]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test.runIf(process.platform === 'win32')('for real: what runs says what a turn is at, and what was over in it', { timeout: 60_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'seen-'));
  const pause = (ms) => new Promise((r) => setTimeout(r, ms)); // Not an animation: a test's own wait.
  // (Node itself under the names of a compiler and of a program of tests.)
  const [rustc, tests] = ['rustc-try.exe', 'test-sim-walls.exe'].map((f) => path.join(at, f));
  for (const f of [rustc, tests]) copyFileSync(process.execPath, f);
  const one = (exe, name) => `spawnSync(${JSON.stringify(exe)}, ['-e', 'setTimeout(() => {}, 3500)', '--', '--crate-name', '${name}'])`;
  // (Tests that go on beside all of it, begun first: no step again while the compiler rests.)
  const beside = path.join(at, 'beside-0123456789abcdef.exe');
  copyFileSync(process.execPath, beside);
  const job = `const { spawn, spawnSync } = require('child_process'); spawn(${JSON.stringify(beside)}, ['-e', 'setTimeout(() => {}, 12500)']); spawnSync(process.execPath, ['-e', 'setTimeout(() => {}, 2500)']); ${one(rustc, 'sim')}; spawnSync(process.execPath, ['-e', 'setTimeout(() => {}, 2500)']); ${one(rustc, 'desk')}; ${one(tests, 'x')}; setTimeout(() => {}, 2500)`;
  const turn = spawn(process.execPath, ['-e', job], { stdio: 'ignore' });
  try {
    execFileSync('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(import.meta.dirname, 'turnCap.ps1'), '-Of', String(turn.pid), '-Dir', at, '-Ticket', 'one'], { stdio: 'ignore', timeout: 50_000, env: { ...process.env, STARGATE_RUSTC: 'rustc-try' } });
    const { steps } = JSON.parse(readFileSync(path.join(at, 'one.steps'), 'utf8'));
    expect(steps.map((s) => [s.kind, s.marks.map((m) => m[0])])).toEqual([['test', []], ['build', ['sim', 'desk']], ['test', ['sim-walls']]]);
    expect(steps[0].from).toBe(0);
    expect(steps[2].from).toBeGreaterThanOrEqual(steps[1].marks[1][1]);
  } finally {
    turn.kill();
    for (let k = 0; k < 20 && existsSync(at); k++) {
      try {
        rmSync(at, { recursive: true, force: true });
      } catch {
        await pause(300);
      }
    }
  }
});
