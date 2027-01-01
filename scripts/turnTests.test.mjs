import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test, vi } from 'vitest';
import { keep, stillTo, usually } from './rustTests.mjs';
import { gone, plan } from './turnSteps.mjs';
import { first, follow, heard, now, round, tell, wanted, whole } from './turnTests.mjs';
import { brief, lasts } from './turnTold.mjs';

vi.setConfig({ testTimeout: 60_000 });
const folder = () => mkdtempSync(path.join(os.tmpdir(), 'turn-tests-'));
const away = (at) => rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });

test('what a job is to test is read from its command and its scripts', () => {
  const of = (text) => ((w) => [w.calls, w.words.join(' ')])(wanted(text));
  expect(of('node F:/x/scripts/rustTests.mjs sim desk:lib,hud')).toEqual([1, 'sim desk:lib,hud']);
  expect(of('cargo build\nnode ../scripts/rustTests.mjs world:rivers,one_wind 2>&1 | grep -E "FAILED" -A3')).toEqual([1, 'world:rivers,one_wind']);
  expect(of('# node scripts/rustTests.mjs sim\nnode scripts/rustTests.mjs long "$@"')).toEqual([1, 'long']);
  expect(of('node scripts/rustTests.mjs ui; node scripts/rustTests.mjs ui sim --list; node "scripts/rustTests.mjs" --all sea')).toEqual([2, 'ui --all sea']);
  expect(of('cargo test -p world')).toEqual([0, '']);
  // What else it does is known apart, and what comes after them.
  expect(['cargo build\nnode scripts/rustTests.mjs ui sim | tail', 'node scripts/rustTests.mjs ui\ncargo build -p desk'].map((t) => plan(wanted(t).after))).toEqual([undefined, ['build']]);
  expect(plan(wanted('node scripts/rustTests.mjs sim && node rust/tools/drive.mjs --open').rest)).toEqual(['game']);
  expect(plan('node scripts/rustTests.mjs sim > out.txt; node scripts/rustTests.mjs ui --list')).toEqual(['build', 'test']);
});

test('what is left: the programs by their last times, one never seen as its crate\'s others, and the crates not begun', () => {
  const todo = [{ name: 'desk', unit: 'sea', last: 40 }, { name: 'desk', unit: 'lib', last: 10.5 }, { name: 'ui', unit: 'new' }];
  expect(stillTo(todo)).toEqual({ left: 80_500, crates: 2 });
  expect(stillTo(todo, new Set(['desk:sea']))).toEqual({ left: 40_500, crates: 1 });
  expect(stillTo([])).toEqual({ left: 0, crates: 0 });
  expect(stillTo([{ name: 'desk', unit: 'new', crate: 7 }])).toEqual({ left: 7000, crates: 1 });
  // Nothing named: nothing foretold.
  expect(first({ words: ['--all'] }, {}, {}, '.')).toEqual({});
  // Of most nothing is known: the session's words are better.
  expect(stillTo([{ name: 'ui', unit: 'a' }, { name: 'ui', unit: 'b' }, todo[0]])).toEqual({ unsure: true, left: 100_000, crates: 2 });
});

test('a program goes by the middle one of its last five where it is to run, the laptop or here', () => {
  const ran = (seconds, away) => ({ seconds, ...(away && { away: true }) });
  const all = [ran(300), ran(50, true), ran(100), ran(40, true), ran(110), ran(90), ran(105), ran(900), ran(900), ran(900)];
  expect([usually(all), usually(all, true)]).toEqual([105, 50]);
  // Never seen there, by the other's; never at all, not known.
  expect([usually(all.slice(0, 1), true), usually([])]).toEqual([300, undefined]);
});

const MIN = 60_000;
const done = (who, steps, minutes, more = {}) => ({ who, code: 0, started: 0, ended: minutes * MIN, steps: steps.map(([kind, from]) => ({ kind, from: from * MIN })), ...more });
test('how long it should take: the tests, their build by its session\'s own, the game where it is opened too', () => {
  const past = [
    ...[1, 1, 3].map((m) => done('sea', [['build', 0], ['test', m]], 10)),
    done('land', [['build', 0], ['game', 8]], 10),
    done('sea', [['build', 0]], 60, { code: 1 }),
  ];
  const tests = { left: 5 * MIN, crates: 2 };
  expect(whole(tests, round(past, 'sea'))).toBe(6.5 * MIN);
  expect(whole(tests, round(past, 'sea', ['build', 'game']))).toBe(8.5 * MIN);
  expect(whole(tests, round([], 'sky'))).toBe(5 * MIN + 100_000);
  // The laptop's builds are its own.
  const far = [...past, ...[5, 5, 5].map((m) => done('sea', [['build', 0], ['test', m]], 10, { away: true }))];
  expect([whole(tests, round(far, 'sea')), whole(tests, round(far, 'sea', [], true))]).toEqual([6.5 * MIN, 10.5 * MIN]);
  // Nothing changed since they passed: some seconds, but for what else is built.
  expect(whole({ left: 0, crates: 0 }, round(past, 'sea'))).toBe(5000);
  expect(whole({ left: 0, crates: 0 }, round(past, 'sea', ['build']))).toBe(MIN);
  // As it goes: what has passed, what is left, half of the build with one crate of two begun.
  expect(now({ at: 4 * MIN, left: 2 * MIN, crates: 1, of: 2 }, round(past, 'sea'), 0)).toBe(6.75 * MIN);
  expect(now({ at: 6 * MIN, left: 0, crates: 0, of: 2 }, round(past, 'sea'), 0)).toBe(6 * MIN);
});

test('a job known by its tests goes by them, whatever its session tells', () => {
  const me = (tested) => ({ who: 'sea', kind: 'tests', purpose: 'The tests, a minute', tested });
  expect([lasts([], me(5 * MIN)), brief([], me(5 * MIN))]).toEqual([5 * MIN, undefined]);
  expect([lasts([], me(20_000)), brief([], me(20_000)), brief([], { ...me(20_000), timing: true })]).toEqual([20_000, true, undefined]);
  expect([lasts([], me()), brief([], me())]).toEqual([MIN, true]);
});

test('the turn hears its tests as they end, and what they said goes with it', async () => {
  const at = folder();
  try {
    const me = { id: 'a', started: Date.now() };
    let written = 0;
    const deaf = follow(at, me, { build: 0, builds: false, games: 0 }, () => written++, 10);
    writeFileSync(path.join(at, 'a.tests'), '{"at":');
    await new Promise((r) => setTimeout(r, 60));
    expect([written, heard(at, 'a')]).toEqual([0, undefined]);
    tell(at, 'a', { unsure: true, at: 1, left: 1, crates: 0, of: 1 });
    expect(heard(at, 'a')).toBeUndefined();
    tell(at, 'a', { at: me.started + 1000, left: 9000, crates: 0, of: 1 });
    await vi.waitFor(() => expect(me.lasts).toBe(10_000));
    tell(at, 'a', { at: me.started + 20_000, left: 0, crates: 0, of: 1 });
    await vi.waitFor(() => expect(me.lasts).toBe(20_000));
    deaf();
    expect([written, me.tested]).toEqual([2, 10_000]);
    // With a build after them, they are not the end of it.
    const more = { ...me, tested: 50_000 };
    const deaf2 = follow(at, more, { build: 0, builds: true, games: 0, later: true }, () => {}, 10);
    await vi.waitFor(() => expect(more.lasts).toBe(50_000));
    deaf2();
    // On the laptop, it takes no more than what is left does, known or not how long that is; what else is in the job counts to its end.
    const [far, then] = [undefined, 'cargo run -p world --example gates'].map((rest) => ({ me: { ...me, far: true, big: true, draws: true }, rest }));
    const ends = [far, then].map((t) => follow(at, t.me, { build: 0, builds: false, games: 0, rest: t.rest }, () => {}, 10));
    tell(at, 'a', { unsure: true, at: 5, left: 1, crates: 0, of: 1, needs: { big: false, draws: true } });
    await vi.waitFor(() => expect(far.me).toMatchObject({ big: undefined, draws: true }));
    await vi.waitFor(() => expect(then.me).toMatchObject({ big: true, draws: true }));
    ends.forEach((end) => end());
    gone(at, 'a');
    expect(readdirSync(at)).toEqual([]);
    tell(at, undefined, {});
    expect(readdirSync(at)).toEqual([]);
  } finally {
    away(at);
  }
});

// (Of a folder that holds the Rust game: the main one, on another branch, has none, and a turn there foretells nothing.)
test.runIf(existsSync(path.join(import.meta.dirname, '..', 'rust', 'Cargo.toml')))('for real: a turn that runs the tests\' script says what they come to, and goes by what they say', async () => {
  const at = folder();
  const turns = path.join(at, 'turns');
  try {
    // (Its own script by that name: it says what is left as the real one does. What the real one foretells is asked of this very checkout.)
    keep(path.join(at, 'tests-passed'), 'rules', 'lib', 'aa', { at: Date.now(), who: 'sea', seconds: 3, tests: 1 });
    keep(path.join(at, 'tests-passed'), 'rules', 'lib', 'bb', { at: Date.now() - 1000, who: 'sea', seconds: 9, tests: 1, away: true });
    const script = path.join(at, 'rustTests.mjs');
    writeFileSync(script, `import { tell } from ${JSON.stringify(`file:///${path.join(import.meta.dirname, 'turnTests.mjs').replaceAll('\\', '/')}`)};
      tell(process.env.STARGATE_TURNS, process.env.STARGATE_TICKET, { at: Date.now(), left: 777000, crates: 0, of: 1 });
      setTimeout(() => {}, 9000);`);
    const run = spawn(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), '--who=sea', '--kind=tests', '--for=The rules, a minute', '--', process.execPath, script, 'rules:lib', '--all'], { env: { ...process.env, STARGATE_TURNS: turns }, stdio: ['ignore', 'pipe', 'pipe'] });
    let out = '';
    for (const s of [run.stdout, run.stderr]) s.on('data', (d) => (out += d));
    const ticket = () => { const f = existsSync(turns) && readdirSync(turns).find((x) => x.endsWith('.ticket')); return f ? JSON.parse(readFileSync(path.join(turns, f), 'utf8')) : {}; };
    await vi.waitFor(() => expect(ticket().lasts).toBeGreaterThan(777_000), { timeout: 25_000, interval: 200 });
    // (Three seconds of tests, a build and a crate begun: nobody has built yet.)
    expect(ticket().tested).toBe(88_000);
    expect(ticket().plan).toEqual(['build', 'test']);
    await new Promise((r) => run.on('close', r));
    expect(out).toContain('by how long the tests it is to run took the last time');
    const [line] = readFileSync(path.join(turns, 'done.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
    expect([line.code, line.tested > 0]).toEqual([0, true]);
    expect(readdirSync(turns).filter((f) => f.endsWith('.tests'))).toEqual([]);
  } finally {
    away(at);
  }
});
