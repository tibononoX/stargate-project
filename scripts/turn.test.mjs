import { execFileSync, spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, expect, test } from 'vitest';
import { AT_ONCE, GATHER_MS, PASSED_MS, copies, copyOpened, doorClosed, kindOf, mayStart, opens, paused, read, stuck, told, unread } from './turn.mjs';
import { joined, summed } from './turnLoad.mjs';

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

test('a timing runs alone, and nothing starts beside it', () => {
  const running = [t('a', 'main', 1, { started: 1 }), t('b', 'load', 2, { timing: true })];
  expect(mayStart(running, 'b', 10)).toBe(false);
  expect(mayStart([running[1]], 'b', 10)).toBe(true);
  const timing = [t('b', 'load', 2, { timing: true, started: 5 }), t('c', 'plants', 6), t('d', 'plants', 7, { timing: true })];
  expect(mayStart(timing, 'c', 10)).toBe(false);
  expect(mayStart(timing, 'd', 10)).toBe(false);
});

test('timings are gathered: heavy jobs go on until two wait, or one has waited long', () => {
  const one = [t('a', 'main', 1, { started: 1 }), t('b', 'load', 2, { timing: true }), t('c', 'plants', 3)];
  expect(doorClosed(one, 10)).toBe(false);
  expect(mayStart(one, 'c', 10)).toBe(true);
  expect(mayStart(one, 'c', 2 + GATHER_MS)).toBe(false);
  const two = [...one, t('d', 'plants', 4, { timing: true })];
  expect(mayStart(two, 'c', 10)).toBe(false);
  // The first done, the second goes before the heavy jobs that wait.
  const next = two.filter((o) => o.id !== 'a' && o.id !== 'b');
  expect(mayStart(next, 'd', 10)).toBe(true);
  expect(mayStart(next, 'c', 10)).toBe(false);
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
  // (What the owner puts before the rest: the worlds' clock at real time, until it is merged.)
  expect(told(['--who=3d-design', '--first', '--', 'x']).first).toBe(true);
  expect(() => told(['--who=plants', '--first', '--', 'x'])).toThrow();
  expect(() => told(['--who=merging', '--first', '--timing', '--', 'x'])).toThrow();
});

test('a timing waits for the open copies, the others go on, and none more is opened', () => {
  const timing = t('b', 'load', 2, { timing: true, copies: ['editor'] });
  const late = 2 + GATHER_MS;
  const all = [timing, t('c', 'plants', 3), t('d', 'sea', 4, { kind: 'open' }), t('e', 'main', 5)];
  expect(['b', 'c', 'd', 'e'].filter((id) => mayStart(all, id, late))).toEqual(['c', 'e']);
  // Closed: the timing holds the others back again, and goes.
  const closed = [{ ...timing, copies: undefined }, ...all.slice(1)];
  expect(['b', 'c', 'd', 'e'].filter((id) => mayStart(closed, id, late))).toEqual(['b']);
  // One of another session, which has no copy to wait for, goes meanwhile.
  expect(mayStart([timing, t('f', 'editor', 6, { timing: true })], 'f', 10)).toBe(true);
  // A copy may be opened while a timing only gathers others.
  expect(mayStart([t('a', 'main', 1, { started: 1 }), timing, all[2]], 'd', 10)).toBe(true);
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
  const job = `const f=require('fs');f.appendFileSync('${log}','+');setTimeout(()=>{f.appendFileSync('${log}','-');process.exit(3)},700)`;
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

test('one copy is open at a time: a second waits even beside a free turn, the others go on', () => {
  const copy = { kind: 'open' };
  const all = [t('a', 'plants', 1, { started: 1, ...copy }), t('b', 'sea', 2, copy), t('c', 'land', 3, { kind: 'tests' })];
  expect(['b', 'c'].filter((id) => mayStart(all, id, 10))).toEqual(['c']);
  expect(mayStart(all.slice(0, 2), 'b', 10)).toBe(false);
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

test('two stretches of a turn are told as one, each by how long it was', () => {
  const a = { cpu: 80, high: 95, beside: 1, free: 20, room: 5 };
  const b = { cpu: 20, high: 40, alone: 20, beside: 0, free: 25, card: 30, held: 900, room: 10 };
  expect(joined(a, 1000, b, 3000)).toEqual({ cpu: 35, high: 95, alone: 20, beside: 1, free: 20, card: 30, held: 900, room: 15 });
  expect(joined(undefined, 0, b, 1)).toBe(b);
});

test('a turn that leaves a copy open is held until the copy is closed, then written once', { timeout: 40_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'kept-'));
  const until = async (what) => {
    for (let k = 0; k < 150; k++) {
      const got = what();
      if (got) return got;
      await new Promise((r) => setTimeout(r, 100)); // Not an animation: a test's own wait.
    }
    throw new Error('waited 15 s for nothing');
  };
  let copy;
  try {
    // (A program that stands for the game: it runs on once the turn's command is over.)
    const here = JSON.stringify(new URL('./turn.mjs', import.meta.url).href);
    const opens = `const { spawn } = await import('node:child_process'); const { copyOpened } = await import(${here}); const c = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 60000)'], { detached: true, stdio: 'ignore' }); c.unref(); copyOpened(c.pid); process.exit(0);`;
    const said = execFileSync(process.execPath, [new URL('./turn.mjs', import.meta.url).pathname.replace(/^\/(?=\w:)/, ''), '--who=sea', '--for=A copy opened', '--', process.execPath, '--input-type=module', '-e', opens], { env: { ...process.env, STARGATE_TURNS: at }, encoding: 'utf8' });
    expect(said).toContain('keeps this turn until it is closed');
    const tickets = () => readdirSync(at).filter((f) => f.endsWith('.ticket'));
    const held = JSON.parse(readFileSync(path.join(at, tickets()[0]), 'utf8'));
    [copy] = held.kept;
    expect([held.who, held.kind, held.started > 0, readdirSync(at).includes('done.jsonl')]).toEqual(['sea', 'open', true, false]);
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
  const go = (tickets) => tickets.map((o) => o.id).filter((id) => mayStart(tickets, id, 10, true));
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
