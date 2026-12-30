import { execFileSync, spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, expect, test, vi } from 'vitest';
import { AT_ONCE, FAIR_MS, PASSED_MS, SOON_MS, WITH_ROOM, copies, copyOpened, kindOf, lifted, mayStart, mode, opens, paused, read, stuck, tellsTime, told, unread } from './turn.mjs';
import { doorClosed } from './turnTimed.mjs';
import { longest } from './turnHeld.mjs';
import { LATELY_MS, MODES, cardRoomy, joined, lately, roomy, summed, takes } from './turnLoad.mjs';

// (Several start PowerShell or Node: seconds each, where three jobs take all of the processor.)
vi.setConfig({ testTimeout: 30_000 });

const t = (id, who, asked, more = {}) => ({ id, who, asked, ...more });

test('two heavy jobs run at once, the third waits for a turn', () => {
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2), t('c', 'editor', 3)];
  expect(AT_ONCE).toBe(2);
  expect(mayStart(all, 'b', 10)).toBe(true);
  expect(mayStart(all, 'c', 10)).toBe(false);
  expect(mayStart(all, 'a', 10)).toBe(false);
});

test('a session with a job running lets one with none go first', () => {
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'main', 2), t('c', 'editor', 3)];
  expect(mayStart(all, 'b', 10)).toBe(false);
  expect(mayStart(all, 'c', 10)).toBe(true);
});

test('a job waits for what its own session asked before it, however it is put forward', () => {
  const build = t('a', 'suns', 1, { kind: 'build', root: 'x' });
  const shots = t('b', 'suns', 2, { kind: 'pictures', root: 'x' });
  const other = t('c', 'editor', 3);
  const may = (all) => all.filter((o) => mayStart(all, o.id, 10)).map((o) => o.id).join('');
  expect(may([build, { ...shots, put: 0 }, other])).toBe('ac');
  // While the build runs too, with a turn free; not once it is over.
  expect(may([{ ...build, started: 1 }, { ...shots, put: 0, brief: true }])).toBe('');
  expect(may([shots])).toBe('b');
  // In another folder it uses nothing of it; beside a copy that is open its session goes on.
  expect(may([build, { ...shots, root: 'y' }])).toBe('ab');
  expect(may([{ ...build, kind: 'open', started: 1 }, { ...shots, kind: 'tests' }])).toBe('b');
  // A timing that waits for its own build holds nobody back, that build least of all.
  const timing = { ...shots, kind: undefined, timing: true, put: 0 };
  expect(may([build, timing, other])).toBe('ac');
  expect(may([timing, other])).toBe('b');
  // Put first, it brings what it waits for along, just before it; the last one put is before them still.
  expect(lifted(['b'], [build, shots, other])).toEqual(['a', 'b']);
  expect(lifted(['c', 'b', 'a', 'gone'], [build, shots, other])).toEqual(['c', 'a', 'b']);
  expect(lifted(['b'], [{ ...build, started: 1 }, shots])).toEqual(['b']);
});

test('a timing runs alone, and nothing starts beside it', () => {
  const running = [t('a', 'main', 1, { started: 1 }), t('b', 'load', 2, { timing: true })];
  expect(mayStart(running, 'b', 10)).toBe(false);
  expect(mayStart([running[1]], 'b', 10)).toBe(true);
  const timing = [t('b', 'load', 2, { timing: true, started: 5 }), t('c', 'plants', 6), t('d', 'stones', 7, { timing: true })];
  expect(mayStart(timing, 'c', 10)).toBe(false);
  expect(mayStart(timing, 'd', 10)).toBe(false);
  // (The next timing follows it at once, whoever asked before: the line has it first.)
  expect(doorClosed(timing)).toBe(true);
  expect(mayStart(timing.slice(1), 'd', 10)).toBe(true);
});

// (The owner, 2026-12-26: "when new jobs appear they do that the slot, and when those jobs are long too, timings basically get stuck in the waiting list".)
test('from when a timing asks, no job starts that would keep it waiting longer than those that run', () => {
  const MIN = 60_000;
  const all = [t('a', 'main', 1, { started: 1, lasts: 20 * MIN }), t('b', 'load', 1, { timing: true }), t('c', 'plants', 2, { lasts: 14 * MIN }), t('d', 'hud', 3, { lasts: 3 * MIN }), t('e', 'sea', 4)];
  const go = (of, now, more) => of.filter((o) => mayStart(of, o.id, now, more)).map((o) => o.id);
  expect(doorClosed(all)).toBe(true);
  // Twenty minutes ahead, both go in their turn; ten, only the short one; once it is late, that one again (the owner, 2026-12-30). One that told no time never does.
  expect(go(all, 5, { most: WITH_ROOM })).toEqual(['c', 'd']);
  expect(go(all, 10 * MIN, { most: WITH_ROOM })).toEqual(['d']);
  expect(go(all, 18 * MIN, { most: WITH_ROOM })).toEqual([]);
  expect(go(all, 25 * MIN)).toEqual(['d']);
  // However many come one after another, the timing starts when the first long one ends.
  expect(go([{ ...all[3], id: 'x', started: 10 * MIN }, ...all.slice(1, 3)], 11 * MIN)).toEqual([]);
  expect(go(all.slice(1), 20 * MIN)).toEqual(['b']);
  // The first done, the second goes before the heavy jobs that wait.
  expect(go([t('f', 'stones', 6, { timing: true }), ...all.slice(2)], 10)).toEqual(['f']);
});

test('two runs of pictures are kept apart while something else waits, for a while, and never leave a slot empty', () => {
  const pictures = { kind: 'pictures' };
  const all = [t('a', 'main', 1, { started: 1, ...pictures }), t('b', 'plants', 2, pictures), t('c', 'editor', 3, { kind: 'tests' })];
  expect(mayStart(all, 'b', 10)).toBe(false);
  expect(mayStart(all, 'c', 10)).toBe(true);
  expect(mayStart(all, 'b', 2 + PASSED_MS)).toBe(true);
  expect(mayStart(all.slice(0, 2), 'b', 10)).toBe(true);
  // (Both slots free: the two that start together are not both of pictures.)
  const none = [t('a', 'main', 1, pictures), ...all.slice(1)];
  expect(['a', 'b', 'c'].filter((id) => mayStart(none, id, 10))).toEqual(['a', 'c']);
});

test('a merge of the overview goes before all that wait, timings too, and beside no timing that runs', () => {
  const first = t('z', 'merging', 9, { first: true });
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2), t('c', 'load', 3, { timing: true }), t('d', 'sea', 4, { timing: true }), first];
  expect(['b', 'c', 'd', 'z'].filter((id) => mayStart(all, id, 10))).toEqual(['z']);
  expect(['b', 'c', 'd', 'z'].filter((id) => mayStart(all.slice(1), id, 10))).toEqual(['z']);
  expect(mayStart([t('a', 'load', 1, { timing: true, started: 1 }), first], 'z', 10)).toBe(false);
  expect(told(['--who=merging', '--first', '--', 'x']).first).toBe(true);
  // (Who had it for what the owner put before the rest has it no more once that is merged.)
  expect(() => told(['--who=3d-design', '--first', '--', 'x'])).toThrow();
  expect(() => told(['--who=plants', '--first', '--', 'x'])).toThrow();
  expect(() => told(['--who=merging', '--first', '--timing', '--', 'x'])).toThrow();
});

test('a timing waits for the open copies, the others go on, and none more is opened', () => {
  const timing = t('b', 'load', 2, { timing: true, copies: ['editor'], loose: true });
  const late = 10;
  const all = [timing, t('c', 'plants', 3), t('d', 'sea', 4, { kind: 'open' }), t('e', 'main', 5)];
  expect(['b', 'c', 'd', 'e'].filter((id) => mayStart(all, id, late))).toEqual(['c', 'e']);
  // Closed: the timing holds the others back again, and goes.
  const closed = [{ ...timing, copies: undefined, loose: undefined }, ...all.slice(1)];
  expect(['b', 'c', 'd', 'e'].filter((id) => mayStart(closed, id, late))).toEqual(['b']);
  // One of another session, which has no copy to wait for, goes meanwhile.
  expect(mayStart([timing, t('f', 'editor', 6, { timing: true })], 'f', 10)).toBe(true);
  // One that holds a turn is waited for as any job is: what would last longer than it doesn't start.
  const held = [t('g', 'editor', 1, { started: 1, kind: 'open', lasts: 60_000 }), { ...timing, loose: undefined }, { ...all[1], lasts: 50_000 }, { ...all[3], lasts: 90_000 }];
  expect(['b', 'c', 'e'].filter((id) => mayStart(held, id, late, { most: WITH_ROOM }))).toEqual(['c']);
});

test('a copy is told by who opened it, and forgotten once closed; its own checkout does not wait for it', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'copies-'));
  const before = process.env.STARGATE_TURN;
  try {
    expect(copies(at, undefined, () => { throw new Error('nothing told, nothing asked'); })).toEqual([]);
    process.env.STARGATE_TURN = 'editor';
    copyOpened(7, at);
    copyOpened(8, at);
    const own = JSON.parse(readFileSync(path.join(at, '7.copy'), 'utf8')).root;
    expect(copies(at, 'elsewhere', () => new Map([[7, 'desk.exe'], [8, 'desk.exe']]))).toEqual(['editor']);
    expect(copies(at, own, () => new Map([[7, 'desk.exe']]))).toEqual([]);
    expect(readdirSync(at)).toEqual(['7.copy']);
    // By whatever name it runs, and not another program that has its number since.
    copyOpened(9, at, 'F:/x/covers.exe');
    expect(copies(at, 'elsewhere', () => new Map([[9, 'Covers.exe']]))).toEqual(['editor']);
    expect(readdirSync(at)).toEqual(['9.copy']);
    expect(copies(at, 'elsewhere', () => new Map([[9, 'svchost.exe']]))).toEqual([]);
    expect(readdirSync(at)).toEqual([]);
    // As Windows tells it, and where it does not answer.
    copyOpened(process.pid, at, process.execPath);
    expect(copies(at, 'elsewhere')).toEqual(['editor']);
    expect(copies(at, 'elsewhere', () => new Map())).toEqual(['editor']);
  } finally {
    if (before === undefined) delete process.env.STARGATE_TURN;
    else process.env.STARGATE_TURN = before;
    rmSync(at, { recursive: true, force: true });
  }
});

test('what a job is comes from its own word, else from what it is for, else from its command', () => {
  expect(kindOf('Snow ridges: built, pictures before and after, then their own tests', 'bash x.sh')).toBe('pictures');
  expect(kindOf("The bushes' tests, then clippy", 'bash look/pictures.sh')).toBe('tests');
  expect(kindOf('The game built once', 'cargo build')).toBe('build');
  expect(kindOf(undefined, 'target/live/desk.exe --shot=a.rgba')).toBe('pictures');
  expect(kindOf('Pictures of the bushes', 'node tools/drive.mjs F:/x/drive --open=desk.exe --world=3000')).toBe('open');
  expect(kindOf('Why one load did not end', 'bash ends.sh')).toBeUndefined();
  expect(told(['--who=plants', '--kind=pictures', '--', 'x']).kind).toBe('pictures');
  expect(() => told(['--who=plants', '--kind=big', '--', 'x'])).toThrow();
});

test('a note is shown once, to whom it is for, never to who wrote it', () => {
  const lines = [{ from: 'optimization', to: 'main', text: '1' }, { from: 'main', to: 'all', text: '2' }, { from: 'load', to: 'plants', text: '3' }].map((n) => JSON.stringify(n));
  expect(unread(lines, 'main', 0).map((n) => n.text)).toEqual(['1']);
  expect(unread(lines, 'plants', 0).map((n) => n.text)).toEqual(['2', '3']);
  expect(unread(lines, 'plants', 3)).toEqual([]);
});

test('the command after -- is kept as it is', () => {
  const o = told(['--who=plants', '--timing', '--', 'cargo', 'test', '--', '--nocapture', '--who=x']);
  expect(o).toMatchObject({ who: 'plants', timing: true, command: ['cargo', 'test', '--', '--nocapture', '--who=x'] });
  expect(() => told(['--who=../x'])).toThrow();
});

test('what a turn took is told in short: with others beside it, alone, and with room for one more', () => {
  const look = (cpu, beside, waited, free = 30) => ({ cpu, beside, waited, free });
  const looks = [look(40, 0, true), look(50, 0, false, 12.4), look(100, 1, true), look(90, 1, true)];
  expect(summed(looks, [{ busy: 20, held: 9000 }, { busy: 41, held: 11000 }], 5000)).toEqual({ cpu: 70, high: 90, alone: 45, beside: 1, free: 12, card: 31, held: 11000, room: 5 });
  expect(summed([look(30, 1, false)], [])).toEqual({ cpu: 30, high: 30, alone: undefined, beside: 1, free: 30, card: undefined, held: undefined, room: 0 });
  expect(summed([], [])).toBeUndefined();
});

const dir = mkdtempSync(path.join(os.tmpdir(), 'turns-'));
afterAll(() => rmSync(dir, { recursive: true, force: true }));
const run = (...args) =>
  new Promise((done) => {
    const c = spawn(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), ...args], { env: { ...process.env, STARGATE_TURNS: dir } });
    let out = '';
    c.stdout.on('data', (d) => (out += d));
    c.stderr.on('data', (d) => (out += d));
    c.on('exit', (code) => done({ code, out }));
  });

test('for real: four at once are never more than two, exit codes pass through, no turn is left', async () => {
  const log = path.join(dir, 'log').replaceAll('\\', '/');
  // (Long enough for two to meet where the computer is busy: 700 ms was not, 2026-12-24.)
  const job = `const f=require('fs');f.appendFileSync('${log}','+');setTimeout(()=>{f.appendFileSync('${log}','-');process.exit(3)},2500)`;
  await run('--who=optimization', '--to=main', '--say=hello');
  const all = await Promise.all(['main', 'plants', 'editor', 'load'].map((w) => run(`--who=${w}`, '--', process.execPath, '-e', job)));
  expect(all.map((r) => r.code)).toEqual([3, 3, 3, 3]);
  expect(all[0].out).toContain('NOTE from optimization');
  expect(all[1].out).not.toContain('hello');
  let now = 0;
  let most = 0;
  for (const c of readFileSync(log, 'utf8')) most = Math.max(most, (now += c === '+' ? 1 : -1));
  expect(most).toBe(2);
  const done = readFileSync(path.join(dir, 'done.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  expect(done).toHaveLength(4);
  for (const d of done) expect(d.load.cpu >= 0 && d.load.cpu <= 100 && d.load.free >= 0).toBe(true);
  expect(readdirSync(dir).filter((f) => f.endsWith('.ticket') || f === 'lock')).toEqual([]);
  expect((await run('list')).out).toContain('nothing runs');
}, 60_000);

test('for real: a timing runs, its exit code passes through', async () => {
  const { code, out } = await run('--who=load', '--timing', '--', process.execPath, '-e', "console.log('timed'); process.exitCode = 4");
  expect(out).toContain('timed');
  expect(code).toBe(4);
}, 60_000);

test('a session that waits for a note is woken by one to its name, not by one to all', async () => {
  let ended = false;
  const waits = run('--who=merging', '--wait').then((r) => ((ended = true), r));
  await run('--who=plants', '--to=all', '--say=to everyone');
  await new Promise((r) => setTimeout(r, 4000)); // Not an animation: longer than it goes between two looks.
  expect(ended).toBe(false);
  await run('--who=plants', '--to=merging', '--say=moss is done');
  const { code, out } = await waits;
  expect(code).toBe(0);
  expect(out).toContain('to everyone');
  expect(out).toContain('moss is done');
  expect((await run('--who=merging', '--wait', '--', 'x')).code).toBe(1);
}, 30_000);

test('nobody waits for its own open copy: a timing beside it, or a job when open copies hold every turn', () => {
  const kept = { started: 1, kept: [7] };
  const mine = t('a', 'plants', 1, kept);
  const job = t('c', 'plants', 3);
  expect(stuck([mine, job], 'c')).toBe(false);
  expect(stuck([mine, t('b', 'sea', 2, { started: 2 }), job], 'c')).toBe(false);
  expect(stuck([mine, t('b', 'sea', 2, kept), job], 'c')).toBe(true);
  expect(stuck([t('b', 'sea', 2, kept), t('d', 'editor', 2, kept), job], 'c')).toBe(false);
  expect(stuck([mine, { ...job, timing: true }], 'c')).toBe(true);
});

test('two turns run the game at once, each session one copy, where the card has the room; a third waits, the others go on', () => {
  const copy = { kind: 'open' };
  const all = [t('a', 'plants', 1, { started: 1, ...copy }), t('b', 'sea', 2, copy), t('c', 'land', 3, { kind: 'tests' })];
  expect(['b', 'c'].filter((id) => mayStart(all, id, 10))).toEqual(['c']);
  expect(MODES.normal.games).toBe(2);
  expect(mayStart(all.slice(0, 2), 'b', 10)).toBe(true);
  expect(mayStart(all.slice(0, 2).map((o) => ({ ...o, who: 'plants' })), 'b', 10)).toBe(false);
  expect(mayStart([all[0], { ...all[1], full: true }], 'b', 10)).toBe(false);
  // One that saw the card full gives its place in line, and is not held once no other runs the game.
  const full = [t('a', 'plants', 1, { started: 1, kind: 'pictures' }), t('b', 'sea', 2, { ...copy, full: true }), t('c', 'land', 9e9, { kind: 'tests' })];
  expect(['b', 'c'].filter((id) => mayStart(full, id, 9e9))).toEqual(['c']);
  expect(mayStart(full.slice(1), 'b', 9e9)).toBe(true);
  // A third game, pictures or a copy, waits beside a free place, which goes to the next.
  const two = [all[0], t('b', 'sea', 2, { started: 2, kind: 'pictures' }), t('d', 'land', 3, copy), t('e', 'hud', 4, { kind: 'pictures' }), t('f', 'sound', 5, { kind: 'build' })];
  expect(['d', 'e', 'f'].filter((id) => mayStart(two, id, 9e9, { most: WITH_ROOM }))).toEqual(['f']);
  expect(['b', 'c'].filter((id) => mayStart(all.slice(1), id, 10))).toEqual(['b', 'c']);
  // One's own second would wait for the first without end.
  expect(stuck([{ ...all[0], kept: [7] }, t('d', 'plants', 4, copy)], 'd')).toBe(true);
  expect(stuck([{ ...all[0], kept: [7] }, all[1]], 'b')).toBe(false);
});

test('a script that opens a copy is known as one by what it holds', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'opens-'));
  try {
    const script = path.join(at, 'look.sh').replaceAll('\\', '/');
    writeFileSync(script, 'cargo build\nnode tools/drive.mjs F:/x \\\n  --open=desk.exe\n');
    expect([opens(['bash', script]), opens(['bash', '-c', `cd rust && bash ${script}`]), opens(['node', 'tools/drive.mjs', 'F:/x', '--open=a.exe'])]).toEqual([true, true, true]);
    writeFileSync(script, 'cargo build && node tools/drive.mjs F:/x close\n');
    expect([opens(['bash', script]), opens(['bash', 'nowhere.sh']), opens(['cargo', 'test'])]).toEqual([false, false, false]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a turn that tells no time is asked to', () => {
  expect(['Built, two minutes', 'Half a minute', 'some 3 min'].map(tellsTime)).toEqual([true, true, true]);
  expect([undefined, '', 'A second look at the sea'].map(tellsTime)).toEqual([false, false, false]);
});

test('two stretches of a turn are told as one, each by how long it was', () => {
  const a = { cpu: 80, high: 95, beside: 1, free: 20, room: 5 };
  const b = { cpu: 20, high: 40, alone: 20, beside: 0, free: 25, card: 30, held: 900, room: 10 };
  expect(joined(a, 1000, b, 3000)).toEqual({ cpu: 35, high: 95, alone: 20, beside: 1, free: 20, card: 30, held: 900, room: 15 });
  expect(joined(undefined, 0, b, 1)).toBe(b);
});

/** A turn of the folder `at`, started by Windows itself: the real turn that these tests run in would hold it too, to the mode the owner has picked, and let go
 *  of what it holds in full mode. Where it writes what it says, and its number. */
const apart = (at, ...args) => {
  const [starts, said, own] = ['starts.mjs', 'said.txt', 'pid.txt'].map((f) => path.join(at, f));
  writeFileSync(starts, `import { spawn } from 'node:child_process';
import { openSync, writeFileSync } from 'node:fs';
const to = openSync(${JSON.stringify(said)}, 'w');
const c = spawn(process.execPath, ${JSON.stringify([path.join(import.meta.dirname, 'turn.mjs'), ...args])}, { env: { ...process.env, STARGATE_TURNS: ${JSON.stringify(at)} }, stdio: ['ignore', to, to], windowsHide: true });
writeFileSync(${JSON.stringify(own)}, String(c.pid));
`);
  const quoted = `"${process.execPath}" "${starts}"`.replaceAll("'", "''");
  const hidden = 'New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ ShowWindow = [uint16]0 }';
  execFileSync('powershell', ['-NoProfile', '-Command', `[void](Invoke-CimMethod Win32_Process -MethodName Create -Arguments @{ CommandLine = '${quoted}'; ProcessStartupInformation = (${hidden}) })`]);
  return [said, own];
};

test.runIf(process.platform === 'win32')('a turn that leaves a copy open is held until the copy is closed, then written once', { timeout: 240_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'kept-'));
  // (A turn starts PowerShell, seconds where three jobs take all of the processor.)
  const until = async (what) => {
    for (const from = Date.now(); Date.now() - from < 90_000;) {
      const got = what();
      if (got) return got;
      await new Promise((r) => setTimeout(r, 100)); // Not an animation: a test's own wait.
    }
    throw new Error('waited 90 s for nothing');
  };
  let copy;
  try {
    // (A program that stands for the game: it runs on once the turn's command is over.)
    const here = JSON.stringify(new URL('./turn.mjs', import.meta.url).href);
    const opens = `const { spawn } = await import('node:child_process'); const { copyOpened } = await import(${here}); const c = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 200000)'], { detached: true, stdio: 'ignore' }); c.unref(); copyOpened(c.pid); process.exit(0);`;
    const [said] = apart(at, '--who=sea', '--for=A copy opened', '--', process.execPath, '--input-type=module', '-e', opens);
    await until(() => existsSync(said) && readFileSync(said, 'utf8').includes('keeps this turn until it is closed'));
    const tickets = () => readdirSync(at).filter((f) => f.endsWith('.ticket'));
    const held = JSON.parse(readFileSync(path.join(at, tickets()[0]), 'utf8'));
    [copy] = held.kept;
    expect([held.who, held.kind, held.started > 0, readdirSync(at).includes('done.jsonl')]).toEqual(['sea', 'open', true, false]);
    expect(execFileSync('powershell', ['-NoProfile', '-Command', `Start-Sleep 2; (Get-Process -Id ${copy}).PriorityClass`], { encoding: 'utf8' }).trim(), 'held still, by what keeps the turn').toBe('BelowNormal');
    process.kill(copy);
    copy = undefined;
    await until(() => !tickets().length);
    const done = readFileSync(path.join(at, 'done.jsonl'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
    expect(done.map((d) => [d.who, d.kind, d.kept, d.code, d.ended > held.started])).toEqual([['sea', 'open', true, 0, true]]);
    expect(readdirSync(at).filter((f) => f.endsWith('.copy'))).toEqual([]);
  } finally {
    if (copy) process.kill(copy);
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

test("the owner's own game goes before all, waits for what runs, then nothing starts beside it but another of theirs", () => {
  const play = { timing: true, play: true };
  const all = [t('a', 'sea', 1, { started: 1 }), t('b', 'merging', 2, { first: true }), t('c', 'plants', 3, { timing: true }), t('d', 'land', 4), t('g', 'owner', 9, play)];
  const go = (tickets) => tickets.map((o) => o.id).filter((id) => mayStart(tickets, id, 10));
  expect(go(all)).toEqual([]);
  expect(go(all.slice(1))).toEqual(['g']);
  const playing = [...all.slice(1, 4), t('g', 'owner', 9, { ...play, started: 9, kept: [7] })];
  expect(go(playing)).toEqual([]);
  expect(go([...playing, t('h', 'owner', 12, play)])).toEqual(['h']);
  expect(stuck([t('a', 'sea', 1, { started: 1, kept: [7] }), t('g', 'owner', 9, play)], 'g')).toBe(false);
});

test('a job is told where the owner says whether hidden runs are seen and open copies heard; a timing of the first alone', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'seen-'));
  const told = (...more) => execFileSync(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), '--who=sea', '--for=a trial, one minute', ...more, '--', process.execPath, '-p', '"told "+[process.env.STARGATE_SHOW,process.env.STARGATE_SOUND]'], { env: { ...process.env, STARGATE_TURNS: at, STARGATE_SHOW: 'old', STARGATE_SOUND: 'old' }, encoding: 'utf8' });
  try {
    expect(told()).toContain(`told ${path.join(at, 'show.json')},${path.join(at, 'sound.json')}`);
    expect(told('--timing')).toMatch(/show\.json,\s/);
  } finally {
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
}, 60_000);

test('paused, what runs ends and nothing starts but their own game, until they start the turns again', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'pause-'));
  const asks = (...args) => execFileSync(process.execPath, [new URL('./turn.mjs', import.meta.url).pathname.replace(/^\/(?=\w:)/, ''), ...args], { env: { ...process.env, STARGATE_TURNS: at }, encoding: 'utf8' });
  try {
    expect([paused(at), asks('list')]).toEqual([false, 'nothing runs, nobody waits\n']);
    writeFileSync(path.join(at, 'paused.json'), '{"at":1}');
    expect(paused(at)).toBe(true);
    expect(asks('list')).toContain('paused the turns');
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
  const all = [t('b', 'merging', 2, { first: true }), t('c', 'plants', 3, { timing: true }), t('d', 'land', 4)];
  const go = (tickets) => tickets.map((o) => o.id).filter((id) => mayStart(tickets, id, 10, { stopped: true }));
  expect(go(all)).toEqual([]);
  expect(go([...all, t('g', 'owner', 9, { timing: true, play: true })])).toEqual(['g']);
});

test("the owner's game keeps its place while its window is open, though what asked for it is gone and has said nothing for an hour", () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'place-'));
  try {
    const gone = 2 ** 30;
    const left = (id, more) => writeFileSync(path.join(at, `${id}.ticket`), JSON.stringify({ id, who: 'owner', timing: true, pid: gone, asked: 1, ...more }));
    left('open', { play: true, kept: [process.pid] });
    left('shut', { play: true, kept: [gone] });
    left('sea', { who: 'sea' });
    expect(read(at, Date.now() + 3_600_000).map((o) => o.id)).toEqual(['open']);
    expect(readdirSync(at)).toEqual(['open.ticket']);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a turn is waited for though nobody can read what it says any more', { timeout: 40_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'mute-'));
  const script = new URL('./turn.mjs', import.meta.url).pathname.replace(/^\/(?=\w:)/, '');
  const runs = ['1', '2'].map((id) => path.join(at, `${id}.ticket`));
  const shut = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore' });
  try {
    runs.forEach((f, k) => writeFileSync(f, JSON.stringify({ id: `${k + 1}`, who: `sea${k}`, kind: 'build', pid: process.pid, purpose: 'A build', asked: 1, started: Date.now() })));
    const game = spawn(process.execPath, [script, '--who=owner', '--play', '--for=The game', `--until=${shut.pid}`], { env: { ...process.env, STARGATE_TURNS: at }, stdio: ['ignore', 'pipe', 'ignore'] });
    game.stdout.destroy();
    const over = new Promise((r) => game.on('exit', r));
    const still = () => Promise.race([over.then((code) => `over, ${code}`), new Promise((r) => setTimeout(() => r('waits'), 3000))]); // Not an animation: a test's own wait.
    expect(await still()).toBe('waits');
    // (It speaks again as one of the two ends: the word it fell at.)
    rmSync(runs[0]);
    expect(await still()).toBe('waits');
    rmSync(runs[1]);
    expect(await over).toBe(0);
  } finally {
    shut.kill();
    await new Promise((r) => setTimeout(r, 3500)); // Not an animation: its keeper lets go of the folder.
    rmSync(at, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  }
});

test("only the owner's own game is asked for so", () => {
  expect(told(['--who=owner', '--play', '--until=7'])).toMatchObject({ who: 'owner', play: true, timing: true, until: 7 });
  expect(() => told(['--who=plants', '--play', '--until=7'])).toThrow('--play');
  expect(() => told(['--who=owner', '--', 'cargo', 'build'])).toThrow('--play');
  expect(() => told(['--who=owner', '--play'])).toThrow('--until');
});

test('the game waits for a turn that runs, tells the session whose copy is open, and keeps both until its window is closed', { timeout: 40_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'play-'));
  const script = new URL('./turn.mjs', import.meta.url).pathname.replace(/^\/(?=\w:)/, '');
  const pause = (ms) => new Promise((r) => setTimeout(r, ms)); // Not an animation: a test's own wait.
  const until = async (what) => {
    for (let k = 0; k < 150; k++) {
      if (what()) return;
      await pause(100);
    }
    throw new Error('waited 15 s for nothing');
  };
  const copy = path.join(at, '1.ticket');
  // (The window the game is started from: a program that is over with it.)
  const shut = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { stdio: 'ignore' });
  try {
    writeFileSync(copy, JSON.stringify({ id: '1', who: 'sea', kind: 'open', kept: [7], pid: process.pid, purpose: 'A copy', asked: 1, started: Date.now() }));
    let said = '';
    let over = false;
    const game = spawn(process.execPath, [script, '--who=owner', '--play', '--for=The game', `--until=${shut.pid}`], { env: { ...process.env, STARGATE_TURNS: at }, stdio: ['ignore', 'pipe', 'inherit'] });
    game.stdout.on('data', (d) => (said += d));
    game.on('exit', () => (over = true));
    await until(() => said.includes('its copy is open'));
    await pause(700);
    expect(over).toBe(false);
    expect(unread(readFileSync(path.join(at, 'notes.jsonl'), 'utf8').trim().split('\n'), 'sea', 0).map((n) => n.text)).toEqual([expect.stringContaining('The owner waits to play')]);
    rmSync(copy);
    await until(() => over);
    const tickets = () => readdirSync(at).filter((f) => f.endsWith('.ticket'));
    const held = JSON.parse(readFileSync(path.join(at, tickets()[0]), 'utf8'));
    expect([held.who, held.play, held.timing, held.started > 0, held.kept, held.root]).toEqual(['owner', true, true, true, [shut.pid], undefined]);
    shut.kill();
    await until(() => !tickets().length);
    expect(JSON.parse(readFileSync(path.join(at, 'done.jsonl'), 'utf8'))).toMatchObject({ who: 'owner', play: true, timing: true, code: 0 });
  } finally {
    shut.kill();
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

test('a third job starts beside two only where there is room for it, in its turn', () => {
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2, { started: 2 }), t('c', 'editor', 3), t('d', 'land', 4)];
  const room = { most: WITH_ROOM };
  expect(['c', 'd'].filter((id) => mayStart(all, id, 10))).toEqual([]);
  expect(['c', 'd'].filter((id) => mayStart(all, id, 10, room))).toEqual(['c']);
  expect(mayStart([...all.slice(0, 2), { ...all[2], started: 5 }, all[3]], 'd', 10, room)).toBe(false);
  // Never beside a timing, nor where one waits, nor paused.
  expect(mayStart([t('z', 'load', 1, { timing: true, started: 1 }), all[2]], 'c', 10, room)).toBe(false);
  expect(mayStart([...all, t('y', 'load', 5, { timing: true })], 'c', 10, room)).toBe(false);
  expect(mayStart(all, 'c', 10, { ...room, stopped: true })).toBe(false);
});

test('there is room by the processor of late, what has just started and what the job takes, under the share of the mode', () => {
  const at = { busy: 90, young: [], need: 25, free: 30, third: MODES.normal.third };
  expect(roomy(at)).toBe(true);
  expect(roomy({ ...at, busy: 96 })).toBe(false);
  expect(roomy({ ...at, third: MODES.full.third })).toBe(true);
  // (In Normal whatever the processor does, or before it was looked at; the memory still counts.)
  for (const busy of [100, undefined]) expect(roomy({ ...at, busy, young: [90], third: MODES.full.third })).toBe(true);
  expect(roomy({ ...at, busy: 10, free: 8, third: MODES.full.third })).toBe(false);
  expect(roomy({ ...at, young: [10] })).toBe(false);
  expect(roomy({ ...at, busy: undefined })).toBe(false);
  expect(roomy({ ...at, busy: 10, free: 8 })).toBe(false);
});

test("what a job takes is told by those before it, its session's own first, measured alone", () => {
  const d = (who, kind, alone, more = {}) => ({ who, kind, load: { alone }, ...more });
  const past = [d('sea', 'tests', 38), d('sea', 'tests', 40), d('sea', 'tests', 90, { slow: true }), d('sea', 'tests', undefined), d('sea', 'build', 90), ...[18, 18, 28, 28, 28].map((a) => d('land', 'tests', a))];
  expect(takes(past, { who: 'sea', kind: 'tests' })).toBe(20);
  expect(takes([...past, d('sea', 'tests', 48)], { who: 'sea', kind: 'tests' })).toBe(32);
  expect(takes([], { who: 'sea', kind: 'tests' })).toBe(26);
  // (Alone it takes the whole computer, beside others no more than it is left there; a copy of the game takes what it takes.)
  expect(['tests', 'open'].map((kind) => takes([d('sea', kind, 95), d('sea', kind, 95), d('sea', kind, 95)], { who: 'sea', kind }))).toEqual([32, 87]);
});

test('the processor of late is the mean of the last half minute, unknown before it was watched as long', () => {
  let now = 0;
  let work = 0;
  const busy = lately(() => ({ work, all: now }), () => now);
  const goes = (ms, share) => ((now += ms), (work += ms * share), busy());
  expect(busy()).toBeUndefined();
  expect(goes(LATELY_MS / 2, 1)).toBeUndefined();
  expect(goes(LATELY_MS / 2, 0)).toBeCloseTo(50);
  goes(LATELY_MS / 2, 0);
  expect(goes(LATELY_MS / 2, 0)).toBeCloseTo(0);
});

test('one more game has room on the card with those that open meanwhile counted; none where nothing tells', () => {
  expect([cardRoomy(0, () => 5000), cardRoomy(1, () => 5000), cardRoomy(1, () => 9000), cardRoomy(0, () => 11_000), cardRoomy(0, () => undefined)]).toEqual([true, true, false, false, false]);
});

test('the mode is the one the owner picked, as usual where nothing is told', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'mode-'));
  try {
    const picked = (text) => (writeFileSync(path.join(at, 'mode.json'), text), mode(at));
    expect(mode(at)).toBe('normal');
    expect([picked('{"mode":"slow"}'), picked('{"mode":"full","at":1}'), picked('{"mode":"toString"}'), picked('{')]).toEqual(['slow', 'full', 'normal', 'normal']);
    expect(MODES.slow.cap).toBe(50);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test("in the owner's slow mode: two jobs, one game among them, no timing starts nor holds the others back", () => {
  const slow = { how: 'slow' };
  const late = 2 + PASSED_MS;
  const all = [t('a', 'main', 1, { started: 1, kind: 'open' }), t('b', 'load', 2, { timing: true }), t('c', 'sea', 3, { timing: true }), t('d', 'land', 4, { kind: 'pictures' }), t('e', 'hud', 5, { kind: 'build' }), t('f', 'sound', 6, { kind: 'tests' })];
  const go = (tickets) => tickets.filter((o) => mayStart(tickets, o.id, late, slow)).map((o) => o.id);
  expect(go(all)).toEqual(['e']);
  expect(go(all.slice(0, 4))).toEqual([]);
  expect(go(all.slice(1, 3))).toEqual([]);
  expect(go([all[0], { ...all[4], started: 5 }, all[5]])).toEqual([]);
  // Over, the timings are first again.
  expect(mayStart(all.slice(1), 'b', late)).toBe(true);
  // Their own game goes as ever.
  expect(mayStart([t('g', 'owner', 9, { play: true, timing: true })], 'g', late, slow)).toBe(true);
});

// (Windows gives a number again: what another program starts under one that a turn's had is not the turn's, or the owner's own would be slowed.)
test.runIf(process.platform === 'win32')('what has the number of a program of the turn that is over is not the turn\'s', { timeout: 30_000 }, () => {
  const script = path.join(import.meta.dirname, 'turnCap.ps1');
  const code = `$t = Get-Content -Raw -LiteralPath '${script}'; Add-Type -TypeDefinition ([regex]::Match($t, "(?s)@'\\r?\\n(.*?)\\r?\\n'@").Groups[1].Value)
"$([Turns]::Came(5, 5, 7)) $([Turns]::Came(5, 5, 4)) $([Turns]::Came(5, 0, 7)) $([Turns]::Came(5, 9, 7)) $([Turns]::Came(5, 9, 12))"`;
  // There still; made before it; over; over, and another has its number since: what the first made, what the other did.
  expect(execFileSync('powershell', ['-NoProfile', '-EncodedCommand', Buffer.from(code, 'utf16le').toString('base64')], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()).toBe('True False True True False');
});

test.runIf(process.platform === 'win32')('for real: what a turn runs is held to the threads of the mode, whatever started it, and let go of', { timeout: 150_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'held-'));
  const file = path.join(at, 'mode.json');
  writeFileSync(file, '{"mode":"slow"}');
  // (One that another starts, which is over at once: nothing leads from the turn to it any more.)
  const last = "setTimeout(() => {}, 120000)";
  const between = `const c = require('child_process').spawn(process.execPath, ['-e', ${JSON.stringify(last)}], { detached: true, stdio: 'ignore' }); c.unref(); console.log('at work ' + c.pid); setTimeout(() => process.exit(0), 1500)`;
  const job = `require('child_process').spawn(process.execPath, ['-e', ${JSON.stringify(between)}], { stdio: 'inherit' }); setTimeout(() => {}, 120000)`;
  const [said, own] = apart(at, '--who=load', '--', process.execPath, '-e', job);
  const told = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : '');
  const turn = () => Number(told(own)) || undefined;
  const pid = () => Number(/at work (\d+)/.exec(told(said))?.[1]) || undefined;
  const goes = () => {
    const [first, threads] = execFileSync('powershell', ['-NoProfile', '-Command', `$p = Get-Process -Id ${pid()}; "$($p.PriorityClass) $($p.ProcessorAffinity.ToInt64())"`], { encoding: 'utf8' }).trim().split(' ');
    return [first, [...BigInt(threads).toString(2)].filter((b) => b === '1').length];
  };
  const all = os.cpus().length;
  const pause = (ms) => new Promise((r) => setTimeout(r, ms)); // Not an animation: a test's own wait.
  // (The helper looks each second or so, later where the computer is busy: waited for, up to 30 s.)
  const comes = async (what) => {
    for (let k = 0; k < 60 && String(goes()) !== String(what); k++) await pause(500);
    expect(goes()).toEqual(what);
  };
  try {
    // (Three programs start one after the other, held to few threads: slow beside a build.)
    for (let k = 0; k < 600 && !pid(); k++) await pause(100);
    expect(pid(), `the job's own program began: ${told(said)}`).toBeTruthy();
    expect(told(said)).not.toContain('could not be held');
    expect(goes()).toEqual(['BelowNormal', Math.round((all * MODES.slow.cap) / 100)]);
    expect(read(at, Date.now(), false)[0].slow).toBe(true);
    await pause(2500);
    writeFileSync(file, '{"mode":"full"}');
    await comes(['Normal', all]);
    rmSync(file);
    await comes(['BelowNormal', Math.round((all * MODES.normal.cap) / 100)]);
    // The turn over, what outlives it is let go of.
    process.kill(turn());
    await comes(['Normal', all]);
  } finally {
    for (const id of [turn(), pid()].filter(Boolean)) spawnSync('taskkill', ['/PID', String(id), '/T', '/F'], { stdio: 'ignore' });
    await pause(1500); // (Its helper ends with it.)
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
});

test('what the owner puts first by hand goes before all, the overview\'s merge and the timings too; a timing put first waits for no other', () => {
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2), t('c', 'load', 3, { timing: true }), t('m', 'merging', 4, { first: true }), t('d', 'sea', 5), t('e', 'land', 6)];
  const go = (put, tickets = all) => tickets.map((o) => (put.includes(o.id) ? { ...o, put: put.indexOf(o.id) } : o)).map((o, _, l) => mayStart(l, o.id, 10) && o.id).filter(Boolean);
  expect(go([])).toEqual(['m']);
  expect(go(['e'])).toEqual(['e']);
  expect(go(['e', 'd'], all.slice(1))).toEqual(['d', 'e']);
  // (The timing: nothing more starts, then it goes alone, before the merge.)
  expect(go(['c'])).toEqual([]);
  expect(go(['c'], all.slice(1))).toEqual(['c']);
  expect(go(['e', 'c'])).toEqual(['e']);
  expect(go(['e', 'c'], all.slice(1))).toEqual(['e']);
});

test('what is put first is read from the file their overview writes, and a spoilt one holds nobody up', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'first-'));
  try {
    for (const id of ['x', 'y']) writeFileSync(path.join(at, `${id}.ticket`), JSON.stringify({ id, who: 'sea', root: id, pid: process.pid, asked: 1 }));
    const puts = () => read(at, Date.now(), false).map((o) => o.put);
    const favs = () => read(at, Date.now(), false).map((o) => !!o.fav);
    expect(favs()).toEqual([false, false]);
    writeFileSync(path.join(at, 'favour.json'), '{"tags":["World"],"whos":["sea"]}');
    expect(favs()).toEqual([true, true]);
    expect(puts()).toEqual([undefined, undefined]);
    writeFileSync(path.join(at, 'first.json'), '{"ids":["gone","y"]}');
    expect(puts()).toEqual([undefined, 0]);
    writeFileSync(path.join(at, 'first.json'), '{"ids"');
    expect(puts()).toEqual([undefined, undefined]);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a short job goes before the longer ones, but not before one that has waited long, nor those the owner favours', () => {
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2), t('c', 'hud', 3, { brief: true })];
  const go = (tickets, now = 10) => tickets.map((o) => o.id).filter((id) => mayStart(tickets, id, now));
  expect(go(all)).toEqual(['c']);
  expect(go(all, 2 + SOON_MS)).toEqual(['b']);
  expect(go([...all, t('d', 'sea', 4, { fav: true })])).toEqual(['d']);
  expect(go([...all, t('m', 'merging', 4, { first: true })])).toEqual(['m']);
  // (A timing is passed by none that would keep it waiting.)
  expect(go([...all, t('z', 'load', 5, { timing: true })])).toEqual([]);
});

test('the sessions the owner favours go before the others that wait, but not before one that has waited long, nor a merge of the overview', () => {
  const fav = { fav: true };
  const all = [t('a', 'main', 1, { started: 1 }), t('b', 'plants', 2), t('c', 'hud', 3, fav)];
  const go = (tickets, now = 10) => tickets.map((o) => o.id).filter((id) => mayStart(tickets, id, now));
  expect(go(all)).toEqual(['c']);
  expect(go(all, 2 + FAIR_MS)).toEqual(['b']);
  expect(go([...all, t('m', 'merging', 4, { first: true })])).toEqual(['m']);
  expect(go([...all, t('p', 'sea', 5, { put: 0 })])).toEqual(['p']);
  // (Of the timings that wait, theirs first.)
  const timing = { timing: true };
  expect(go([t('b', 'plants', 2, timing), t('c', 'hud', 3, { ...timing, ...fav })])).toEqual(['c']);
});

test('what hangs in a turn is stopped, all of it, and its session told why; what works on is left alone', async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'hung-'));
  const script = new URL('./turn.mjs', import.meta.url).pathname.replace(/^\/(?=\w:)/, '');
  const runs = (who, code) =>
    new Promise((done) => {
      const child = spawn(process.execPath, [script, `--who=${who}`, '--for=a trial, one minute', '--', process.execPath, '-e', code], { env: { ...process.env, STARGATE_TURNS: at, STARGATE_STILL: '8000' } });
      let said = '';
      for (const out of [child.stdout, child.stderr]) out.on('data', (d) => (said += d));
      child.on('exit', (c) => {
        if (inner(said)) all.push(inner(said));
        done([c, said]);
      });
    });
  // (On a full computer a program told to end is there a moment longer; one that a failure leaves is ended here.)
  const all = [];
  const inner = (said) => Number(/inner (\d+)/.exec(said)?.[1]);
  const there = (pid) => {
    try {
      return process.kill(pid, 0);
    } catch {
      return false;
    }
  };
  const until = async (done) => {
    for (let k = 0; k < 100 && !done(); k++) await new Promise((go) => setTimeout(go, 200));
    return done();
  };
  const over = (pid) => until(() => pid > 0 && !there(pid));
  try {
    // (The one that hangs is the child of a child, as a test's program is.)
    const still = `require('node:child_process').spawnSync(process.execPath,['-e','console.log("inner "+process.pid);setInterval(()=>{},1e6)'],{stdio:'inherit'})`;
    const works = `const t=Date.now();const f=()=>{const a=Date.now();while(Date.now()-a<400);if(Date.now()-t<13000)setTimeout(f,100)};f()`;
    // (Started by one that is over at once, as Git Bash starts most of what it runs: what waits for it does nothing itself. On 2026-12-24 four such turns were stopped as they worked.)
    // (`ms`, how long that one stays: what hangs is not to be over by itself before a full computer has seen it.)
    const lost = (code, ms = 13_500) => `require('node:child_process').spawn(process.execPath,['-e',${JSON.stringify(`require('node:child_process').spawn(process.execPath,['-e',${JSON.stringify(code)}],{detached:true,stdio:'inherit'}).unref()`)}],{stdio:'inherit'});setTimeout(()=>{},${ms})`;
    const [hung, worked, away, gone] = await Promise.all([runs('sea', still), runs('land', works), runs('far', lost(works)), runs('gone', lost('console.log("inner "+process.pid);setInterval(()=>{},1e6)', 150_000))]);
    expect([away[0], away[1].includes('STOPPED')]).toEqual([0, false]);
    expect([gone[0], gone[1].includes('STOPPED: it hung')]).toEqual([124, true]);
    expect(await over(inner(gone[1])), 'its program is gone').toBe(true);
    expect(hung[0]).toBe(124);
    expect(hung[1]).toContain('STOPPED: it hung');
    expect(await over(inner(hung[1])), 'its program is gone').toBe(true);
    expect([worked[0], worked[1].includes('STOPPED')]).toEqual([0, false]);
    // (One written as its turn was ending is taken away by what wrote it.)
    expect(await until(() => !readdirSync(at).some((f) => f.endsWith('.stopped')))).toBe(true);
  } finally {
    for (const pid of all.filter(there)) process.kill(pid);
    rmSync(at, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
  }
  // (Each counts its own looks: on a full computer the seconds are many times as long. It failed at 40 s three times in a day.)
}, 180_000);

test('a job that runs is counted though its file is being written as one looks', () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'half-'));
  try {
    const file = path.join(at, 'a.ticket');
    writeFileSync(file, '{"id":"a","wh');
    const whole = JSON.stringify(t('a', 'merging', 1, { started: 1, pid: process.pid }));
    spawn(process.execPath, ['-e', 'setTimeout(() => require("fs").writeFileSync(process.argv[1], process.argv[2]), 100)', file, whole]);
    expect(read(at, Date.now()).map((o) => o.id)).toEqual(['a']);
  } finally {
    rmSync(at, { recursive: true, force: true });
  }
});

test('a turn goes on for four times what its session told, fifteen minutes at least', () => {
  expect(['two minutes', 'some ten minutes', 'the land'].map((w) => longest(w) / 60_000)).toEqual([15, 40, 30]);
  expect([longest('two minutes', 25 * 60_000), longest('some ten minutes', 60_000)].map((ms) => ms / 60_000)).toEqual([50, 40]);
});

test('a third job starts beside two that build, though it builds too', () => {
  const builds = { kind: 'tests', plan: ['build', 'test'] };
  const all = [t('a', 'main', 1, { ...builds, started: 1 }), t('b', 'plants', 2, { ...builds, started: 2 }), t('c', 'editor', 3, builds), t('d', 'land', 4, { kind: 'pictures', plan: ['game'] })];
  expect(all.filter((o) => mayStart(all, o.id, 10, { most: WITH_ROOM })).map((o) => o.id)).toEqual(['c']);
});

// (The owner, 2026-12-26: "timing runs shouldn't only run during the night, it's okay". Until then they waited for it by day, unless `--now` said why not.)
test('a timing runs at any hour, once nothing else does, and still takes the words that said it could not wait', () => {
  for (const h of [3, 14]) {
    const now = new Date(2026, 11, 26, h).getTime();
    const all = [t('a', 'main', now - 9, { started: now - 5 }), t('b', 'load', now - 4, { timing: true }), t('c', 'plants', now - 3)];
    const go = (of) => of.filter((o) => mayStart(of, o.id, now)).map((o) => o.id);
    expect([go(all), go(all.slice(1))]).toEqual([[], ['b']]);
  }
  expect(told(['--who=load', '--timing', '--now=which of the two ways I keep', '--', 'x']).timing).toBe(true);
});
