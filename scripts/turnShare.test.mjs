import { execFileSync, spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { expect, test } from 'vitest';
import { follows, shares } from './turnShare.mjs';

test('one alone takes the computer but two threads, two halve it, three have what they had; the mode and the memory hold it', () => {
  const of = (mode, free = 30) => [1, 2, 3].map((n) => shares(n, mode, free, 16));
  expect(of('full')).toEqual([14, 7, 4]);
  expect(of('normal')).toEqual([12, 6, 4]);
  expect(of('slow')).toEqual([8, 4, 4]);
  expect(of('full', 8)).toEqual([4, 4, 4]);
  expect(shares(0, 'full', 30, 16)).toBe(14);
});

test('it is written as the others come and go, told to the command, and taken away', () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'share-'));
  try {
    let there = [{ started: 1 }, { started: 1, away: true }, {}];
    const s = follows(dir, 'a', () => there, () => 'full');
    const told = () => Number(readFileSync(s.file, 'utf8'));
    const alone = told();
    expect(alone).toBe(shares(1, 'full'));
    there = [...there, { started: 1 }, { started: 1 }];
    s.look();
    expect(told()).toBe(shares(3, 'full'));
    expect(s.env(true, {})).toMatchObject({ CARGO_MAKEFLAGS: '-j --jobserver-auth=stargate-turn-a', STARGATE_SHARE: s.file, CARGO_BUILD_JOBS: '4', RUST_TEST_THREADS: '4' });
    // Not held, or by numbers of its own: as it says.
    expect(s.env(false, {})).not.toHaveProperty('CARGO_MAKEFLAGS');
    const own = s.env(true, { CARGO_BUILD_JOBS: '2', RUST_TEST_THREADS: '1' });
    expect([own.CARGO_BUILD_JOBS, own.RUST_TEST_THREADS, own.CARGO_MAKEFLAGS, own.STARGATE_SHARE]).toEqual(['2', '1', undefined, undefined]);
    s.end();
    expect(existsSync(s.file)).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test.runIf(process.platform === 'win32')('its counter: more at once, fewer as they are given back, and right again after a compiler was killed', { timeout: 40_000 }, () => {
  const name = `stargate-try-${process.pid}`;
  const code = `$t = Get-Content -Raw -LiteralPath '${path.join(import.meta.dirname, 'turnCap.ps1')}'; Add-Type -TypeDefinition ([regex]::Match($t, "(?s)@'\\r?\\n(.*?)\\r?\\n'@").Groups[1].Value)
[Turns]::Jobs('${name}'); $c = [Threading.Semaphore]::OpenExisting('${name}')
function Left { Start-Sleep -Milliseconds 300; $n = 0; while ($c.WaitOne(0)) { $n++ }; if ($n) { [void]$c.Release($n) }; $n }
[Turns]::Share(14); $a = Left
1..13 | % { [void]$c.WaitOne(0) }; [Turns]::Share(4); $b = Left; [void]$c.Release(13); $d = Left
[Turns]::Share(8); $e = Left
1..2 | % { [void]$c.WaitOne(0) }; 1..6 | % { [Turns]::Whole() }; $f = Left
"$a $b $d $e $f"`;
  expect(execFileSync('powershell', ['-NoProfile', '-EncodedCommand', Buffer.from(code, 'utf16le').toString('base64')], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] }).trim()).toBe('13 0 3 7 7');
});

test.runIf(process.platform === 'win32')('compilers beyond its share go after the others, and no longer once it may take more; those of the compilers\' server by whom they work for', { timeout: 150_000 }, async () => {
  const dir = mkdtempSync(path.join(os.tmpdir(), 'share-'));
  // (Node by the names of the compilers and of their server.)
  const exe = (name) => { const to = path.join(dir, name); copyFileSync(process.execPath, to); return to; };
  const [rustc, server] = [exe('rustc-try.exe'), exe('sccache.exe')];
  const until = async (is) => { const end = Date.now() + 45_000; while (!is() && Date.now() < end) await new Promise((r) => setTimeout(r, 200)); return is(); };
  const mine = [];
  const starts = (cmd, words, more) => { const c = spawn(cmd, words, { stdio: ['ignore', 'pipe', 'inherit'], ...more }); mine.push(c.pid); return c; };
  const says = (c) => new Promise((r) => c.stdout.once('data', (d) => r(String(d).trim())));
  try {
    writeFileSync(path.join(dir, 'mode.json'), '{"mode":"full"}');
    const [share, log] = [path.join(dir, 'a.share'), path.join(dir, 'moved.txt')];
    writeFileSync(share, '14');
    const turn = starts(process.execPath, ['-e', 'setInterval(() => {}, 1000)']);
    // Three of ours and one of another turn, none of which the turn started.
    const four = await says(starts(server, ['-e', `const one = (t) => require('child_process').spawn(process.argv[1], ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore', env: { ...process.env, STARGATE_TICKETS: t } }).pid; console.log([';a;', ';a;', ';a;', ';b;'].map(one).join(' ')); setInterval(() => {}, 1000)`, rustc]));
    const pids = four.split(' ').map(Number);
    mine.push(...pids);
    const [ours, other] = [pids.slice(0, 3), pids[3]];
    const held = starts('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', path.join(import.meta.dirname, 'turnCap.ps1'), '-Of', String(turn.pid), '-Dir', dir, '-Slow', '50', '-Normal', '75', '-Full', '0', '-Server', '-Ticket', 'a', '-Share', share, '-Jobs', `stargate-try-back-${process.pid}`], { env: { ...process.env, STARGATE_CAPLOG: log, STARGATE_RUSTC: 'rustc-try' } });
    expect(await says(held)).toBe('held');
    const { PRIORITY_BELOW_NORMAL: BELOW, PRIORITY_NORMAL: USUAL } = os.constants.priority;
    // By what this holder says it did: a turn these tests run in, held to a part of the threads, moves the same programs, and this one moves them back for that alone
    // (2026-12-31: both were seen, and the test was over before its own had begun). What they are is looked at too where no turn is.
    const told = () => new Map((existsSync(log) ? readFileSync(log, 'utf8') : '').trim().split('\n').filter(Boolean).map((l) => l.split(' ').map(Number)));
    const alone = !process.env.STARGATE_TICKETS;
    const all = (windows, to) => ours.every((p) => told().get(p) === windows && (!alone || os.getPriority(p) === to));
    writeFileSync(share, '1');
    expect(await until(() => all(0x4000, BELOW))).toBe(true);
    writeFileSync(share, '7');
    expect(await until(() => all(0x20, USUAL))).toBe(true);
    expect(told().has(other)).toBe(false);
  } finally {
    for (const p of mine) try { process.kill(p); } catch { /* over */ }
    await new Promise((r) => setTimeout(r, 500));
    rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
  }
});
