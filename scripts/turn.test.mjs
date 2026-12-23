import { spawn } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, expect, test } from 'vitest';
import { AT_ONCE, GATHER_MS, doorClosed, mayStart, told, unread } from './turn.mjs';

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
  expect(readdirSync(dir).filter((f) => f.endsWith('.ticket') || f === 'lock')).toEqual([]);
  expect((await run('list')).out).toContain('nothing runs');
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
